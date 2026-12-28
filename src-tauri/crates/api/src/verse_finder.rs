//! Asks Gemini which Bible passage a preacher means when he does not name it.
//!
//! The prompt and the answer's shape live in `verse_finder.json`.

use std::time::Duration;

use serde::Deserialize;

const ENDPOINT: &str = "https://generativelanguage.googleapis.com/v1beta/models";
const PROMPT: &str = include_str!("verse_finder.json");

#[derive(Deserialize)]
struct Prompt {
    model: String,
    system: String,
    schema: serde_json::Value,
}

/// A passage Gemini believes the preacher is referring to.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FoundVerse {
    pub book_number: i32,
    #[serde(default)]
    pub book: String,
    pub chapter: i32,
    pub verse_start: i32,
    pub kind: String,
    pub confidence: f64,
    #[serde(default)]
    pub heard: String,
}

impl FoundVerse {
    /// Sure enough to go on screen without the operator.
    pub fn is_certain(&self) -> bool {
        self.confidence >= 0.9
    }
}

/// Why asking failed, in words for the operator.
#[derive(Debug)]
pub struct FinderError {
    pub message: String,
    /// The key is wrong, so asking again cannot work.
    pub permanent: bool,
    /// How long Google asks us to wait, when it says.
    pub retry_after: Option<Duration>,
}

#[derive(Clone)]
pub struct VerseFinder {
    key: String,
    http: reqwest::Client,
    base: String,
}

impl VerseFinder {
    /// `None` when there is no key.
    pub fn new(key: &str) -> Option<Self> {
        let key = key.trim();
        (!key.is_empty()).then(|| Self { key: key.into(), http: reqwest::Client::new(), base: ENDPOINT.into() })
    }

    /// Passages meant by `newest`, best first. `earlier` is only context, and
    /// `on_screen` is never returned.
    ///
    /// # Errors
    ///
    /// Fails when Gemini cannot be reached or refuses the request.
    pub async fn find(&self, earlier: &str, newest: &str, on_screen: &str) -> Result<Vec<FoundVerse>, FinderError> {
        let fail = |message: &str, permanent| FinderError { message: message.into(), permanent, retry_after: None };
        let prompt: Prompt = serde_json::from_str(PROMPT).map_err(|e| fail(&e.to_string(), true))?;
        let or_none = |text: &str| if text.trim().is_empty() { "(none)".to_string() } else { text.trim().to_string() };
        let user = format!(
            "CURRENT REFERENCE ON SCREEN: {}\nRECENT TRANSCRIPT (older context only — do not match passages the preacher already moved on from): {}\nNEWEST WORDS (judge ONLY these words): {}",
            or_none(on_screen),
            or_none(earlier),
            newest.trim()
        );
        let body = serde_json::json!({
            "systemInstruction": { "parts": [{ "text": prompt.system }] },
            "contents": [{ "role": "user", "parts": [{ "text": user }] }],
            "generationConfig": {
                "temperature": 0,
                "responseMimeType": "application/json",
                "responseJsonSchema": prompt.schema,
                "thinkingConfig": { "thinkingLevel": "minimal" }
            }
        });
        let mut again = true;
        let (status, answer) = loop {
            let response = self
                .http
                .post(format!("{}/{}:generateContent", self.base, prompt.model))
                // In a header, never the address, so the key stays out of logs.
                .header("x-goog-api-key", &self.key)
                .json(&body)
                .timeout(Duration::from_secs(9))
                .send()
                .await
                .map_err(|_| fail("Could not reach Gemini. Check the internet connection.", false))?;
            let status = response.status().as_u16();
            // Busy moments usually pass at once, so one more try is worth it.
            // Not at a limit: asking again there only uses up more of it.
            if again && status == 503 {
                again = false;
                tokio::time::sleep(Duration::from_millis(600)).await;
                continue;
            }
            break (status, response.json::<serde_json::Value>().await.unwrap_or_default());
        };
        let detail = answer["error"]["message"].as_str().unwrap_or_default();
        match status {
            200..=299 => {}
            401 | 403 => return Err(fail("Gemini refused this API key.", true)),
            400 if detail.contains("API key") => return Err(fail("Gemini refused this API key.", true)),
            429 => return Err(at_limit(&answer)),
            _ => {
                let detail: String = detail.chars().take(160).collect();
                return Err(fail(format!("Gemini answered with error {status}. {detail}").trim(), false));
            }
        }
        let text = answer["candidates"][0]["content"]["parts"]
            .as_array()
            .and_then(|p| p.iter().rev().find_map(|p| p["text"].as_str()))
            .unwrap_or("{}");
        #[derive(Deserialize)]
        struct Answer {
            #[serde(default)]
            matches: Vec<FoundVerse>,
        }
        let mut found = serde_json::from_str::<Answer>(text).map(|a| a.matches).unwrap_or_default();
        found.truncate(2);
        Ok(found)
    }
}

/// Free keys have a limit each minute and another each day.
fn at_limit(answer: &serde_json::Value) -> FinderError {
    let details = answer["error"]["details"].as_array().cloned().unwrap_or_default();
    let daily = details
        .iter()
        .filter_map(|d| d["violations"].as_array())
        .flatten()
        .any(|v| v["quotaId"].as_str().is_some_and(|q| q.contains("PerDay")));
    let asked = details.iter().find_map(|d| d["retryDelay"].as_str()?.trim_end_matches('s').parse::<f64>().ok());
    if daily {
        return FinderError {
            message: "This Gemini key has used up its free questions for today.".into(),
            permanent: false,
            retry_after: Some(Duration::from_secs(600)),
        };
    }
    FinderError {
        message: "Gemini asked for a short pause.".into(),
        permanent: false,
        retry_after: Some(Duration::from_secs_f64(asked.unwrap_or(20.0).clamp(5.0, 60.0))),
    }
}

/// Collects speech and decides when it is worth asking.
#[derive(Debug, Default)]
pub struct Listener {
    /// Finished sentences, as words.
    said: Vec<String>,
    /// The sentence being spoken now.
    speaking: Vec<String>,
    /// How many words had been heard at the last question.
    asked: usize,
    /// `asked` before the last question, in case it gets no answer.
    before: usize,
    /// Words before this were a command already obeyed.
    done: usize,
    /// Words dropped from the front of `said`.
    dropped: usize,
}

/// Fewer new words than this rarely identify a passage.
const ENOUGH_WORDS: usize = 8;
/// About a minute of preaching.
const MEMORY: usize = 150;

impl Listener {
    pub fn hear(&mut self, text: &str, finished: bool) {
        let words: Vec<String> = text.split_whitespace().map(ToString::to_string).collect();
        if finished {
            self.speaking.clear();
            self.said.extend(words);
            let extra = self.said.len().saturating_sub(MEMORY);
            self.said.drain(..extra);
            self.dropped += extra;
        } else {
            self.speaking = words;
        }
    }

    /// `(earlier, newest)` once enough has been said since the last question.
    pub fn question(&mut self) -> Option<(String, String)> {
        let all: Vec<&str> = self.said.iter().chain(&self.speaking).map(String::as_str).collect();
        let total = self.dropped + all.len();
        // A sentence can shrink when its final wording arrives.
        self.asked = self.asked.min(total);
        if total - self.asked < ENOUGH_WORDS {
            return None;
        }
        // Overlap a little: a quotation may start before the last question.
        self.done = self.done.min(total);
        let from = self.asked.saturating_sub(12).max(self.done).saturating_sub(self.dropped).min(all.len());
        let question = (all[..from].join(" "), all[from..].join(" "));
        self.before = self.asked;
        self.asked = total;
        Some(question)
    }

    /// The last question got no answer, so its words are asked about again.
    pub fn unanswered(&mut self) {
        self.asked = self.asked.min(self.before);
    }

    fn total(&self) -> usize {
        self.dropped + self.said.len() + self.speaking.len()
    }

    /// What was said so far was a command and has been obeyed.
    pub fn obeyed(&mut self) {
        self.asked = self.total();
        self.done = self.asked;
    }

    /// Look once more at about the last half minute.
    pub fn look_again(&mut self) {
        self.done = 0;
        self.asked = self.total().saturating_sub(70);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    async fn ask(status: &str, body: &str) -> (Result<Vec<FoundVerse>, FinderError>, String) {
        ask_each(&[(status, body)]).await
    }

    /// Answers each request in turn with the next of `replies`.
    async fn ask_each(replies: &[(&str, &str)]) -> (Result<Vec<FoundVerse>, FinderError>, String) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}/models", listener.local_addr().unwrap());
        let replies: Vec<String> = replies
            .iter()
            .map(|(status, body)| format!("HTTP/1.1 {status}\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}", body.len()))
            .collect();
        let server = tokio::spawn(async move {
            let mut got = Vec::new();
            for reply in replies {
                let (mut s, _) = listener.accept().await.unwrap();
                let mut chunk = [0; 8192];
                while let Ok(Ok(n @ 1..)) = tokio::time::timeout(Duration::from_millis(200), s.read(&mut chunk)).await {
                    got.extend_from_slice(&chunk[..n]);
                }
                s.write_all(reply.as_bytes()).await.unwrap();
            }
            String::from_utf8_lossy(&got).into_owned()
        });
        let finder = VerseFinder { base, ..VerseFinder::new("secret").unwrap() };
        let answer = finder.find("good morning church", "the lord is my shepherd", "John 3:16").await;
        (answer, server.await.unwrap())
    }

    #[tokio::test]
    async fn reads_the_passage_and_keeps_the_key_out_of_the_address() {
        let body = serde_json::json!({ "candidates": [{ "content": { "parts": [{ "text":
            r#"{"matches":[{"book_number":19,"book":"Psalms","chapter":23,"verse_start":1,"verse_end":null,"kind":"quoted","confidence":0.97,"heard":"the lord is my shepherd"}]}"#
        }] } }] });
        let (answer, request) = ask("200 OK", &body.to_string()).await;
        let found = answer.unwrap();
        assert_eq!((found[0].book_number, found[0].chapter, found[0].verse_start), (19, 23, 1));
        assert!(found[0].is_certain());
        assert!(!request.lines().next().unwrap().contains("secret") && request.contains("x-goog-api-key: secret"));
        assert!(request.contains("John 3:16") && request.contains("the lord is my shepherd"));
    }

    #[tokio::test]
    async fn a_bad_key_is_permanent_and_a_limit_is_not() {
        let bad = ask("400 Bad Request", r#"{"error":{"message":"API key not valid."}}"#).await.0.unwrap_err();
        assert!(bad.permanent);
        let minute = r#"{"error":{"details":[{"violations":[{"quotaId":"GenerateRequestsPerMinutePerProjectPerModel-FreeTier"}]},{"retryDelay":"23.5s"}]}}"#;
        let limit = ask("429 Too Many Requests", minute).await.0.unwrap_err();
        assert!(!limit.permanent && limit.retry_after == Some(Duration::from_secs_f64(23.5)));
        let day = minute.replace("PerMinutePer", "PerDayPer");
        assert_eq!(ask("429 Too Many Requests", &day).await.0.unwrap_err().retry_after, Some(Duration::from_secs(600)));
    }

    #[tokio::test]
    async fn a_busy_moment_gets_one_more_try() {
        let found = ask_each(&[("503 Service Unavailable", "{}"), ("200 OK", "{}")]).await.0;
        assert!(found.unwrap().is_empty());
    }

    #[test]
    fn nothing_said_during_a_failure_is_lost() {
        let mut l = Listener::default();
        l.hear("Jonah ran from God and a great fish swallowed him", true);
        assert!(l.question().unwrap().1.contains("Jonah"));
        l.unanswered();
        l.hear("and he was there for three days", true);
        assert!(l.question().unwrap().1.starts_with("Jonah ran from God"));
        assert!(l.question().is_none());
        l.look_again();
        assert!(l.question().unwrap().1.contains("Jonah"));
    }

    #[test]
    fn an_obeyed_command_is_not_asked_about() {
        let mut l = Listener::default();
        l.hear("move to the last verse in Genesis chapter 22", true);
        l.obeyed();
        assert!(l.question().is_none());
        l.hear("and we see how God blessed the family of Abraham", true);
        assert!(!l.question().unwrap().1.contains("Genesis"));
    }

    #[test]
    fn asks_only_when_enough_is_new() {
        let mut l = Listener::default();
        l.hear("the lord is my", false);
        assert!(l.question().is_none());
        l.hear("the lord is my shepherd I shall not want", false);
        assert_eq!(l.question().unwrap().1, "the lord is my shepherd I shall not want");
        l.hear("the lord is my shepherd I shall not want", true);
        assert!(l.question().is_none(), "the same words again are not new");
        for _ in 0..60 {
            l.hear("he makes me lie down in green pastures today", true);
            assert!(l.question().is_some());
        }
        assert!(l.said.len() <= MEMORY);
    }
}
