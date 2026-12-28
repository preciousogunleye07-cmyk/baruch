//! Cuts live audio into phrases for engines that take one recording at a time.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

use crossbeam_channel::{Receiver, RecvTimeoutError};
use rhema_audio::{AudioFrame, Vad, VadConfig, VadTransition};
use tokio::sync::mpsc;

use crate::types::TranscriptEvent;

const RATE: usize = 16_000;

/// Samples per frame, 64 ms. The voice detector counts frames, and computers
/// deliver anything from 10 ms to 100 ms at a time, so frames are rebuilt here.
/// Without this, a 10 ms microphone ends a phrase at every tiny gap.
const FRAME: usize = 1024;

/// Longest phrase before it is cut at its quietest recent moment.
const MAX_PHRASE: usize = RATE * 8;

/// Whisper refuses less than a second, so short phrases are padded to this.
const MIN_PHRASE: usize = RATE + RATE / 10;

/// Shorter sounds than this are coughs and knocks, not words.
const MIN_SPEECH: usize = RATE / 3;

/// Takes the phrases as they are cut.
pub(crate) trait Sink {
    /// A finished phrase.
    fn phrase(&self, audio: Vec<i16>);
    /// The phrase being spoken right now, so far.
    fn so_far(&self, _audio: &[i16]) {}
    /// Nobody is transcribing any more.
    fn closed(&self) -> bool;
}

impl Sink for mpsc::Sender<Vec<i16>> {
    fn phrase(&self, audio: Vec<i16>) {
        // Never wait: a slow service must not stop the microphone.
        if self.try_send(audio).is_err() {
            log::warn!("[SPEECH] phrase dropped, the service is behind");
        }
    }
    fn closed(&self) -> bool {
        self.is_closed()
    }
}

/// Reads audio until it ends or `cancelled` is set. Blocks, so run it on a
/// blocking thread.
pub(crate) fn split_speech(
    audio_rx: &Receiver<Vec<i16>>,
    sink: &impl Sink,
    event_tx: &mpsc::Sender<TranscriptEvent>,
    cancelled: &AtomicBool,
) {
    let mut vad = Vad::new(VadConfig {
        // Above the default, so near-silence never reaches Whisper, which
        // makes words up when it hears nothing.
        silence_threshold: 0.01,
        frame_threshold: 0.005,
        silence_frame_count: 8, // about half a second
        max_utterance_frames: usize::MAX,
        ..VadConfig::default()
    });
    let mut incoming: Vec<i16> = Vec::new();
    let mut phrase: Vec<i16> = Vec::new();

    while !sink.closed() && !cancelled.load(Ordering::SeqCst) {
        match audio_rx.recv_timeout(Duration::from_millis(50)) {
            Ok(samples) => incoming.extend(samples),
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
        }
        while incoming.len() >= FRAME {
            let rest = incoming.split_off(FRAME);
            let samples = std::mem::replace(&mut incoming, rest);
            let result = vad.process(&AudioFrame { samples, timestamp_ms: 0 });
            for frame in result.frames {
                phrase.extend(frame.samples);
            }
            match result.transition {
                Some(VadTransition::SpeechStarted) => {
                    let _ = event_tx.try_send(TranscriptEvent::SpeechStarted);
                }
                Some(VadTransition::SpeechEnded) => finish(sink, std::mem::take(&mut phrase)),
                None => {}
            }
            if phrase.len() >= MAX_PHRASE {
                let rest = phrase.split_off(quietest_moment(&phrase));
                finish(sink, std::mem::replace(&mut phrase, rest));
            }
        }
        if phrase.len() >= RATE {
            sink.so_far(&phrase);
        }
    }
    finish(sink, phrase);
}

fn finish(sink: &impl Sink, mut audio: Vec<i16>) {
    if audio.len() < MIN_SPEECH {
        return;
    }
    if audio.len() < MIN_PHRASE {
        audio.resize(MIN_PHRASE, 0);
    }
    sink.phrase(audio);
}

/// Where to cut a long phrase: the quietest 50 ms of its last two seconds, so
/// a reference is less likely to be split in the middle.
fn quietest_moment(audio: &[i16]) -> usize {
    const STEP: usize = RATE / 20;
    let start = audio.len().saturating_sub(RATE * 2);
    audio[start..]
        .chunks_exact(STEP)
        .enumerate()
        .min_by_key(|(_, c)| c.iter().map(|s| u64::from(s.unsigned_abs())).sum::<u64>())
        .map_or(audio.len(), |(i, _)| start + i * STEP + STEP / 2)
}

/// What an engine should work on next.
pub(crate) enum Work {
    Phrase(Vec<i16>),
    SoFar(Vec<i16>),
}

#[derive(Default)]
struct Waiting {
    phrases: VecDeque<Vec<i16>>,
    so_far: Option<Vec<i16>>,
    closed: bool,
    behind: bool,
}

/// Hands audio to an engine that may be slower than speech. The engine always
/// gets the newest words, and old audio never piles up.
#[derive(Default)]
pub(crate) struct Desk {
    waiting: Mutex<Waiting>,
    changed: Condvar,
}

impl Desk {
    fn lock(&self) -> std::sync::MutexGuard<'_, Waiting> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn close(&self) {
        self.lock().closed = true;
        self.changed.notify_all();
    }

    /// True once each time old audio had to be thrown away.
    pub(crate) fn fell_behind(&self) -> bool {
        std::mem::take(&mut self.lock().behind)
    }

    /// Waits for audio. `None` when listening has ended. `seen` is the length
    /// of the unfinished phrase already transcribed; half a second must be
    /// added to it before it is worth another look.
    pub(crate) fn next(&self, seen: usize) -> Option<Work> {
        let mut w = self.lock();
        loop {
            if let Some(mut audio) = w.phrases.pop_front() {
                // Phrases that queued up are quicker to do as one.
                while w.phrases.front().is_some_and(|p| audio.len() + p.len() <= RATE * 20) {
                    audio.extend(w.phrases.pop_front().unwrap_or_default());
                }
                return Some(Work::Phrase(audio));
            }
            if w.closed {
                return None;
            }
            if w.so_far.as_ref().is_some_and(|a| a.len() >= seen + RATE / 2 || a.len() < seen) {
                return w.so_far.take().map(Work::SoFar);
            }
            w = self.changed.wait(w).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

impl Sink for Desk {
    fn phrase(&self, audio: Vec<i16>) {
        let mut w = self.lock();
        w.so_far = None;
        w.phrases.push_back(audio);
        // A verse named half a minute ago is no use on screen now.
        while w.phrases.iter().map(Vec::len).sum::<usize>() > RATE * 20 && w.phrases.len() > 1 {
            w.phrases.pop_front();
            w.behind = true;
        }
        self.changed.notify_all();
    }

    fn so_far(&self, audio: &[i16]) {
        self.lock().so_far = Some(audio.to_vec());
        self.changed.notify_all();
    }

    fn closed(&self) -> bool {
        self.lock().closed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(ms: usize) -> Vec<i16> {
        (0..ms * 16).map(|i| if i % 40 < 20 { 6000 } else { -6000 }).collect()
    }

    /// Phrases cut from `audio` when it arrives in pieces of `slice` samples.
    fn cut(audio: &[i16], slice: usize) -> Vec<usize> {
        let (tx, rx) = crossbeam_channel::unbounded();
        audio.chunks(slice).for_each(|c| tx.send(c.to_vec()).unwrap());
        drop(tx);
        let (out, mut phrases) = mpsc::channel(32);
        let (events, _keep) = mpsc::channel(32);
        split_speech(&rx, &out, &events, &AtomicBool::new(false));
        std::iter::from_fn(|| phrases.try_recv().ok()).map(|p| p.len()).collect()
    }

    #[test]
    fn short_gaps_do_not_cut_a_sentence_on_any_microphone() {
        let mut audio = Vec::new();
        for _ in 0..5 {
            audio.extend(tone(600));
            audio.extend(vec![0; 200 * 16]); // the gap between words
        }
        audio.extend(vec![0; 1000 * 16]);
        for slice in [160, 512, 1024, 1600] {
            assert_eq!(cut(&audio, slice).len(), 1, "slice {slice}");
        }
    }

    #[test]
    fn a_short_phrase_is_kept_and_padded() {
        let mut audio = tone(600);
        audio.extend(vec![0; 1000 * 16]);
        assert_eq!(cut(&audio, 160).first().map(|n| *n >= MIN_PHRASE), Some(true));
    }

    #[test]
    fn nonstop_speech_is_cut_without_losing_any() {
        let audio = tone(20_000);
        let phrases = cut(&audio, 160);
        assert!(phrases.len() >= 3 && phrases.iter().all(|n| *n <= MAX_PHRASE + FRAME));
        assert!(phrases.iter().sum::<usize>() >= audio.len() - FRAME * 2);
    }

    #[test]
    fn a_slow_engine_gets_the_newest_words() {
        let desk = Desk::default();
        for _ in 0..6 {
            desk.phrase(vec![1; RATE * 8]);
        }
        assert!(desk.fell_behind() && !desk.fell_behind());
        assert!(matches!(desk.next(0), Some(Work::Phrase(a)) if a.len() == RATE * 16));
        desk.so_far(&vec![1; RATE]);
        assert!(matches!(desk.next(0), Some(Work::SoFar(_))));
        desk.close();
        assert!(desk.next(0).is_none());
    }
}
