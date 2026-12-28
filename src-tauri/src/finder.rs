//! Runs the Gemini verse finder beside the ordinary detection.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rhema_api::{FoundVerse, Listener, VerseFinder};
use rhema_detection::{Detection, DetectionSource, MergedDetection, ReadingMode, VerseRef};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::commands::detection::{to_result, DetectionResult};
use crate::state::AppState;

/// Goes up whenever the preacher names a verse or says "next". An answer from
/// Gemini that was asked for before that must not replace it.
static COMMANDS: AtomicU64 = AtomicU64::new(0);

pub fn preacher_commanded() {
    COMMANDS.fetch_add(1, Ordering::SeqCst);
}

/// Free keys allow only so many questions a minute.
const PAUSE: Duration = Duration::from_secs(5);
const PAUSE_AT_LIMIT: Duration = Duration::from_secs(40);
/// A passage is offered once, then not again for this long.
const REPEAT_AFTER: Duration = Duration::from_secs(180);

pub type Speech = Arc<Mutex<Listener>>;

/// Listen along until `active` turns false.
pub fn start(app: AppHandle, finder: VerseFinder, speech: Speech, active: Arc<AtomicBool>) {
    tauri::async_runtime::spawn(async move {
        let mut offered: Vec<(i32, i32, i32, Instant)> = Vec::new();
        let mut warned = false;
        let mut wait = Duration::ZERO;
        while active.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(400)).await;
            wait = wait.saturating_sub(Duration::from_millis(400));
            if !wait.is_zero() {
                continue;
            }
            let Some((earlier, newest)) = speech.lock().ok().and_then(|mut s| s.question()) else { continue };
            wait = PAUSE;
            let commands = COMMANDS.load(Ordering::SeqCst);
            let screen = on_screen(&app);
            let asked = Instant::now();
            match finder.find(&earlier, &newest, screen.as_deref().unwrap_or_default()).await {
                Ok(found) => {
                    warned = false;
                    log::info!("[FINDER] {} found in {:.1?}", found.len(), asked.elapsed());
                    offered.retain(|o| o.3.elapsed() < REPEAT_AFTER);
                    let fresh = COMMANDS.load(Ordering::SeqCst) == commands;
                    let results: Vec<DetectionResult> = found
                        .iter()
                        .filter(|f| {
                            !offered.iter().any(|o| (o.0, o.1, o.2) == (f.book_number, f.chapter, f.verse_start))
                        })
                        .filter_map(|f| resolve(&app, f, fresh))
                        .filter(|r| screen.as_deref() != Some(r.verse_ref.as_str()))
                        .collect();
                    offered.extend(results.iter().map(|r| (r.book_number, r.chapter, r.verse, Instant::now())));
                    if !results.is_empty() && active.load(Ordering::SeqCst) {
                        let _ = app.emit("verse_detections", &results);
                    }
                }
                Err(e) => {
                    log::warn!("[FINDER] {}", e.message);
                    if !std::mem::replace(&mut warned, true) || e.permanent {
                        let _ = app.emit("finder_problem", &e.message);
                    }
                    if e.permanent {
                        return;
                    }
                    wait = PAUSE_AT_LIMIT;
                }
            }
        }
    });
}

fn on_screen(app: &AppHandle) -> Option<String> {
    let reading: State<'_, Mutex<ReadingMode>> = app.state();
    let rm = reading.lock().ok()?;
    let verse = rm.current_verse()?;
    Some(format!("{} {}:{verse}", rm.current_book_name(), rm.current_chapter()))
}

/// Turn an answer into a verse from the Bible in use. `None` when there is no
/// such verse, because Gemini can make one up.
fn resolve(app: &AppHandle, found: &FoundVerse, fresh: bool) -> Option<DetectionResult> {
    let merged = MergedDetection {
        detection: Detection {
            verse_ref: VerseRef {
                book_number: found.book_number,
                book_name: String::new(),
                chapter: found.chapter,
                verse_start: found.verse_start,
                verse_end: None,
            },
            verse_id: None,
            confidence: found.confidence.clamp(0.0, 1.0),
            source: DetectionSource::DirectReference,
            transcript_snippet: found.heard.clone(),
            detected_at: 0,
            is_chapter_only: false,
        },
        auto_queued: fresh && found.is_certain(),
    };
    let state: State<'_, Mutex<AppState>> = app.state();
    let mut result = to_result(&*state.lock().ok()?, &merged);
    // The model gives both a name and a number; if they disagree, trust neither.
    if !result.book_name.to_lowercase().starts_with(found.book.trim().trim_end_matches('s').to_lowercase().as_str()) {
        log::warn!("[FINDER] {} is not book {}", found.book, found.book_number);
        return None;
    }
    result.source = "ai".into();
    (!result.verse_text.is_empty()).then_some(result)
}

/// Ask about a well-known line, to prove the key works before a service.
#[tauri::command]
pub async fn check_gemini_key(api_key: String) -> Result<(), String> {
    let finder = VerseFinder::new(&api_key).ok_or("Paste a key first.")?;
    let found = finder
        .find("", "the lord is my shepherd I shall not want he makes me lie down", "")
        .await
        .map_err(|e| e.message)?;
    if found.iter().any(|f| f.book_number == 19 && f.chapter == 23) {
        Ok(())
    } else {
        Err("The key works, but Gemini did not recognise Psalm 23. Try again.".into())
    }
}
