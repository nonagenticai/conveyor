#![forbid(unsafe_code)]
//! Async media jobs — the generic `POST/GET/DELETE {base}/v1/jobs` transport.
//!
//! The model hosts (`mlx-inference-server` roles ocr/image/speech and `asr_backend`) answer
//! long work through a Postgres-backed job surface next to their sync routes:
//!
//! - `POST {base}/v1/jobs` with `{"kind": "<kind>", "input": <sync request body>}` → `202
//!   {"id", "kind", "status": "queued"}`;
//! - `GET {base}/v1/jobs/{id}` → `{"id", "kind", "status", "result", "error", ...}`, where a
//!   terminal row is `queued | running | succeeded | failed | cancelled`; `result` is the stored
//!   HTTP answer `{status, content_type, body_base64}`;
//! - `DELETE {base}/v1/jobs/{id}` — cancel.
//!
//! `input` is the sync route's own body, so this transport does not translate requests. The
//! returned stored answer has the sync route's status and body, which the caller classifies with
//! the same code it uses for the sync call.
//!
//! **BYO/third-party destinations.** A tenant-registered endpoint may be an ordinary
//! OpenAI-compatible vendor with no job surface. When `POST /v1/jobs` answers 404/405/501, or
//! 503 with error code `jobs_not_configured`, [`JobAttempt::Unsupported`] is returned and the
//! caller falls back to its existing synchronous route. The same holds for a 2xx answer that is
//! not a job submission — a catch-all endpoint that answers its own page or error object at
//! every path carries no `id`, so it has no job surface either. That is the one fallback here:
//! every other error is reported exactly as the sync call would report it.
//!
//! **The deadline is the caller's action budget.** Each leg (submit/poll/cancel) is bounded at
//! [`LEG_TIMEOUT`]; the overall wait is bounded by `timeout_ms`. On expiry the job is cancelled
//! best-effort (`DELETE`) and [`JobAttempt::Timeout`] is returned, which callers map to their
//! typed `timeout`. The poll cadence defaults to two seconds and is overridable for tests through
//! [`POLL_INTERVAL_ENV`].

use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use crate::service_endpoint::gateway::join_endpoint;
use crate::studio::metering::Meter;

/// The job surface every async-capable host mounts next to its sync routes.
pub(crate) const JOBS_PATH: &str = "/v1/jobs";

/// Test/ops override of the poll cadence in milliseconds.
pub(crate) const POLL_INTERVAL_ENV: &str = "CONVEYOR_JOBS_POLL_INTERVAL_MS";

/// Default interval between status polls.
const DEFAULT_POLL_INTERVAL_MS: u64 = 2_000;

/// One submit/poll/cancel HTTP leg is bounded on its own; the overall wait is the action budget.
const LEG_TIMEOUT: Duration = Duration::from_secs(30);

/// What one async-job attempt produced.
pub(crate) enum JobAttempt {
    /// The destination answered with an HTTP status and body to classify: the stored sync answer
    /// of a terminal job (2xx or the sync route's own error), or an HTTP error from the job legs.
    Answer {
        status: reqwest::StatusCode,
        body: Vec<u8>,
        retry_after: Option<u16>,
    },
    /// The destination has no job surface, or jobs are not configured on it: the caller should
    /// use its synchronous route (BYO provider / pre-provisioning host).
    Unsupported,
    /// The caller's overall budget expired; a cancel was attempted.
    Timeout,
    /// The destination could not be reached on a job leg.
    Unreachable,
}

/// One job submission.
pub(crate) struct JobCall<'a> {
    /// The destination-guarded HTTP client (redirects disabled, addresses pinned).
    pub client: &'a reqwest::Client,
    /// The service base URL (with or without a trailing `/v1`; `join_endpoint` deduplicates it).
    pub base: &'a str,
    /// Headers sent on every leg: the caller's credential and identity headers.
    pub headers: &'a [(String, String)],
    /// The host's job kind (`ocr`, `image`, `speech`, `transcription`).
    pub kind: &'a str,
    /// The sync request body for that kind.
    pub input: &'a Value,
    /// The caller's overall budget in milliseconds (its action timeout).
    pub timeout_ms: u32,
    /// Test override of the poll cadence; `None` uses [`POLL_INTERVAL_ENV`] or the default.
    pub poll_interval: Option<Duration>,
    /// The service key, for logs.
    pub service: &'a str,
    /// The action name, for logs.
    pub action: &'a str,
}

/// The status of a job the host ended without delivering: its own `failed` or `cancelled`, or a
/// stored sync answer that is an error. `None` for a delivered job, usable or not.
fn undelivered(view: &Value) -> Option<u16> {
    let stored = view
        .pointer("/result/status")
        .and_then(Value::as_u64)
        .and_then(|code| u16::try_from(code).ok());
    match view.get("status").and_then(Value::as_str) {
        Some("failed" | "cancelled") => Some(stored.filter(|code| *code >= 400).unwrap_or(502)),
        Some("succeeded") => stored.filter(|code| *code >= 400),
        _ => None,
    }
}

fn with_headers(
    mut builder: reqwest::RequestBuilder,
    headers: &[(String, String)],
) -> reqwest::RequestBuilder {
    for (name, value) in headers {
        builder = builder.header(name.as_str(), value.as_str());
    }
    builder
}

fn retry_after(headers: &reqwest::header::HeaderMap) -> Option<u16> {
    headers
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<u16>().ok())
}

fn synthetic_failure(message: &str) -> JobAttempt {
    let body = serde_json::to_vec(&json!({"error": {"message": message}})).unwrap_or_default();
    JobAttempt::Answer {
        status: reqwest::StatusCode::BAD_GATEWAY,
        body,
        retry_after: None,
    }
}

fn status_from_u16(code: u16) -> reqwest::StatusCode {
    reqwest::StatusCode::from_u16(code).unwrap_or(reqwest::StatusCode::BAD_GATEWAY)
}

/// `404/405/501` (no such route) or `503 jobs_not_configured`: the destination has no usable job
/// surface and the caller should take its synchronous path.
fn looks_unsupported(status: reqwest::StatusCode, body: &[u8]) -> bool {
    if matches!(status.as_u16(), 404 | 405 | 501) {
        return true;
    }
    if status.as_u16() == 503
        && let Ok(value) = serde_json::from_slice::<Value>(body)
    {
        return value.pointer("/error/code").and_then(Value::as_str) == Some("jobs_not_configured");
    }
    false
}

/// The stored HTTP answer of a terminal job row.
fn stored_answer(view: &Value) -> JobAttempt {
    let result = view.get("result");
    let stored_status = result
        .and_then(|result| result.get("status"))
        .and_then(Value::as_u64);
    let encoded = result
        .and_then(|result| result.get("body_base64"))
        .and_then(Value::as_str);
    match (stored_status, encoded) {
        (Some(code), Some(encoded)) => match STANDARD.decode(encoded.trim()) {
            Ok(body) => JobAttempt::Answer {
                status: status_from_u16(u16::try_from(code).unwrap_or(502)),
                body,
                retry_after: None,
            },
            Err(_) => synthetic_failure("the async job result body is not valid base64"),
        },
        _ => {
            let message = view
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or("the async job failed without a stored answer");
            synthetic_failure(&format!("async job failed: {message}"))
        }
    }
}

fn poll_interval() -> Duration {
    let millis = std::env::var(POLL_INTERVAL_ENV)
        .ok()
        .and_then(|raw| raw.trim().parse::<u64>().ok())
        .filter(|millis| *millis > 0)
        .unwrap_or(DEFAULT_POLL_INTERVAL_MS);
    Duration::from_millis(millis)
}

/// Percent-encode one path segment of a job id (ids are opaque to this client).
fn escape_segment(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    for byte in segment.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Encode bytes for a job input (`audio_base64`).
pub(crate) fn encode_base64(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

/// The filename a transcription job's `filename` member carries: the ASR host reads only its
/// extension to label the audio decoder, so it follows the stored content type.
pub(crate) fn upload_filename(content_type: &str) -> &'static str {
    let base = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    match base.as_str() {
        "audio/wav" | "audio/x-wav" | "audio/wave" => "upload.wav",
        "audio/mpeg" | "audio/mp3" => "upload.mp3",
        "audio/mp4" | "audio/m4a" | "audio/x-m4a" => "upload.m4a",
        "audio/ogg" => "upload.ogg",
        "audio/flac" | "audio/x-flac" => "upload.flac",
        "audio/webm" => "upload.webm",
        "audio/aac" => "upload.aac",
        _ => "upload.bin",
    }
}

/// Project a stored transcription job answer to the minimal OpenAI `json` body the synchronous
/// `/v1/audio/transcriptions` route answers by default (`{text, usage}`). The ASR job stores the
/// richer `/api/transcribe` `TranscriptionResponse` (`backend`, `model`, `language`, `duration`,
/// `segments`, `srt`, `usage`), so `media.transcribe` — whose host contract is the OpenAI
/// dialect — must see the same shape over the job path as over the sync path. `None` when the
/// body is not a JSON object carrying `text` (an error or unexpected body passes through).
pub(crate) fn openai_transcription_body(body: &[u8]) -> Option<Vec<u8>> {
    let value: Value = serde_json::from_slice(body).ok()?;
    let object = value.as_object()?;
    let text = object.get("text")?.clone();
    let mut out = serde_json::Map::new();
    out.insert("text".to_owned(), text);
    if let Some(usage) = object.get("usage") {
        out.insert("usage".to_owned(), usage.clone());
    }
    serde_json::to_vec(&Value::Object(out)).ok()
}

/// Submit one job and wait for its terminal answer within `timeout_ms`.
pub(crate) async fn run(call: JobCall<'_>) -> JobAttempt {
    run_metered(call, None).await
}

/// [`run`] for a job the caller ledgers as a purchase. The meter is told when the host accepts
/// the job and when the host reports that the accepted job failed. A poll that breaks says
/// neither.
pub(crate) async fn run_metered(call: JobCall<'_>, meter: Option<&Meter>) -> JobAttempt {
    let deadline = Instant::now() + Duration::from_millis(u64::from(call.timeout_ms));
    let submit_url = join_endpoint(call.base, JOBS_PATH);
    let payload = json!({"kind": call.kind, "input": call.input});
    let submitted = with_headers(
        call.client
            .post(&submit_url)
            .timeout(LEG_TIMEOUT)
            .json(&payload),
        call.headers,
    )
    .send()
    .await;
    let response = match submitted {
        Ok(response) => response,
        Err(error) => {
            if error.is_timeout() {
                return JobAttempt::Timeout;
            }
            tracing::warn!(
                error = ?error,
                action = call.action,
                service = call.service,
                "the async job submit leg failed"
            );
            if let Some(meter) = meter {
                meter.interrupted(!error.is_connect());
            }
            return JobAttempt::Unreachable;
        }
    };
    let status = response.status();
    let retry = retry_after(response.headers());
    let body = match response.bytes().await {
        Ok(body) => body,
        Err(error) => {
            tracing::warn!(
                error = ?error,
                action = call.action,
                service = call.service,
                "reading the async job submit answer failed"
            );
            if let Some(meter) = meter
                && status.is_success()
            {
                meter.delivered();
            }
            return JobAttempt::Unreachable;
        }
    };
    if looks_unsupported(status, &body) {
        return JobAttempt::Unsupported;
    }
    if !status.is_success() {
        return JobAttempt::Answer {
            status,
            body: body.to_vec(),
            retry_after: retry,
        };
    }
    let job_id = match serde_json::from_slice::<Value>(&body)
        .ok()
        .and_then(|value| {
            value
                .get("id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|id| !id.is_empty())
                .map(str::to_owned)
        }) {
        Some(id) => id,
        // A 2xx that is not a job submission is a catch-all endpoint with no job surface
        // (an OpenAI-compatible vendor's generic JSON/HTML answer): take the sync route.
        None => return JobAttempt::Unsupported,
    };
    if let Some(meter) = meter {
        meter.delivered();
    }
    let poll_url = join_endpoint(
        call.base,
        &format!("{JOBS_PATH}/{}", escape_segment(&job_id)),
    );
    let interval = call.poll_interval.unwrap_or_else(poll_interval);
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        tokio::time::sleep(interval.min(remaining)).await;
        if Instant::now() >= deadline {
            break;
        }
        let polled = with_headers(
            call.client.get(&poll_url).timeout(LEG_TIMEOUT),
            call.headers,
        )
        .send()
        .await;
        let response = match polled {
            Ok(response) => response,
            Err(error) if error.is_timeout() => continue,
            Err(error) => {
                tracing::warn!(
                    error = ?error,
                    action = call.action,
                    service = call.service,
                    "the async job poll leg failed"
                );
                return JobAttempt::Unreachable;
            }
        };
        let status = response.status();
        let retry = retry_after(response.headers());
        let body = match response.bytes().await {
            Ok(body) => body,
            Err(error) => {
                tracing::warn!(
                    error = ?error,
                    action = call.action,
                    service = call.service,
                    "reading the async job status answer failed"
                );
                return JobAttempt::Unreachable;
            }
        };
        if !status.is_success() {
            return JobAttempt::Answer {
                status,
                body: body.to_vec(),
                retry_after: retry,
            };
        }
        let view: Value = match serde_json::from_slice(&body) {
            Ok(view) => view,
            Err(_) => return synthetic_failure("the async job status answer is not JSON"),
        };
        if let Some(meter) = meter
            && let Some(status) = undelivered(&view)
        {
            meter.failed(status);
        }
        match view.get("status").and_then(Value::as_str) {
            Some("queued") | Some("running") => continue,
            Some("succeeded") | Some("failed") => return stored_answer(&view),
            Some("cancelled") => return synthetic_failure("the async job was cancelled"),
            other => {
                return synthetic_failure(&format!(
                    "unexpected async job status: {}",
                    other.unwrap_or("<missing>")
                ));
            }
        }
    }
    // Best effort: cancel so the GPU work stops and the host's row ends cleanly.
    let _ = with_headers(
        call.client.delete(&poll_url).timeout(LEG_TIMEOUT),
        call.headers,
    )
    .send()
    .await;
    JobAttempt::Timeout
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_endpoint_deduplicates_a_base_ending_in_v1() {
        assert_eq!(
            join_endpoint("http://jobs.example:9201/v1", JOBS_PATH),
            "http://jobs.example:9201/v1/jobs"
        );
        assert_eq!(
            join_endpoint("http://jobs.example:9201", JOBS_PATH),
            "http://jobs.example:9201/v1/jobs"
        );
    }

    #[test]
    fn unsupported_is_absent_route_or_jobs_not_configured_only() {
        assert!(looks_unsupported(
            reqwest::StatusCode::NOT_FOUND,
            b"not found"
        ));
        assert!(looks_unsupported(
            reqwest::StatusCode::METHOD_NOT_ALLOWED,
            b""
        ));
        assert!(looks_unsupported(reqwest::StatusCode::NOT_IMPLEMENTED, b""));
        assert!(looks_unsupported(
            reqwest::StatusCode::SERVICE_UNAVAILABLE,
            br#"{"error":{"code":"jobs_not_configured","message":"x"}}"#
        ));
        assert!(!looks_unsupported(
            reqwest::StatusCode::SERVICE_UNAVAILABLE,
            br#"{"error":{"code":"license_unavailable","message":"x"}}"#
        ));
        assert!(!looks_unsupported(
            reqwest::StatusCode::BAD_REQUEST,
            br#"{"error":{"code":"invalid_kind","message":"x"}}"#
        ));
    }

    #[test]
    fn a_stored_answer_decodes_the_sync_body_and_status() {
        let encoded = STANDARD.encode(b"{\"text\":\"hi\"}");
        let view = json!({
            "id": "job-1",
            "status": "succeeded",
            "result": {"status": 200, "content_type": "application/json", "body_base64": encoded}
        });
        match stored_answer(&view) {
            JobAttempt::Answer { status, body, .. } => {
                assert_eq!(status, reqwest::StatusCode::OK);
                assert_eq!(body, b"{\"text\":\"hi\"}");
            }
            _ => panic!("a stored answer is returned as the sync answer"),
        }
    }

    #[test]
    fn a_failed_job_without_a_stored_answer_is_a_502_naming_the_error() {
        let view = json!({
            "id": "job-1",
            "status": "failed",
            "result": null,
            "error": "engine shed"
        });
        match stored_answer(&view) {
            JobAttempt::Answer { status, body, .. } => {
                assert_eq!(status, reqwest::StatusCode::BAD_GATEWAY);
                assert!(String::from_utf8_lossy(&body).contains("engine shed"));
            }
            _ => panic!("a failed job is an upstream failure"),
        }
    }

    #[test]
    fn only_the_hosts_own_failure_is_undelivered() {
        for (view, expected) in [
            (
                json!({"status": "failed", "error": "engine shed"}),
                Some(502),
            ),
            (
                json!({"status": "failed", "result": {"status": 422}}),
                Some(422),
            ),
            (json!({"status": "cancelled"}), Some(502)),
            (
                json!({"status": "succeeded", "result": {"status": 503}}),
                Some(503),
            ),
            (
                json!({"status": "succeeded", "result": {"status": 200}}),
                None,
            ),
            (json!({"status": "succeeded"}), None),
            (json!({"status": "running"}), None),
        ] {
            assert_eq!(undelivered(&view), expected, "{view}");
        }
    }

    #[test]
    fn escape_segment_encodes_path_metacharacters() {
        assert_eq!(escape_segment("abc-123_x.y"), "abc-123_x.y");
        assert_eq!(escape_segment("../a b"), "..%2Fa%20b");
    }

    #[test]
    fn a_transcription_job_answer_projects_to_the_openai_json_shape() {
        let rich = json!({
            "backend": "whisper-rs",
            "model": "ggml-large-v3-turbo-q5_0",
            "language": "en",
            "duration": 1.5,
            "text": "hello",
            "segments": [{"id": 0, "start": 0.0, "end": 1.5, "text": "hello", "words": []}],
            "srt": null,
            "usage": {"type": "duration", "seconds": 1.5}
        });
        let projected = openai_transcription_body(rich.to_string().as_bytes())
            .expect("a TranscriptionResponse projects");
        let value: Value = serde_json::from_slice(&projected).expect("valid JSON");
        assert_eq!(
            value,
            json!({"text": "hello", "usage": {"type": "duration", "seconds": 1.5}}),
            "only the OpenAI json members survive"
        );
        assert!(
            openai_transcription_body(br#"{"text":"hi"}"#)
                .and_then(|body| serde_json::from_slice::<Value>(&body).ok())
                == Some(json!({"text": "hi"})),
            "a body without usage keeps text only"
        );
        assert!(
            openai_transcription_body(br#"{"error":{"message":"bad"}}"#).is_none(),
            "a body without text passes through untouched"
        );
        assert!(openai_transcription_body(b"not json").is_none());
    }

    // --- a hand-rolled HTTP stub (no extra dependencies) for the poll loop ---

    use std::io::{Read, Write};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    type Handler = Box<dyn Fn(&str) -> (u16, String) + Send + Sync>;

    struct Stub {
        base: String,
        requests: Arc<Mutex<Vec<String>>>,
        stop: Arc<AtomicBool>,
    }

    impl Stub {
        fn start(handler: Handler) -> Stub {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind stub");
            listener.set_nonblocking(true).expect("nonblocking");
            let addr = listener.local_addr().expect("addr");
            let requests = Arc::new(Mutex::new(Vec::new()));
            let recorded = requests.clone();
            let stop = Arc::new(AtomicBool::new(false));
            let running = stop.clone();
            std::thread::spawn(move || {
                while !running.load(Ordering::SeqCst) {
                    match listener.accept() {
                        Ok((mut stream, _)) => {
                            let _ = stream.set_nonblocking(false);
                            let mut raw = Vec::new();
                            let mut chunk = [0u8; 4096];
                            let mut header_end = None;
                            loop {
                                match stream.read(&mut chunk) {
                                    Ok(0) => break,
                                    Ok(n) => {
                                        raw.extend_from_slice(&chunk[..n]);
                                        if let Some(pos) =
                                            raw.windows(4).position(|w| w == b"\r\n\r\n")
                                        {
                                            header_end = Some(pos + 4);
                                            break;
                                        }
                                    }
                                    Err(_) => break,
                                }
                            }
                            if let Some(end) = header_end {
                                let head =
                                    String::from_utf8_lossy(&raw[..end]).to_ascii_lowercase();
                                let length = head
                                    .lines()
                                    .find_map(|line| {
                                        line.strip_prefix("content-length:")
                                            .and_then(|v| v.trim().parse::<usize>().ok())
                                    })
                                    .unwrap_or(0);
                                while raw.len() < end + length {
                                    match stream.read(&mut chunk) {
                                        Ok(0) => break,
                                        Ok(n) => raw.extend_from_slice(&chunk[..n]),
                                        Err(_) => break,
                                    }
                                }
                            }
                            let text = String::from_utf8_lossy(&raw).to_string();
                            let first = text.lines().next().unwrap_or("").to_owned();
                            recorded
                                .lock()
                                .unwrap_or_else(|poison| poison.into_inner())
                                .push(first.clone());
                            let (status, body) = handler(&first);
                            let response = format!(
                                "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                                body.len()
                            );
                            let _ = stream.write_all(response.as_bytes());
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(std::time::Duration::from_millis(5));
                        }
                        Err(_) => break,
                    }
                }
            });
            Stub {
                base: format!("http://{addr}"),
                requests,
                stop,
            }
        }

        fn lines(&self) -> Vec<String> {
            self.requests
                .lock()
                .unwrap_or_else(|poison| poison.into_inner())
                .clone()
        }

        fn path_of(&self, index: usize) -> String {
            self.lines()[index]
                .split_whitespace()
                .nth(1)
                .unwrap_or_default()
                .to_owned()
        }
    }

    impl Drop for Stub {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
        }
    }

    fn call<'a>(
        client: &'a reqwest::Client,
        base: &'a str,
        input: &'a Value,
        timeout_ms: u32,
    ) -> JobCall<'a> {
        JobCall {
            client,
            base,
            headers: &[],
            kind: "image",
            input,
            timeout_ms,
            poll_interval: Some(Duration::from_millis(5)),
            service: "image_gen",
            action: "media.generate_image",
        }
    }

    #[tokio::test]
    async fn a_job_round_trip_returns_the_stored_sync_answer() {
        let stored = STANDARD.encode(br#"{"data":[]}"#);
        let render = stored.clone();
        let stub = Stub::start(Box::new(move |line| {
            if line.starts_with("POST ") {
                (
                    202,
                    r#"{"id":"job-1","kind":"image","status":"queued"}"#.to_owned(),
                )
            } else if line.starts_with("GET ") {
                let count = line.len(); // line identity is not needed; answer terminal
                let _ = count;
                (
                    200,
                    format!(
                        r#"{{"id":"job-1","status":"succeeded","result":{{"status":200,"content_type":"application/json","body_base64":"{render}"}}}}"#
                    ),
                )
            } else {
                (200, "{}".to_owned())
            }
        }));
        let client = reqwest::Client::new();
        let input = json!({"prompt": "a wave"});
        match run(call(&client, &stub.base, &input, 5_000)).await {
            JobAttempt::Answer { status, body, .. } => {
                assert_eq!(status, reqwest::StatusCode::OK);
                assert_eq!(body, br#"{"data":[]}"#);
            }
            _ => panic!("a succeeded job answers the stored sync body"),
        }
        assert_eq!(stub.path_of(0), "/v1/jobs");
        assert_eq!(stub.path_of(1), "/v1/jobs/job-1");
    }

    #[tokio::test]
    async fn an_absent_job_route_is_unsupported() {
        let stub = Stub::start(Box::new(|_| (404, "not found".to_owned())));
        let client = reqwest::Client::new();
        let input = json!({"prompt": "x"});
        match run(call(&client, &stub.base, &input, 1_000)).await {
            JobAttempt::Unsupported => {}
            _ => panic!("a 404 on /v1/jobs is the sync-route fallback signal"),
        }
    }

    #[tokio::test]
    async fn a_2xx_submit_without_a_job_id_is_unsupported() {
        // A BYO catch-all endpoint answers 200 with its own JSON at every path; with no job
        // `id` it has no job surface, so the caller must fall back to its sync route.
        let stub = Stub::start(Box::new(|_| (200, r#"{"object":"ok"}"#.to_owned())));
        let client = reqwest::Client::new();
        let input = json!({"prompt": "x"});
        match run(call(&client, &stub.base, &input, 1_000)).await {
            JobAttempt::Unsupported => {}
            _ => panic!("a 2xx submit answer without an id is the sync-route fallback signal"),
        }
    }

    #[tokio::test]
    async fn a_jobs_not_configured_503_is_unsupported() {
        let stub = Stub::start(Box::new(|_| {
            (
                503,
                r#"{"error":{"code":"jobs_not_configured","message":"off"}}"#.to_owned(),
            )
        }));
        let client = reqwest::Client::new();
        let input = json!({"prompt": "x"});
        match run(call(&client, &stub.base, &input, 1_000)).await {
            JobAttempt::Unsupported => {}
            _ => panic!("503 jobs_not_configured is the sync-route fallback signal"),
        }
    }

    #[tokio::test]
    async fn a_deadline_expiry_cancels_the_job_and_times_out() {
        let stub = Stub::start(Box::new(|line| {
            if line.starts_with("POST ") {
                (202, r#"{"id":"job-9","status":"queued"}"#.to_owned())
            } else if line.starts_with("DELETE ") {
                (200, r#"{"id":"job-9","status":"cancelled"}"#.to_owned())
            } else {
                (200, r#"{"id":"job-9","status":"running"}"#.to_owned())
            }
        }));
        let client = reqwest::Client::new();
        let input = json!({"prompt": "x"});
        match run(call(&client, &stub.base, &input, 60)).await {
            JobAttempt::Timeout => {}
            _ => panic!("a running job past the budget is a timeout"),
        }
        let lines = stub.lines();
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with("DELETE /v1/jobs/job-9")),
            "the expired job is cancelled: {lines:?}"
        );
    }
}
