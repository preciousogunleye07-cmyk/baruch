//! Listening through a Chrome tab: free, online, no API key.

use rhema_api::{Heard, Hearing, OVERLAY_PORT};
use rhema_stt::{SttError, SttProvider, TranscriptEvent};
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;
use tokio::sync::mpsc;

pub struct BrowserListening {
    app: AppHandle,
    hearing: Hearing,
}

impl BrowserListening {
    pub fn new(app: AppHandle, hearing: Hearing) -> Self {
        Self { app, hearing }
    }

    /// Chrome when it is installed, otherwise the usual browser, which then
    /// says whether it can listen.
    fn open_page(&self, url: &str) -> Result<(), String> {
        let opener = self.app.opener();
        #[cfg(target_os = "macos")]
        let chrome = std::path::Path::new("/Applications/Google Chrome.app").exists().then_some("Google Chrome");
        #[cfg(windows)]
        let chrome = Some("chrome");
        #[cfg(not(any(target_os = "macos", windows)))]
        let chrome = Some("google-chrome");
        if chrome.is_some_and(|c| opener.open_url(url, Some(c)).is_ok()) {
            return Ok(());
        }
        opener.open_url(url, None::<&str>).map_err(|e| format!("Could not open the browser: {e}"))
    }
}

#[async_trait::async_trait]
impl SttProvider for BrowserListening {
    async fn start(
        &self,
        audio_rx: crossbeam_channel::Receiver<Vec<i16>>,
        event_tx: mpsc::Sender<TranscriptEvent>,
    ) -> Result<(), SttError> {
        let key = format!("{:032x}", rand::random::<u128>());
        let mut words = self.hearing.open(key.clone());
        if let Err(e) = self.open_page(&format!("http://localhost:{OVERLAY_PORT}/listen?key={key}")) {
            let _ = event_tx.send(TranscriptEvent::Error(e)).await;
        }

        // Chrome has its own microphone. Ours only moves the level meter, and
        // its channel closing is how Baruch says stop.
        let mut stopped = tokio::task::spawn_blocking(move || while audio_rx.recv().is_ok() {});
        loop {
            let event = tokio::select! {
                _ = &mut stopped => break,
                heard = words.recv() => match heard {
                    None => break,
                    Some(Heard::Ready) => TranscriptEvent::Connected,
                    Some(Heard::Partial(transcript)) => TranscriptEvent::Partial { transcript, words: vec![] },
                    Some(Heard::Final(transcript)) => {
                        TranscriptEvent::Final { transcript, words: vec![], confidence: 1.0, speech_final: true }
                    }
                    Some(Heard::Problem(message)) => TranscriptEvent::Error(message),
                },
            };
            if event_tx.send(event).await.is_err() {
                break;
            }
        }
        self.hearing.close(&key);
        Ok(())
    }

    fn stop(&self) {}

    fn name(&self) -> &'static str {
        "Browser"
    }
}
