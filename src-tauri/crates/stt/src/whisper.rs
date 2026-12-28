//! Local Whisper STT provider using whisper.cpp via whisper-rs.
//!
//! Processes audio through the app's VAD to detect speech boundaries,
//! then runs Whisper inference on each speech segment. Emits the same
//! [`TranscriptEvent`] types as the Deepgram provider.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crossbeam_channel::Receiver;
use tokio::sync::mpsc;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState};

use crate::error::SttError;
use crate::keyterms::SERMON_PROMPT;
use crate::provider::SttProvider;
use crate::segment::{split_speech, Desk, Work};
use crate::types::{TranscriptEvent, Word};

/// Convert i16 PCM samples to f32 in [-1.0, 1.0] range.
fn i16_to_f32(samples: &[i16]) -> Vec<f32> {
    samples.iter().map(|&s| f32::from(s) / 32768.0).collect()
}

/// Extract transcript text, words, and average confidence from Whisper state.
#[expect(clippy::cast_precision_loss, reason = "timestamps and word counts are small enough")]
fn extract_segments(state: &WhisperState) -> (String, Vec<Word>, f64) {
    let n_segments = state.full_n_segments();
    let mut full_text = String::new();
    let mut words = Vec::new();
    let mut total_confidence: f64 = 0.0;

    for i in 0..n_segments {
        let Some(segment) = state.get_segment(i) else { continue; };
        let text = segment.to_str_lossy().unwrap_or_default().to_string();
        let start_ts = segment.start_timestamp();
        let end_ts = segment.end_timestamp();

        let start_sec = start_ts as f64 / 100.0;
        let end_sec = end_ts as f64 / 100.0;
        let confidence = 0.9;

        let n_words = text.split_whitespace().count();
        if n_words > 0 {
            let duration_per_word = (end_sec - start_sec) / n_words as f64;
            for (j, word_text) in text.split_whitespace().enumerate() {
                let w_start = start_sec + (j as f64 * duration_per_word);
                let w_end = w_start + duration_per_word;
                words.push(Word {
                    text: word_text.to_lowercase(),
                    start: w_start,
                    end: w_end,
                    confidence,
                    punctuated_word: Some(word_text.to_string()),
                });
            }
        }

        full_text.push_str(&text);
        total_confidence += confidence;
    }

    let avg_confidence = if n_segments > 0 {
        total_confidence / f64::from(n_segments)
    } else {
        0.0
    };

    (full_text.trim().to_string(), words, avg_confidence)
}

/// Local Whisper STT provider.
pub struct WhisperProvider {
    model_path: PathBuf,
    language: Option<String>,
    n_threads: i32,
    cancelled: Arc<AtomicBool>,
}

impl WhisperProvider {
    /// Create a new Whisper provider.
    ///
    /// - `model_path`: path to a GGML model file
    /// - `language`: ISO language code (e.g. "en") or `None` for auto-detect
    /// - `n_threads`: number of CPU threads for inference
    pub fn new(model_path: PathBuf, language: Option<String>, n_threads: i32) -> Self {
        Self {
            model_path,
            language,
            n_threads: n_threads.max(1),
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl std::fmt::Debug for WhisperProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WhisperProvider")
            .field("model_path", &self.model_path)
            .field("language", &self.language)
            .field("n_threads", &self.n_threads)
            .finish_non_exhaustive()
    }
}

#[async_trait::async_trait]
impl SttProvider for WhisperProvider {
    async fn start(
        &self,
        audio_rx: Receiver<Vec<i16>>,
        event_tx: mpsc::Sender<TranscriptEvent>,
    ) -> Result<(), SttError> {
        if !self.model_path.exists() {
            return Err(SttError::ModelNotFound(format!(
                "Whisper model not found: {}",
                self.model_path.display()
            )));
        }

        let _ = event_tx.send(TranscriptEvent::Connected).await;

        let model_path = self.model_path.clone();
        let language = self.language.clone();
        let n_threads = self.n_threads;
        let cancelled = self.cancelled.clone();

        let desk = Arc::new(Desk::default());

        let (split_desk, split_events) = (desk.clone(), event_tx.clone());
        let splitter = tokio::task::spawn_blocking(move || {
            split_speech(&audio_rx, &*split_desk, &split_events, &cancelled);
            split_desk.close();
        });

        let events = event_tx.clone();
        let listener = tokio::task::spawn_blocking(move || {
            let result = Engine::load(&model_path, language, n_threads)
                .and_then(|mut engine| listen(&mut engine, &desk, &events));
            if let Err(e) = result {
                log::error!("[Whisper] {e}");
                let _ = events.blocking_send(TranscriptEvent::Error(e));
            }
            desk.close();
        });

        let _ = tokio::join!(splitter, listener);
        let _ = event_tx.send(TranscriptEvent::Disconnected).await;

        Ok(())
    }

    fn stop(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    fn name(&self) -> &'static str {
        "whisper"
    }
}

/// Transcribes until the audio ends. While someone is still speaking it shows
/// the words so far, so a verse can appear before the sentence is over.
fn listen(engine: &mut Engine, desk: &Desk, events: &mpsc::Sender<TranscriptEvent>) -> Result<(), String> {
    log::info!("[Whisper] Model loaded, ready to listen");
    let mut seen = 0;
    while let Some(work) = desk.next(seen) {
        let (audio, finished) = match work {
            Work::Phrase(audio) => (audio, true),
            Work::SoFar(audio) => (audio, false),
        };
        let start = std::time::Instant::now();
        let (transcript, words, confidence) = engine.transcribe(&audio)?;
        log::info!(
            "[Whisper] {} ms of speech in {} ms, finished={finished}",
            audio.len() / 16,
            start.elapsed().as_millis()
        );
        seen = if finished { 0 } else { audio.len() };
        if desk.fell_behind() {
            let _ = events.blocking_send(TranscriptEvent::Behind);
        }
        if !transcript.is_empty() {
            let _ = events.blocking_send(if finished {
                TranscriptEvent::Final { transcript, words, confidence, speech_final: true }
            } else {
                TranscriptEvent::Partial { transcript, words }
            });
        }
        if finished {
            let _ = events.blocking_send(TranscriptEvent::UtteranceEnd);
        }
    }
    Ok(())
}

/// A loaded Whisper model, ready to turn speech into text.
pub struct Engine {
    state: WhisperState,
    language: Option<String>,
    n_threads: i32,
}

impl Engine {
    /// # Errors
    ///
    /// Returns a message fit for the operator when this computer cannot run
    /// the model or the file is damaged.
    pub fn load(model_path: &std::path::Path, language: Option<String>, n_threads: i32) -> Result<Self, String> {
        // The engine is compiled for these; without them it would crash the app.
        #[cfg(target_arch = "x86_64")]
        if !(std::is_x86_feature_detected!("avx2")
            && std::is_x86_feature_detected!("fma")
            && std::is_x86_feature_detected!("f16c")
            && std::is_x86_feature_detected!("bmi2"))
        {
            return Err("This computer's processor is too old to listen offline. Use Cloud (Deepgram) in Settings.".into());
        }
        let mut params = WhisperContextParameters::default();
        params.use_gpu(cfg!(all(target_os = "macos", target_arch = "aarch64")));
        let state = WhisperContext::new_with_params(model_path, params)
            .and_then(|ctx| ctx.create_state())
            .map_err(|e| format!("Could not load the offline speech model: {e}"))?;
        Ok(Self { state, language, n_threads: n_threads.max(1) })
    }

    /// Transcribe 16 kHz mono audio.
    ///
    /// # Errors
    ///
    /// Returns a message when the model fails on this audio.
    pub fn transcribe(&mut self, audio: &[i16]) -> Result<(String, Vec<Word>, f64), String> {
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_language(Some(self.language.as_deref().unwrap_or("en")));
        params.set_n_threads(self.n_threads);
        params.set_initial_prompt(SERMON_PROMPT);
        params.set_print_progress(false);
        params.set_print_special(false);
        params.set_print_realtime(false);
        params.set_single_segment(true);
        params.set_no_context(true);
        params.set_no_timestamps(true);
        // Never start again with other settings: on unclear speech Whisper
        // would do the same phrase up to six times over.
        params.set_temperature_inc(0.0);
        params.set_max_tokens(100);
        params.set_no_speech_thold(0.6);
        params.set_suppress_blank(true);
        params.set_suppress_nst(true);
        if !cfg!(all(target_os = "macos", target_arch = "aarch64")) {
            params.set_audio_ctx(audio_context(audio.len()));
        }
        self.state
            .full(params, &i16_to_f32(audio))
            .map_err(|e| format!("Offline listening failed: {e}"))?;
        Ok(extract_segments(&self.state))
    }
}

/// How much of Whisper's 30 second window to process, in 20 ms steps. Without
/// a graphics chip, skipping the empty part makes short phrases much faster.
/// Below 768 Whisper starts to repeat itself.
fn audio_context(samples: usize) -> i32 {
    let steps = samples / 320 + 128;
    i32::try_from(steps.next_multiple_of(64).clamp(768, 1500)).unwrap_or(1500)
}
