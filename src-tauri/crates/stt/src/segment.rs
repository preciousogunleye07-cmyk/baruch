//! Cuts live audio into phrases for engines that take one recording at a time.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crossbeam_channel::Receiver;
use rhema_audio::{AudioFrame, Vad, VadConfig, VadTransition};
use tokio::sync::mpsc;

use crate::types::TranscriptEvent;

/// Maximum audio buffer before force-flushing to inference (10 seconds at 16 kHz).
const MAX_BUFFER_SAMPLES: usize = 16_000 * 10;

/// Minimum audio buffer for inference (1.0 seconds).
/// Whisper warns "input is too short" below 1s.
const MIN_BUFFER_SAMPLES: usize = 16_000;

/// Reads audio until it ends or `cancelled` is set, sending each phrase to
/// `speech_tx`. Blocks, so run it on a blocking thread.
#[expect(clippy::cast_precision_loss, reason = "sample counts are small")]
pub(crate) fn split_speech(
    audio_rx: &Receiver<Vec<i16>>,
    speech_tx: &mpsc::Sender<Vec<i16>>,
    event_tx: &mpsc::Sender<TranscriptEvent>,
    cancelled: &AtomicBool,
) {
    // Higher thresholds than default to avoid sending near-silence
    // to Whisper (which causes hallucinations).
    let vad_config = VadConfig {
        silence_threshold: 0.01,
        frame_threshold: 0.005,
        min_voice_frames: 6,
        ..VadConfig::default()
    };
    let mut vad = Vad::new(vad_config);
    let mut audio_buffer: Vec<i16> = Vec::new();
    let mut frames_seen: u64 = 0;

    loop {
        if speech_tx.is_closed() {
            // Nobody is transcribing any more.
            break;
        }
        if cancelled.load(Ordering::SeqCst) {
            if audio_buffer.len() >= MIN_BUFFER_SAMPLES {
                let _ = speech_tx.blocking_send(std::mem::take(&mut audio_buffer));
            }
            break;
        }

        match audio_rx.recv_timeout(Duration::from_millis(50)) {
            Ok(samples) => {
                let frame = AudioFrame { samples, timestamp_ms: 0 };
                let result = vad.process(&frame);

                if let Some(transition) = result.transition {
                    match transition {
                        VadTransition::SpeechStarted => {
                            let _ = event_tx
                                .blocking_send(TranscriptEvent::SpeechStarted);
                        }
                        VadTransition::SpeechEnded => {
                            log::info!(
                                "[SPEECH] flush on SpeechEnded: audio_buffer={} samples ({:.1}s)",
                                audio_buffer.len(),
                                audio_buffer.len() as f64 / 16_000.0,
                            );
                            if audio_buffer.len() >= MIN_BUFFER_SAMPLES {
                                let _ = speech_tx
                                    .blocking_send(std::mem::take(&mut audio_buffer));
                            } else {
                                audio_buffer.clear();
                            }
                        }
                    }
                }

                for frame in result.frames {
                    audio_buffer.extend_from_slice(&frame.samples);
                    frames_seen += 1;
                }

                if frames_seen.is_multiple_of(50) && !audio_buffer.is_empty() {
                    log::debug!(
                        "[SPEECH] audio_buffer={} samples ({:.1}s) frames_seen={frames_seen}",
                        audio_buffer.len(),
                        audio_buffer.len() as f64 / 16_000.0,
                    );
                }

                if audio_buffer.len() >= MAX_BUFFER_SAMPLES {
                    log::warn!(
                        "[SPEECH] flush on MAX_BUFFER ({} samples / {:.1}s) — VAD never closed",
                        audio_buffer.len(),
                        audio_buffer.len() as f64 / 16_000.0,
                    );
                    let _ = speech_tx.blocking_send(std::mem::take(&mut audio_buffer));
                }
            }
            Err(crossbeam_channel::RecvTimeoutError::Timeout) => {}
            Err(crossbeam_channel::RecvTimeoutError::Disconnected) => {
                if audio_buffer.len() >= MIN_BUFFER_SAMPLES {
                    let _ = speech_tx.blocking_send(std::mem::take(&mut audio_buffer));
                }
                break;
            }
        }
    }
}
