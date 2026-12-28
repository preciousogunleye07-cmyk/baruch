//! Free online listening: a page in Chrome turns speech into words and posts
//! them back here. Served by the overlay server, so only to this computer.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use axum::{
    extract::{Query, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use tokio::sync::{mpsc, watch};

const PAGE: &str = include_str!("hearing.html");

/// What the page reports.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", content = "text", rename_all = "lowercase")]
pub enum Heard {
    /// The microphone is on.
    Ready,
    /// Words so far; they may still change.
    Partial(String),
    Final(String),
    /// Why listening cannot go on, in words for the operator.
    Problem(String),
}

struct Session {
    key: String,
    words: mpsc::Sender<Heard>,
    /// Closes when the session ends, which releases the waiting page.
    alive: watch::Sender<()>,
}

/// The listening session, if there is one.
#[derive(Clone, Default)]
pub struct Hearing(Arc<Mutex<Option<Session>>>);

impl Hearing {
    fn lock(&self) -> std::sync::MutexGuard<'_, Option<Session>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Accept words from the page opened with `key`, ending any older session.
    /// The key keeps other web pages from putting verses on screen.
    pub fn open(&self, key: String) -> mpsc::Receiver<Heard> {
        let (words, rx) = mpsc::channel(64);
        *self.lock() = Some(Session { key, words, alive: watch::channel(()).0 });
        rx
    }

    /// End the session, but only if it still belongs to `key`.
    pub fn close(&self, key: &str) {
        let mut session = self.lock();
        if session.as_ref().is_some_and(|s| s.key == key) {
            *session = None;
        }
    }

    fn with<T>(&self, key: &str, f: impl FnOnce(&Session) -> T) -> Option<T> {
        self.lock().as_ref().filter(|s| s.key == key).map(f)
    }
}

#[derive(Deserialize)]
struct Key {
    #[serde(default)]
    key: String,
}

async fn page() -> impl IntoResponse {
    ([(header::CACHE_CONTROL, "no-store"), (header::REFERRER_POLICY, "no-referrer")], Html(PAGE))
}

/// JSON only, so a page from another site cannot post here without a
/// permission this server never gives.
async fn heard(State(hearing): State<Hearing>, Query(q): Query<Key>, Json(heard): Json<Heard>) -> StatusCode {
    match hearing.with(&q.key, |s| s.words.try_send(heard)) {
        Some(_) => StatusCode::NO_CONTENT,
        None => StatusCode::GONE,
    }
}

/// Answers when Baruch stops listening, or after a few seconds to be asked again.
async fn wait(State(hearing): State<Hearing>, Query(q): Query<Key>) -> StatusCode {
    let Some(mut alive) = hearing.with(&q.key, |s| s.alive.subscribe()) else {
        return StatusCode::GONE;
    };
    match tokio::time::timeout(Duration::from_secs(6), alive.changed()).await {
        Ok(_) => StatusCode::GONE,
        Err(_) => StatusCode::NO_CONTENT,
    }
}

pub(crate) fn routes(hearing: Hearing) -> Router {
    Router::new()
        .route("/listen", get(page))
        .route("/listen/heard", post(heard))
        .route("/listen/wait", get(wait))
        .with_state(hearing)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(k: &str) -> Query<Key> {
        Query(Key { key: k.into() })
    }

    #[tokio::test]
    async fn only_the_page_with_the_key_is_heard() {
        let hearing = Hearing::default();
        let mut words = hearing.open("right".into());
        let say = |k: &str| heard(State(hearing.clone()), key(k), Json(Heard::Final("John 1:1".into())));
        assert_eq!(say("wrong").await, StatusCode::GONE);
        assert!(words.try_recv().is_err());
        assert_eq!(say("right").await, StatusCode::NO_CONTENT);
        assert_eq!(words.try_recv().unwrap(), Heard::Final("John 1:1".into()));
        hearing.close("older session");
        assert_eq!(say("right").await, StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn stopping_releases_the_page() {
        let hearing = Hearing::default();
        let _words = hearing.open("k".into());
        let waiting = tokio::spawn(wait(State(hearing.clone()), key("k")));
        tokio::time::sleep(Duration::from_millis(50)).await;
        hearing.close("k");
        let answer = tokio::time::timeout(Duration::from_secs(1), waiting).await.unwrap().unwrap();
        assert_eq!(answer, StatusCode::GONE);
    }

    #[test]
    fn reads_what_the_page_sends() {
        let ready: Heard = serde_json::from_str(r#"{"kind":"ready"}"#).unwrap();
        let partial: Heard = serde_json::from_str(r#"{"kind":"partial","text":"John"}"#).unwrap();
        assert_eq!((ready, partial), (Heard::Ready, Heard::Partial("John".into())));
    }
}
