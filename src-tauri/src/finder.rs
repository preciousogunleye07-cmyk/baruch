//! Runs the Gemini verse finder beside the ordinary detection.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rhema_api::{gate, FoundVerse, Listener, VerseFinder};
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

/// Set when the pastor calls the media team: the next answer is only offered.
static CALLED: AtomicBool = AtomicBool::new(false);

/// Ask again about what was just said, because the screen missed something.
pub fn look_again(speech: &Speech) {
    if let Ok(mut s) = speech.lock() {
        s.look_again();
        CALLED.store(true, Ordering::SeqCst);
    }
}

/// The shortest gap between questions. With free keys giving a few hundred
/// questions a day, asking more often would not last a service.
const PAUSE: Duration = Duration::from_secs(10);
/// About what a free Flash-Lite key allows each day.
pub const DAILY: u32 = 500;
/// After a failure that is probably only a moment of bad network.
const PAUSE_AFTER_FAILURE: Duration = Duration::from_secs(4);
/// A passage put on screen is not put there again for this long, because the
/// same words are still being heard.
const REPEAT_AFTER: Duration = Duration::from_secs(45);
/// Below this a passage waits in the list for the operator.
const SURE: f64 = 0.8;

pub type Speech = Arc<Mutex<Listener>>;

/// Listen along until `active` turns false.
pub fn start(app: AppHandle, finder: VerseFinder, speech: Speech, active: Arc<AtomicBool>) {
    tauri::async_runtime::spawn(async move {
        let mut shown: Vec<(String, Instant)> = Vec::new();
        let mut failures = 0;
        let mut wait = Duration::ZERO;
        while active.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(300)).await;
            wait = wait.saturating_sub(Duration::from_millis(300));
            if !wait.is_zero() {
                continue;
            }
            let Some((earlier, newest)) = speech.lock().ok().and_then(|mut s| s.question()) else { continue };
            let called = CALLED.swap(false, Ordering::SeqCst);
            // Greetings, prayers and announcements are not worth a question.
            if !called && !gate::worth_asking(&newest) && !quotes_scripture(&app, &newest) {
                log::info!("[FINDER] skipped: {:?}", newest.chars().take(60).collect::<String>());
                continue;
            }
            // Near the day's limit, ask half as often so the service is covered.
            wait = if used_today(&app) >= DAILY * 4 / 5 { PAUSE * 2 } else { PAUSE };
            let commands = COMMANDS.load(Ordering::SeqCst);
            let screen = on_screen(&app);
            let asked = Instant::now();
            match finder.find(&earlier, &newest, screen.as_deref().unwrap_or_default()).await {
                Ok(found) => {
                    counted(&app);
                    if std::mem::take(&mut failures) > 0 {
                        let _ = app.emit("finder_status", None::<String>);
                    }
                    log::info!("[FINDER] {} found in {:.1?}", found.len(), asked.elapsed());
                    shown.retain(|(_, at)| at.elapsed() < REPEAT_AFTER);
                    let fresh = COMMANDS.load(Ordering::SeqCst) == commands;
                    let mut results: Vec<(DetectionResult, FoundVerse)> =
                        found.into_iter().filter_map(|f| Some((resolve(&app, &f)?, f))).collect();
                    // One of the readings is already showing, so the other one
                    // is only an alternative to it.
                    let before = results.len();
                    results.retain(|(r, _)| screen.as_deref() != Some(r.verse_ref.as_str()));
                    let settled = results.len() < before;
                    results.retain(|(r, _)| called || !shown.iter().any(|(s, _)| *s == r.verse_ref));
                    if results.is_empty() || !active.load(Ordering::SeqCst) {
                        continue;
                    }
                    let may_show = fresh && !called && !settled;
                    let place = screen.as_deref().and_then(|s| s.rsplit_once(':')).map(|(chapter, _)| chapter.to_string());
                    let chosen = if may_show { choose(&results, &newest, place.as_deref()) } else { None };
                    if let Some(i) = chosen {
                        results[i].0.auto_queued = true;
                        shown.push((results[i].0.verse_ref.clone(), Instant::now()));
                    }
                    let results: Vec<DetectionResult> = results.into_iter().map(|(r, _)| r).collect();
                    let _ = app.emit("verse_detections", &results);
                    // Anything not put up by itself is offered in the middle of the screen.
                    if chosen.is_none() {
                        let _ = app.emit("verse_choices", &results);
                    }
                }
                Err(e) => {
                    log::warn!("[FINDER] {}", e.message);
                    // These words still need an answer.
                    if let Ok(mut s) = speech.lock() {
                        s.unanswered();
                    }
                    if called {
                        CALLED.store(true, Ordering::SeqCst);
                    }
                    failures += 1;
                    if e.permanent {
                        let _ = app.emit("finder_problem", &e.message);
                        let _ = app.emit("finder_status", Some(&e.message));
                        return;
                    }
                    // One slow answer is not worth mentioning.
                    if failures > 1 || e.retry_after.is_some() {
                        let _ = app.emit("finder_status", Some(&e.message));
                    }
                    wait = e.retry_after.unwrap_or(PAUSE_AFTER_FAILURE);
                }
            }
        }
        let _ = app.emit("finder_status", None::<String>);
    });
}

/// Whether five words in a row match a verse, as when a verse is quoted
/// without any name or story word around it.
fn quotes_scripture(app: &AppHandle, text: &str) -> bool {
    let phrases = gate::phrases(text);
    if phrases.is_empty() {
        return false;
    }
    let managed: State<'_, Mutex<AppState>> = app.state();
    let Ok(state) = managed.lock() else { return false };
    let Some(db) = state.bible_db.as_ref() else { return false };
    phrases.iter().any(|p| db.has_phrase(p).unwrap_or(false))
}

/// Free keys count questions per day from midnight in California.
fn today() -> u64 {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    secs.saturating_sub(8 * 3600) / 86_400
}

static USED: Mutex<Option<(u64, u32)>> = Mutex::new(None);

fn usage_file(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|d| d.join("gemini-usage.json"))
}

/// Questions asked today, kept across restarts.
pub fn used_today(app: &AppHandle) -> u32 {
    let Ok(mut used) = USED.lock() else { return 0 };
    if used.is_none() {
        let saved = usage_file(app)
            .and_then(|f| std::fs::read_to_string(f).ok())
            .and_then(|s| serde_json::from_str::<(u64, u32)>(&s).ok());
        *used = Some(saved.unwrap_or((today(), 0)));
    }
    match *used {
        Some((day, n)) if day == today() => n,
        _ => 0,
    }
}

fn counted(app: &AppHandle) {
    let n = used_today(app) + 1;
    if let Ok(mut used) = USED.lock() {
        *used = Some((today(), n));
    }
    if let Some(file) = usage_file(app) {
        let _ = std::fs::create_dir_all(file.parent().unwrap_or(&file));
        let _ = std::fs::write(file, serde_json::json!([today(), n]).to_string());
    }
    let _ = app.emit("finder_usage", n);
}

/// How many questions this computer sent to Gemini today, and about how many a
/// free key allows.
#[tauri::command]
pub fn gemini_usage(app: AppHandle) -> (u32, u32) {
    (used_today(&app), DAILY)
}

/// Which passage goes on screen by itself. `None` leaves it to the operator.
fn choose(results: &[(DetectionResult, FoundVerse)], newest: &str, place: Option<&str>) -> Option<usize> {
    // Still telling a story from the chapter being read: do not pull the
    // screen back to where the story began.
    let retelling = |i: usize| {
        let (r, f) = &results[i];
        f.kind == "story" && place.is_some_and(|p| r.verse_ref.rsplit_once(':').is_some_and(|(c, _)| c == p))
    };
    let sure = match results {
        [_] => (results[0].1.confidence >= SURE).then_some(0),
        [(_, a), (_, b)] => match (a.is_certain(), b.is_certain()) {
            (true, false) => Some(0),
            (false, true) => Some(1),
            // Two passages from different words: the later one is current. From
            // the same words they are rival readings, such as two Gospels.
            (true, true) if a.heard != b.heard => {
                let at = |f: &FoundVerse| newest.to_lowercase().rfind(&f.heard.to_lowercase());
                match (at(a), at(b)) {
                    (Some(x), Some(y)) if x + a.heard.len() <= y => Some(1),
                    (Some(x), Some(y)) if y + b.heard.len() <= x => Some(0),
                    _ => None,
                }
            }
            _ => None,
        },
        _ => None,
    };
    sure.filter(|&i| !retelling(i))
}

fn on_screen(app: &AppHandle) -> Option<String> {
    let reading: State<'_, Mutex<ReadingMode>> = app.state();
    let rm = reading.lock().ok()?;
    let (_, chapter, verse) = rm.position()?;
    Some(format!("{} {chapter}:{verse}", rm.current_book_name()))
}

/// Turn an answer into a verse from the Bible in use. `None` when there is no
/// such verse, because Gemini can make one up.
fn resolve(app: &AppHandle, found: &FoundVerse) -> Option<DetectionResult> {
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
        auto_queued: false,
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


#[cfg(test)]
mod tests {
    use super::*;

    fn heard(reference: &str, kind: &str, confidence: f64, heard: &str) -> (DetectionResult, FoundVerse) {
        let result = DetectionResult { verse_ref: reference.into(), ..Default::default() };
        let found = serde_json::json!({ "book_number": 1, "chapter": 1, "verse_start": 1, "kind": kind, "confidence": confidence, "heard": heard });
        (result, serde_json::from_value(found).unwrap())
    }

    #[test]
    fn one_likely_passage_goes_on_screen_and_rivals_do_not() {
        let said = "jonah ran from god and remember be still and know that i am god";
        let jonah = || heard("Jonah 1:17", "story", 0.95, "jonah ran from god");
        let still = || heard("Psalms 46:10", "quoted", 0.98, "be still and know that i am god");
        assert_eq!(choose(&[heard("Luke 1:1", "quoted", 0.82, "x")], said, None), Some(0));
        assert_eq!(choose(&[heard("Luke 1:1", "quoted", 0.7, "x")], said, None), None);
        assert_eq!(choose(&[still(), jonah()], said, None), Some(0), "the later one is current");
        assert_eq!(choose(&[jonah(), still()], said, None), Some(1));
        let gospels = [heard("Mark 5:25", "story", 0.95, "she touched him"), heard("Luke 8:43", "story", 0.95, "she touched him")];
        assert_eq!(choose(&gospels, "she touched him", None), None);
        assert_eq!(choose(&[jonah()], said, Some("Jonah 1")), None, "already reading that story");
    }
}
