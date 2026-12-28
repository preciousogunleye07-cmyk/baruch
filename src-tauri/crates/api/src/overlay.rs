//! Verse overlay for OBS, vMix and any app with a browser source.
//!
//! Bound to this computer only and separate from the control API, so showing
//! verses in OBS never exposes the remote-control commands to the network.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::{
    extract::State,
    http::header,
    response::{Html, IntoResponse},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::error::CommandError;
use crate::hearing::Hearing;

/// Address to paste into OBS: `http://localhost:7117`.
pub const OVERLAY_PORT: u16 = 7117;

const PAGE: &str = include_str!("overlay.html");

/// The verse on screen now. Empty text means nothing is live.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverlayVerse {
    pub reference: String,
    pub text: String,
}

pub type SharedOverlay = Arc<RwLock<OverlayVerse>>;

async fn page() -> Html<&'static str> {
    Html(PAGE)
}

async fn live(State(verse): State<SharedOverlay>) -> impl IntoResponse {
    ([(header::CACHE_CONTROL, "no-store")], Json(verse.read().await.clone()))
}

/// Serve the overlay until the app exits. Returns the bound port.
///
/// # Errors
///
/// Returns `CommandError::DispatchFailed` if the port is already in use.
pub async fn start_overlay_server(port: u16, verse: SharedOverlay, hearing: Hearing) -> Result<u16, CommandError> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| CommandError::DispatchFailed(format!("Failed to bind overlay on {addr}: {e}")))?;
    let bound = listener.local_addr().map_or(port, |a| a.port());
    let app = Router::new().route("/", get(page)).route("/live", get(live)).with_state(verse).merge(crate::hearing::routes(hearing));
    tokio::spawn(async move {
        if let Err(e) = axum::serve(listener, app).await {
            log::error!("Overlay server error: {e}");
        }
    });
    Ok(bound)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    async fn fetch(port: u16, path: &str) -> String {
        let mut s = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        s.write_all(format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n").as_bytes())
            .await
            .unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).await.unwrap();
        out
    }

    #[tokio::test]
    async fn serves_page_and_follows_the_live_verse() {
        let verse = SharedOverlay::default();
        let port = start_overlay_server(0, verse.clone(), Hearing::default()).await.unwrap();
        assert!(fetch(port, "/").await.contains("<title>Verse overlay</title>"));
        assert!(fetch(port, "/listen").await.contains("<title>Baruch is listening</title>"));
        assert!(fetch(port, "/live").await.contains(r#"{"reference":"","text":""}"#));
        *verse.write().await = OverlayVerse { reference: "John 1:1".into(), text: "In the beginning".into() };
        assert!(fetch(port, "/live").await.contains(r#""reference":"John 1:1""#));
    }
}
