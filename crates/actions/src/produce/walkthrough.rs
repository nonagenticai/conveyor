#![forbid(unsafe_code)]
//! `produce.walkthrough` — one action that records a page, composes the recording into a stored
//! video and optionally hands that video to the tenant's YouTube channel (#1802 P2).
//!
//! ## Why this handler is detached
//!
//! Every other internal action runs inside the invocation transaction. A `job` enqueued from that
//! transaction is invisible to the runner's worker — which claims it on another connection —
//! until the transaction commits, and this action must observe the enqueued job finish. A
//! transaction-held poll would therefore wait on a row no worker can ever see. The handler
//! therefore uses the engine's **detached** arm (#1735 P3): it holds the pool, never an invocation
//! transaction; every enqueue is its own short transaction; and the poll sleeps holding nothing.
//!
//! The trade is the detached arm's reach: only the engine (`Authority::Internal` — a workflow
//! node's own dispatch) may invoke it, never a direct HTTP or MCP caller. That is the right door
//! for a run-level composer anyway: the caller the issue names is "one conveyor run".
//!
//! ## The chain
//!
//! 1. invoke the registered `media.record_browser` action through the engine, passing the
//!    optional session and login objects as its own members — media.rs owns the sealing
//!    (`SESSION_SECRET_PREFIX`, `LOGIN_SECRET_PREFIX`) and the executor's work-directory hand-off,
//!    and this composer never re-implements it. When the login declares a one-time-code challenge,
//!    the record poll reads `runner_run.progress`; on `awaiting_otp` it opens the
//!    `approvals.request` gate once (the caller named `gate.project_id`/`gate.card_id`), seals the
//!    person's answer under the job's declared `otp_secret` name, and continues. A rejection or an
//!    expiry is the step's typed failure; the code never enters a log line, an error or the result;
//! 2. poll the job store for that action's job to a deadline strictly inside the budget;
//! 3. derive the recorded clip's stored document from the completed attempt's
//!    `runner_artefact` row (the bytes conveyor already holds);
//! 4. invoke the registered `media.compile_video` action with that clip as its one `documents`
//!    entry and poll the same way;
//! 5. derive the compiled `video/mp4` document;
//! 6. when `narration` is present, either invoke the registered `produce.speech` action with its
//!    text or use the caller's supplied `audio_document` (no synthesis), then invoke the
//!    registered `media.mux_video` action with the compiled video and the narration audio as its
//!    two documents, and poll the mux job the same way — the muxed document replaces the compiled
//!    one as the deliverable;
//! 7. when `publish` is present, invoke the registered `youtube.upload` action through the engine
//!    — the one upload path, with its own validation and dedupe — and return its job id.
//!
//! Every leg is the registered action's own enqueue, not a second copy of it: the composer adds
//! ordering and waiting, never another transport.
//!
//! A failed step is a typed [`ActionError`] naming the step, and no document row is written for
//! a job that did not succeed: the action claims no video and no upload after a failure.

use std::borrow::Cow;
use std::time::{Duration, Instant};

use conveyor_domain::TenantId;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::invoke::{ActionError, Authority, HandlerCtx, InvokeRequest};
use crate::registry::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, Confirm, DetachedFuture, Effect, FieldError, HandlerOutput,
    HandlerRef, SchemaRef, Scope, Tenancy,
};

/// The action's name: the composer in the production family.
pub const ACTION: &str = "produce.walkthrough";

/// The action's budget. It covers every leg of the chain, not one job: the engine's detached
/// wrapper enforces exactly this number, and every poll deadline below is derived from it.
pub const TIMEOUT_MS: u32 = 900_000;

/// The budget is never spent to the last millisecond: the typed timeout refusal must fire
/// strictly inside the engine's own deadline, so the chain stops this long before it.
const SAFETY_MARGIN_MS: u64 = 30_000;

// The step budgets below are per-leg CEILINGS, not a partition of the chain: every wait takes the
// earlier of its own budget and the chain deadline ([`step_deadline`]), so their sum is never a
// promised duration and may exceed [`TIMEOUT_MS`] — the chain stops at the deadline regardless.

/// The recording leg's own budget. Recordings are the long leg; the executor's own cap is 120 s,
/// but the cluster leg (dispatch, pod start, upload) is what this bounds.
const RECORD_BUDGET_MS: u64 = 600_000;

/// The compile leg's own budget.
const COMPILE_BUDGET_MS: u64 = 240_000;

/// The narration leg's own budget. `produce.speech` synthesises synchronously, so this bounds the
/// composer's wait on the host; the host's own action declares a longer budget than the chain can
/// ever give it, and the step's typed timeout fires first.
const NARRATION_BUDGET_MS: u64 = 300_000;

/// The mux leg's own budget.
const MUX_BUDGET_MS: u64 = 120_000;

/// How often the job store is read while waiting. Between reads the poll holds nothing.
const POLL_INTERVAL_MS: u64 = 500;

/// The recording job kind, exactly the action name it would otherwise be invoked as.
const RECORD_KIND: &str = "media.record_browser";
/// The compile job kind.
const COMPILE_KIND: &str = "media.compile_video";
/// The narration action: a synchronous external synthesis, not a job.
const NARRATION_ACTION: &str = "produce.speech";
/// The mux action: one ffmpeg job joining the compiled video and the spoken narration.
const MUX_ACTION: &str = "media.mux_video";
/// The published upload path: the registered action, invoked through the engine.
const UPLOAD_ACTION: &str = "youtube.upload";

/// The output stem the recording job writes (`part_id`); the executor writes `<stem>.mp4`.
const PART_ID: &str = "walkthrough";
/// The recorded clip's artefact/document name.
const CLIP_NAME: &str = "walkthrough.mp4";
/// The compiled video's artefact/document name.
const VIDEO_NAME: &str = "walkthrough-video.mp4";
/// The muxed video's artefact/document name.
const NARRATED_VIDEO_NAME: &str = "walkthrough-narrated.mp4";

/// The narration cap `produce.speech`'s route enforces; refusing here keeps the failure
/// field-scoped.
const NARRATION_MAX_CHARS: usize = 10_000;
/// The speaking rates the speech route accepts.
const SPEECH_SPEEDS: std::ops::RangeInclusive<f64> = 0.5..=2.0;

/// The recording executor's duration range (`apps/media/src/browser/record.rs`).
const MIN_DURATION_MS: u64 = 100;
const MAX_DURATION_MS: u64 = 600_000;
/// The recording defaults when the caller names none. The executor pins no viewport default, so
/// the composer must pick one; 1280×720 is the media group's own capture size.
const DEFAULT_DURATION_MS: u64 = 10_000;
const DEFAULT_FPS: u32 = 25;
const DEFAULT_WIDTH: u32 = 1280;
const DEFAULT_HEIGHT: u32 = 720;

/// The one-time-code wait ceiling `media.record_browser` enforces (`OTP_WAIT_MAX_MS`); the gate's
/// expiry is derived from the same value, so the person's window and the pod's wait agree.
const OTP_WAIT_MAX_MS: u64 = 600_000;
/// The secret scope the media action uses for a job-transfer secret. The OTP answer is sealed
/// under the name the job declared (a `job`-scoped row the byte route deletes when served).
const JOB_SECRET_SCOPE: &str = "job";
/// The gate name an OTP challenge opens. It is the action the answer unblocks, so the approvals
/// screen and the run are talking about the same thing.
const OTP_GATE: &str = "media.record_browser";

/// The metadata caps `youtube.upload` itself enforces; refusing here keeps the failure field-scoped.
const TITLE_MAX_CHARS: usize = 100;
const DESCRIPTION_MAX_CHARS: usize = 5_000;
/// The visibilities the upload worker accepts, and the default when the caller names none.
const PRIVACIES: [&str; 3] = ["public", "unlisted", "private"];
const DEFAULT_PRIVACY: &str = "private";

// ── the input ─────────────────────────────────────────────────────────────────────────────

/// What the caller asks for: one page and, optionally, one publication.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WalkthroughIn {
    /// The page to record, as an `http(s)` or `file://` URL. Pass exactly one of `url` and `html`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The page to record, as inline HTML. Pass exactly one of `url` and `html`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// The browser session (a Playwright `storageState` JSON object) the recording applies
    /// before it captures. The recording action seals it in the tenant secret store; the payload
    /// never becomes a job parameter or a log line, is never serialised back out, and the
    /// hand-written [`Debug`] below prints it as `[redacted]`.
    #[serde(default, skip_serializing)]
    #[schemars(extend("x-secret" = true))]
    pub session: Option<Value>,
    /// The tenant's login: the same `{url, username, password, selectors, otp?}` object
    /// `media.record_browser` drives. The media action seals it in the tenant secret store; it
    /// never becomes a job parameter or a log line here. When `login.otp` declares a one-time-code
    /// challenge the composer opens the approval gate and the person's answer is sealed under the
    /// job's `otp_secret` name.
    #[serde(default, skip_serializing)]
    #[schemars(extend("x-secret" = true))]
    pub login: Option<Value>,
    /// The parent the one-time-code gate hangs on. Required when `login.otp` declares a
    /// human-answered challenge (no `totp_secret`): the invocation context carries no `run_id`,
    /// so the gate binds to a project or a card. Optional — and not opened — when the OTP block
    /// declares a Base32 `totp_secret`, because the executor generates the RFC 6238 code itself
    /// and no person answers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate: Option<GateParent>,
    /// The recording's shape. Every member is optional; the defaults mirror the executor's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record: Option<RecordIn>,
    /// Narrate the walkthrough and mux the voice onto the compiled video. Absent means the
    /// deliverable carries the recording's own (silent) soundtrack.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub narration: Option<NarrationIn>,
    /// Publish the composed video to the tenant's YouTube channel. Absent means compose only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publish: Option<PublishIn>,
}

/// The session is a secret: no `{:?}`, log line or error may print a cookie.
impl std::fmt::Debug for WalkthroughIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WalkthroughIn")
            .field("url", &self.url)
            .field("html", &self.html)
            .field("session", &self.session.as_ref().map(|_| "[redacted]"))
            .field("login", &self.login.as_ref().map(|_| "[redacted]"))
            .field("gate", &self.gate)
            .field("record", &self.record)
            .field("narration", &self.narration)
            .field("publish", &self.publish)
            .finish()
    }
}

/// The gate's parent: exactly one of a project or a card.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GateParent {
    /// The project the one-time-code gate belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// The card the one-time-code gate belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
}

/// The recording leg's knobs.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecordIn {
    /// The clip's length in milliseconds, within `[100, 600000]`. Defaults to 10 000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// The capture cadence; defaults to 25.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<u32>,
    /// The viewport width, an even pixel count; defaults to 1280.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// The viewport height, an even pixel count; defaults to 720.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
}

/// The narration leg's knobs — `produce.speech`'s own fields, or a supplied WAV document.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NarrationIn {
    /// What the narration says. The speech route caps it at 10 000 characters. Pass exactly one
    /// of `text` and `audio_document`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// A stored `audio/wav` document to mux as the narration instead of synthesising speech.
    /// Pass exactly one of `text` and `audio_document`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_document: Option<Uuid>,
    /// A voice pack of the served checkpoint; absent means the service's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// Speaking rate in `[0.5, 2.0]`; absent means the service's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    /// The language to speak as a BCP-47 tag (e.g. `en-US`, `nl-NL`); absent means the voice's
    /// own language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// The publish leg's metadata — `youtube.upload`'s own fields.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PublishIn {
    /// The video title (1–100 characters).
    pub title: String,
    /// The optional description (≤ 5 000 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `public`, `unlisted` or `private`; defaults to `private`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub privacy: Option<String>,
}

/// What the composer returns: the stored video and, when `publish` was asked for, its upload job.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct WalkthroughOut {
    /// The `video/mp4` document in this tenant's store: the muxed video when `narration` was
    /// asked for, the compiled video otherwise.
    pub document_id: Uuid,
    /// The `youtube.upload` job the publish leg enqueued; absent when `publish` was not asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upload_job_id: Option<Uuid>,
}

// ── validation and defaults ───────────────────────────────────────────────────────────────

/// The page source, exactly one.
enum Source {
    Html(String),
    Url(String),
}

/// The validated request, with every default applied.
struct Plan {
    source: Source,
    session: Option<Value>,
    login: Option<Value>,
    /// The one-time-code gate, when the login declares a challenge.
    otp: Option<OtpGate>,
    duration_ms: u64,
    fps: u32,
    width: u32,
    height: u32,
    narration: Option<Narration>,
    publish: Option<Publish>,
}

/// The gate the composer opens for a site's one-time-code challenge.
struct OtpGate {
    /// The site host the gate names — never the username or password.
    host: String,
    /// How long a person has to answer, from the login's own `otp.wait_ms`.
    wait_ms: u64,
    parent: GateParent,
}

/// The validated narration request: either text to synthesise or a supplied audio document.
struct Narration {
    text: Option<String>,
    audio_document: Option<Uuid>,
    voice: Option<String>,
    speed: Option<f64>,
    language: Option<String>,
}

/// The validated publish request.
struct Publish {
    title: String,
    description: Option<String>,
    privacy: String,
}

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

impl Plan {
    fn parse(input: WalkthroughIn) -> Result<Plan, ActionError> {
        let source = match (input.url, input.html) {
            (Some(url), None) => {
                let remote = url.starts_with("http://") || url.starts_with("https://");
                if !remote && !url.starts_with("file://") {
                    return Err(invalid(
                        "url",
                        "invalid_value",
                        "must be an http(s) URL or a file:// document",
                    ));
                }
                Source::Url(url)
            }
            (None, Some(html)) => {
                if html.is_empty() {
                    return Err(invalid(
                        "html",
                        "too_short",
                        "must have at least 1 character",
                    ));
                }
                Source::Html(html)
            }
            (Some(_), Some(_)) => {
                return Err(invalid(
                    "url",
                    "one_of",
                    "pass exactly one of url or html, not both",
                ));
            }
            (None, None) => {
                return Err(invalid("url", "one_of", "pass exactly one of url or html"));
            }
        };

        if let Some(session) = &input.session
            && !session.is_object()
        {
            return Err(invalid(
                "session",
                "invalid_value",
                "must be the Playwright storageState JSON object",
            ));
        }
        if let Some(login) = &input.login
            && !login.is_object()
        {
            return Err(invalid(
                "login",
                "invalid_value",
                "must be the login object media.record_browser drives",
            ));
        }
        let declares_otp = login_declares_otp(input.login.as_ref());
        let declares_totp = login_declares_totp(input.login.as_ref());
        if input.gate.is_some() && !declares_otp {
            return Err(invalid(
                "gate",
                "invalid_value",
                "only an OTP login opens a gate; none is declared",
            ));
        }
        if declares_totp && input.gate.is_some() {
            return Err(invalid(
                "gate",
                "invalid_value",
                "a TOTP login generates its own code and opens no approval gate; omit gate",
            ));
        }
        let otp = if declares_otp && !declares_totp {
            let login = input
                .login
                .as_ref()
                .expect("a declared OTP implies a login object");
            let parent = input.gate.as_ref().ok_or_else(|| {
                invalid(
                    "gate",
                    "missing",
                    "an OTP login needs the gate parent (project_id or card_id) the answer hangs on",
                )
            })?;
            match (parent.project_id, parent.card_id) {
                (Some(_), None) | (None, Some(_)) => {}
                _ => {
                    return Err(invalid(
                        "gate",
                        "one_of",
                        "pass exactly one of gate.project_id or gate.card_id",
                    ));
                }
            }
            let otp = login
                .get("otp")
                .expect("declares_otp implies the otp block");
            let wait_ms = otp
                .get("wait_ms")
                .and_then(Value::as_u64)
                .filter(|wait| (1..=OTP_WAIT_MAX_MS).contains(wait))
                .ok_or_else(|| {
                    invalid(
                        "login",
                        "invalid_value",
                        format!("otp.wait_ms must be an integer in [1, {OTP_WAIT_MAX_MS}]"),
                    )
                })?;
            let url = login.get("url").and_then(Value::as_str).unwrap_or_default();
            let host = url::Url::parse(url)
                .ok()
                .and_then(|url| url.host_str().map(str::to_owned))
                .filter(|host| !host.is_empty())
                .ok_or_else(|| {
                    invalid("login", "invalid_value", "login.url must name a site host")
                })?;
            Some(OtpGate {
                host,
                wait_ms,
                parent: parent.clone(),
            })
        } else if declares_totp {
            let otp = input
                .login
                .as_ref()
                .and_then(|login| login.get("otp"))
                .expect("declares_totp implies the otp block");
            if let Some(wait) = otp.get("wait_ms").filter(|value| !value.is_null()) {
                let valid = wait
                    .as_u64()
                    .is_some_and(|wait| (1..=OTP_WAIT_MAX_MS).contains(&wait));
                if !valid {
                    return Err(invalid(
                        "login",
                        "invalid_value",
                        format!("otp.wait_ms must be an integer in [1, {OTP_WAIT_MAX_MS}]"),
                    ));
                }
            }
            if !otp
                .get("totp_secret")
                .and_then(Value::as_str)
                .is_some_and(totp_base32_shape_ok)
            {
                return Err(invalid(
                    "login.otp.totp_secret",
                    "invalid_value",
                    "login.otp.totp_secret must be a non-empty RFC 4648 base32 secret (A-Z, 2-7)",
                ));
            }
            // No approval gate: the executor generates the RFC 6238 code at submit time.
            None
        } else {
            None
        };

        let record = input.record.unwrap_or(RecordIn {
            duration_ms: None,
            fps: None,
            width: None,
            height: None,
        });
        let duration_ms = record.duration_ms.unwrap_or(DEFAULT_DURATION_MS);
        if !(MIN_DURATION_MS..=MAX_DURATION_MS).contains(&duration_ms) {
            return Err(invalid(
                "record.duration_ms",
                "invalid_value",
                format!("must be in [{MIN_DURATION_MS}, {MAX_DURATION_MS}] milliseconds"),
            ));
        }
        let fps = record.fps.unwrap_or(DEFAULT_FPS);
        if fps == 0 {
            return Err(invalid("record.fps", "invalid_value", "must be positive"));
        }
        let width = record.width.unwrap_or(DEFAULT_WIDTH);
        let height = record.height.unwrap_or(DEFAULT_HEIGHT);
        for (field, value) in [("record.width", width), ("record.height", height)] {
            if value == 0 || value % 2 != 0 {
                return Err(invalid(
                    field,
                    "invalid_value",
                    "must be a positive even integer",
                ));
            }
        }

        let narration = match input.narration {
            None => None,
            Some(narration) => match (narration.text.as_deref(), narration.audio_document) {
                (Some(text), None) => {
                    let text = text.trim();
                    if text.is_empty() {
                        return Err(invalid(
                            "narration.text",
                            "too_short",
                            "a narration needs at least 1 character",
                        ));
                    }
                    if text.chars().count() > NARRATION_MAX_CHARS {
                        return Err(invalid(
                            "narration.text",
                            "too_long",
                            format!("a narration is capped at {NARRATION_MAX_CHARS} characters"),
                        ));
                    }
                    if let Some(speed) = narration.speed
                        && !SPEECH_SPEEDS.contains(&speed)
                    {
                        return Err(invalid(
                            "narration.speed",
                            "invalid_value",
                            format!(
                                "must be in [{}, {}]",
                                SPEECH_SPEEDS.start(),
                                SPEECH_SPEEDS.end()
                            ),
                        ));
                    }
                    Some(Narration {
                        text: Some(text.to_owned()),
                        audio_document: None,
                        voice: narration.voice,
                        speed: narration.speed,
                        language: narration.language,
                    })
                }
                (None, Some(audio_document)) => Some(Narration {
                    text: None,
                    audio_document: Some(audio_document),
                    voice: None,
                    speed: None,
                    language: None,
                }),
                (Some(_), Some(_)) => {
                    return Err(invalid(
                        "narration.audio_document",
                        "one_of",
                        "pass exactly one of narration.text or narration.audio_document, not both",
                    ));
                }
                (None, None) => {
                    return Err(invalid(
                        "narration.text",
                        "one_of",
                        "pass exactly one of narration.text or narration.audio_document",
                    ));
                }
            },
        };

        let publish = match input.publish {
            None => None,
            Some(publish) => {
                let title = publish.title.trim();
                if title.is_empty() {
                    return Err(invalid(
                        "publish.title",
                        "too_short",
                        "a YouTube title needs at least 1 character",
                    ));
                }
                if title.chars().count() > TITLE_MAX_CHARS {
                    return Err(invalid(
                        "publish.title",
                        "too_long",
                        format!("a YouTube title is capped at {TITLE_MAX_CHARS} characters"),
                    ));
                }
                if let Some(description) = publish.description.as_deref()
                    && description.chars().count() > DESCRIPTION_MAX_CHARS
                {
                    return Err(invalid(
                        "publish.description",
                        "too_long",
                        format!(
                            "a YouTube description is capped at {DESCRIPTION_MAX_CHARS} characters"
                        ),
                    ));
                }
                let privacy = publish
                    .privacy
                    .unwrap_or_else(|| DEFAULT_PRIVACY.to_owned());
                if !PRIVACIES.contains(&privacy.as_str()) {
                    return Err(invalid(
                        "publish.privacy",
                        "invalid_value",
                        format!("must be one of {}", PRIVACIES.join(", ")),
                    ));
                }
                Some(Publish {
                    title: title.to_owned(),
                    description: publish.description,
                    privacy,
                })
            }
        };

        Ok(Plan {
            source,
            session: input.session,
            login: input.login,
            otp,
            duration_ms,
            fps,
            width,
            height,
            narration,
            publish,
        })
    }
}

/// Whether a login declares a one-time-code challenge (the executor's `login.otp` block).
fn login_declares_otp(login: Option<&Value>) -> bool {
    login
        .and_then(|login| login.get("otp"))
        .is_some_and(|otp| !otp.is_null())
}

/// Whether a login's `otp` block declares a Base32 `totp_secret`: the executor generates the
/// RFC 6238 code itself and no person answers, so no approval gate is needed or opened.
fn login_declares_totp(login: Option<&Value>) -> bool {
    login
        .and_then(|login| login.get("otp"))
        .and_then(Value::as_object)
        .and_then(|otp| otp.get("totp_secret"))
        .is_some_and(|secret| !secret.is_null())
}

/// Whether `input` is a non-empty RFC 4648 Base32 secret (optional padding, ignored whitespace
/// and hyphens). The value is never echoed in a refusal.
fn totp_base32_shape_ok(input: &str) -> bool {
    let mut data = 0usize;
    let mut padding = false;
    for ch in input.chars() {
        if ch.is_ascii_whitespace() || ch == '-' {
            if padding {
                return false;
            }
            continue;
        }
        if ch == '=' {
            padding = true;
            continue;
        }
        if padding {
            return false;
        }
        if !(ch.is_ascii_uppercase() || ch.is_ascii_lowercase() || ('2'..='7').contains(&ch)) {
            return false;
        }
        data += 1;
    }
    data >= 2
}

// ── the handler ──────────────────────────────────────────────────────────────────────────

fn walkthrough_handler(pool: &PgPool, ctx: HandlerCtx, input: Value) -> DetachedFuture<'_> {
    Box::pin(async move {
        let input: WalkthroughIn =
            serde_json::from_value(input).map_err(ActionError::from_serde)?;
        let outcome = compose(pool, &ctx, input).await?;
        let value = serde_json::to_value(outcome).map_err(ActionError::serialize)?;
        Ok(HandlerOutput::ok(value))
    })
}

/// Run the chain: record → compile → optionally publish.
async fn compose(
    pool: &PgPool,
    ctx: &HandlerCtx,
    input: WalkthroughIn,
) -> Result<WalkthroughOut, ActionError> {
    let plan = Plan::parse(input)?;
    // Every poll deadline below is capped by this one: the chain as a whole stops strictly
    // inside the action's declared budget.
    let deadline = Instant::now() + Duration::from_millis(u64::from(TIMEOUT_MS) - SAFETY_MARGIN_MS);

    // 1. Record the page. An OTP login pauses the job on its challenge; the wait opens the
    //    approval gate and seals the person's answer under the job's declared secret name.
    let record_job = enqueue_record(pool, ctx, &plan).await?;
    let record_deadline = step_deadline(deadline, RECORD_BUDGET_MS);
    wait_for_record(pool, ctx, record_job, &plan, record_deadline).await?;
    let clip = store_artefact(pool, ctx, record_job, "walkthrough recording", "record").await?;

    // 2. Compile the recording into the stored video.
    let compile_job = enqueue_compile(pool, ctx, &plan, &clip).await?;
    let compile_deadline = step_deadline(deadline, COMPILE_BUDGET_MS);
    wait_for(
        pool,
        ctx.tenant,
        compile_job,
        "compile",
        "walkthrough-compile-failed",
        compile_deadline,
    )
    .await?;
    let video = store_artefact(pool, ctx, compile_job, "walkthrough video", "compile").await?;

    // 3. Narrate and mux, when asked: speak the narration, then join it to the compiled video.
    // The muxed document replaces the compiled one as the deliverable, so the upload leg
    // publishes the film the caller asked for.
    let video = match &plan.narration {
        None => video,
        Some(narration) => {
            let audio = match narration.audio_document {
                Some(audio_document) => audio_document,
                None => {
                    let narration_deadline = step_deadline(deadline, NARRATION_BUDGET_MS);
                    enqueue_narration(pool, ctx, narration, narration_deadline).await?
                }
            };
            let mux_job = enqueue_mux(pool, ctx, &video, audio).await?;
            let mux_deadline = step_deadline(deadline, MUX_BUDGET_MS);
            wait_for(
                pool,
                ctx.tenant,
                mux_job,
                "mux",
                "walkthrough-mux-failed",
                mux_deadline,
            )
            .await?;
            store_artefact(pool, ctx, mux_job, "narrated walkthrough video", "mux").await?
        }
    };

    // 4. Optionally hand the stored deliverable to the upload action.
    let upload_job_id = match &plan.publish {
        Some(publish) => Some(enqueue_upload(pool, ctx, &video, publish).await?),
        None => None,
    };

    Ok(WalkthroughOut {
        document_id: video.document_id,
        upload_job_id,
    })
}

/// The earlier of the chain's deadline and this step's own budget.
fn step_deadline(chain: Instant, budget_ms: u64) -> Instant {
    let step = Instant::now() + Duration::from_millis(budget_ms);
    if step < chain { step } else { chain }
}

// ── enqueue ─────────────────────────────────────────────────────────────────────────────

/// Invoke the registered `media.record_browser` action and return the job it enqueued.
async fn enqueue_record(pool: &PgPool, ctx: &HandlerCtx, plan: &Plan) -> Result<Uuid, ActionError> {
    let mut input = serde_json::Map::new();
    match &plan.source {
        Source::Html(html) => {
            input.insert("html".to_owned(), json!(html));
        }
        Source::Url(url) => {
            input.insert("url".to_owned(), json!(url));
        }
    }
    // The executor's network grant covers the recorded page *and* an interactive login page: an
    // `http(s)` URL of either kind needs the flag, or the executor refuses `egress_denied`.
    let page_needs_network = matches!(
        &plan.source,
        Source::Url(url) if url.starts_with("http://") || url.starts_with("https://")
    );
    let login_needs_network = plan
        .login
        .as_ref()
        .and_then(|login| login.get("url"))
        .and_then(Value::as_str)
        .is_some_and(|url| url.starts_with("http://") || url.starts_with("https://"));
    if page_needs_network || login_needs_network {
        // The caller named this page explicitly; the deployment grants network egress per kind,
        // and `media.record_browser`'s own action requires this flag.
        input.insert("allow_network".to_owned(), json!(true));
    }
    if let Some(session) = &plan.session {
        // The media action owns the hand-off: it seals the storageState in the tenant secret
        // store and tells the executor the work-directory path the pod materialises. The cookie
        // payload never enters this action's params.
        input.insert("session".to_owned(), session.clone());
    }
    if let Some(login) = &plan.login {
        // The same hand-off for the interactive login; the media action seals it and the job
        // carries only the secret's name and the work-directory path.
        input.insert("login".to_owned(), login.clone());
    }
    input.insert("part_id".to_owned(), json!(PART_ID));
    input.insert("duration_ms".to_owned(), json!(plan.duration_ms));
    input.insert("fps".to_owned(), json!(plan.fps));
    input.insert("width".to_owned(), json!(plan.width));
    input.insert("height".to_owned(), json!(plan.height));

    let output = invoke_step(pool, ctx, "record", RECORD_KIND, Value::Object(input)).await?;
    output_job_id("record", &output)
}

/// Invoke the registered `media.compile_video` action with the recorded clip as its one shot.
async fn enqueue_compile(
    pool: &PgPool,
    ctx: &HandlerCtx,
    plan: &Plan,
    clip: &StoredArtefact,
) -> Result<Uuid, ActionError> {
    let output = invoke_step(
        pool,
        ctx,
        "compile",
        COMPILE_KIND,
        json!({
            "documents": { CLIP_NAME: clip.document_id },
            "shots": [{
                "id": PART_ID,
                "seconds": plan.duration_ms as f64 / 1000.0,
                // The runner downloads the declared document to `inputs/<name>`; the executor
                // resolves the shot's source inside its own work directory.
                "video_url": format!("inputs/{CLIP_NAME}"),
            }],
            "cadence": plan.fps,
            "name": VIDEO_NAME,
            "width": plan.width,
            "height": plan.height,
        }),
    )
    .await?;
    output_job_id("compile", &output)
}

/// Invoke the registered `produce.speech` action and return the stored narration document.
///
/// The synthesis is synchronous — the host returns the WAV in its response and the engine stores
/// it — so this leg waits on the action rather than on a job. Its wait is bounded by the narration
/// step's deadline so a slow host is the step's typed `504`, never the engine's whole-chain one.
async fn enqueue_narration(
    pool: &PgPool,
    ctx: &HandlerCtx,
    narration: &Narration,
    deadline: Instant,
) -> Result<Uuid, ActionError> {
    let mut input = serde_json::Map::new();
    input.insert(
        "text".to_owned(),
        json!(narration.text.as_deref().unwrap_or_default()),
    );
    if let Some(voice) = &narration.voice {
        input.insert("voice".to_owned(), json!(voice));
    }
    if let Some(speed) = narration.speed {
        input.insert("speed".to_owned(), json!(speed));
    }
    if let Some(language) = &narration.language {
        input.insert("language".to_owned(), json!(language));
    }
    let output = invoke_step_before(
        pool,
        ctx,
        "narration",
        NARRATION_ACTION,
        Value::Object(input),
        deadline,
    )
    .await?;
    output_document_id("narration", &output)
}

/// Invoke the registered `media.mux_video` action with the compiled video and the narration.
///
/// The mux action validates both documents (active, bytes stored), declares the job's two inputs
/// and enqueues exactly one ffmpeg job; this composer never builds an ffmpeg invocation itself.
async fn enqueue_mux(
    pool: &PgPool,
    ctx: &HandlerCtx,
    video: &StoredArtefact,
    audio: Uuid,
) -> Result<Uuid, ActionError> {
    let output = invoke_step(
        pool,
        ctx,
        "mux",
        MUX_ACTION,
        json!({
            "video_document": video.document_id,
            "audio_document": audio,
            "output_name": NARRATED_VIDEO_NAME,
        }),
    )
    .await?;
    output_job_id("mux", &output)
}

/// Invoke the registered `youtube.upload` action — the one upload path.
///
/// The action validates the metadata, requires the tenant's connected channel, derives its own
/// dedupe key and enqueues its worker job; this composer never re-implements that transport, so
/// an upload's idempotency and refusals are exactly `youtube.upload`'s.
async fn enqueue_upload(
    pool: &PgPool,
    ctx: &HandlerCtx,
    video: &StoredArtefact,
    publish: &Publish,
) -> Result<Uuid, ActionError> {
    let output = invoke_step(
        pool,
        ctx,
        "publish",
        UPLOAD_ACTION,
        json!({
            "document_id": video.document_id,
            "title": publish.title,
            "description": publish.description,
            "privacy": publish.privacy,
        }),
    )
    .await?;
    output_job_id("publish", &output)
}

/// Invoke one registered action through the engine and return its output document.
///
/// This is the same dispatch a workflow node performs (`Authority::Internal`, one level deeper):
/// the composed action validates its own input, takes its own short transaction and enqueues its
/// own job. The depth is the caller's **plus one**, never a constant — the engine's recursion
/// ceiling (S04 trap 6) only holds when every composed leg counts its own chain. A refusal keeps
/// the nested action's typed status and code, with the chain's step named in the detail so a
/// caller can tell which leg refused.
async fn invoke_step(
    pool: &PgPool,
    ctx: &HandlerCtx,
    step: &'static str,
    action: &str,
    input: Value,
) -> Result<Value, ActionError> {
    let request = InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: ctx.approval_id,
        actor_id: ctx.actor_id,
        actor_kind: ctx.actor_kind.clone(),
        role: ctx.role,
        policy: ctx.policy.clone(),
        // The composer is the engine's own step: the composed action runs as the same run's
        // dispatch, and its scope check is the second belt.
        authority: Authority::Internal,
        request_id: ctx.request_id.clone(),
        trace_id: None,
        depth: ctx.depth.saturating_add(1),
        app_key: ctx.app_key.clone(),
        usage: ctx.usage.clone(),
        credential_alias: None,
    };
    let outcome = crate::invoke::invoke(pool, crate::registry::registry(), ctx.tenant, request)
        .await
        .map_err(|error| {
            tracing::warn!(
                action,
                step,
                status = error.status,
                code = error.code,
                detail = %error.detail,
                "walkthrough: a composed action refused"
            );
            ActionError::new(
                error.status,
                error.code,
                format!("{step}: {}: {}", error.code, error.detail),
            )
        })?;
    outcome.body.get("output").cloned().ok_or_else(|| {
        tracing::error!(
            action,
            step,
            "walkthrough: the composed action returned no output"
        );
        ActionError::internal()
    })
}

/// The job id a composed media action's output names.
fn output_job_id(step: &'static str, output: &Value) -> Result<Uuid, ActionError> {
    output
        .get("job_id")
        .and_then(Value::as_str)
        .and_then(|id| Uuid::parse_str(id).ok())
        .ok_or_else(|| {
            tracing::error!(step, %output, "walkthrough: the composed action named no job");
            ActionError::internal()
        })
}

/// The stored document id a composed action's output names under `document`.
fn output_document_id(step: &'static str, output: &Value) -> Result<Uuid, ActionError> {
    output
        .get("document")
        .and_then(|document| document.get("id"))
        .and_then(Value::as_str)
        .and_then(|id| Uuid::parse_str(id).ok())
        .ok_or_else(|| {
            tracing::error!(step, %output, "walkthrough: the composed action stored no document");
            ActionError::new(
                502,
                "walkthrough-document-missing",
                format!("{step}: the composed action returned no stored document"),
            )
        })
}

/// Invoke one registered action through the engine, bounded by the step's own deadline.
///
/// Used by the synchronous legs (narration): their wait must fail as the step's typed `504`
/// strictly inside the chain's own deadline, rather than letting the detached wrapper's whole
/// action timeout be the first thing to fire.
async fn invoke_step_before(
    pool: &PgPool,
    ctx: &HandlerCtx,
    step: &'static str,
    action: &str,
    input: Value,
    deadline: Instant,
) -> Result<Value, ActionError> {
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Err(synchronous_step_timeout(step));
    }
    match tokio::time::timeout(left, invoke_step(pool, ctx, step, action, input)).await {
        Ok(result) => result,
        Err(_) => Err(synchronous_step_timeout(step)),
    }
}

/// The typed timeout for one synchronous leg (a step with no job to name).
fn synchronous_step_timeout(step: &'static str) -> ActionError {
    tracing::warn!(step, "walkthrough: the step's deadline elapsed");
    ActionError::new(
        504,
        "walkthrough-step-timeout",
        format!(
            "{step}: the step did not finish before its deadline inside the chain's \
             {TIMEOUT_MS} ms budget"
        ),
    )
}

// ── poll ────────────────────────────────────────────────────────────────────────────────

/// One person's answer to the one-time-code gate, as the composer observes it.
enum OtpDecision {
    Pending,
    Approved(String),
    Rejected,
    Expired,
}

/// Wait for the recording job, and while it is paused on a one-time-code challenge open the
/// approval gate once per attempt and seal the answer the person supplies under the job's own
/// `otp_secret` name.
///
/// The answer never enters a log line, an error, the result or this action's params: it is read
/// from the decision note and written straight into the sealed secret the pod fetches.
async fn wait_for_record(
    pool: &PgPool,
    ctx: &HandlerCtx,
    job_id: Uuid,
    plan: &Plan,
    deadline: Instant,
) -> Result<(), ActionError> {
    let mut gate: Option<(i32, Uuid)> = None;
    let mut sealed: Option<i32> = None;
    loop {
        let job = store::jobs::get(pool, ctx.tenant, job_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, %job_id, "walkthrough: read the record job");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                tracing::error!(%job_id, "walkthrough: the enqueued record job vanished");
                ActionError::internal()
            })?;
        match job.status.as_str() {
            "succeeded" => return Ok(()),
            "failed" | "dead" | "cancelled" => {
                let detail = job.last_error.as_deref().unwrap_or("no error was recorded");
                tracing::warn!(%job_id, status = %job.status, detail, "walkthrough: the record step failed");
                return Err(ActionError::new(
                    502,
                    "walkthrough-record-failed",
                    format!(
                        "record: job {job_id} ended {} without a result: {detail}",
                        job.status
                    ),
                ));
            }
            _ => {}
        }

        if let Some(otp) = &plan.otp
            && let Some(run) = store::runner::latest(pool, ctx.tenant, job_id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, %job_id, "walkthrough: read the record attempt");
                    ActionError::internal()
                })?
        {
            let awaiting =
                run.progress.get("capability").and_then(Value::as_str) == Some("awaiting_otp");
            if awaiting && sealed != Some(run.attempt) {
                // The gate is opened once per attempt: a re-poll of the same pause must not open
                // a second question.
                let approval = match gate {
                    Some((attempt, id)) if attempt == run.attempt => id,
                    _ => {
                        let id = open_otp_gate(pool, ctx, otp, job_id).await?;
                        gate = Some((run.attempt, id));
                        id
                    }
                };
                match poll_otp_gate(pool, ctx, approval).await? {
                    OtpDecision::Pending => {}
                    OtpDecision::Approved(code) => {
                        seal_otp_answer(pool, ctx, &run, &code).await?;
                        sealed = Some(run.attempt);
                    }
                    OtpDecision::Rejected => {
                        tracing::warn!(%job_id, "walkthrough: the one-time-code gate was rejected");
                        return Err(ActionError::new(
                            409,
                            "walkthrough-otp-refused",
                            format!("otp: job {job_id}: the one-time-code gate was rejected"),
                        ));
                    }
                    OtpDecision::Expired => {
                        tracing::warn!(%job_id, "walkthrough: the one-time-code gate expired");
                        return Err(ActionError::new(
                            504,
                            "walkthrough-otp-expired",
                            format!(
                                "otp: job {job_id}: no one-time code was answered before the gate \
                                 expired"
                            ),
                        ));
                    }
                }
            }
        }

        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(step_timeout("record", job_id));
        }
        tokio::time::sleep(Duration::from_millis(POLL_INTERVAL_MS).min(left)).await;
        if Instant::now() >= deadline {
            return Err(step_timeout("record", job_id));
        }
    }
}

/// Open the approval gate a paused one-time-code challenge asks for. The description names the
/// site host and the job, never the username, the password or the code.
async fn open_otp_gate(
    pool: &PgPool,
    ctx: &HandlerCtx,
    otp: &OtpGate,
    job_id: Uuid,
) -> Result<Uuid, ActionError> {
    let expires = chrono::Utc::now() + chrono::Duration::milliseconds(otp.wait_ms as i64);
    let mut input = serde_json::Map::new();
    if let Some(project_id) = otp.parent.project_id {
        input.insert("project_id".to_owned(), json!(project_id));
    }
    if let Some(card_id) = otp.parent.card_id {
        input.insert("card_id".to_owned(), json!(card_id));
    }
    input.insert("gate".to_owned(), json!(OTP_GATE));
    input.insert("kind".to_owned(), json!("otp"));
    input.insert(
        "description".to_owned(),
        json!(format!(
            "Enter the one-time code for {} to continue the walkthrough (record job {job_id}). \
             The code is the answer to the site's two-factor challenge.",
            otp.host
        )),
    );
    // The decision writer refuses an empty note on a `requires_answer` gate, so the code is the
    // answer and there is no second channel it could drift from.
    input.insert("requires_answer".to_owned(), json!(true));
    input.insert("expires_at".to_owned(), json!(expires.to_rfc3339()));
    let output = invoke_step(pool, ctx, "otp", "approvals.request", Value::Object(input)).await?;
    output
        .get("id")
        .and_then(Value::as_str)
        .and_then(|id| Uuid::parse_str(id).ok())
        .ok_or_else(|| {
            tracing::error!(%job_id, "walkthrough: the approval gate named no id");
            ActionError::internal()
        })
}

/// One read of the gate. A rejection or expiry is the caller's typed failure; the answer note is
/// returned unchanged and must never be logged.
async fn poll_otp_gate(
    pool: &PgPool,
    ctx: &HandlerCtx,
    approval_id: Uuid,
) -> Result<OtpDecision, ActionError> {
    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, %approval_id, "walkthrough: scope the gate read");
            ActionError::internal()
        })?;
    let record = store::approval::get_approval_tx(&mut tx, ctx.tenant, approval_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %approval_id, "walkthrough: read the one-time-code gate");
            ActionError::internal()
        })?;
    let decision = match record {
        None => {
            tracing::error!(%approval_id, "walkthrough: the one-time-code gate vanished");
            let _ = tx.rollback().await;
            return Err(ActionError::internal());
        }
        Some(record) => match record.approval.status.as_str() {
            "pending" => {
                let expired = record
                    .approval
                    .expires_at
                    .is_some_and(|expires| expires <= chrono::Utc::now());
                if expired {
                    OtpDecision::Expired
                } else {
                    OtpDecision::Pending
                }
            }
            "approved" => {
                let decisions = store::approval::list_decisions_for_approvals_tx(
                    &mut tx,
                    ctx.tenant,
                    &[approval_id],
                )
                .await
                .map_err(|error| {
                    tracing::error!(%error, %approval_id, "walkthrough: read the gate's answer");
                    ActionError::internal()
                })?;
                let note = decisions
                    .iter()
                    .find(|decision| decision.decision == "approve")
                    .map(|decision| decision.note.clone())
                    .unwrap_or_default();
                OtpDecision::Approved(note)
            }
            "rejected" => OtpDecision::Rejected,
            "expired" | "voided" => OtpDecision::Expired,
            other => {
                tracing::error!(status = other, %approval_id, "walkthrough: unknown gate status");
                let _ = tx.rollback().await;
                return Err(ActionError::internal());
            }
        },
    };
    let _ = tx.rollback().await;
    Ok(decision)
}

/// Seal the person's answer under the secret name the record job declared. The pod's late fetch
/// is the same serve-and-delete byte route the session and login ride.
async fn seal_otp_answer(
    pool: &PgPool,
    ctx: &HandlerCtx,
    run: &store::runner::Run,
    code: &str,
) -> Result<(), ActionError> {
    let code = code.trim();
    if code.is_empty() {
        return Err(ActionError::new(
            422,
            "walkthrough-otp-refused",
            "otp: the gate was approved without a code",
        ));
    }
    let name = run
        .instruction
        .get("params")
        .and_then(|params| params.get("otp_secret"))
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .ok_or_else(|| {
            tracing::error!(job_id = %run.job_id, "walkthrough: the record attempt declares no otp_secret");
            ActionError::internal()
        })?;
    // The executor's strict document shape; the code itself is never logged.
    let document = json!({ "code": code }).to_string();
    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, job_id = %run.job_id, "walkthrough: scope the answer write");
            ActionError::internal()
        })?;
    match store::secret::create_secret_tx(
        &mut tx,
        ctx.tenant,
        name,
        document.as_bytes(),
        JOB_SECRET_SCOPE,
    )
    .await
    {
        Ok(_) => tx.commit().await.map_err(|error| {
            tracing::error!(%error, job_id = %run.job_id, "walkthrough: commit the answer");
            ActionError::internal()
        })?,
        // A retry after a crash may find the answer already sealed; the pod reads it once and the
        // name is the job's own, so this is the same transfer, not a second one.
        Err(store::secret::SecretError::NameTaken(_)) => {
            let _ = tx.rollback().await;
        }
        Err(error) => {
            tracing::error!(%error, job_id = %run.job_id, "walkthrough: seal the one-time code");
            return Err(ActionError::internal());
        }
    }
    Ok(())
}

/// Wait for one job to finish, reading the store between sleeps and holding nothing across them.
///
/// A succeeded job returns; a failed, dead or cancelled one is the step's typed failure; the
/// deadline is the earlier of this step's budget and the chain's, and reaching it is a timeout
/// that names the step.
async fn wait_for(
    pool: &PgPool,
    tenant: TenantId,
    job_id: Uuid,
    step: &'static str,
    failed_code: &'static str,
    deadline: Instant,
) -> Result<(), ActionError> {
    loop {
        let job = store::jobs::get(pool, tenant, job_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, %job_id, step, "walkthrough: read the job");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                tracing::error!(%job_id, step, "walkthrough: the enqueued job vanished");
                ActionError::internal()
            })?;
        match job.status.as_str() {
            "succeeded" => return Ok(()),
            "failed" | "dead" | "cancelled" => {
                let detail = job.last_error.as_deref().unwrap_or("no error was recorded");
                tracing::warn!(%job_id, step, status = %job.status, detail, "walkthrough: the step failed");
                return Err(ActionError::new(
                    502,
                    failed_code,
                    format!(
                        "{step}: job {job_id} ended {} without a result: {detail}",
                        job.status
                    ),
                ));
            }
            _ => {}
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(step_timeout(step, job_id));
        }
        tokio::time::sleep(Duration::from_millis(POLL_INTERVAL_MS).min(left)).await;
        if Instant::now() >= deadline {
            return Err(step_timeout(step, job_id));
        }
    }
}

/// The typed timeout for one leg: a `504` naming the step and the job it was waiting on.
fn step_timeout(step: &'static str, job_id: Uuid) -> ActionError {
    tracing::warn!(%job_id, step, "walkthrough: the step's deadline elapsed");
    ActionError::new(
        504,
        "walkthrough-step-timeout",
        format!("{step}: job {job_id} did not finish inside the chain's {TIMEOUT_MS} ms budget"),
    )
}

// ── the stored artefact ─────────────────────────────────────────────────────────────────

/// A job's `video/mp4` artefact, materialised as a stored tenant document.
struct StoredArtefact {
    document_id: Uuid,
}

/// Derive a succeeded job's `video/mp4` artefact and store it as an active tenant document.
///
/// The bytes already live in conveyor's own object store — the runner wrote them and the
/// dispatcher bound them to the attempt — so the document row names that object and its hash
/// rather than copying the bytes a second time.
async fn store_artefact(
    pool: &PgPool,
    ctx: &HandlerCtx,
    job_id: Uuid,
    title: &str,
    step: &'static str,
) -> Result<StoredArtefact, ActionError> {
    let run = store::runner::latest(pool, ctx.tenant, job_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, step, "walkthrough: read the job's attempt");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)?;
    let artefacts = store::runner::artefacts(pool, ctx.tenant, run.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, step, "walkthrough: read the attempt's artefacts");
            ActionError::internal()
        })?;
    let artefact = artefacts
        .iter()
        .find(|artefact| artefact.content_type == "video/mp4")
        .or_else(|| artefacts.first())
        .ok_or_else(|| {
            // A succeeded job with no stored artefact is a broken step, never an empty video.
            tracing::error!(%job_id, step, "walkthrough: the job succeeded but stored no artefact");
            ActionError::new(
                502,
                "walkthrough-artefact-missing",
                format!("{step}: job {job_id} succeeded but stored no artefact"),
            )
        })?;

    let document_id = Uuid::now_v7();
    let created_by = (!ctx.actor_id.is_nil()).then_some(ctx.actor_id);
    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, step, "walkthrough: scope the document write");
            ActionError::internal()
        })?;
    store::document::create_document_tx(
        &mut tx,
        ctx.tenant,
        &store::document::NewDocument {
            id: document_id,
            project_id: None,
            kind: "document".to_owned(),
            title: title.to_owned(),
            status: "active".to_owned(),
            object_key: Some(artefact.object_key.clone()),
            content_hash: Some(artefact.sha256.clone()),
            card_id: None,
            parent_document_id: None,
            body: None,
            external_ref: None,
            meta: json!({
                "content_type": artefact.content_type.clone(),
                "size_bytes": artefact.bytes,
                "sha256": artefact.sha256.clone(),
                "job_id": job_id,
                "action": ACTION,
                "step": step,
            }),
            publishable: false,
            category: None,
            unit: None,
            created_by,
            updated_by: created_by,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, %job_id, step, "walkthrough: write the stored document");
        ActionError::internal()
    })?;
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, %document_id, "walkthrough: commit the stored document");
        ActionError::internal()
    })?;

    Ok(StoredArtefact { document_id })
}

// ── registration ────────────────────────────────────────────────────────────────────────

fn walkthrough_input() -> schemars::Schema {
    schemars::schema_for!(WalkthroughIn)
}
fn walkthrough_output() -> schemars::Schema {
    schemars::schema_for!(WalkthroughOut)
}

fn walkthrough_spec() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed(ACTION),
        version: 1,
        kind: ActionKind::Internal,
        input: SchemaRef::Compiled(walkthrough_input),
        output: SchemaRef::Compiled(walkthrough_output),
        // It enqueues media capability jobs and reads them back.
        scopes: Cow::Borrowed(&[Scope::CapabilitiesWrite, Scope::JobsRead]),
        idempotent: false,
        timeout_ms: TIMEOUT_MS,
        effect: Effect::Spend,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints::default(),
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        // Detached: no invocation transaction is held while the chain waits (#1735 P3).
        handler: HandlerRef::Detached(walkthrough_handler),
    }
}
inventory::submit! { ActionRegistration::new(walkthrough_spec) }

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The session and login are write-only in every representation: parsing them must not make
    /// them printable, and serialising the input back out must not emit them.
    #[test]
    fn the_input_never_prints_or_emits_the_session() {
        let raw = json!({
            "html": "<p>a page</p>",
            "session": {"cookies": [{"name": "sid", "value": "cookie-secret-value"}]},
            "login": {
                "url": "https://app.example.test/login",
                "username": "alice",
                "password": "login-secret-value",
                "username_selector": "#email",
                "password_selector": "#password",
                "submit_selector": "#submit",
                "otp": {"otp_selector": "#code", "wait_ms": 30000},
            },
            "gate": {"project_id": Uuid::now_v7()},
            "publish": {"title": "A walkthrough"},
        });
        let input: WalkthroughIn =
            serde_json::from_value(raw.clone()).expect("a valid walkthrough input");
        let printed = format!("{input:?}");
        for secret in ["cookie-secret-value", "login-secret-value", "alice"] {
            assert!(
                !printed.contains(secret),
                "a Debug line printed the credential {secret:?}: {printed}"
            );
        }
        assert!(printed.contains("[redacted]"), "{printed}");
        let re_emitted = serde_json::to_string(&input).expect("serialise the input");
        for secret in ["cookie-secret-value", "login-secret-value"] {
            assert!(
                !re_emitted.contains(secret),
                "serialising the input emitted the credential {secret:?}: {re_emitted}"
            );
        }
        assert!(!re_emitted.contains("\"session\""), "{re_emitted}");
        assert!(!re_emitted.contains("\"login\""), "{re_emitted}");
        // The gate is not a secret; it stays visible so the run names its parent.
        assert!(re_emitted.contains("\"gate\""), "{re_emitted}");
    }

    fn walkthrough_with(otp: Value, gate: Option<Value>) -> Value {
        let mut raw = json!({
            "html": "<p>a page</p>",
            "login": {
                "url": "https://app.example.test/login",
                "username": "alice",
                "password": "login-secret-value",
                "username_selector": "#email",
                "password_selector": "#password",
                "submit_selector": "#submit",
                "otp": otp,
            },
        });
        if let Some(gate) = gate {
            raw["gate"] = gate;
        }
        raw
    }

    /// A TOTP login opens no approval gate: `gate` is optional and omitted, and a supplied gate
    /// is refused by field. A human-answer OTP still requires its gate parent.
    #[test]
    fn a_totp_login_needs_no_gate_and_a_human_otp_still_does() {
        let totp = json!({
            "otp_selector": "#code",
            "submit_selector": "#verify",
            "totp_secret": "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
        });
        let raw = walkthrough_with(totp.clone(), None);
        let input: WalkthroughIn =
            serde_json::from_value(raw).expect("a TOTP walkthrough input deserialises");
        let plan = Plan::parse(input).expect("a TOTP login needs no gate");
        assert!(plan.otp.is_none(), "no approval gate is planned");

        let raw = walkthrough_with(totp.clone(), Some(json!({"project_id": Uuid::now_v7()})));
        let input: WalkthroughIn = serde_json::from_value(raw).expect("the gate deserialises");
        let Err(error) = Plan::parse(input) else {
            panic!("a TOTP login opens no gate");
        };
        assert_eq!(error.status, 422);
        assert!(
            error.errors.iter().any(|field| field.field == "gate"),
            "{:?}",
            error.errors
        );

        // A malformed secret is refused by field without echoing it.
        let bad = json!({"otp_selector": "#code", "totp_secret": "NOT-BASE32-SECRET-VALUE!!"});
        let raw = walkthrough_with(bad, None);
        let input: WalkthroughIn =
            serde_json::from_value(raw).expect("the walkthrough input deserialises");
        let Err(error) = Plan::parse(input) else {
            panic!("a malformed secret is refused");
        };
        assert_eq!(error.status, 422);
        assert!(
            error
                .errors
                .iter()
                .all(|field| !field.detail.contains("NOT-BASE32-SECRET-VALUE!!")),
            "{:?}",
            error.errors
        );

        // A human-answer OTP still requires the gate parent.
        let human = json!({"otp_selector": "#code", "wait_ms": 30_000});
        let raw = walkthrough_with(human.clone(), None);
        let input: WalkthroughIn =
            serde_json::from_value(raw).expect("a human OTP input deserialises");
        let Err(error) = Plan::parse(input) else {
            panic!("a human OTP needs a gate");
        };
        assert_eq!(error.status, 422);
        assert!(
            error
                .errors
                .iter()
                .any(|field| field.field == "gate" && field.code == "missing"),
            "{:?}",
            error.errors
        );
        let raw = walkthrough_with(human, Some(json!({"project_id": Uuid::now_v7()})));
        let input: WalkthroughIn =
            serde_json::from_value(raw).expect("a gated human OTP input deserialises");
        let plan = Plan::parse(input).expect("a human OTP with a gate is valid");
        assert!(plan.otp.is_some(), "the human OTP schedules the gate");
    }

    #[test]
    fn walkthrough_accepts_180_seconds() {
        let raw = json!({
            "html": "<p>a page</p>",
            "record": {"duration_ms": 180_000},
        });
        let input: WalkthroughIn =
            serde_json::from_value(raw).expect("a walkthrough input deserialises");
        let plan = Plan::parse(input).expect("180 s is within the ten-minute ceiling");
        assert_eq!(plan.duration_ms, 180_000);
    }

    #[test]
    fn walkthrough_refuses_past_600_seconds() {
        let raw = json!({
            "html": "<p>a page</p>",
            "record": {"duration_ms": 600_001},
        });
        let input: WalkthroughIn =
            serde_json::from_value(raw).expect("a walkthrough input deserialises");
        let Err(error) = Plan::parse(input) else {
            panic!("600001 ms must be refused");
        };
        assert_eq!(error.status, 422);
        assert!(
            error
                .errors
                .iter()
                .any(|field| field.field == "record.duration_ms"
                    && field.detail.contains("100")
                    && field.detail.contains("600000")),
            "{:?}",
            error.errors
        );
    }
}
