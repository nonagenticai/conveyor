//! The executor side of `runner/v1`: one instruction in, one result out (ADR 0007 §3–4).
//!
//! A media image is not an HTTP service. It is handed one [`Instruction`] — declared inputs, a
//! closed set of outputs, a deadline — and this module is the whole loop around the capability
//! itself:
//!
//! 1. refuse what can be refused without touching the network (a different contract tag, an
//!    instruction the contract itself rejects, a deadline that has already passed, a kind this
//!    image does not implement);
//! 2. fetch every declared input through conveyor's byte route, verifying the declared hash
//!    before the capability ever sees the bytes — and, for a login that declares a one-time-code
//!    challenge, start the LATE transfer: watch for the executor's `otp.pending` marker, report
//!    `awaiting_otp` on the progress route, and poll the sealed answer into the work directory
//!    while the capability holds the challenge open;
//! 3. run the capability through the same [`Dispatch`] table the CLI uses, keeping the result
//!    document it returns;
//! 4. upload every declared output through conveyor's own route, reporting the hash the route
//!    returned rather than one computed here — the route is the writer, so its hash is the record;
//! 5. post one [`RunResult`], built from the outcome of steps 2–4, carrying the capability's own
//!    result document when it produced one. The server persists that document on the job's
//!    `payload.result` with the report, which is where a follow-up such as
//!    `studio.render_finalize` reads it.
//!
//! **The job token is read from `RUNNER_TOKEN` and is never logged**, never placed in an error
//! string and never written to the result. The routes carry it in one `Authorization` header.
//!
//! **A result that cannot be posted is not a silent success.** The failure is logged and the
//! process still exits failed; the dispatcher's poll is what notices a pod that died
//! (`apps/server/src/runner_dispatch.rs`). Re-running the work belongs to the dispatcher, never
//! here; only the report itself (outputs and result) is sent again, for a bounded time.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use bytes::Bytes;
use chrono::{DateTime, Utc};
use conveyor_domain::runner::{
    Artefact, CONTRACT, ErrorClass, ErrorInfo, Input, Instruction, MEMORY_KILLED, Output,
    RunResult, Status,
};
use reqwest::StatusCode;
use reqwest::header::CONTENT_TYPE;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::common::entry::Dispatch;
use crate::common::{CapabilityError, Config, OTP_PENDING_FILE};

/// The environment variable the pod's job token arrives in. Never argv: a process listing is a
/// second, unmanaged place a credential would live.
pub const TOKEN_ENV: &str = "RUNNER_TOKEN";

/// How long a refused or unreachable report is sent again.
///
/// Conveyor answers 403 while the worker's lease on the job is expired and until the next claim
/// hands the job back to this attempt. The lease is 60 s by default (`JOB_LEASE_SECS`), so this
/// covers it plus a minute.
const REPORT_RETRY: Duration = Duration::from_secs(120);
/// The first pause between two sends of a report; it doubles up to [`REPORT_PAUSE_MAX`].
const REPORT_PAUSE: Duration = Duration::from_secs(1);
const REPORT_PAUSE_MAX: Duration = Duration::from_secs(10);

/// Execute one instruction: prechecks, inputs, dispatch, outputs, and exactly one posted result.
///
/// The result is returned even when the network is unavailable, so the caller can exit with a
/// status that matches what it would have reported.
pub async fn execute(instruction: Instruction, config: &Config, dispatch: Dispatch) -> RunResult {
    let started = Utc::now();
    if let Some(result) = precheck(&instruction, dispatch, started) {
        return result;
    }
    let token = std::env::var(TOKEN_ENV)
        .map(|token| token.trim().to_owned())
        .unwrap_or_default();
    if token.is_empty() {
        return failed(
            &instruction,
            started,
            info(
                ErrorClass::Permanent,
                "job_token_missing",
                format!("{TOKEN_ENV} is not set"),
            ),
            Vec::new(),
            json!({}),
        );
    }
    execute_with(&instruction, config, dispatch, &token, started).await
}

/// The refusals that need neither a credential nor a socket, in the order they are cheapest to
/// explain: contract tag, contract validity, deadline, kind.
fn precheck(
    instruction: &Instruction,
    dispatch: Dispatch,
    started: DateTime<Utc>,
) -> Option<RunResult> {
    if instruction.schema != CONTRACT {
        return Some(failed(
            instruction,
            started,
            info(
                ErrorClass::Input,
                "unsupported_contract",
                format!(
                    "this executor speaks {CONTRACT}, not {:?}",
                    instruction.schema
                ),
            ),
            Vec::new(),
            json!({}),
        ));
    }
    if let Err(error) = instruction.validate() {
        return Some(failed(
            instruction,
            started,
            info(ErrorClass::Input, "invalid_instruction", error.to_string()),
            Vec::new(),
            json!({}),
        ));
    }
    match instruction.deadline() {
        None => {
            return Some(failed(
                instruction,
                started,
                info(
                    ErrorClass::Input,
                    "deadline_invalid",
                    format!(
                        "{} is not a representable deadline",
                        instruction.deadline_unix_ms
                    ),
                ),
                Vec::new(),
                json!({}),
            ));
        }
        Some(deadline) if deadline <= Utc::now() => {
            return Some(failed(
                instruction,
                started,
                info(
                    ErrorClass::Input,
                    "deadline_passed",
                    format!(
                        "the deadline {} passed before this image started",
                        instruction.deadline_unix_ms
                    ),
                ),
                Vec::new(),
                json!({}),
            ));
        }
        Some(_) => {}
    }
    if !dispatch.kinds.contains(&instruction.kind.as_str()) {
        return Some(failed(
            instruction,
            started,
            info(
                ErrorClass::Input,
                "unknown_kind",
                format!(
                    "this image does not implement {:?}; it implements {:?}",
                    instruction.kind, dispatch.kinds
                ),
            ),
            Vec::new(),
            json!({}),
        ));
    }
    None
}

/// The loop proper. `started` is the process's own start, not the first request's.
/// The same loop as [`execute`] with the token supplied by the caller, so a test never has to
/// mutate the process environment (which is shared by every test in the binary).
pub async fn execute_with(
    instruction: &Instruction,
    config: &Config,
    dispatch: Dispatch,
    token: &str,
    started: DateTime<Utc>,
) -> RunResult {
    let inputs_dir = config.work_dir.join("inputs");
    if let Err(error) = std::fs::create_dir_all(&inputs_dir) {
        return failed(
            instruction,
            started,
            info(
                ErrorClass::Permanent,
                "work_dir_unavailable",
                format!("cannot create {:?}: {error}", inputs_dir),
            ),
            Vec::new(),
            json!({}),
        );
    }

    let session = match Session::new(instruction, config, token) {
        Ok(session) => session,
        Err(error) => return failed(instruction, started, error, Vec::new(), json!({})),
    };

    let mut input_bytes: i64 = 0;
    for declared in &instruction.inputs {
        let Some(path) = safe_file(&inputs_dir, &declared.name) else {
            return session
                .fail(
                    instruction,
                    started,
                    info(
                        ErrorClass::Input,
                        "input_unsafe_name",
                        format!("input name {:?} is not a plain file name", declared.name),
                    ),
                )
                .await;
        };
        match session.fetch_input(declared, &path).await {
            Ok(bytes) => input_bytes += bytes,
            Err(error) => return session.fail(instruction, started, error).await,
        }
    }

    // The write-only job inputs (`media.record_browser`): declared in params rather than in
    // `inputs`, because conveyor holds each one as a sealed job secret, not a document. The byte
    // route opens and deletes the secret as it serves it; this write is the only copy the pod
    // keeps. The order is fixed (session, then login) so materialisation is deterministic.
    for file in secret_inputs(&instruction.params) {
        let Some(path) = safe_file(&inputs_dir, file) else {
            return session
                .fail(
                    instruction,
                    started,
                    info(
                        ErrorClass::Input,
                        "input_unsafe_name",
                        format!("session input name {file:?} is not a plain file name"),
                    ),
                )
                .await;
        };
        match session.fetch_secret(file, &path).await {
            Ok(bytes) => input_bytes += bytes,
            Err(error) => return session.fail(instruction, started, error).await,
        }
    }

    // The late write-only input: a one-time code is declared as `params.otp` /
    // `params.otp_secret` exactly like the session and login, but the secret does NOT exist at
    // dispatch — it is sealed only after a person answers the challenge. So it is not fetched
    // here. The runner watches for the executor's pod-local marker, reports `awaiting_otp` on the
    // progress route, and only then polls the input route until the answer is sealed or the
    // instruction's deadline passes. The capability is the failure authority: an answer that never
    // comes ends in its typed `otp_timeout`, never in a runner failure of its own.
    let late_otp = match otp_pair(&instruction.params) {
        None => None,
        Some((file, secret)) => {
            let Some(path) = safe_file(&inputs_dir, file) else {
                return session
                    .fail(
                        instruction,
                        started,
                        info(
                            ErrorClass::Input,
                            "input_unsafe_name",
                            format!("otp input name {file:?} is not a plain file name"),
                        ),
                    )
                    .await;
            };
            Some(tokio::spawn(
                LateOtp {
                    client: session.client.clone(),
                    base: session.base.clone(),
                    job_id: session.job_id,
                    token: token.to_owned(),
                    service: config.service.clone(),
                    pending: config.work_dir.join(OTP_PENDING_FILE),
                    path,
                    file: file.to_owned(),
                    secret: secret.to_owned(),
                    deadline_unix_ms: instruction.deadline_unix_ms,
                }
                .serve(),
            ))
        }
    };

    let kills_before = oom_kills();
    let dispatched = (dispatch.call)(
        instruction.kind.clone(),
        instruction.params.clone(),
        config.clone(),
    )
    .await;
    // The capability has returned, so a pause it may have signalled is over: the watcher must not
    // outlive the dispatch that owns it (its late write is atomic, so an abort cannot leave a
    // half-file the capability would read).
    if let Some(watcher) = late_otp {
        watcher.abort();
    }

    let capability_result = match dispatched {
        Ok(value) => value,
        Err(error) => {
            // A capability that fails may still have written its verdict: the gherkin executor
            // writes `report.json` before it returns the failing scenario. Upload what exists
            // before reporting the failure, so a failed run still says *what* failed. The attempt
            // stays failed — the artefact is diagnosis, not evidence.
            let artefacts = session.upload_existing_outputs(instruction, config).await;
            return session
                .fail_with(
                    instruction,
                    started,
                    name_memory_kill(classify(&error), kills_before, oom_kills()),
                    artefacts,
                )
                .await;
        }
    };

    let mut artefacts = Vec::with_capacity(instruction.outputs.len());
    let mut output_bytes: i64 = 0;
    for declared in &instruction.outputs {
        let Some(path) = safe_file(&config.out_dir, &declared.name) else {
            return session
                .fail(
                    instruction,
                    started,
                    info(
                        ErrorClass::Input,
                        "output_unsafe_name",
                        format!("output name {:?} is not a plain file name", declared.name),
                    ),
                )
                .await;
        };
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return session
                    .fail(
                        instruction,
                        started,
                        info(
                            ErrorClass::Permanent,
                            "output_missing",
                            format!(
                                "the capability succeeded but wrote no output {name:?} at {path:?}",
                                name = declared.name
                            ),
                        ),
                    )
                    .await;
            }
            Err(error) => {
                return session
                    .fail(
                        instruction,
                        started,
                        info(
                            ErrorClass::Permanent,
                            "output_unreadable",
                            format!("cannot read {path:?}: {error}"),
                        ),
                    )
                    .await;
            }
        };
        if bytes.len() as i64 > declared.max_bytes {
            return session
                .fail(
                    instruction,
                    started,
                    info(
                        ErrorClass::Permanent,
                        "output_too_large",
                        format!(
                            "output {:?} is {} bytes; the instruction allows {}",
                            declared.name,
                            bytes.len(),
                            declared.max_bytes
                        ),
                    ),
                )
                .await;
        }
        match session.upload_output(declared, bytes).await {
            Ok(artefact) => {
                output_bytes += artefact.bytes;
                artefacts.push(artefact);
            }
            Err(error) => return session.fail(instruction, started, error).await,
        }
    }

    let result = RunResult {
        schema: CONTRACT.to_owned(),
        job_id: instruction.job_id,
        attempt: instruction.attempt,
        status: Status::Succeeded,
        error: None,
        artefacts,
        metrics: json!({
            "input_bytes": input_bytes,
            "output_bytes": output_bytes,
            "duration_ms": elapsed_ms(started),
        }),
        result: Some(capability_result),
        started_at: started,
        finished_at: Utc::now(),
    };
    match session.post_result(&result).await {
        Ok(()) => result,
        // Conveyor does not hold this result, so the process must not exit as if it did.
        Err(error) => failed(instruction, started, error, Vec::new(), json!({})),
    }
}

/// One attempt's HTTP session: the client, the base route, and the credential every call carries.
struct Session<'a> {
    client: reqwest::Client,
    base: String,
    job_id: Uuid,
    token: &'a str,
    service: &'a str,
    deadline_unix_ms: i64,
    /// Since when reports have been refused without one getting through. Shared by every report
    /// of the attempt, so many outputs cannot each spend [`REPORT_RETRY`].
    refused_since: Mutex<Option<Instant>>,
}

impl<'a> Session<'a> {
    fn new(
        instruction: &Instruction,
        config: &'a Config,
        token: &'a str,
    ) -> Result<Self, ErrorInfo> {
        let remaining = instruction
            .deadline_unix_ms
            .saturating_sub(Utc::now().timestamp_millis());
        if remaining <= 0 {
            return Err(info(
                ErrorClass::Input,
                "deadline_passed",
                "the deadline passed before the first request could be sent",
            ));
        }
        // One request can never outlive the instruction's own deadline: the Job's
        // `activeDeadlineSeconds` is the backstop, this is the ordinary bound.
        let client = reqwest::Client::builder()
            .timeout(Duration::from_millis(remaining as u64))
            .build()
            .map_err(|error| {
                info(
                    ErrorClass::Permanent,
                    "http_client_unavailable",
                    format!("cannot build the HTTP client: {error}"),
                )
            })?;
        Ok(Self {
            client,
            base: instruction
                .conveyor_base_url
                .trim_end_matches('/')
                .to_owned(),
            job_id: instruction.job_id,
            token,
            service: &config.service,
            deadline_unix_ms: instruction.deadline_unix_ms,
            refused_since: Mutex::new(None),
        })
    }

    /// `GET /api/jobs/{id}/inputs/{name}`, the bytes only. The caller owns verification: a
    /// document input is checked against its declared hash, a job secret is not hashed (the route
    /// deletes it as it serves, so a mismatch could not be retried anyway).
    async fn fetch_bytes(&self, name: &str) -> Result<Vec<u8>, ErrorInfo> {
        let url = self.url(&["inputs", name])?;
        let response = self
            .client
            .get(url)
            .bearer_auth(self.token)
            .send()
            .await
            .map_err(|error| request_error("input_fetch_failed", &error))?;
        if !response.status().is_success() {
            return Err(match response.status() {
                StatusCode::FORBIDDEN => info(
                    ErrorClass::Permanent,
                    "job_token_refused",
                    "conveyor refused the job token while serving an input",
                ),
                StatusCode::NOT_FOUND | StatusCode::UNPROCESSABLE_ENTITY => info(
                    ErrorClass::Input,
                    "input_unavailable",
                    format!(
                        "conveyor holds no bytes for input {name:?} (HTTP {})",
                        response.status().as_u16()
                    ),
                ),
                status if status.is_server_error() => info(
                    ErrorClass::Transient,
                    "input_fetch_failed",
                    format!("conveyor answered {} for an input", status.as_u16()),
                ),
                status => info(
                    ErrorClass::Permanent,
                    "input_fetch_failed",
                    format!("conveyor answered {} for an input", status.as_u16()),
                ),
            });
        }
        response
            .bytes()
            .await
            .map(|bytes| bytes.to_vec())
            .map_err(|error| request_error("input_fetch_failed", &error))
    }

    /// `GET /api/jobs/{id}/inputs/{name}` into `path`, after verifying the declared hash.
    async fn fetch_input(&self, declared: &Input, path: &Path) -> Result<i64, ErrorInfo> {
        let bytes = self.fetch_bytes(&declared.name).await?;
        let actual = hex(&Sha256::digest(&bytes));
        if actual != declared.sha256 {
            return Err(info(
                ErrorClass::Input,
                "input_hash_mismatch",
                format!(
                    "input {:?} has sha256 {actual}, not the declared {}",
                    declared.name, declared.sha256
                ),
            ));
        }
        std::fs::write(path, &bytes).map_err(|error| {
            info(
                ErrorClass::Permanent,
                "work_dir_unavailable",
                format!("cannot write {path:?}: {error}"),
            )
        })?;
        Ok(bytes.len() as i64)
    }

    /// Materialise the write-only session input. The route opens the job secret and deletes it as
    /// it serves, so this write is the transfer's last step and the work directory is the only
    /// copy the pod holds.
    async fn fetch_secret(&self, name: &str, path: &Path) -> Result<i64, ErrorInfo> {
        let bytes = self.fetch_bytes(name).await?;
        std::fs::write(path, &bytes).map_err(|error| {
            info(
                ErrorClass::Permanent,
                "work_dir_unavailable",
                format!("cannot write {path:?}: {error}"),
            )
        })?;
        Ok(bytes.len() as i64)
    }

    /// Send one report request, again while conveyor answers 403, 408 or 5xx or cannot be reached.
    ///
    /// Bounded by [`REPORT_RETRY`] and by the instruction's deadline; the last answer is returned
    /// as it is. Both report routes accept a repeat: an output with the same bytes is a no-op and
    /// a second result is a 409. The flag says whether an earlier send may have arrived.
    async fn send_report(
        &self,
        what: &str,
        request: impl Fn() -> reqwest::RequestBuilder,
    ) -> (reqwest::Result<reqwest::Response>, bool) {
        let mut pause = REPORT_PAUSE;
        let mut repeated = false;
        loop {
            let mut next = request().bearer_auth(self.token);
            if repeated {
                next = next.timeout(self.remaining());
            }
            let outcome = next.send().await;
            let problem = match &outcome {
                Ok(response)
                    if response.status() == StatusCode::FORBIDDEN
                        || is_transient(response.status()) =>
                {
                    format!("HTTP {}", response.status().as_u16())
                }
                Err(error) if !error.is_timeout() && !error.is_builder() => {
                    "no connection".to_owned()
                }
                _ => {
                    *self.refused_since.lock().expect("report clock") = None;
                    return (outcome, repeated);
                }
            };
            let since = *self
                .refused_since
                .lock()
                .expect("report clock")
                .get_or_insert_with(Instant::now);
            if since.elapsed() + pause > REPORT_RETRY || self.remaining() <= pause {
                return (outcome, repeated);
            }
            eprintln!("{}: {what}: {problem}; sending it again", self.service);
            tokio::time::sleep(pause).await;
            pause = (pause * 2).min(REPORT_PAUSE_MAX);
            repeated = true;
        }
    }

    /// The time left before the instruction's deadline.
    fn remaining(&self) -> Duration {
        let left = self
            .deadline_unix_ms
            .saturating_sub(Utc::now().timestamp_millis());
        Duration::from_millis(u64::try_from(left).unwrap_or(0))
    }

    /// `POST /api/jobs/{id}/outputs/{name}`; the artefact carries the hash the route returned.
    async fn upload_output(
        &self,
        declared: &Output,
        bytes: Vec<u8>,
    ) -> Result<Artefact, ErrorInfo> {
        let url = self.url(&["outputs", &declared.name])?;
        let bytes = Bytes::from(bytes);
        let (outcome, _) = self
            .send_report("an output", || {
                self.client
                    .post(url.clone())
                    // The route stores bytes and takes the artefact's type from the instruction,
                    // so the header is informational — but it is the declared type, not a generic
                    // one: a proxy log that says `video/mp4` is worth more than one that says
                    // octets.
                    .header(CONTENT_TYPE, declared.content_type.clone())
                    .body(bytes.clone())
            })
            .await;
        let response = outcome.map_err(|error| request_error("output_upload_failed", &error))?;
        if !response.status().is_success() {
            return Err(match response.status() {
                StatusCode::FORBIDDEN => info(
                    ErrorClass::Permanent,
                    "job_token_refused",
                    "conveyor refused the job token for an output",
                ),
                StatusCode::PAYLOAD_TOO_LARGE => info(
                    ErrorClass::Permanent,
                    "output_too_large",
                    format!(
                        "conveyor refused output {:?} as larger than the instruction allows",
                        declared.name
                    ),
                ),
                StatusCode::CONFLICT => info(
                    ErrorClass::Permanent,
                    "output_conflict",
                    format!(
                        "conveyor already holds different bytes for output {:?}",
                        declared.name
                    ),
                ),
                StatusCode::UNPROCESSABLE_ENTITY => info(
                    ErrorClass::Permanent,
                    "output_refused",
                    format!(
                        "conveyor refused output {:?}: the instruction does not declare it",
                        declared.name
                    ),
                ),
                status if is_transient(status) => info(
                    ErrorClass::Transient,
                    "output_upload_failed",
                    format!("conveyor answered {} for an output", status.as_u16()),
                ),
                status => info(
                    ErrorClass::Permanent,
                    "output_refused",
                    format!("conveyor answered {} for an output", status.as_u16()),
                ),
            });
        }
        #[derive(serde::Deserialize)]
        struct Stored {
            sha256: String,
            bytes: i64,
        }
        let stored: Stored = response.json().await.map_err(|error| {
            info(
                ErrorClass::Transient,
                "output_upload_failed",
                format!("the output route answered with an unreadable body: {error}"),
            )
        })?;
        Ok(Artefact {
            name: declared.name.clone(),
            sha256: stored.sha256,
            bytes: stored.bytes,
            content_type: declared.content_type.clone(),
        })
    }

    /// `POST /api/jobs/{id}/result`, sent again as [`Self::send_report`] allows. A result that
    /// still does not arrive is logged and returned as the error it is.
    async fn post_result(&self, result: &RunResult) -> Result<(), ErrorInfo> {
        let posted = self.try_post_result(result).await;
        if let Err(error) = &posted {
            eprintln!("{}: {}: {}", self.service, error.code, error.message);
        }
        posted
    }

    async fn try_post_result(&self, result: &RunResult) -> Result<(), ErrorInfo> {
        let url = self.url(&["result"])?;
        let (outcome, repeated) = self
            .send_report("the result", || self.client.post(url.clone()).json(result))
            .await;
        let status = outcome
            .map_err(|error| request_error("result_post_failed", &error))?
            .status();
        match status {
            status if status.is_success() => Ok(()),
            // An earlier send arrived and only its answer was lost.
            StatusCode::CONFLICT if repeated => Ok(()),
            StatusCode::FORBIDDEN => Err(info(
                ErrorClass::Permanent,
                "job_token_refused",
                "conveyor refused the job token for the result",
            )),
            status => Err(info(
                if is_transient(status) {
                    ErrorClass::Transient
                } else {
                    ErrorClass::Permanent
                },
                "result_post_failed",
                format!("conveyor answered {} for the result", status.as_u16()),
            )),
        }
    }

    /// Build the failed result and post it, so every early return reports the same way.
    async fn fail(
        &self,
        instruction: &Instruction,
        started: DateTime<Utc>,
        error: ErrorInfo,
    ) -> RunResult {
        self.fail_with(instruction, started, error, Vec::new())
            .await
    }

    /// A failure that carries the artefacts written before it.
    async fn fail_with(
        &self,
        instruction: &Instruction,
        started: DateTime<Utc>,
        error: ErrorInfo,
        artefacts: Vec<Artefact>,
    ) -> RunResult {
        let result = failed(
            instruction,
            started,
            error,
            artefacts,
            json!({"duration_ms": elapsed_ms(started)}),
        );
        // The attempt has already failed with its own cause; a lost report is logged, not swapped
        // in for it.
        let _ = self.post_result(&result).await;
        result
    }

    /// Best-effort upload of every declared output that exists on disk.
    ///
    /// Used on the failure path only: a capability may have written its report before failing. A
    /// missing, oversized or unuploadable file is skipped rather than replacing the capability
    /// error that is the headline; the success path keeps its strict loop, where a missing
    /// declared output is itself the failure.
    async fn upload_existing_outputs(
        &self,
        instruction: &Instruction,
        config: &Config,
    ) -> Vec<Artefact> {
        let mut artefacts = Vec::new();
        for declared in &instruction.outputs {
            let Some(path) = safe_file(&config.out_dir, &declared.name) else {
                continue;
            };
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            if bytes.len() as i64 > declared.max_bytes {
                continue;
            }
            if let Ok(artefact) = self.upload_output(declared, bytes).await {
                artefacts.push(artefact);
            }
        }
        artefacts
    }

    fn url(&self, tail: &[&str]) -> Result<reqwest::Url, ErrorInfo> {
        let mut url = reqwest::Url::parse(&self.base).map_err(|error| {
            info(
                ErrorClass::Input,
                "conveyor_url_invalid",
                format!("{:?} is not a URL: {error}", self.base),
            )
        })?;
        {
            let mut segments = url.path_segments_mut().map_err(|_| {
                info(
                    ErrorClass::Input,
                    "conveyor_url_invalid",
                    format!("{:?} cannot carry a path", self.base),
                )
            })?;
            segments.pop_if_empty();
            segments.extend(["api", "jobs", &self.job_id.to_string()]);
            segments.extend(tail);
        }
        Ok(url)
    }
}

/// The capability error vocabulary, projected onto the contract's classes with a stable code.
pub fn classify(error: &CapabilityError) -> ErrorInfo {
    match error {
        CapabilityError::Refused { code, message } => ErrorInfo {
            class: ErrorClass::Input,
            code: code.clone(),
            message: message.clone(),
        },
        CapabilityError::Invalid(message) => {
            info(ErrorClass::Input, "invalid_params", message.clone())
        }
        CapabilityError::UnknownKind(kind) => info(
            ErrorClass::Input,
            "unknown_kind",
            format!("this image does not implement {kind:?}"),
        ),
        CapabilityError::ToolMissing { tool, source } => info(
            ErrorClass::Permanent,
            "tool_missing",
            format!("{tool} is not available: {source}"),
        ),
        CapabilityError::Failed(message) => {
            info(ErrorClass::Transient, "capability_failed", message.clone())
        }
        CapabilityError::Permanent(message) => {
            info(ErrorClass::Permanent, "capability_failed", message.clone())
        }
    }
}

/// How many processes the kernel has killed for memory in this container (cgroup v2), or `None`
/// where the counter does not exist.
fn oom_kills() -> Option<u64> {
    parse_oom_kills(&std::fs::read_to_string("/sys/fs/cgroup/memory.events").ok()?)
}

fn parse_oom_kills(events: &str) -> Option<u64> {
    events
        .lines()
        .find_map(|line| line.strip_prefix("oom_kill "))
        .and_then(|count| count.trim().parse().ok())
}

/// Name a failure during which the kernel killed a process of this container for memory. A killed
/// browser otherwise reads as a failed scenario or a closed connection — a verdict on the page.
fn name_memory_kill(error: ErrorInfo, before: Option<u64>, after: Option<u64>) -> ErrorInfo {
    match (before, after) {
        (Some(before), Some(after)) if after > before => info(
            ErrorClass::Transient,
            MEMORY_KILLED,
            format!(
                "the kernel killed {} process(es) in this pod for memory; the run then failed \
                 with {}: {}",
                after - before,
                error.code,
                error.message
            ),
        ),
        _ => error,
    }
}

fn failed(
    instruction: &Instruction,
    started: DateTime<Utc>,
    error: ErrorInfo,
    artefacts: Vec<Artefact>,
    metrics: Value,
) -> RunResult {
    RunResult {
        schema: CONTRACT.to_owned(),
        job_id: instruction.job_id,
        attempt: instruction.attempt,
        status: Status::Failed,
        error: Some(error),
        artefacts,
        metrics,
        result: None,
        started_at: started,
        finished_at: Utc::now(),
    }
}

fn info(class: ErrorClass, code: &str, message: impl Into<String>) -> ErrorInfo {
    ErrorInfo {
        class,
        code: code.to_owned(),
        message: message.into(),
    }
}

/// Whether a report with this answer may succeed when it is sent again: conveyor failed, or the
/// request arrived too slowly.
fn is_transient(status: StatusCode) -> bool {
    status == StatusCode::REQUEST_TIMEOUT || status.is_server_error()
}

/// A request that never reached an answer. A timeout here can only be the deadline: the client's
/// own timeout is the instruction's remaining wall clock.
fn request_error(code: &str, error: &reqwest::Error) -> ErrorInfo {
    if error.is_timeout() {
        return info(
            ErrorClass::Input,
            "deadline_passed",
            "conveyor did not answer before the instruction's deadline",
        );
    }
    info(
        ErrorClass::Transient,
        code,
        format!("conveyor is unreachable: {error}"),
    )
}

/// A single path segment, never an escape: `..`, an absolute path and a nested path all fail.
fn safe_file(root: &Path, name: &str) -> Option<PathBuf> {
    Path::new(name)
        .file_name()
        .filter(|file| *file == OsStr::new(name))
        .map(|file| root.join(file))
}

/// The late one-time-code transfer, owned so it can run on its own task beside the capability.
///
/// The executor (a capability with only a work directory, no token) creates `otp.pending` in the
/// work directory when the site's challenge appears. The runner — this struct — waits for that
/// marker, posts `{"capability":"awaiting_otp"}` on `PUT /api/jobs/{id}/progress` so the composer
/// can open the approval gate, then polls `GET /api/jobs/{id}/inputs/{file}` at a one-second
/// cadence until the answer is sealed. The route is the same serve-and-delete arm the session and
/// login use, so the bytes land in the work directory exactly once and the row is gone.
struct LateOtp {
    client: reqwest::Client,
    base: String,
    job_id: Uuid,
    token: String,
    service: String,
    /// The marker the executor writes when the challenge appears.
    pending: PathBuf,
    /// Where the served answer is written — `inputs/<file>`, the path the executor polls.
    path: PathBuf,
    /// The declared input name, one safe path segment.
    file: String,
    /// The secret name the composer seals the answer under.
    secret: String,
    /// The instruction's own deadline: the wait cannot outlive it.
    deadline_unix_ms: i64,
}

impl LateOtp {
    /// Wait for the challenge, report it, then serve the answer — or stop at the deadline.
    async fn serve(self) {
        if !self.wait_for_challenge().await {
            return;
        }
        self.post_awaiting().await;
        match self.fetch_when_ready().await {
            Ok(bytes) => eprintln!(
                "{}: the one-time code was served ({} bytes) for job {}",
                self.service, bytes, self.job_id
            ),
            Err(error) => eprintln!("{}: {}", self.service, error.message),
        }
    }

    /// Poll the work directory for the executor's marker. `false` means the deadline passed first.
    async fn wait_for_challenge(&self) -> bool {
        loop {
            if self.pending.exists() {
                return true;
            }
            if past_deadline(self.deadline_unix_ms) {
                return false;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// `PUT /api/jobs/{id}/progress` with `{"capability":"awaiting_otp"}`.
    ///
    /// This post is the composer's signal to open the approval gate, so a lost one would fail a
    /// job a person would have answered; a short retry ladder is the cheap defence. A final
    /// failure is logged and the executor's `otp_timeout` is the verdict — never a runner failure
    /// the capability did not report.
    async fn post_awaiting(&self) {
        let progress = json!({"capability": "awaiting_otp"});
        for attempt in 1..=3 {
            match self
                .client
                .put(format!("{}/api/jobs/{}/progress", self.base, self.job_id))
                .bearer_auth(&self.token)
                .json(&progress)
                .send()
                .await
            {
                Ok(response) if response.status().is_success() => return,
                Ok(response) => eprintln!(
                    "{}: the awaiting_otp progress was refused with HTTP {} (attempt {attempt})",
                    self.service,
                    response.status().as_u16()
                ),
                Err(error) => eprintln!(
                    "{}: the awaiting_otp progress could not be posted: {error} (attempt {attempt})",
                    self.service
                ),
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
    }

    /// Poll the input route until the answer is sealed or the deadline passes, then write it.
    ///
    /// A `404` is the ordinary "not sealed yet": the person has not answered. The file is written
    /// to a sibling part file and renamed into place, so the executor's poll can never read a
    /// half-written document.
    async fn fetch_when_ready(&self) -> Result<usize, ErrorInfo> {
        loop {
            if past_deadline(self.deadline_unix_ms) {
                return Err(info(
                    ErrorClass::Input,
                    "deadline_passed",
                    format!(
                        "the one-time code (secret {:?}) was not sealed before the instruction's \
                         deadline",
                        self.secret
                    ),
                ));
            }
            let url = format!(
                "{}/api/jobs/{}/inputs/{}",
                self.base, self.job_id, self.file
            );
            match self.client.get(url).bearer_auth(&self.token).send().await {
                Ok(response) if response.status().is_success() => {
                    let bytes = response.bytes().await.map_err(|error| {
                        info(
                            ErrorClass::Transient,
                            "input_fetch_failed",
                            format!("the one-time code body could not be read: {error}"),
                        )
                    })?;
                    let part = self.path.with_file_name(format!(".{}.part", self.file));
                    std::fs::write(&part, &bytes).map_err(|error| {
                        info(
                            ErrorClass::Permanent,
                            "work_dir_unavailable",
                            format!("cannot write {part:?}: {error}"),
                        )
                    })?;
                    std::fs::rename(&part, &self.path).map_err(|error| {
                        info(
                            ErrorClass::Permanent,
                            "work_dir_unavailable",
                            format!("cannot move {part:?} into place: {error}"),
                        )
                    })?;
                    return Ok(bytes.len());
                }
                // The ordinary first answer: the answer has not been sealed yet.
                Ok(response) if response.status() == StatusCode::NOT_FOUND => {}
                Ok(response) if response.status() == StatusCode::FORBIDDEN => {
                    return Err(info(
                        ErrorClass::Permanent,
                        "job_token_refused",
                        "conveyor refused the job token while serving the one-time code",
                    ));
                }
                Ok(response) => {
                    return Err(info(
                        ErrorClass::Permanent,
                        "input_fetch_failed",
                        format!(
                            "conveyor answered {} for the one-time code",
                            response.status().as_u16()
                        ),
                    ));
                }
                // Unreachable conveyor is worth retrying until the deadline: the answer may still
                // be sealed once the connection recovers.
                Err(error) => {
                    eprintln!("{}: the one-time code fetch failed: {error}", self.service)
                }
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }
}

fn past_deadline(deadline_unix_ms: i64) -> bool {
    Utc::now().timestamp_millis() >= deadline_unix_ms
}

/// The one-time-code declaration: `params.otp` (the `inputs/<file>` the executor waits for) and
/// `params.otp_secret` (the sealed row's name). Both, or the request declares no late transfer —
/// the same pair-is-the-declaration rule as [`secret_inputs`].
fn otp_pair(params: &Value) -> Option<(&str, &str)> {
    let file = params
        .get("otp")
        .and_then(Value::as_str)
        .and_then(|value| value.strip_prefix("inputs/"))?;
    let secret = params.get("otp_secret").and_then(Value::as_str)?;
    (!file.is_empty() && !secret.is_empty()).then_some((file, secret))
}

/// The work-directory files a request declares as its write-only job inputs.
///
/// The pair is the declaration: `media.record_browser` writes `session` (the `inputs/<name>` path
/// the executor's capability reads) and `session_secret` (the sealed secret behind it) together,
/// or `login` / `login_secret`, only when it sealed a payload. A params object carrying neither
/// pair is an ordinary request. The order is fixed so the materialisation is deterministic.
fn secret_inputs(params: &Value) -> Vec<&str> {
    const SECRET_PAIRS: [(&str, &str); 2] =
        [("session", "session_secret"), ("login", "login_secret")];
    let mut files = Vec::new();
    for (file_key, secret_key) in SECRET_PAIRS {
        let Some(file) = params
            .get(file_key)
            .and_then(Value::as_str)
            .and_then(|value| value.strip_prefix("inputs/"))
        else {
            continue;
        };
        let Some(secret) = params.get(secret_key).and_then(Value::as_str) else {
            continue;
        };
        if !file.is_empty() && !secret.is_empty() {
            files.push(file);
        }
    }
    files
}

fn elapsed_ms(started: DateTime<Utc>) -> i64 {
    (Utc::now() - started).num_milliseconds().max(0)
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    use axum::Router;
    use axum::body::{Body, Bytes};
    use axum::extract::{Path as AxumPath, State};
    use axum::http::{HeaderMap, StatusCode as HttpStatus, header};
    use axum::response::{IntoResponse, Response};
    use axum::routing::{get, post, put};
    use conveyor_domain::runner::Limits;
    use futures_util::future::BoxFuture;
    use serde_json::Value as JsonValue;

    use super::*;
    use crate::common::entry::Dispatch;

    const KIND: &str = "media.render_html";

    #[derive(Default)]
    struct Stub {
        token: String,
        input: Vec<u8>,
        /// The body served for the write-only session input.
        session: Vec<u8>,
        /// The body served for the write-only login input.
        login: Vec<u8>,
        /// The body served for the late one-time-code input, once its misses are exhausted. A
        /// `Mutex` because serving it is a take: the real route deletes the row as it serves.
        otp: Mutex<Vec<u8>>,
        /// How many OTP fetches answer the ordinary 404 before the answer is "sealed".
        otp_misses: AtomicUsize,
        /// Every OTP fetch, so a test can prove the cadence and that the pair is not pre-fetched.
        otp_hits: AtomicUsize,
        /// Every progress document the pod posted.
        progress: Mutex<Vec<JsonValue>>,
        hits: AtomicUsize,
        outputs: Mutex<Vec<(String, Vec<u8>)>>,
        results: Mutex<Vec<JsonValue>>,
        /// The answers the next output and result posts get instead of being stored.
        refusals: Mutex<Vec<HttpStatus>>,
    }

    impl Stub {
        fn new(input: &[u8]) -> Self {
            Self {
                token: "test-token".to_owned(),
                input: input.to_vec(),
                ..Self::default()
            }
        }

        fn hits(&self) -> usize {
            self.hits.fetch_add(0, Ordering::SeqCst)
        }
    }

    fn authorized(headers: &HeaderMap, token: &str) -> bool {
        let expected = format!("Bearer {token}");
        headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            == Some(expected.as_str())
    }

    async fn stub_input(
        State(stub): State<Arc<Stub>>,
        headers: HeaderMap,
        AxumPath((_id, name)): AxumPath<(String, String)>,
    ) -> Response {
        stub.hits.fetch_add(1, Ordering::SeqCst);
        if !authorized(&headers, &stub.token) {
            return HttpStatus::FORBIDDEN.into_response();
        }
        if name.ends_with("otp.json") {
            // The late transfer: the route answers the ordinary 404 until the composer seals a
            // person's answer, and serves it once — the same serve-and-delete rule as the real
            // route.
            stub.otp_hits.fetch_add(1, Ordering::SeqCst);
            if stub.otp_misses.load(Ordering::SeqCst) > 0 {
                stub.otp_misses.fetch_sub(1, Ordering::SeqCst);
                return HttpStatus::NOT_FOUND.into_response();
            }
            let body = std::mem::take(&mut *stub.otp.lock().expect("otp"));
            return (
                HttpStatus::OK,
                [(header::CONTENT_TYPE, "application/json")],
                Body::from(body),
            )
                .into_response();
        }
        let body = if name.ends_with("session.storage-state.json") {
            stub.session.clone()
        } else if name.ends_with("login.json") {
            stub.login.clone()
        } else {
            stub.input.clone()
        };
        (
            HttpStatus::OK,
            [(header::CONTENT_TYPE, "text/plain")],
            Body::from(body),
        )
            .into_response()
    }

    async fn stub_progress(
        State(stub): State<Arc<Stub>>,
        headers: HeaderMap,
        axum::Json(value): axum::Json<JsonValue>,
    ) -> HttpStatus {
        stub.hits.fetch_add(1, Ordering::SeqCst);
        if !authorized(&headers, &stub.token) {
            return HttpStatus::FORBIDDEN;
        }
        stub.progress.lock().expect("progress").push(value);
        HttpStatus::ACCEPTED
    }

    async fn stub_output(
        State(stub): State<Arc<Stub>>,
        headers: HeaderMap,
        AxumPath((_id, name)): AxumPath<(String, String)>,
        body: Bytes,
    ) -> Response {
        stub.hits.fetch_add(1, Ordering::SeqCst);
        if !authorized(&headers, &stub.token) {
            return HttpStatus::FORBIDDEN.into_response();
        }
        if let Some(status) = stub.refusal() {
            return status.into_response();
        }
        let sha256 = hex(&Sha256::digest(&body));
        let bytes = body.len() as i64;
        stub.outputs_lock().push((name.clone(), body.to_vec()));
        (
            HttpStatus::CREATED,
            axum::Json(json!({ "name": name, "sha256": sha256, "bytes": bytes })),
        )
            .into_response()
    }

    async fn stub_result(
        State(stub): State<Arc<Stub>>,
        headers: HeaderMap,
        axum::Json(value): axum::Json<JsonValue>,
    ) -> HttpStatus {
        stub.hits.fetch_add(1, Ordering::SeqCst);
        if !authorized(&headers, &stub.token) {
            return HttpStatus::FORBIDDEN;
        }
        if let Some(status) = stub.refusal() {
            return status;
        }
        stub.results_lock().push(value);
        HttpStatus::ACCEPTED
    }

    impl Stub {
        fn outputs_lock(&self) -> std::sync::MutexGuard<'_, Vec<(String, Vec<u8>)>> {
            self.outputs.lock().expect("outputs")
        }

        fn refusal(&self) -> Option<HttpStatus> {
            self.refusals.lock().expect("refusals").pop()
        }

        fn results_lock(&self) -> std::sync::MutexGuard<'_, Vec<JsonValue>> {
            self.results.lock().expect("results")
        }
    }

    async fn start_stub(stub: Arc<Stub>) -> (String, tokio::task::JoinHandle<()>) {
        let app = Router::new()
            .route("/api/jobs/{id}/inputs/{name}", get(stub_input))
            .route("/api/jobs/{id}/outputs/{name}", post(stub_output))
            .route("/api/jobs/{id}/progress", put(stub_progress))
            .route("/api/jobs/{id}/result", post(stub_result))
            .with_state(stub);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind an ephemeral port");
        let address = listener.local_addr().expect("local address");
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        (format!("http://{address}"), server)
    }

    fn instruction(base: &str, deadline_unix_ms: i64, input_sha256: String) -> Instruction {
        Instruction {
            schema: CONTRACT.to_owned(),
            job_id: Uuid::now_v7(),
            tenant: Uuid::now_v7(),
            kind: KIND.to_owned(),
            attempt: 1,
            correlation_id: Uuid::now_v7(),
            deadline_unix_ms,
            params: json!({"html": "<p>hi</p>"}),
            inputs: vec![Input {
                name: "source".to_owned(),
                document_id: Uuid::now_v7(),
                sha256: input_sha256,
                content_type: "text/plain".to_owned(),
                bytes: 5,
            }],
            outputs: vec![Output {
                name: "page.png".to_owned(),
                content_type: "image/png".to_owned(),
                max_bytes: 1024 * 1024,
            }],
            limits: Limits {
                cpu_millis: 500,
                memory_bytes: 512 * 1024 * 1024,
                wall_secs: 60,
                max_output_bytes: 1024 * 1024,
            },
            conveyor_base_url: base.to_owned(),
            trace_id: "trace-1".to_owned(),
        }
    }

    fn config() -> Config {
        let root = std::env::temp_dir().join(format!("conveyor-media-runner-{}", Uuid::now_v7()));
        std::fs::create_dir_all(&root).expect("temp root");
        Config {
            service: "conveyor-media-test".to_owned(),
            work_dir: root.join("work"),
            out_dir: root.join("out"),
        }
    }

    fn renders(
        kind: String,
        _params: JsonValue,
        config: Config,
    ) -> BoxFuture<'static, Result<JsonValue, CapabilityError>> {
        Box::pin(async move {
            assert_eq!(kind, KIND);
            std::fs::create_dir_all(&config.out_dir).expect("out dir");
            std::fs::write(config.out_dir.join("page.png"), b"rendered").expect("write output");
            Ok(json!({"ok": true}))
        })
    }

    /// A capability that writes its declared verdict and then fails: the gherkin executor's shape
    /// (it writes `report.json` before it returns the failing scenario).
    fn fails_after_writing_the_report(
        _kind: String,
        _params: JsonValue,
        config: Config,
    ) -> BoxFuture<'static, Result<JsonValue, CapabilityError>> {
        Box::pin(async move {
            std::fs::create_dir_all(&config.out_dir).expect("out dir");
            std::fs::write(config.out_dir.join("page.png"), b"{\"failed\":true}")
                .expect("write the report");
            Err(CapabilityError::refused(
                "scenario_failed",
                "the scenario failed; the report names the step",
            ))
        })
    }

    /// A dispatch that must never be reached: any precheck failure or fetch failure that ran the
    /// capability would panic the test rather than return a tidy result.
    fn must_not_run(
        _kind: String,
        _params: JsonValue,
        _config: Config,
    ) -> BoxFuture<'static, Result<JsonValue, CapabilityError>> {
        Box::pin(async move { panic!("the capability must not run") })
    }

    const KINDS: &[&str] = &[KIND];

    fn table(
        call: fn(
            String,
            JsonValue,
            Config,
        ) -> BoxFuture<'static, Result<JsonValue, CapabilityError>>,
    ) -> Dispatch {
        Dispatch { kinds: KINDS, call }
    }

    fn future_deadline() -> i64 {
        Utc::now().timestamp_millis() + 60_000
    }

    #[tokio::test]
    async fn a_declared_input_is_fetched_and_a_rendered_output_is_reported() {
        let stub = Arc::new(Stub::new(b"hello"));
        let (base, server) = start_stub(stub.clone()).await;
        let config = config();
        let instruction = instruction(&base, future_deadline(), hex(&Sha256::digest(b"hello")));

        let result = execute_with(
            &instruction,
            &config,
            table(renders),
            "test-token",
            Utc::now(),
        )
        .await;

        assert_eq!(result.status, Status::Succeeded, "{:?}", result.error);
        assert_eq!(result.artefacts.len(), 1);
        assert_eq!(result.artefacts[0].name, "page.png");
        assert_eq!(
            result.artefacts[0].sha256,
            hex(&Sha256::digest(b"rendered"))
        );
        assert_eq!(result.artefacts[0].bytes, 8);
        assert_eq!(result.artefacts[0].content_type, "image/png");

        assert_eq!(
            std::fs::read(config.work_dir.join("inputs/source")).expect("downloaded input"),
            b"hello"
        );
        {
            let outputs = stub.outputs_lock();
            assert_eq!(outputs.len(), 1);
            assert_eq!(outputs[0].0, "page.png");
            assert_eq!(outputs[0].1, b"rendered");
        }
        {
            let results = stub.results_lock();
            assert_eq!(results.len(), 1);
            assert_eq!(results[0]["schema"], json!(CONTRACT));
            assert_eq!(results[0]["status"], json!("succeeded"));
            assert_eq!(results[0]["job_id"], json!(instruction.job_id));
            assert_eq!(
                results[0]["artefacts"][0]["sha256"],
                json!(hex(&Sha256::digest(b"rendered")))
            );
            assert_eq!(
                results[0]["result"],
                json!({"ok": true}),
                "the capability's own result document rides in the report"
            );
        }
        server.abort();
    }

    /// The write-only session is a job secret, not a document input: `params.session` names the
    /// work-directory file and `params.session_secret` declares the sealed row behind it. The
    /// executor fetches it through the byte route and writes the file the capability reads; the
    /// route deletes the row as it serves, so this file is the pod's only copy.
    #[tokio::test]
    async fn a_declared_session_secret_is_materialised_into_the_work_dir() {
        let secret_body =
            br#"{"cookies":[{"name":"session","value":"SECRET-1802"}],"origins":[]}"#.to_vec();
        let mut stub = Stub::new(b"hello");
        stub.session = secret_body.clone();
        let stub = Arc::new(stub);
        let (base, server) = start_stub(stub.clone()).await;
        let config = config();
        let mut instruction = instruction(&base, future_deadline(), hex(&Sha256::digest(b"hello")));
        instruction.params = json!({
            "html": "<p>hi</p>",
            "session": "inputs/session.storage-state.json",
            "session_secret": "media.session.test",
        });

        let result = execute_with(
            &instruction,
            &config,
            table(renders),
            "test-token",
            Utc::now(),
        )
        .await;

        assert_eq!(result.status, Status::Succeeded, "{:?}", result.error);
        assert_eq!(
            std::fs::read(config.work_dir.join("inputs/session.storage-state.json"))
                .expect("the session file is materialised"),
            secret_body,
            "the executor writes the secret's bytes into the work directory"
        );
        server.abort();
    }

    /// The login is the same transfer as the session: `params.login` names the work-directory
    /// file and `params.login_secret` declares the sealed row behind it, and both pairs are
    /// materialised when one request declares both.
    #[tokio::test]
    async fn a_declared_login_secret_is_materialised_into_the_work_dir() {
        let login_body =
            br#"{"url":"https://app.example.test/login","username":"u","password":"p"}"#.to_vec();
        let mut stub = Stub::new(b"hello");
        stub.session = br#"{"cookies":[],"origins":[]}"#.to_vec();
        stub.login = login_body.clone();
        let stub = Arc::new(stub);
        let (base, server) = start_stub(stub.clone()).await;
        let config = config();
        let mut instruction = instruction(&base, future_deadline(), hex(&Sha256::digest(b"hello")));
        instruction.params = json!({
            "html": "<p>hi</p>",
            "session": "inputs/session.storage-state.json",
            "session_secret": "media.session.test",
            "login": "inputs/login.json",
            "login_secret": "media.login.test",
        });

        let result = execute_with(
            &instruction,
            &config,
            table(renders),
            "test-token",
            Utc::now(),
        )
        .await;

        assert_eq!(result.status, Status::Succeeded, "{:?}", result.error);
        assert_eq!(
            std::fs::read(config.work_dir.join("inputs/login.json"))
                .expect("the login file is materialised"),
            login_body,
            "the executor writes the login secret's bytes into the work directory"
        );
        server.abort();
    }

    /// The executor's side of the OTP pause: announce the challenge on the pod-local marker, then
    /// wait for the runner to serve `inputs/otp.json` and read it exactly as the real capability
    /// does.
    fn challenge_then_wait(
        _kind: String,
        _params: JsonValue,
        config: Config,
    ) -> BoxFuture<'static, Result<JsonValue, CapabilityError>> {
        Box::pin(async move {
            std::fs::create_dir_all(&config.out_dir).expect("out dir");
            std::fs::write(config.out_dir.join("page.png"), b"recorded").expect("write output");
            std::fs::write(config.work_dir.join(OTP_PENDING_FILE), b"awaiting\n")
                .expect("write the pause marker");
            let path = config.work_dir.join("inputs/otp.json");
            for _ in 0..200 {
                if path.exists() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            assert!(path.exists(), "the runner served the late one-time code");
            let body = std::fs::read(&path).expect("read the served code");
            assert_eq!(
                body,
                br#"{"code":"123456"}"#.to_vec(),
                "the sealed answer is written verbatim"
            );
            Ok(json!({"otp_served": true}))
        })
    }

    /// An executor that announces the challenge and waits for the answer far longer than the
    /// instruction's deadline: the runner must stop fetching at the deadline, not at the wait.
    fn challenge_then_give_up(
        _kind: String,
        _params: JsonValue,
        config: Config,
    ) -> BoxFuture<'static, Result<JsonValue, CapabilityError>> {
        Box::pin(async move {
            std::fs::create_dir_all(&config.out_dir).expect("out dir");
            std::fs::write(config.out_dir.join("page.png"), b"recorded").expect("write output");
            std::fs::write(config.work_dir.join(OTP_PENDING_FILE), b"awaiting\n")
                .expect("write the pause marker");
            tokio::time::sleep(Duration::from_millis(2000)).await;
            Ok(json!({"otp_served": false}))
        })
    }

    /// The late pair is declared like the session and login but NOT fetched at dispatch: the
    /// secret does not exist until a person answers. The runner reports `awaiting_otp` once the
    /// executor's marker appears and then polls the input route — the ordinary 404 until the
    /// answer is sealed — until it serves the code once.
    #[tokio::test]
    async fn a_declared_otp_is_fetched_only_after_the_challenge_is_announced() {
        let mut stub = Stub::new(b"hello");
        stub.otp = Mutex::new(br#"{"code":"123456"}"#.to_vec());
        stub.otp_misses = AtomicUsize::new(2);
        let stub = Arc::new(stub);
        let (base, server) = start_stub(stub.clone()).await;
        let config = config();
        let mut instruction = instruction(&base, future_deadline(), hex(&Sha256::digest(b"hello")));
        instruction.params = json!({
            "html": "<p>hi</p>",
            "otp": "inputs/otp.json",
            "otp_secret": "media.otp.test",
        });

        let result = execute_with(
            &instruction,
            &config,
            table(challenge_then_wait),
            "test-token",
            Utc::now(),
        )
        .await;

        assert_eq!(result.status, Status::Succeeded, "{:?}", result.error);
        assert_eq!(
            *stub.progress.lock().expect("progress"),
            vec![json!({"capability": "awaiting_otp"})],
            "the pod reports the pause exactly once"
        );
        assert_eq!(
            std::fs::read(config.work_dir.join("inputs/otp.json")).expect("the answer is served"),
            br#"{"code":"123456"}"#.to_vec(),
            "the executor reads the served answer"
        );
        assert_eq!(
            stub.otp_hits.load(Ordering::SeqCst),
            3,
            "two ordinary 404s, then the served answer"
        );
        assert_eq!(
            stub.otp.lock().expect("otp").len(),
            0,
            "the stub models serve-once: the answer is taken"
        );
        server.abort();
    }

    /// A login that never pauses (the executor writes no marker) fetches no OTP and posts no
    /// progress: the pair is a declaration of a possible transfer, not a pre-fetch.
    #[tokio::test]
    async fn an_otp_pair_with_no_challenge_fetches_nothing_and_reports_nothing() {
        let mut stub = Stub::new(b"hello");
        stub.otp = Mutex::new(br#"{"code":"123456"}"#.to_vec());
        let stub = Arc::new(stub);
        let (base, server) = start_stub(stub.clone()).await;
        let config = config();
        let mut instruction = instruction(&base, future_deadline(), hex(&Sha256::digest(b"hello")));
        instruction.params = json!({
            "html": "<p>hi</p>",
            "otp": "inputs/otp.json",
            "otp_secret": "media.otp.test",
        });

        let result = execute_with(
            &instruction,
            &config,
            table(renders),
            "test-token",
            Utc::now(),
        )
        .await;

        assert_eq!(result.status, Status::Succeeded, "{:?}", result.error);
        assert!(stub.progress.lock().expect("progress").is_empty());
        assert_eq!(
            stub.otp_hits.load(Ordering::SeqCst),
            0,
            "an unpaused login never touches the late transfer"
        );
        server.abort();
    }

    /// The wait is bounded by the instruction's deadline: an answer that never comes stops the
    /// fetch instead of outliving the job's wall clock.
    #[tokio::test]
    async fn the_late_otp_fetch_stops_at_the_instruction_deadline() {
        let mut stub = Stub::new(b"hello");
        stub.otp_misses = AtomicUsize::new(1000);
        let stub = Arc::new(stub);
        let (base, server) = start_stub(stub.clone()).await;
        let config = config();
        let started = std::time::Instant::now();
        let mut instruction = instruction(
            &base,
            Utc::now().timestamp_millis() + 1200,
            hex(&Sha256::digest(b"hello")),
        );
        instruction.params = json!({
            "html": "<p>hi</p>",
            "otp": "inputs/otp.json",
            "otp_secret": "media.otp.test",
        });

        let result = execute_with(
            &instruction,
            &config,
            table(challenge_then_give_up),
            "test-token",
            Utc::now(),
        )
        .await;

        assert_eq!(result.status, Status::Succeeded, "{:?}", result.error);
        assert_eq!(
            stub.progress.lock().expect("progress").len(),
            1,
            "the pause was reported before the deadline"
        );
        let hits = stub.otp_hits.load(Ordering::SeqCst);
        assert!(
            (1..=6).contains(&hits),
            "the poll stops at the deadline instead of running forever: {hits} fetches"
        );
        assert!(
            !config.work_dir.join("inputs/otp.json").exists(),
            "an answer nobody sealed is never written"
        );
        assert!(
            started.elapsed() < Duration::from_secs(6),
            "the watcher does not outlive the dispatch"
        );
        server.abort();
    }

    /// A failed capability keeps the artefact it wrote: the report is how a failed run says
    /// *what* failed, and the server validates artefacts on a failed result too. Losing it here
    /// left a failed gherkin run with no durable verdict.
    #[tokio::test]
    async fn a_failed_capability_still_uploads_its_declared_report() {
        let stub = Arc::new(Stub::new(b"hello"));
        let (base, server) = start_stub(stub.clone()).await;
        let config = config();
        let instruction = instruction(&base, future_deadline(), hex(&Sha256::digest(b"hello")));

        let result = execute_with(
            &instruction,
            &config,
            table(fails_after_writing_the_report),
            "test-token",
            Utc::now(),
        )
        .await;

        assert_eq!(result.status, Status::Failed);
        let error = result.error.expect("a failed result carries its error");
        assert_eq!(error.code, "scenario_failed");
        assert_eq!(
            result.artefacts.len(),
            1,
            "the report is the failure's verdict, not a success-only output"
        );
        assert_eq!(result.artefacts[0].name, "page.png");
        {
            let outputs = stub.outputs_lock();
            assert_eq!(outputs.len(), 1, "the report reached the server");
            assert_eq!(outputs[0].0, "page.png");
            assert_eq!(outputs[0].1, b"{\"failed\":true}");
        }
        let results = stub.results_lock();
        assert_eq!(results.len(), 1, "the failure is still reported");
        assert_eq!(results[0]["status"], json!("failed"));
        assert_eq!(results[0]["artefacts"][0]["name"], json!("page.png"));
        assert!(
            results[0].get("result").is_none(),
            "a failed report carries no capability document; nothing finalizes a failure"
        );
        server.abort();
    }

    /// @verify=WALK-BROWSER.2
    ///
    /// A 403 while the worker's lease is expired, a 503 during a restart and a 408 on a slow
    /// connection lose nothing.
    #[tokio::test]
    async fn a_refused_report_is_sent_again() {
        let stub = Arc::new(Stub::new(b"hello"));
        // Popped from the end: the output meets 408, 503 and 403, the result meets 408.
        *stub.refusals.lock().expect("refusals") = vec![
            HttpStatus::REQUEST_TIMEOUT,
            HttpStatus::FORBIDDEN,
            HttpStatus::SERVICE_UNAVAILABLE,
            HttpStatus::REQUEST_TIMEOUT,
        ];
        let (base, server) = start_stub(stub.clone()).await;
        let instruction = instruction(&base, future_deadline(), hex(&Sha256::digest(b"hello")));
        let result = execute_with(
            &instruction,
            &config(),
            table(renders),
            "test-token",
            Utc::now(),
        )
        .await;

        assert_eq!(result.status, Status::Succeeded, "{result:?}");
        assert_eq!(stub.outputs_lock().len(), 1);
        let results = stub.results_lock();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0]["status"], json!("succeeded"));
        server.abort();
    }

    /// @verify=WALK-BROWSER.2
    ///
    /// A refusal that stays ends at the deadline as a failure, for an output and for the result.
    #[tokio::test]
    async fn a_report_that_stays_refused_fails_at_the_deadline() {
        for with_output in [true, false] {
            let stub = Arc::new(Stub::new(b"hello"));
            *stub.refusals.lock().expect("refusals") = vec![HttpStatus::FORBIDDEN; 100];
            let (base, server) = start_stub(stub.clone()).await;
            let deadline = Utc::now().timestamp_millis() + 3_000;
            let mut instruction = instruction(&base, deadline, hex(&Sha256::digest(b"hello")));
            if !with_output {
                instruction.outputs.clear();
            }
            let begun = Instant::now();
            let result = execute_with(
                &instruction,
                &config(),
                table(renders),
                "test-token",
                Utc::now(),
            )
            .await;

            assert_eq!(result.status, Status::Failed);
            let error = result.error.expect("a failed result carries its error");
            assert_eq!(error.code, "job_token_refused");
            assert!(!error.message.contains("test-token"), "{error:?}");
            assert!(begun.elapsed() < Duration::from_secs(10));
            assert!(stub.results_lock().is_empty());
            server.abort();
        }
    }

    /// @verify=WALK-BROWSER.2
    #[test]
    fn a_browser_killed_for_memory_is_not_a_failed_scenario() {
        let events = "low 0\nhigh 0\nmax 41\noom 2\noom_kill 3\noom_group_kill 0\n";
        assert_eq!(parse_oom_kills(events), Some(3));
        assert_eq!(parse_oom_kills("low 0\n"), None);

        let scenario = || info(ErrorClass::Input, "scenario_failed", "1 scenario(s) failed");
        let named = name_memory_kill(scenario(), Some(1), Some(3));
        assert_eq!(named.code, MEMORY_KILLED);
        assert_eq!(named.class, ErrorClass::Transient);
        assert!(named.message.contains("killed 2 process(es)"), "{named:?}");
        assert!(named.message.contains("scenario_failed"), "{named:?}");

        for (before, after) in [(Some(3), Some(3)), (None, None), (None, Some(3))] {
            assert_eq!(name_memory_kill(scenario(), before, after), scenario());
        }
    }

    #[tokio::test]
    async fn an_input_that_does_not_match_its_declared_hash_fails_as_input() {
        let stub = Arc::new(Stub::new(b"hello"));
        let (base, server) = start_stub(stub.clone()).await;
        let config = config();
        let instruction = instruction(&base, future_deadline(), hex(&Sha256::digest(b"other")));

        let result = execute_with(
            &instruction,
            &config,
            table(must_not_run),
            "test-token",
            Utc::now(),
        )
        .await;

        assert_eq!(result.status, Status::Failed);
        let error = result.error.expect("a failed result carries its error");
        assert_eq!(error.class, ErrorClass::Input);
        assert_eq!(error.code, "input_hash_mismatch");
        assert!(stub.outputs_lock().is_empty(), "nothing may be uploaded");
        let results = stub.results_lock();
        assert_eq!(results.len(), 1, "the failure is still reported");
        assert_eq!(results[0]["status"], json!("failed"));
        assert_eq!(results[0]["error"]["class"], json!("input"));
        assert_eq!(results[0]["error"]["code"], json!("input_hash_mismatch"));
        assert_eq!(results[0]["artefacts"], json!([]));
        server.abort();
    }

    #[tokio::test]
    async fn a_past_deadline_fails_as_input_without_any_http_call() {
        let stub = Arc::new(Stub::new(b"hello"));
        let (base, server) = start_stub(stub.clone()).await;
        let config = config();
        let instruction = instruction(
            &base,
            Utc::now().timestamp_millis() - 1,
            hex(&Sha256::digest(b"hello")),
        );

        let result = execute(instruction, &config, table(must_not_run)).await;

        assert_eq!(result.status, Status::Failed);
        let error = result.error.expect("a failed result carries its error");
        assert_eq!(error.class, ErrorClass::Input);
        assert_eq!(error.code, "deadline_passed");
        assert_eq!(stub.hits(), 0, "no request may leave the pod");
        server.abort();
    }

    #[tokio::test]
    async fn an_unknown_kind_is_refused_before_any_http_call() {
        let stub = Arc::new(Stub::new(b"hello"));
        let (base, server) = start_stub(stub.clone()).await;
        let config = config();
        let mut instruction = instruction(&base, future_deadline(), hex(&Sha256::digest(b"hello")));
        instruction.kind = "media.not_implemented".to_owned();

        let result = execute(instruction, &config, table(must_not_run)).await;

        assert_eq!(result.status, Status::Failed);
        let error = result.error.expect("a failed result carries its error");
        assert_eq!(error.class, ErrorClass::Input);
        assert_eq!(error.code, "unknown_kind");
        assert_eq!(stub.hits(), 0, "no request may leave the pod");
        server.abort();
    }

    #[test]
    fn the_capability_error_vocabulary_maps_to_the_contract() {
        let refused = classify(&CapabilityError::refused(
            "wait_until_not_supported",
            "no headless equivalent",
        ));
        assert_eq!(refused.class, ErrorClass::Input);
        assert_eq!(refused.code, "wait_until_not_supported");

        let invalid = classify(&CapabilityError::Invalid("bad params".to_owned()));
        assert_eq!(invalid.class, ErrorClass::Input);
        assert_eq!(invalid.code, "invalid_params");

        let unknown = classify(&CapabilityError::UnknownKind("x.y".to_owned()));
        assert_eq!(unknown.class, ErrorClass::Input);
        assert_eq!(unknown.code, "unknown_kind");

        let missing = classify(&CapabilityError::ToolMissing {
            tool: "ffmpeg".to_owned(),
            source: std::io::Error::from(std::io::ErrorKind::NotFound),
        });
        assert_eq!(missing.class, ErrorClass::Permanent);
        assert_eq!(missing.code, "tool_missing");

        let failed = classify(&CapabilityError::Failed("the browser died".to_owned()));
        assert_eq!(failed.class, ErrorClass::Transient);
        assert_eq!(failed.code, "capability_failed");

        // #2109 (measured 2026-12-10): a browser that exits 0 without a frame is deterministic,
        // so the runner must not retry it 2/2.
        let permanent = classify(&CapabilityError::Permanent(
            "the browser reported success but wrote no frame".to_owned(),
        ));
        assert_eq!(permanent.class, ErrorClass::Permanent);
        assert_eq!(permanent.code, "capability_failed");
    }
}
