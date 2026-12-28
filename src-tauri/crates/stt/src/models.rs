//! Offline speech models: what can be installed, where they live, and download.

use std::path::{Path, PathBuf};

use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct WhisperModel {
    pub id: &'static str,
    pub file: &'static str,
    pub label: &'static str,
    pub size_mb: u32,
}

/// Best first: when several are installed, the first one found is used.
pub const MODELS: &[WhisperModel] = &[
    WhisperModel { id: "turbo", file: "ggml-large-v3-turbo-q8_0.bin", label: "Best accuracy, for a strong computer", size_mb: 874 },
    WhisperModel { id: "small", file: "ggml-small.en-q5_1.bin", label: "Good accuracy, for a recent laptop", size_mb: 190 },
    WhisperModel { id: "base", file: "ggml-base.en-q5_1.bin", label: "Fastest, for an older laptop", size_mb: 60 },
];

const BASE_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

/// File naming the model the operator chose, kept beside the models.
const CHOICE: &str = "chosen-model.txt";

/// Use this model from now on.
///
/// # Errors
///
/// Fails for an unknown id or when the folder cannot be written.
pub fn choose_model(id: &str, dir: &Path) -> Result<(), String> {
    let model = MODELS.iter().find(|m| m.id == id).ok_or("Unknown model")?;
    std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::write(dir.join(CHOICE), model.id))
        .map_err(|e| e.to_string())
}

/// The chosen model if it is installed, otherwise the best one in `dirs`.
pub fn find_model(dirs: &[PathBuf]) -> Option<PathBuf> {
    let chosen = dirs.iter().find_map(|d| std::fs::read_to_string(d.join(CHOICE)).ok());
    if let Some(model) = MODELS.iter().find(|m| Some(m.id) == chosen.as_deref().map(str::trim)) {
        if let Some(path) = dirs.iter().map(|d| d.join(model.file)).find(|p| p.is_file()) {
            return Some(path);
        }
    }
    MODELS.iter().flat_map(|m| dirs.iter().map(move |d| d.join(m.file))).find(|p| p.is_file())
}

/// Download a model into `dir`, calling `progress(done, total)` as bytes arrive.
/// Writes to a temporary file first, so a broken download is never loaded.
#[cfg(feature = "rest-fallback")]
pub async fn download_model(id: &str, dir: &Path, progress: impl Fn(u64, u64) + Send) -> Result<PathBuf, String> {
    let model = MODELS.iter().find(|m| m.id == id).ok_or("Unknown model")?;
    download_file(&format!("{BASE_URL}/{}", model.file), &dir.join(model.file), progress).await
}

#[cfg(feature = "rest-fallback")]
async fn download_file(url: &str, dest: &Path, progress: impl Fn(u64, u64) + Send) -> Result<PathBuf, String> {
    use futures_util::StreamExt;
    use tokio::io::AsyncWriteExt;

    let dir = dest.parent().ok_or("Bad destination")?;
    tokio::fs::create_dir_all(dir).await.map_err(|e| e.to_string())?;
    let partial = dest.with_extension("part");
    let res = reqwest::get(url).await.and_then(reqwest::Response::error_for_status).map_err(|e| format!("Download failed: {e}"))?;
    let total = res.content_length().unwrap_or(0);
    let mut file = tokio::fs::File::create(&partial).await.map_err(|e| e.to_string())?;
    let (mut done, mut stream) = (0_u64, res.bytes_stream());
    let written: Result<(), String> = async {
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| format!("Download stopped: {e}"))?;
            file.write_all(&chunk).await.map_err(|e| e.to_string())?;
            done += chunk.len() as u64;
            progress(done, total);
        }
        file.flush().await.map_err(|e| e.to_string())?;
        if done == 0 || (total > 0 && done != total) {
            return Err("Download was incomplete. Please try again.".into());
        }
        Ok(())
    }
    .await;
    drop(file);
    if let Err(e) = written {
        let _ = tokio::fs::remove_file(&partial).await;
        return Err(e);
    }
    tokio::fs::rename(&partial, dest).await.map_err(|e| e.to_string())?;
    Ok(dest.to_path_buf())
}

#[cfg(all(test, feature = "rest-fallback"))]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// One-shot HTTP server that promises `claimed` bytes and sends `body`.
    async fn serve(claimed: usize, body: &'static [u8]) -> String {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/m", l.local_addr().unwrap());
        tokio::spawn(async move {
            let (mut s, _) = l.accept().await.unwrap();
            let mut b = [0; 1024];
            let _ = s.read(&mut b).await;
            let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {claimed}\r\n\r\n").as_bytes()).await;
            let _ = s.write_all(body).await;
        });
        url
    }

    #[tokio::test]
    async fn keeps_only_complete_downloads() {
        let dir = std::env::temp_dir().join(format!("rhema-models-{}", std::process::id()));
        let dest = dir.join(MODELS[1].file);
        assert!(download_file(&serve(100, b"short").await, &dest, |_, _| {}).await.is_err());
        assert!(find_model(&[dir.clone()]).is_none());
        download_file(&serve(5, b"model").await, &dest, |_, _| {}).await.unwrap();
        assert_eq!(find_model(&[dir.clone()]), Some(dest.clone()));
        let base = dir.join(MODELS[2].file);
        std::fs::write(&base, "x").unwrap();
        assert_eq!(find_model(&[dir.clone()]), Some(dest));
        choose_model("base", &dir).unwrap();
        assert_eq!(find_model(&[dir.clone()]), Some(base));
        assert!(choose_model("nope", &dir).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
