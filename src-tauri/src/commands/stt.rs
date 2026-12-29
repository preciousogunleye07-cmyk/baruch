#![expect(clippy::needless_pass_by_value, reason = "Tauri command extractors require pass-by-value")]

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, Manager, State};

use crate::events::{
    AudioLevelPayload, TranscriptPayload, EVENT_AUDIO_LEVEL, EVENT_AUDIO_SOURCE_LOST,
    EVENT_AUDIO_SOURCE_RECOVERED, EVENT_TRANSCRIPT_FINAL, EVENT_TRANSCRIPT_PARTIAL,
};
use crate::state::AppState;

/// Epoch milliseconds — the shared clock for `[LAT]` latency marks. The
/// frontend logs `Date.now()` through the `ui_mark` command, so backend and
/// webview timestamps interleave comparably in one log.
pub(crate) fn epoch_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default()
}

/// Truncate a string to at most `max_bytes`, snapping to a valid UTF-8 char boundary.
fn truncate_safe(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}
use rhema_audio::{AudioConfig, AudioFrame};
use rhema_stt::{CloudClient, CloudConfig, DeepgramClient, SttConfig, SttProvider, TranscriptEvent};

/// Start the full audio-capture-to-transcription pipeline.
///
/// 1. Opens the microphone via cpal (on a dedicated thread so the non-Send
///    `AudioCapture` never crosses thread boundaries).
/// 2. Connects to the selected STT provider (Deepgram cloud or Whisper local).
/// 3. Fans audio out to both the level meter (emits `audio_level` events) and STT.
/// 4. Receives transcripts and emits `transcript_partial` / `transcript_final` events.
/// 5. On final transcripts, runs the detection pipeline and emits `verse_detected` events.
#[expect(clippy::too_many_lines, reason = "pipeline setup is inherently complex")]
#[tauri::command]
pub async fn start_transcription(
    app: AppHandle,
    state: State<'_, Mutex<AppState>>,
    api_key: String,
    device_id: Option<String>,
    gain: Option<f32>,
    provider: Option<String>,
    base_url: Option<String>,
    model: Option<String>,
    gemini_key: Option<String>,
) -> Result<(), String> {
    // ── 1. Guard: already running? ──────────────────────────────────────
    let (stt_active, audio_active, audio_test_active) = {
        let app_state = state.lock().map_err(|e| e.to_string())?;
        if app_state.stt_active.load(Ordering::Relaxed) {
            return Err("Transcription is already running".into());
        }
        (
            app_state.stt_active.clone(),
            app_state.audio_active.clone(),
            app_state.audio_test_active.clone(),
        )
    };

    // Transcription preempts a running audio test — both would open the same
    // capture device. Clearing the flag makes the test thread exit within
    // ~100 ms; the short sleep lets its cpal stream drop first.
    if audio_test_active.swap(false, Ordering::SeqCst) {
        log::info!("Preempting running audio test for transcription");
        tokio::time::sleep(Duration::from_millis(200)).await;
    }

    let provider_name = provider.as_deref().unwrap_or("deepgram");

    // ── 2. Build the STT provider ───────────────────────────────────────
    let stt_provider: Box<dyn SttProvider> = match provider_name {
        #[cfg(feature = "whisper")]
        "whisper" => {
            let model_path = rhema_stt::models::find_model(&whisper_dirs(&app)).ok_or_else(|| {
                "The offline speech model is not installed yet. Open Settings, then Listening, and install one."
                    .to_string()
            })?;

            let n_threads = whisper_threads();

            log::info!(
                "Starting Whisper transcription: model={}, threads={n_threads}, device_id={device_id:?}",
                model_path.display()
            );

            Box::new(rhema_stt::WhisperProvider::new(
                model_path,
                None,
                n_threads,
            ))
        }
        #[cfg(not(feature = "whisper"))]
        "whisper" => {
            return Err(
                "Whisper support not compiled. Rebuild with --features whisper".into(),
            );
        }
        "cloud" => {
            let config = CloudConfig::new(&base_url.unwrap_or_default(), &model.unwrap_or_default(), &api_key)?;
            log::info!("Starting online transcription: model={}, device_id={device_id:?}", config.model);
            Box::new(CloudClient::new(config))
        }
        "browser" => Box::new(crate::browser_listening::BrowserListening::new(
            app.clone(),
            app.state::<rhema_api::Hearing>().inner().clone(),
        )),
        _ => {
            // Deepgram (default)
            let resolved_api_key = if api_key.is_empty() {
                std::env::var("DEEPGRAM_API_KEY").unwrap_or_default()
            } else {
                api_key
            };

            if resolved_api_key.is_empty() {
                return Err(
                    "No Deepgram API key provided. Set it in Settings or via DEEPGRAM_API_KEY env var."
                        .into(),
                );
            }

            // Never log key material: this file is exported by users for
            // support, and a prefix is still a prefix of a secret.
            log::info!(
                "Starting Deepgram transcription: api_key={}, device_id={device_id:?}, gain={gain:?}",
                if resolved_api_key.is_empty() { "missing" } else { "set" }
            );

            let stt_config = SttConfig {
                api_key: resolved_api_key,
                model: "nova-3".to_string(),
                sample_rate: 16_000,
                encoding: "linear16".to_string(),
                language: None,
            };

            Box::new(DeepgramClient::new(stt_config))
        }
    };

    stt_active.store(true, Ordering::SeqCst);
    audio_active.store(true, Ordering::SeqCst);

    // ── 3. Prepare channels ─────────────────────────────────────────────
    let (audio_send_tx, audio_send_rx) = crossbeam_channel::bounded::<Vec<i16>>(64);

    // ── 4. Spawn the audio-capture + fan-out thread ─────────────────────
    // cpal's `Stream` (inside `AudioCapture`) is !Send, so we must create
    // and drop it on the same thread. This thread:
    //   a) starts the cpal capture
    //   b) reads AudioFrames
    //   c) computes levels → emits audio_level events
    //   d) forwards samples to STT provider via crossbeam
    let gain_val = gain.unwrap_or(1.0).clamp(0.0, 2.0);
    let fan_active = stt_active.clone();
    let fan_app = app.clone();

    std::thread::Builder::new()
        .name("audio-fanout".into())
        .spawn(move || {
            // Watchdog flag — set by cpal's stream-error callback when the OS
            // device vanishes. The outer loop polls this (and frame silence)
            // to detect loss and rebuild the capture once the device returns.
            let device_lost = Arc::new(AtomicBool::new(false));
            let mut frame_count: u64 = 0;
            let mut announced_lost = false;

            // Outer loop: rebuild `AudioCapture` whenever the device is lost
            // and reappears. Exits only when `fan_active` is cleared by
            // `stop_transcription`.
            'outer: loop {
                if !fan_active.load(Ordering::SeqCst) {
                    break 'outer;
                }

                let config = AudioConfig {
                    device_id: device_id.clone(),
                    sample_rate: 16_000,
                    gain: gain_val,
                };

                let (audio_tx, audio_rx) = crossbeam_channel::bounded::<AudioFrame>(64);
                device_lost.store(false, Ordering::SeqCst);

                let capture = match rhema_audio::capture::start(
                    config,
                    audio_tx,
                    device_lost.clone(),
                ) {
                    Ok(c) => {
                        if announced_lost {
                            log::info!("[AUDIO] Source recovered — capture rebuilt");
                            let _ = fan_app.emit(EVENT_AUDIO_SOURCE_RECOVERED, ());
                            announced_lost = false;
                        }
                        c
                    }
                    Err(e) => {
                        if !announced_lost {
                            log::warn!(
                                "[AUDIO] Source unavailable: {e} — waiting for reconnect"
                            );
                            let _ = fan_app.emit(EVENT_AUDIO_SOURCE_LOST, ());
                            announced_lost = true;
                            // Drop level meter to zero so UI reflects the gap.
                            let _ = fan_app.emit(
                                EVENT_AUDIO_LEVEL,
                                AudioLevelPayload { rms: 0.0, peak: 0.0 },
                            );
                        }
                        std::thread::sleep(Duration::from_millis(750));
                        continue 'outer;
                    }
                };

                log::info!("Audio capture started on fanout thread");

                let mut last_frame_at = Instant::now();

                // Inner loop: pump frames until loss is detected or stop is requested.
                loop {
                    if !fan_active.load(Ordering::SeqCst) {
                        capture.stop();
                        break 'outer;
                    }

                    // Loss signal #1: cpal's err_fn fired.
                    // Loss signal #2: no frames for >2s (some platforms silently
                    // stop delivering rather than calling err_fn).
                    if device_lost.load(Ordering::SeqCst)
                        || last_frame_at.elapsed() > Duration::from_secs(2)
                    {
                        log::warn!(
                            "[AUDIO] Source lost (err_flag={}, silent_for={:?}) — dropping capture",
                            device_lost.load(Ordering::SeqCst),
                            last_frame_at.elapsed()
                        );
                        if !announced_lost {
                            let _ = fan_app.emit(EVENT_AUDIO_SOURCE_LOST, ());
                            let _ = fan_app.emit(
                                EVENT_AUDIO_LEVEL,
                                AudioLevelPayload { rms: 0.0, peak: 0.0 },
                            );
                            announced_lost = true;
                        }
                        break; // drop `capture`, outer loop rebuilds
                    }

                    match audio_rx.recv_timeout(Duration::from_millis(100)) {
                        Ok(frame) => {
                            last_frame_at = Instant::now();
                            frame_count += 1;

                            // (a) Compute audio levels at ~15 Hz
                            //     At 16 kHz with ~1024-sample frames, every 4th frame is ~15 Hz.
                            if frame_count % 4 == 0 {
                                let level = rhema_audio::meter::compute_level(&frame.samples);
                                let _ = fan_app.emit(
                                    EVENT_AUDIO_LEVEL,
                                    AudioLevelPayload {
                                        rms: level.rms,
                                        peak: level.peak,
                                    },
                                );
                            }

                            // (b) Forward all audio to STT provider
                            let _ = audio_send_tx.try_send(frame.samples);
                        }
                        Err(crossbeam_channel::RecvTimeoutError::Timeout) => {}
                        Err(crossbeam_channel::RecvTimeoutError::Disconnected) => {
                            // Capture's sender was dropped — fall through to rebuild.
                            break;
                        }
                    }
                }

                // Dropping `capture` stops the cpal stream.
                capture.stop();
            }

            log::info!("Audio capture stopped on fanout thread");
        })
        .map_err(|e| {
            stt_active.store(false, Ordering::SeqCst);
            audio_active.store(false, Ordering::SeqCst);
            format!("Failed to spawn audio fanout thread: {e}")
        })?;

    // ── 5. Spawn the STT provider on the tokio runtime ──────────────────
    let (event_tx, mut event_rx) = tokio::sync::mpsc::channel::<TranscriptEvent>(64);

    let conn_active = stt_active.clone();
    let provider_log_name = stt_provider.name().to_string();
    let provider_log_name_for_settle = stt_provider.name();

    // Task A: run the STT provider (Deepgram WS+REST or Whisper local).
    tauri::async_runtime::spawn(async move {
        let result = stt_provider.start(audio_send_rx, event_tx).await;
        if let Err(e) = result {
            log::error!("[STT-{provider_log_name}] Provider failed: {e}");
        }
        conn_active.store(false, Ordering::SeqCst);
        log::info!("[STT-{provider_log_name}] Provider task exited");
    });

    // Task B: consume TranscriptEvents, emit to frontend, run detection
    let evt_active = stt_active.clone();
    let event_app = app.clone();

    // Background detection channel — direct + reading mode + FTS, non-blocking.
    // Carries (transcript, is_final): partials get instant direct-reference
    // detection; finals get the full pipeline.
    let (detect_tx, mut detect_rx) = tokio::sync::mpsc::channel::<(String, bool)>(16);

    // [DIAG] Counters so we can see whether transcripts are being dropped
    // because the detection worker can't keep up. Logged every 25 sends
    // alongside current queue depth.
    let detect_sent = Arc::new(AtomicU64::new(0));
    let detect_dropped = Arc::new(AtomicU64::new(0));

    // Spawn ONE detection worker that runs direct detection first, then the
    // FTS5 pass — sequentially. They used to run concurrently on the same
    // utterance and contended for the single SQLite connection mutex, which
    // pushed direct detection from ~1-2ms to ~18ms. Sequential also lets us
    // skip the FTS pass entirely when the utterance IS a spoken reference:
    // text-searching "Revelation chapter 3 verse 4" only yields junk hits
    // that pollute (and now replace) the semantic detections column.
    //
    // PARTIALS run direct detection only. Measured with the [LAT] timeline:
    // the complete reference text was legible in a Deepgram partial 2.8-5.4s
    // before the final arrived (endpointing holds the segment open while the
    // speaker keeps talking), and the entire post-final pipeline is ~50ms —
    // so finals-only detection made spoken references feel 3-5s slow. Direct
    // detection is ~1-3ms, cheap enough for every changed partial. Reading
    // mode and the FTS pass stay finals-only. Identical repeated partials
    // (Deepgram re-emits the same text ~1/s while audio continues) are
    // skipped.
    //
    // Uses spawn_blocking so mutex locks and DB I/O don't starve the tokio
    // runtime (WebSocket readers, event emitters, etc.).
    let speech = crate::finder::Speech::default();
    if let Some(finder) = rhema_api::VerseFinder::new(gemini_key.as_deref().unwrap_or_default()) {
        crate::finder::start(app.clone(), finder, speech.clone(), stt_active.clone());
    }

    let det_app = app.clone();
    let det_speech = speech.clone();
    // Online services send words as they are said, so words that stop changing
    // mean the speaker stopped. "Next" then need not wait for the final text.
    // Offline words come in slow batches, where a gap means nothing.
    let settle = (provider_log_name_for_settle != "whisper").then_some(Duration::from_millis(600));
    tauri::async_runtime::spawn(async move {
        let mut last_partial = String::new();
        let mut utterance = rhema_detection::Utterance::default();
        let mut deadline: Option<tokio::time::Instant> = None;
        loop {
            let heard = match deadline {
                Some(at) => tokio::time::timeout_at(at, detect_rx.recv()).await,
                None => Ok(detect_rx.recv().await),
            };
            let (transcript, is_final) = match heard {
                Ok(Some(heard)) => heard,
                Ok(None) => break,
                Err(_) => {
                    deadline = None;
                    let (app, speech, text) = (det_app.clone(), det_speech.clone(), last_partial.clone());
                    utterance = tokio::task::spawn_blocking(move || {
                        let moves = utterance.new_steps(&text, true, false);
                        obey(&app, &speech, &text, &moves, &mut utterance);
                        utterance
                    })
                    .await
                    .unwrap_or_default();
                    continue;
                }
            };
            if is_final {
                deadline = None;
                last_partial.clear();
            } else {
                if transcript == last_partial {
                    continue;
                }
                last_partial = transcript.clone();
                deadline = settle.map(|s| tokio::time::Instant::now() + s);
            }
            let app_clone = det_app.clone();
            let speech = det_speech.clone();
            utterance = tokio::task::spawn_blocking(move || {
                log::info!(
                    "[LAT] worker start t={} final={is_final} {:?}",
                    epoch_ms(),
                    truncate_safe(&transcript, 40)
                );
                let named = run_direct_detection(&app_clone, &transcript, is_final, &mut utterance);
                let steps = utterance.new_steps(&transcript, is_final, named == Named::New);
                if named == Named::New {
                    crate::finder::preacher_commanded();
                    // A verse said by name needs no help from Gemini.
                    if let Ok(mut s) = speech.lock() {
                        s.obeyed();
                    }
                }
                if let Some(ask) = utterance.version_ask(&transcript) {
                    log::info!("[VOICE] version {ask:?}");
                    let _ = app_clone.emit("voice_version", ask.abbreviation());
                }
                obey(&app_clone, &speech, &transcript, &steps, &mut utterance);
                if utterance.calls_media(&transcript) {
                    log::info!("[VOICE] the media team was called");
                    crate::finder::look_again(&speech);
                    let _ = app_clone.emit("media_called", ());
                }
                if utterance.opened {
                    close_opened_chapter(&app_clone);
                }
                open_chapter_soon(&app_clone, &transcript);
                if !is_final {
                    return utterance;
                }
                if named != Named::Nothing || utterance.moved() {
                    log::info!("[DET-SEMANTIC] Skipped — utterance is a spoken reference or command");
                } else if check_reading_mode(&app_clone, &transcript) {
                    // The pastor is reading the passage on screen.
                    if let Ok(mut s) = speech.lock() {
                        s.obeyed();
                    }
                } else if !only_directions(&transcript) {
                    run_semantic_detection(&app_clone, &transcript);
                }
                rhema_detection::Utterance::default()
            })
            .await
            .unwrap_or_default();
        }
    });

    let detect_sent_evt = detect_sent.clone();
    let detect_dropped_evt = detect_dropped.clone();

    tauri::async_runtime::spawn(async move {
        while let Some(event) = event_rx.recv().await {
            if !evt_active.load(Ordering::SeqCst) {
                break;
            }

            match event {
                TranscriptEvent::Partial { transcript, .. } => {
                    if !transcript.is_empty() {
                        if let Ok(mut s) = speech.lock() {
                            s.hear(&transcript, false);
                        }
                        let t0 = std::time::Instant::now();
                        log::info!("[LAT] partial t={} {:?}", epoch_ms(), truncate_safe(&transcript, 60));
                        let _ = event_app.emit(
                            EVENT_TRANSCRIPT_PARTIAL,
                            TranscriptPayload {
                                text: transcript.clone(),
                                is_final: false,
                                confidence: 0.0,
                            },
                        );

                        // Check for translation commands on partials too (cheap string matching)
                        // This makes translation switching feel instant without waiting for speech_final
                        check_translation_command(&event_app, &transcript);

                        // Direct reference detection on partials too: the full
                        // reference is legible seconds before Deepgram issues
                        // the final. Dropped silently if the worker is busy —
                        // the final always follows and re-runs detection.
                        let _ = detect_tx.try_send((transcript.clone(), false));
                        log::debug!("[EVT] Partial processed in {:?}", t0.elapsed());
                    }
                }
                TranscriptEvent::Final {
                    transcript,
                    confidence,
                    speech_final: _,
                    ..
                } => {
                    if !transcript.is_empty() {
                        if let Ok(mut s) = speech.lock() {
                            s.hear(&transcript, true);
                        }
                        let t0 = std::time::Instant::now();
                        log::info!("[LAT] final t={} {:?}", epoch_ms(), truncate_safe(&transcript, 60));
                        // Emit as permanent transcript segment IMMEDIATELY
                        // (never blocked by detection work)
                        let _ = event_app.emit(
                            EVENT_TRANSCRIPT_FINAL,
                            TranscriptPayload {
                                text: transcript.clone(),
                                is_final: true,
                                confidence,
                            },
                        );

                        // Check for translation commands (cheap, <1ms, stays inline)
                        check_translation_command(&event_app, &transcript);

                        // Fire-and-forget: detection runs in background thread pool.
                        // Event consumer proceeds immediately to next transcript.
                        match detect_tx.try_send((transcript.clone(), true)) {
                            Ok(()) => {
                                let n = detect_sent_evt.fetch_add(1, Ordering::Relaxed) + 1;
                                if n % 25 == 0 {
                                    let depth = detect_tx.max_capacity() - detect_tx.capacity();
                                    let dropped = detect_dropped_evt.load(Ordering::Relaxed);
                                    log::info!(
                                        "[QUEUE] detect_tx sent={n} dropped={dropped} depth={depth}/{}",
                                        detect_tx.max_capacity()
                                    );
                                }
                            }
                            Err(_) => {
                                let d = detect_dropped_evt.fetch_add(1, Ordering::Relaxed) + 1;
                                let sent = detect_sent_evt.load(Ordering::Relaxed);
                                log::warn!(
                                    "[QUEUE] detect_tx DROPPED (consumer behind) sent={sent} dropped={d}"
                                );
                            }
                        }

                        log::debug!("[EVT] Final processed in {:?} ({:?})", t0.elapsed(), truncate_safe(&transcript, 40));
                    }
                }
                TranscriptEvent::UtteranceEnd => {}
                TranscriptEvent::SpeechStarted => {
                    let _ = event_app.emit("stt_speech_started", ());
                }
                TranscriptEvent::Error(msg) => {
                    log::error!("[STT] Error: {msg}");
                    let _ = event_app.emit("stt_error", msg);
                }
                TranscriptEvent::Connected => {
                    log::info!("[STT] Connected");
                    let _ = event_app.emit("stt_connected", ());
                }
                TranscriptEvent::Behind => {
                    let _ = event_app.emit("stt_behind", ());
                }
                TranscriptEvent::Disconnected => {
                    log::warn!("[STT] Disconnected");
                    let _ = event_app.emit("stt_disconnected", ());
                }
            }
        }

        log::info!("Transcript event consumer task exited");
    });

    Ok(())
}

/// Whether an utterance names a verse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Named {
    Nothing,
    /// Only verses already shown from this same sentence.
    Again,
    New,
}

/// Point reading mode at the verse on screen, loading its chapter if needed.
fn follow(app: &AppHandle, book: i32, chapter: i32, verse: i32) {
    let reading: State<'_, Mutex<rhema_detection::ReadingMode>> = app.state();
    let heard_as = |name: &str| {
        let detector: State<'_, Mutex<rhema_detection::DirectDetector>> = app.state();
        if let Ok(mut d) = detector.lock() {
            d.follow(book, name, chapter);
        };
    };
    let loaded = reading.lock().ok().and_then(|mut rm| {
        rm.follow(book, chapter, verse).then(|| rm.current_book_name().to_string())
    });
    if let Some(name) = loaded {
        heard_as(&name);
        return;
    }
    let managed: State<'_, Mutex<AppState>> = app.state();
    let verses = {
        let Ok(state) = managed.lock() else { return };
        state
            .bible_db
            .as_ref()
            .and_then(|db| db.get_chapter(state.active_translation_id, book, chapter).ok())
            .unwrap_or_default()
    };
    let Some(name) = verses.first().map(|v| v.book_name.clone()) else { return };
    heard_as(&name);
    let verses = verses.into_iter().map(|v| (v.verse, v.text)).collect();
    if let Ok(mut rm) = reading.lock() {
        rm.start(book, &name, chapter, verse, verses);
    };
}

/// Carry out spoken directions, starting from the verse on screen.
fn obey(
    app: &AppHandle,
    speech: &crate::finder::Speech,
    transcript: &str,
    moves: &[rhema_detection::Move],
    utterance: &mut rhema_detection::Utterance,
) {
    use rhema_detection::Move;
    if moves.is_empty() {
        return;
    }
    crate::finder::preacher_commanded();
    if let Ok(mut s) = speech.lock() {
        s.obeyed();
    }
    for go in moves {
        log::info!("[VOICE] {go:?}");
        match go {
            // The interface steps by itself, just as its own buttons do.
            Move::Verses(by @ (1 | -1)) => {
                let _ = app.emit("voice_step", by);
            }
            go => travel(app, *go, transcript, utterance),
        }
    }
}

/// Jump to where `go` leads and show it.
fn travel(app: &AppHandle, go: rhema_detection::Move, transcript: &str, utterance: &mut rhema_detection::Utterance) {
    use rhema_detection::Move;
    let shown = {
        let reading: State<'_, Mutex<rhema_detection::ReadingMode>> = app.state();
        let Ok(rm) = reading.lock() else { return };
        rm.position()
    };
    // "The last verse in Genesis chapter 22" names its own place.
    let (named, whole_book) = {
        let detector: State<'_, Mutex<rhema_detection::DirectDetector>> = app.state();
        let Ok(d) = detector.lock() else { return };
        let book = d.mentioned_books(transcript).last().copied();
        let chapter = rhema_detection::names_chapter(transcript) || d.open_chapter().is_some();
        match (d.current_chapter(), book) {
            (Some((b, c)), _) if chapter => (Some((b, c, 1)), false),
            (_, Some(b)) => (Some((b, 1, 1)), true),
            _ => (None, false),
        }
    };
    let ends = matches!(go, Move::FirstVerse | Move::LastVerse(_) | Move::FirstChapter | Move::LastChapter);
    let from = if ends { named.or(shown) } else { shown };
    utterance.opened |= ends && named.is_some();
    let Some((book, chapter, verse)) =
        from.and_then(|from| rhema_detection::land(go, from, whole_book && named.is_some()))
    else {
        return;
    };
    let found = {
        let managed: State<'_, Mutex<AppState>> = app.state();
        let Ok(state) = managed.lock() else { return };
        let verses = state
            .bible_db
            .as_ref()
            .and_then(|db| db.get_chapter(state.active_translation_id, book, chapter).ok())
            .unwrap_or_default();
        // Some versions end a chapter a verse earlier.
        let last = verses.iter().map(|v| v.verse).max().unwrap_or(0);
        verses.into_iter().find(|v| v.verse == verse.min(last))
    };
    let Some(v) = found else { return };
    follow(app, book, chapter, v.verse);
    let _ = app.emit(
        "reading_mode_verse",
        rhema_detection::ReadingAdvance {
            book_number: book,
            reference: format!("{} {chapter}:{}", v.book_name, v.verse),
            book_name: v.book_name,
            chapter,
            verse: v.verse,
            verse_text: v.text,
            confidence: 1.0,
        },
    );
}

/// "The last verse of Genesis 22" also reads as "Genesis 22", which would
/// open the chapter at verse 1 a moment later.
fn close_opened_chapter(app: &AppHandle) {
    let detector: State<'_, Mutex<rhema_detection::DirectDetector>> = app.state();
    if let Ok(mut d) = detector.lock() {
        d.close_chapter();
    };
}

/// The interface tells listening which verse is on screen, so "verse 5" and
/// reading along carry on from a verse the operator chose by hand.
#[tauri::command]
pub async fn follow_verse(app: AppHandle, book: i32, chapter: i32, verse: i32) -> Result<(), String> {
    tokio::task::spawn_blocking(move || follow(&app, book, chapter, verse)).await.map_err(|e| e.to_string())
}

/// "Mark chapter 10" with no verse: give the speaker a moment to say one,
/// then open the chapter at its first verse.
fn open_chapter_soon(app: &AppHandle, transcript: &str) {
    const PATIENCE: Duration = Duration::from_millis(2500);
    static WAITING: Mutex<Option<(i32, i32)>> = Mutex::new(None);

    let pending = |app: &AppHandle| {
        let detector: State<'_, Mutex<rhema_detection::DirectDetector>> = app.state();
        detector.lock().ok().and_then(|d| d.open_chapter().cloned())
    };
    let chapter = pending(app).map(|r| (r.book_number, r.chapter));
    {
        let Ok(mut waiting) = WAITING.lock() else { return };
        if *waiting == chapter {
            return;
        }
        // "Mark 10 people" is not a chapter, so the word itself must be said.
        *waiting = chapter.filter(|_| transcript.to_lowercase().contains("chapter"));
        if waiting.is_none() {
            return;
        }
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(PATIENCE).await;
        let _ = tokio::task::spawn_blocking(move || {
            let Some(mut verse_ref) = pending(&app).filter(|r| Some((r.book_number, r.chapter)) == chapter) else {
                return;
            };
            verse_ref.verse_start = 1;
            verse_ref.verse_end = None;
            let merged = rhema_detection::MergedDetection {
                detection: rhema_detection::Detection {
                    verse_ref,
                    verse_id: None,
                    confidence: 0.9,
                    source: rhema_detection::DetectionSource::DirectReference,
                    transcript_snippet: String::new(),
                    detected_at: u64::try_from(epoch_ms()).unwrap_or(u64::MAX),
                    is_chapter_only: false,
                },
                auto_queued: true,
            };
            let managed: State<'_, Mutex<AppState>> = app.state();
            let result = {
                let Ok(state) = managed.lock() else { return };
                super::detection::to_result(&state, &merged)
            };
            if !result.verse_text.is_empty() {
                follow(&app, result.book_number, result.chapter, 1);
                let _ = app.emit("verse_detections", vec![result]);
            }
        })
        .await;
    });
}

/// Run direct (regex/pattern) detection only. Instant, no ONNX.
/// Uses SEPARATE Mutex<DirectDetector> and Mutex<DetectionMerger> so it
/// never blocks on the semantic worker, and cooldown state persists across calls.
/// Returns true if high-confidence results were found (>= 0.90).
#[expect(clippy::similar_names, reason = "merger and merged are naturally named")]
fn run_direct_detection(
    app: &AppHandle,
    transcript: &str,
    is_final: bool,
    utterance: &mut rhema_detection::Utterance,
) -> Named {
    use rhema_detection::{DirectDetector, DetectionMerger};

    let t0 = std::time::Instant::now();
    let detector_state: State<'_, Mutex<DirectDetector>> = app.state();
    let mut detector = match detector_state.lock() {
        Ok(d) => d,
        Err(e) => {
            log::error!("Failed to lock DirectDetector: {e}");
            return Named::Nothing;
        }
    };
    let direct_results = detector.detect(transcript);
    drop(detector); // Release immediately

    if direct_results.is_empty() {
        return Named::Nothing;
    }

    // Check if any result has high confidence before merging
    let has_high_confidence = direct_results.iter().any(|d| d.confidence >= 0.90);
    let direct_results = utterance.new_refs(direct_results, is_final);
    if direct_results.is_empty() {
        return Named::Again;
    }

    // Merge using the managed merger (persists cooldown state across calls,
    // preventing duplicate emissions when running on both partials and finals)
    let merger_state: State<'_, Mutex<DetectionMerger>> = app.state();
    let mut merger = match merger_state.lock() {
        Ok(m) => m,
        Err(e) => {
            log::error!("Failed to lock DetectionMerger: {e}");
            return Named::Nothing;
        }
    };
    let merged = merger.merge(direct_results, vec![]);
    drop(merger);
    if merged.is_empty() {
        return Named::Nothing;
    }

    // Resolve verse info from DB (needs AppState, but only briefly for DB lookup).
    // Blocking lock is OK — we're inside spawn_blocking. Emitting detections
    // without verse text (the old try_lock fallback) left auto-queued items
    // with an empty text field (issue #103).
    let app_managed: State<'_, Mutex<AppState>> = app.state();
    let app_state = match app_managed.lock() {
        Ok(s) => s,
        Err(e) => {
            log::error!("[DET-DIRECT] Failed to lock AppState for verse resolution: {e}");
            return Named::Nothing;
        }
    };
    let mut results: Vec<super::detection::DetectionResult> = merged
        .iter()
        .map(|m| super::detection::to_result(&app_state, m))
        .collect();

    // Backstop for issue #141: the detector validates against union-max verse
    // counts across all translations, so a verse can still be missing from
    // the *active* translation. Never emit a detection with no text.
    if app_state.bible_db.is_some() {
        results.retain(|r| {
            if r.verse_text.is_empty() {
                log::warn!(
                    "[DET-DIRECT] Dropping {} — verse not found in active translation",
                    r.verse_ref
                );
                false
            } else {
                true
            }
        });
    }

    for r in &results {
        log::info!("[DET-DIRECT] Found: {} ({:.0}%)", r.verse_ref, r.confidence * 100.0);
    }
    drop(app_state);
    if results.is_empty() {
        return Named::Nothing;
    }
    log::info!(
        "[LAT] emit verse_detections t={} src=direct n={} first={:?}",
        epoch_ms(),
        results.len(),
        results.first().map_or("", |r| r.verse_ref.as_str())
    );
    let _ = app.emit("verse_detections", &results);
    log::info!("[DET-DIRECT] Detection took {:?} for {:?}", t0.elapsed(), truncate_safe(transcript, 50));
    if !has_high_confidence {
        return Named::Nothing;
    }
    if let Some(r) = results.first() {
        follow(app, r.book_number, r.chapter, r.verse);
    }
    Named::New
}

/// Run FTS5-only detection. ONNX/vector pipeline is skipped for speed.
/// True for "okay next verse" or "let's go back to chapter 2": words that move
/// around the Bible rather than quote it. Searching for those finds verses
/// that merely contain "next". A quotation needs at least four other words.
fn only_directions(transcript: &str) -> bool {
    const DIRECTIONS: &[&str] = &[
        "next", "previous", "last", "verse", "verses", "chapter", "chapters", "back", "go", "going", "to", "the",
        "one", "let", "lets", "us", "okay", "ok", "please", "read", "now", "and", "in", "from", "open", "turn",
        "your", "bible", "bibles", "book", "of", "again", "can", "you", "we", "at", "look",
    ];
    let words = transcript.to_lowercase().replace(['\'', '’'], "");
    words
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !w.chars().all(|c| c.is_ascii_digit()) && !DIRECTIONS.contains(w))
        .count()
        < 4
}

/// FTS5 phrase match finds exact scripture quotes; direct detection handles
/// verse references; ONNX can be re-enabled later with parallelized vector search.
fn run_semantic_detection(app: &AppHandle, transcript: &str) {
    let t0 = std::time::Instant::now();
    log::info!("[DET-SEMANTIC] Running on: {:?}", truncate_safe(transcript, 80));

    // FTS5 BM25 phrase search (~5ms)
    let fts_results = {
        let managed: State<'_, Mutex<AppState>> = app.state();
        let Ok(app_state) = managed.lock() else {
            log::error!("Failed to lock AppState for FTS5");
            return;
        };
        app_state.bible_db.as_ref().and_then(|db| {
            db.search_verses_bm25(transcript, 10).ok()
        })
    };

    let Some(fts) = fts_results else {
        log::info!("[DET-SEMANTIC] No FTS5 results");
        return;
    };
    if fts.is_empty() {
        log::info!("[DET-SEMANTIC] No FTS5 results");
        return;
    }

    // Build results directly from FTS5 hits — no ONNX, no vector search.
    // Resolve verse text from DB for each FTS5 hit.
    let managed: State<'_, Mutex<AppState>> = app.state();
    let Ok(app_state) = managed.lock() else {
        log::error!("Failed to lock AppState for verse resolution");
        return;
    };

    use rhema_detection::fusion::{FTS5_RANK0_CONFIDENCE, FTS5_CONFIDENCE_DECAY, FTS5_MIN_CONFIDENCE};

    let results: Vec<super::detection::DetectionResult> = fts
        .iter()
        .enumerate()
        .filter_map(|(rank, hit)| {
            #[expect(clippy::cast_precision_loss, reason = "rank is small")]
            let confidence = FTS5_RANK0_CONFIDENCE - (rank as f64 * FTS5_CONFIDENCE_DECAY);
            if confidence < FTS5_MIN_CONFIDENCE {
                return None;
            }

            // Resolve verse text from active translation
            let verse_text = app_state.bible_db.as_ref()
                .and_then(|db| {
                    db.get_verse(
                        app_state.active_translation_id,
                        hit.book_number,
                        hit.chapter,
                        hit.verse,
                    ).ok().flatten()
                })
                .map(|v| v.text)
                .unwrap_or_default();

            Some(super::detection::DetectionResult {
                verse_ref: format!("{} {}:{}", hit.book_name, hit.chapter, hit.verse),
                verse_text,
                book_name: hit.book_name.clone(),
                book_number: hit.book_number,
                chapter: hit.chapter,
                verse: hit.verse,
                confidence,
                source: "semantic".to_string(),
                auto_queued: false,
                transcript_snippet: truncate_safe(transcript, 100).to_string(),
                is_chapter_only: false,
            })
        })
        .collect();

    if results.is_empty() {
        log::info!("[DET-SEMANTIC] No detections");
        return;
    }

    for r in &results {
        log::info!(
            "[DET-SEMANTIC] Found: {} ({:.0}% {}) auto_q={}",
            r.verse_ref, r.confidence * 100.0, r.source, r.auto_queued
        );
    }
    drop(app_state);
    log::info!(
        "[LAT] emit verse_detections t={} src=semantic n={} first={:?}",
        epoch_ms(),
        results.len(),
        results.first().map_or("", |r| r.verse_ref.as_str())
    );
    let _ = app.emit("verse_detections", &results);
    log::info!("[DET-SEMANTIC] Total: {:?}", t0.elapsed());
}

/// Check reading mode: if active, test transcript against expected verse.
/// Returns `true` when reading mode handled the transcript (suppresses semantic).
#[expect(clippy::too_many_lines, reason = "sequential state-machine logic is clearer in one flow")]
fn check_reading_mode(app: &AppHandle, transcript: &str) -> bool {
    use rhema_detection::ReadingMode;

    let rm_managed: &Mutex<ReadingMode> = app.state::<Mutex<ReadingMode>>().inner();

    // If the utterance explicitly names a book that differs from the one
    // being read, it's a spoken reference (possibly one direct detection
    // rejected as non-existent), not an in-book navigation command. Reading
    // mode must not reinterpret its numbers against its own book — that's
    // how "Revelation chapter 20 verse 22" while reading Hebrews 12 ended
    // up presenting Hebrews 12:22 (issue #141).
    {
        let rm_book = {
            let Ok(rm) = rm_managed.lock() else { return false };
            if rm.is_active() || rm.has_verses() { rm.current_book() } else { 0 }
        };
        if rm_book != 0 {
            let detector_state: State<'_, Mutex<rhema_detection::DirectDetector>> = app.state();
            let mentioned = match detector_state.lock() {
                Ok(d) => d.mentioned_books(transcript),
                Err(_) => Vec::new(),
            };
            drop(detector_state);
            if !mentioned.is_empty() && !mentioned.contains(&rm_book) {
                log::info!("[READING] Skipping — utterance names a different book than the one being read");
                return false;
            }
        }
    }

    // Check for chapter navigation commands (e.g., "let's go to chapter seven").
    {
        let chapter_change = {
            let Ok(mut rm) = rm_managed.lock() else { return false };
            if !rm.is_active() && !rm.has_verses() {
                None
            } else {
                log::info!("[READING] Checking chapter command for: {:?}", transcript);
                rm.check_chapter_command(transcript)
            }
        };

        if let Some(change) = chapter_change {
            let chapter_data = {
                let t_db = std::time::Instant::now();
                let app_managed: State<'_, Mutex<crate::state::AppState>> = app.state();
                // Blocking lock is OK — we're inside spawn_blocking, not on the async runtime.
                let Ok(app_state) = app_managed.lock() else {
                    log::error!("[READING] AppState lock poisoned (chapter nav)");
                    return false;
                };
                let result = match &app_state.bible_db {
                    Some(db) => db.get_chapter(
                        app_state.active_translation_id,
                        change.book_number,
                        change.new_chapter,
                    ).ok(),
                    None => None,
                };
                log::info!("[READING] get_chapter (nav) took {:?}", t_db.elapsed());
                result
            };

            if let Some(chapter_verses) = chapter_data {
                if !chapter_verses.is_empty() {
                    let start_verse = change.start_verse.unwrap_or(1);

                    // Never navigate to a verse that doesn't exist in the
                    // chapter (e.g. "chapter 12 verse 64") — presenting
                    // verse 1's text under a wrong reference is worse than
                    // ignoring the command (issue #141).
                    let Some(start_verse_text) = chapter_verses
                        .iter()
                        .find(|v| v.verse == start_verse)
                        .map(|v| v.text.clone())
                    else {
                        log::warn!(
                            "[READING] Ignoring chapter change — verse {start_verse} not in {} {}",
                            change.book_name,
                            change.new_chapter
                        );
                        return false;
                    };

                    let verses: Vec<(i32, String)> = chapter_verses
                        .into_iter()
                        .map(|v| (v.verse, v.text))
                        .collect();

                    if let Ok(mut rm) = rm_managed.lock() {
                        rm.start(
                            change.book_number,
                            &change.book_name,
                            change.new_chapter,
                            start_verse,
                            verses,
                        );
                    }

                    // Emit the starting verse of the new chapter
                    let reference = format!("{} {}:{}", change.book_name, change.new_chapter, start_verse);
                    let advance = rhema_detection::ReadingAdvance {
                        book_number: change.book_number,
                        book_name: change.book_name.clone(),
                        chapter: change.new_chapter,
                        verse: start_verse,
                        verse_text: start_verse_text.clone(),
                        reference: reference.clone(),
                        confidence: 1.0,
                    };
                    let _ = app.emit("reading_mode_verse", &advance);

                    return true;
                }
            }
        }
    }

    // Check reading mode for verse advancement.
    // Allow check even when paused (has_verses but !active) so "verse N"
    // commands can re-activate reading mode after timeout.
    let advance = {
        let Ok(mut rm) = rm_managed.lock() else { return false };
        if !rm.is_active() && !rm.has_verses() {
            return false;
        }
        rm.check_transcript(transcript)
    };

    if let Some(advance) = advance {
        let _ = app.emit("reading_mode_verse", &advance);
        return true;
    }

    false
}

/// Check for voice translation commands like "read in NIV", "switch to ESV".
fn check_translation_command(app: &AppHandle, transcript: &str) {
    #[derive(serde::Serialize, Clone)]
    struct TranslationSwitch {
        abbreviation: String,
        translation_id: i64,
    }

    let detector_state: State<'_, Mutex<rhema_detection::DirectDetector>> = app.state();
    let Ok(detector) = detector_state.lock() else { return };

    if let Some(abbrev) = detector.detect_translation_command(transcript) {
        drop(detector);

        // Find the translation ID for this abbreviation
        let managed: State<'_, Mutex<AppState>> = app.state();
        let Ok(mut app_state) = managed.try_lock() else { return };

        if let Some(ref db) = app_state.bible_db {
            if let Ok(translations) = db.list_translations() {
                if let Some(t) = translations.iter().find(|t| t.abbreviation == abbrev) {
                    app_state.active_translation_id = t.id;
                    log::info!("[STT] Voice command: switched to {abbrev} (id={})", t.id);
                    drop(app_state);

                    let _ = app.emit("translation_command", TranslationSwitch {
                        abbreviation: abbrev,
                        translation_id: t.id,
                    });
                }
            }
        }
    }
}

/// Stop the transcription pipeline (audio capture + STT provider).
#[tauri::command]
pub fn stop_transcription(
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    let app_state = state.lock().map_err(|e| e.to_string())?;

    if !app_state.stt_active.load(Ordering::Relaxed) {
        return Err("Transcription is not running".into());
    }

    // Setting these flags causes the background threads/tasks to exit.
    app_state.stt_active.store(false, Ordering::SeqCst);
    app_state.audio_active.store(false, Ordering::SeqCst);

    log::info!("Transcription stop requested");
    Ok(())
}


/// Folders searched for offline speech models: the source checkout, the
/// installed app, then the user's own data folder (where downloads go).
fn whisper_dirs(app: &AppHandle) -> Vec<std::path::PathBuf> {
    let sub = |p: std::path::PathBuf| p.join("models").join("whisper");
    let mut dirs = vec![sub(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".."))];
    dirs.extend(app.path().resource_dir().ok().map(sub));
    dirs.extend(app.path().app_data_dir().ok().map(sub));
    dirs
}

#[derive(serde::Serialize)]
pub struct WhisperModelStatus {
    #[serde(flatten)]
    model: rhema_stt::models::WhisperModel,
    installed: bool,
    active: bool,
}

#[tauri::command]
pub fn list_whisper_models(app: AppHandle) -> Vec<WhisperModelStatus> {
    let dirs = whisper_dirs(&app);
    let active = rhema_stt::models::find_model(&dirs);
    rhema_stt::models::MODELS
        .iter()
        .map(|m| WhisperModelStatus { model: *m, installed: dirs.iter().any(|d| d.join(m.file).is_file()), active: active.as_ref().is_some_and(|p| p.ends_with(m.file)) })
        .collect()
}

/// Download an offline speech model. Emits `whisper_download` with a percentage.
#[tauri::command]
pub async fn download_whisper_model(app: AppHandle, id: String) -> Result<(), String> {
    static BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("models").join("whisper");
    if BUSY.swap(true, Ordering::SeqCst) {
        return Err("A download is already running".into());
    }
    let last = std::sync::atomic::AtomicU64::new(u64::MAX);
    let result = rhema_stt::models::download_model(&id, &dir, |done, total| {
        let percent = (done * 100).checked_div(total).unwrap_or(0);
        if last.swap(percent, Ordering::Relaxed) != percent {
            let _ = app.emit("whisper_download", percent);
        }
    })
    .await;
    BUSY.store(false, Ordering::SeqCst);
    result.and_then(|_| rhema_stt::models::choose_model(&id, &dir))
}

/// Listen with an installed model from the next start.
#[tauri::command]
pub fn use_whisper_model(app: AppHandle, id: String) -> Result<(), String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("models").join("whisper");
    rhema_stt::models::choose_model(&id, &dir)
}

/// Send one second of silence to an online service, to prove the key, the
/// address and the model name before a service starts.
#[tauri::command]
pub async fn check_cloud_key(base_url: String, model: String, api_key: String) -> Result<(), String> {
    let client = CloudClient::new(CloudConfig::new(&base_url, &model, &api_key)?);
    client.transcribe(&[0; 16_000]).await.map(|_| ()).map_err(|e| e.message)
}

/// `Baruch --check-speech MODEL WAV` plays a recording through offline
/// listening at normal speed, in 10 ms pieces as Windows does, and prints
/// when each word came out. The release build runs it, so a speech engine
/// that crashes or falls behind never ships.
#[cfg(feature = "whisper")]
pub fn check_speech(model: &str, wav: &str) -> Result<(), String> {
    let bytes = std::fs::read(wav).map_err(|e| e.to_string())?;
    let data = bytes.windows(4).position(|w| w == b"data").ok_or("not a WAV file")? + 8;
    let audio: Vec<i16> = bytes[data..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
    println!("{} ms of speech, {} threads", audio.len() / 16, whisper_threads());

    let provider = rhema_stt::WhisperProvider::new(model.into(), None, whisper_threads());
    let (audio_tx, audio_rx) = crossbeam_channel::bounded(1000);
    let (event_tx, mut event_rx) = tokio::sync::mpsc::channel(64);
    let start = Instant::now();
    std::thread::spawn(move || {
        for (i, piece) in audio.chunks(160).enumerate() {
            let due = Duration::from_millis(10 * i as u64);
            std::thread::sleep(due.saturating_sub(start.elapsed()));
            let _ = audio_tx.try_send(piece.to_vec());
        }
    });
    tauri::async_runtime::block_on(async move {
        let running = tauri::async_runtime::spawn(async move { provider.start(audio_rx, event_tx).await });
        while let Some(event) = event_rx.recv().await {
            println!("{} ms {event:?}", start.elapsed().as_millis());
            if let TranscriptEvent::Error(e) = event {
                return Err(e);
            }
        }
        running.await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())
    })
}

/// Half the processor's threads, which is one for each real core.
#[cfg(feature = "whisper")]
fn whisper_threads() -> i32 {
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    i32::try_from(threads / 2).unwrap_or(4).clamp(2, 8)
}

#[cfg(test)]
mod tests {
    use super::only_directions;

    #[test]
    fn directions_are_not_searched_as_scripture() {
        for text in ["next verse", "next verse let's go to the previous one", "okay let’s go back to", "chapter 2 verse"] {
            assert!(only_directions(text), "{text}");
        }
        for text in ["the lord is my shepherd I shall not want", "in the beginning God created the heaven and the earth"] {
            assert!(!only_directions(text), "{text}");
        }
    }
}
