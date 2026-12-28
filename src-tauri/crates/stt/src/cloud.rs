//! Online listening through any service that copies `OpenAI`'s
//! `/audio/transcriptions` endpoint: `OpenAI`, Groq, Mistral and many more.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crossbeam_channel::Receiver;
use tokio::sync::mpsc;

use crate::error::SttError;
use crate::keyterms::SERMON_PROMPT;
use crate::provider::SttProvider;
use crate::segment::split_speech;
use crate::types::TranscriptEvent;

#[derive(Clone)]
pub struct CloudConfig {
    url: url::Url,
    pub model: String,
    api_key: String,
}

impl CloudConfig {
    /// # Errors
    ///
    /// Returns a message for the operator when something is missing, or when
    /// the address would send the key over an open connection.
    pub fn new(base_url: &str, model: &str, api_key: &str) -> Result<Self, String> {
        let (model, api_key) = (model.trim(), api_key.trim());
        if api_key.is_empty() {
            return Err("No API key yet. Add one in Settings.".into());
        }
        if model.is_empty() {
            return Err("Type the name of the speech model to use.".into());
        }
        let base = base_url.trim().trim_end_matches('/').trim_end_matches("/audio/transcriptions");
        let url = url::Url::parse(&format!("{base}/audio/transcriptions"))
            .map_err(|_| "That service address is not a web address.")?;
        let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1"));
        if url.scheme() != "https" && !(local && url.scheme() == "http") {
            return Err("The service address must start with https://".into());
        }
        Ok(Self { url, model: model.into(), api_key: api_key.into() })
    }
}

/// Why a request failed, in words for the operator.
#[derive(Debug)]
pub struct CloudError {
    pub message: String,
    /// Trying again with the same settings cannot work.
    pub permanent: bool,
}

pub struct CloudClient {
    config: CloudConfig,
    http: reqwest::Client,
    cancelled: Arc<AtomicBool>,
}

impl CloudClient {
    pub fn new(config: CloudConfig) -> Self {
        Self { config, http: reqwest::Client::new(), cancelled: Arc::default() }
    }

    /// Transcribe one phrase of 16 kHz mono audio.
    ///
    /// # Errors
    ///
    /// Fails when the service cannot be reached or refuses the request.
    pub async fn transcribe(&self, audio: &[i16]) -> Result<String, CloudError> {
        let fail = |message: String, permanent| CloudError { message, permanent };
        let file = reqwest::multipart::Part::bytes(wav(audio))
            .file_name("speech.wav")
            .mime_str("audio/wav")
            .map_err(|e| fail(e.to_string(), true))?;
        let mut form = reqwest::multipart::Form::new()
            .part("file", file)
            .text("model", self.config.model.clone())
            .text("language", "en");
        // Not every service accepts a prompt; these two do.
        if matches!(self.config.url.host_str(), Some("api.openai.com" | "api.groq.com")) {
            form = form.text("prompt", SERMON_PROMPT);
        }
        let response = self
            .http
            .post(self.config.url.clone())
            .bearer_auth(&self.config.api_key)
            .multipart(form)
            .timeout(Duration::from_secs(20))
            .send()
            .await
            .map_err(|_| fail("Could not reach the online service. Check the internet connection.".into(), false))?;

        let status = response.status().as_u16();
        let body: serde_json::Value = response.json().await.unwrap_or_default();
        match status {
            200..=299 => Ok(body["text"].as_str().unwrap_or_default().trim().to_string()),
            401 | 403 => Err(fail("The service refused this API key.".into(), true)),
            404 => Err(fail("The service does not know this address or model name.".into(), true)),
            402 | 429 => Err(fail("The service says this key is out of credit or over its limit.".into(), false)),
            _ => {
                let detail = body["error"]["message"].as_str().or(body["message"].as_str()).unwrap_or_default();
                let detail: String = detail.chars().take(160).collect();
                Err(fail(format!("The service answered with error {status}. {detail}").trim().into(), false))
            }
        }
    }
}

#[async_trait::async_trait]
impl SttProvider for CloudClient {
    async fn start(
        &self,
        audio_rx: Receiver<Vec<i16>>,
        event_tx: mpsc::Sender<TranscriptEvent>,
    ) -> Result<(), SttError> {
        let _ = event_tx.send(TranscriptEvent::Connected).await;
        let (speech_tx, mut speech_rx) = mpsc::channel::<Vec<i16>>(4);
        let (events, cancelled) = (event_tx.clone(), self.cancelled.clone());
        let splitter = tokio::task::spawn_blocking(move || split_speech(&audio_rx, &speech_tx, &events, &cancelled));

        let mut failing = false;
        while let Some(audio) = speech_rx.recv().await {
            if self.cancelled.load(Ordering::SeqCst) {
                break;
            }
            let start = std::time::Instant::now();
            match self.transcribe(&audio).await {
                Ok(text) => {
                    log::info!("[CLOUD] {} ms of speech in {:.1?}", audio.len() / 16, start.elapsed());
                    if std::mem::take(&mut failing) {
                        let _ = event_tx.send(TranscriptEvent::Connected).await;
                    }
                    if !text.is_empty() {
                        let _ = event_tx
                            .send(TranscriptEvent::Final { transcript: text, words: vec![], confidence: 1.0, speech_final: true })
                            .await;
                    }
                    let _ = event_tx.send(TranscriptEvent::UtteranceEnd).await;
                }
                Err(e) => {
                    log::error!("[CLOUD] {}", e.message);
                    // Say it once, not for every phrase while the network is down.
                    if !std::mem::replace(&mut failing, true) {
                        let _ = event_tx.send(TranscriptEvent::Error(e.message)).await;
                    }
                    if e.permanent {
                        break;
                    }
                }
            }
        }
        drop(speech_rx);
        let _ = splitter.await;
        Ok(())
    }

    fn stop(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    fn name(&self) -> &'static str {
        "Cloud"
    }
}

/// 16 kHz mono 16-bit WAV.
fn wav(audio: &[i16]) -> Vec<u8> {
    let size = u32::try_from(audio.len() * 2).unwrap_or(u32::MAX - 36);
    let mut out = Vec::with_capacity(44 + audio.len() * 2);
    out.extend(b"RIFF");
    out.extend((size + 36).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes()); // PCM
    out.extend(1u16.to_le_bytes()); // mono
    out.extend(16_000u32.to_le_bytes());
    out.extend(32_000u32.to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    out.extend(audio.iter().flat_map(|s| s.to_le_bytes()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    /// Answers one request and returns what was asked.
    fn server(status: &'static str, body: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/v1/", listener.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
            let mut request = Vec::new();
            let mut chunk = [0; 4096];
            while let Ok(n @ 1..) = stream.read(&mut chunk) {
                request.extend_from_slice(&chunk[..n]);
            }
            write!(stream, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
            String::from_utf8_lossy(&request).into_owned()
        });
        (url, handle)
    }

    #[tokio::test]
    async fn sends_speech_and_reads_the_words() {
        let (url, handle) = server("200 OK", r#"{"text":" John 3:16 "}"#);
        let client = CloudClient::new(CloudConfig::new(&url, "whisper-x", "secret").unwrap());
        assert_eq!(client.transcribe(&[1; 1600]).await.unwrap(), "John 3:16");
        let request = handle.join().unwrap();
        assert!(request.starts_with("POST /v1/audio/transcriptions "));
        assert!(request.contains("Bearer secret") && request.contains("whisper-x") && request.contains("WAVEfmt"));
    }

    #[tokio::test]
    async fn a_refused_key_is_permanent() {
        let (url, _handle) = server("401 Unauthorized", "{}");
        let client = CloudClient::new(CloudConfig::new(&url, "m", "bad").unwrap());
        let error = client.transcribe(&[0; 160]).await.unwrap_err();
        assert!(error.permanent && error.message.contains("refused"));
    }

    #[test]
    fn checks_the_settings() {
        assert!(CloudConfig::new("http://example.com/v1", "m", "k").is_err());
        assert!(CloudConfig::new("https://example.com/v1", "m", " ").is_err());
        assert!(CloudConfig::new("https://example.com/v1", "", "k").is_err());
        let full = CloudConfig::new("https://example.com/v1/audio/transcriptions", "m", "k").unwrap();
        assert_eq!(full.url.as_str(), "https://example.com/v1/audio/transcriptions");
    }
}
