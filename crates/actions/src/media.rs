//! The media group's toolkit: one action per capability kind, plus the probe (SPEC_V2 §11.3–11.4).
//!
//! A run never reaches a media capability directly. Each capability kind this module declares is
//! an action here; the action validates the capability's parameters and enqueues exactly one job
//! of that kind. `apps/server`'s runner dispatch turns the job into a pod, and its
//! `runner_image(kind)` lookup is the fail-closed readiness gate: a kind with no configured image
//! never dispatches, whatever this registry says.
//!
//! Four properties are deliberate:
//!
//! - **One action per kind, named exactly the kind.** The catalogue a broker binds to and the job
//!   kind the dispatcher looks up are the same string, so there is no mapping table to drift.
//! - **Closed schemas.** Every input type denies unknown fields and carries only parameters the
//!   executor reads (the handlers in `apps/media/src/browser/render.rs` and
//!   `apps/media/src/ffmpeg/`). A parameter the executor refuses, ignores, or answers as a no-op
//!   is not in the schema; a caller cannot smuggle it past the broker.
//! - **Effects are declared, not inferred from the verb.** The four measuring kinds are `read`;
//!   the four that produce an artefact are `write`.
//! - **The probe is the catalogue.** `media.capabilities` reads this process's own registry, so it
//!   cannot list a kind this build does not declare, or disagree about an effect class.
//!
//! Idempotency is the store's, not a wider claim: `store::jobs::enqueue_tx` dedupes on
//! `(tenant, kind, dedupe_key)` among live rows. Every action derives the key from the SHA-256 of
//! the canonical job payload, so a replay while the first job is still pending or running returns
//! that job instead of racing it with a second worker. The store keeps no history beyond the live
//! row, so a call after the job has finished starts a new job; `idempotent = true` declares exactly
//! the live-window coalescing that is implemented.

use conveyor_domain::runner::{Input, JobEnvelope, Limits, Output};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, sha256_hex};

/// The probe: no job, no effect on tenant state.
pub const CAPABILITIES: &str = "media.capabilities";

/// `media.capabilities` takes nothing, and refuses a caller who sends anything.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CapabilitiesIn {}

/// The browser kind — an HTML document to a PDF or a PNG.
pub const RENDER_HTML: &str = "media.render_html";
/// `media.render_mermaid` — Mermaid source to one static SVG document (CONTENT WP2, conveyor#2943).
pub const RENDER_MERMAID: &str = "media.render_mermaid";
/// The pinned `@mermaid-js/mermaid-cli` version installed in the browser image (AD6).
pub const MERMAID_CLI_VERSION: &str = "11.4.2";
/// The renderer name recorded on every Mermaid render and figure plan.
pub const MERMAID_RENDERER_NAME: &str = "@mermaid-js/mermaid-cli";
/// The default Mermaid SVG width when the source/SVG names none.
pub const MERMAID_DEFAULT_WIDTH: u32 = 960;
/// The default Mermaid SVG height when the source/SVG names none.
pub const MERMAID_DEFAULT_HEIGHT: u32 = 600;
/// Shots to one encoded video.
pub const COMPILE_VIDEO: &str = "media.compile_video";
/// Poster frames from a video.
pub const THUMBNAIL: &str = "media.thumbnail";
/// Audio clips joined into one track.
pub const CONCAT_AUDIO: &str = "media.concat_audio";
/// What a file is, before anything is decided about it.
pub const PROBE_VIDEO: &str = "media.probe_video";
/// The reference's own video measurements.
pub const ANALYZE_VIDEO: &str = "media.analyze_video";
/// The reference's own audio measurements.
pub const ANALYZE_AUDIO: &str = "media.analyze_audio";
/// Text out of an image.
pub const OCR: &str = "media.ocr";
/// A deliverable assembled from explicit shot definitions.
pub const PRODUCE_VIDEO: &str = "media.produce_video";
/// A browser page stepped through virtual time and encoded into a video.
pub const RECORD_BROWSER: &str = "media.record_browser";
/// Crawl an app's pages through a browser and archive a screenshot of each.
pub const INSPECT_APP: &str = "media.inspect_app";
/// Browser QA across a page path set and viewport matrix (CONTENT WP3, conveyor#2942).
pub const QA_PAGE: &str = conveyor_media::browser::qa_page::KIND;
/// The one work-directory name `media.record_browser` resolves its session to.
///
/// The session is a write-only payload sealed into the tenant secret store; the job carries only
/// the secret's NAME (`session_secret`), and the byte route opens and deletes the row as the pod
/// materialises `inputs/<name>`. The cookie payload itself never enters the job params, the
/// action's schema, the document store or a log line (#1802 P1, owner decision 2026-12-07).
pub const SESSION_DOCUMENT: &str = "session.storage-state.json";
/// The reserved prefix of the generated secret a session payload is sealed under.
///
/// Every request gets its own name (`media.session.<uuid>`); the row exists only for the
/// enqueue→materialise transfer and is deleted by the byte route. A recording that never
/// dispatches leaves a **sealed** row behind: the store has no expiry, no route reveals a value,
/// and an operator can find (`scope = "job"`) and delete it by name with `secrets.delete`.
pub const SESSION_SECRET_PREFIX: &str = "media.session.";
/// The one work-directory name a `media.record_browser` login is resolved to.
///
/// The login (username, password and the selectors the executor drives) is a write-only payload
/// sealed exactly like the session: the job carries only the secret's NAME (`login_secret`), and
/// the byte route opens and deletes the row as the pod materialises `inputs/<name>`. The
/// credentials never enter the job params, the action's schema, the document store or a log line
/// (owner requirement 2026-12-10: real sites with real authentication).
pub const LOGIN_DOCUMENT: &str = "login.json";
/// The reserved prefix of the generated secret a login payload is sealed under.
///
/// Every request gets its own name (`media.login.<uuid>`); the row exists only for the
/// enqueue→materialise transfer and is deleted by the byte route, so the credentials live for one
/// job. Like a session row, a login that never dispatches is left **sealed** (`scope = "job"`) and
/// an operator can delete it by name.
pub const LOGIN_SECRET_PREFIX: &str = "media.login.";
/// The one work-directory name a `media.record_browser` one-time code is resolved to.
///
/// The code is the answer to a site's 2FA challenge. It crosses exactly like the login — a sealed
/// job secret whose name only enters the job — but it is sealed LATER: the action reserves the
/// name (`otp_secret`) at enqueue with no row, the pod reports `awaiting_otp`, a person answers
/// the approval gate, and the composer seals the answer under the reserved name. The pod's late
/// read is the same serve-and-delete route, so the code lives for one read, is never a job
/// parameter and never a tenant document (#2109, owner requirement 2026-12-10).
pub const OTP_DOCUMENT: &str = "otp.json";
/// The reserved prefix of the generated secret name an OTP answer is sealed under.
///
/// Every request gets its own name (`media.otp.<uuid>`); it is generated and declared at enqueue
/// but the row does not exist until the answer is sealed. An answer nobody collects is a sealed
/// `scope = "job"` row an operator can find and delete by name, exactly like a session.
pub const OTP_SECRET_PREFIX: &str = "media.otp.";
/// The longest a pod may wait for a person's one-time code, in milliseconds.
///
/// The default runner wall clock is 900 s (`apps/server/src/runner_dispatch.rs`), and the wait is
/// capped strictly inside it so an unanswered challenge fails the job typed (`otp_timeout`)
/// instead of wedging it. The executor enforces the same bound on the login document
/// (`apps/media/src/browser/record.rs`).
pub const OTP_WAIT_MAX_MS: u64 = 600_000;
/// The furthest a `wait_until` timestamp may schedule a job ahead, in seconds (7 days).
///
/// The action holds the job in the queue with `run_after`; a typo more than a week out would park
/// it invisibly, so anything beyond this bound is refused with a field-scoped `wait_until` error.
pub const WAIT_UNTIL_MAX_AHEAD_SECS: i64 = 7 * 24 * 60 * 60;

/// Parse and validate the optional `wait_until` RFC 3339 timestamp against an injected clock.
///
/// Refuses a malformed timestamp, a time at or before `now`, and a time more than
/// [`WAIT_UNTIL_MAX_AHEAD_SECS`] ahead; every refusal is field-scoped to `wait_until`.
///
/// This is the pure half of the action's `parse_wait_until` wrapper: production passes
/// `Utc::now()`, while tests pass a mocked clock instant so the boundary and the scheduled window
/// are deterministic.
pub fn parse_wait_until_at(
    raw: Option<&str>,
    now: chrono::DateTime<chrono::Utc>,
) -> Result<Option<chrono::DateTime<chrono::Utc>>, ActionError> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    let parsed = chrono::DateTime::parse_from_rfc3339(raw.trim()).map_err(|_| {
        invalid(
            "wait_until",
            "must be an RFC 3339 timestamp, for example 2026-12-15T12:00:00Z",
        )
    })?;
    let at = parsed.with_timezone(&chrono::Utc);
    if at <= now {
        return Err(invalid("wait_until", "must be in the future"));
    }
    if at - now > chrono::Duration::seconds(WAIT_UNTIL_MAX_AHEAD_SECS) {
        return Err(invalid("wait_until", "must be at most 7 days ahead"));
    }
    Ok(Some(at))
}

/// Parse and validate the optional `wait_until` RFC 3339 timestamp against the real clock.
///
/// Refuses a malformed timestamp, a time in the past, and a time more than
/// [`WAIT_UNTIL_MAX_AHEAD_SECS`] ahead; every refusal is field-scoped to `wait_until`.
fn parse_wait_until(
    raw: Option<&str>,
) -> Result<Option<chrono::DateTime<chrono::Utc>>, ActionError> {
    parse_wait_until_at(raw, chrono::Utc::now())
}
/// The secret scope of a job-transfer secret, distinct from tenant credentials.
const SESSION_SECRET_SCOPE: &str = "job";
/// A native Gherkin feature executed against one page.
pub const RUN_GHERKIN: &str = "media.run_gherkin";
/// A timeline-derived render plan executed as segments, joined and mastered (M5V W5).
pub const RENDER_TIMELINE: &str = "media.render_timeline";
/// One segment of a render plan, so a one-clip edit re-renders only the changed segment.
pub const RENDER_SEGMENT: &str = "media.render_segment";
/// The caption track exported as an SRT or WebVTT sidecar.
pub const EXPORT_CAPTIONS: &str = "media.export_captions";
/// The per-source editing proxy (M5V W6, video-editor-design §6.3/§7.6).
///
/// It is an executor kind, deliberately **not** a public `media.*` action: its input is produced
/// by `studio.media_import`, and the studio's own authorization already ran before the row
/// exists. `media.capabilities` lists it so the probe cannot disagree with the runner.
pub const PROXY: &str = "media.proxy";
/// Peak data for audio scrubbing (M5V W6, video-editor-design §6.3/§7.6).
pub const WAVEFORM: &str = "media.waveform";

/// The executor kinds that have no public action of their own.
///
/// §6.3 is explicit: `media.proxy` and `media.waveform` are job kinds the studio's actions
/// enqueue, not actions a caller invokes. They are still this build's capabilities, so the probe
/// lists them and [`declared_outputs`] names their artefact; the registry does not carry them.
pub const EXECUTOR_ONLY_KINDS: [&str; 2] = [PROXY, WAVEFORM];
/// The fixed report `media.run_gherkin` writes. A failed scenario fails the job; the runner
/// uploads the report even then (it is the failure's durable detail), so the artefact alone is not
/// the verdict — a succeeded attempt carrying it means every selected scenario passed.
pub const GHERKIN_REPORT: &str = "report.json";

/// Every kind this module publishes, in the order the group's evidence names them.
///
/// `media.mux_video` lives in [`crate::media_mux`] because it was delivered alongside a
/// concurrent edit of this file (#1802 P4); it is still one of this group's job kinds, so the
/// probe's test names it here.
pub const KINDS: [&str; 19] = [
    RENDER_HTML,
    RENDER_MERMAID,
    COMPILE_VIDEO,
    THUMBNAIL,
    CONCAT_AUDIO,
    PROBE_VIDEO,
    ANALYZE_VIDEO,
    ANALYZE_AUDIO,
    OCR,
    PRODUCE_VIDEO,
    RECORD_BROWSER,
    RUN_GHERKIN,
    RENDER_TIMELINE,
    RENDER_SEGMENT,
    EXPORT_CAPTIONS,
    crate::media_mux::MUX_VIDEO,
    INSPECT_APP,
    crate::media_selectors::ACTION,
    QA_PAGE,
];

/// `media.generate_image` — the one capability served by an external model host rather than by the
/// media executor (#174).
///
/// It lives outside [`KINDS`] on purpose: `KINDS` are the job kinds the executor dispatches, and this
/// one has no executor envelope and no job row — the engine calls media-1's MOSS-Image host directly
/// and stores the render. It is still a capability this service advertises, so `capabilities()` lists
/// it (the probe reads the registry, not this list).
pub const GENERATE_IMAGE: &str = "media.generate_image";

/// `media.generate_svg` — the SVG host's one capability, served directly like the image host's
/// (#1746). No executor envelope, no job row: the engine calls the host and stores the SVG.
pub const GENERATE_SVG: &str = "media.generate_svg";

/// `media.generate_video` — the v1 video-provider transport served directly by the engine
/// (submit, bounded poll, stored clip; conveyor#1725 S10). It has no executor envelope or job
/// row, and it spends the tenant's money.
pub const GENERATE_VIDEO: &str = "media.generate_video";

/// `media.jeveration_text_to_image` — the Jeveration model host's text-to-image capability,
/// served directly like the image host's. No executor envelope, no job row: the engine calls the
/// tenant-registered host and stores the PNG.
pub const JEVERATION_TEXT_TO_IMAGE: &str = "media.jeveration_text_to_image";

/// The capability kinds [`KINDS`] does not cover: declared here so the probe's test can name them.
///
/// `media.transcribe` joins `media.generate_image`: both are served directly by an external model
/// host rather than by an executor job, and both spend the tenant's money instead of writing the
/// store alone (#173). `media.generate_svg` is the third (#1746). `media.captions` is the fourth
/// (#1819): the engine calls the ASR host, maps its segments onto the shot windows and stores the
/// export — again no executor envelope and no job row. `media.generate_video` is the fifth
/// (#1725 S10). `media.jeveration_text_to_image` is the sixth.
pub const DIRECT_KINDS: [&str; 6] = [
    GENERATE_IMAGE,
    "media.transcribe",
    GENERATE_SVG,
    crate::captions::ACTION,
    GENERATE_VIDEO,
    JEVERATION_TEXT_TO_IMAGE,
];

/// The kinds that produce an artefact. The other four only measure.
pub const WRITE_KINDS: [&str; 15] = [
    RENDER_HTML,
    RENDER_MERMAID,
    COMPILE_VIDEO,
    THUMBNAIL,
    CONCAT_AUDIO,
    PRODUCE_VIDEO,
    RECORD_BROWSER,
    RUN_GHERKIN,
    RENDER_TIMELINE,
    RENDER_SEGMENT,
    EXPORT_CAPTIONS,
    crate::media_mux::MUX_VIDEO,
    INSPECT_APP,
    crate::media_selectors::ACTION,
    QA_PAGE,
];

/// The kinds served directly (no executor envelope, no job row) that **write** the store without
/// spending the tenant's money: `media.generate_deck` renders a PPTX and stores it as a document.
///
/// [`DIRECT_KINDS`] are the direct kinds that call an external model host and therefore spend;
/// these write alone. `media.verify_recording` (#2935) validates a recording and stores its
/// findings. Both are listed by the probe because it reads the registry, not [`KINDS`].
pub const STORED_KINDS: [&str; 5] = [
    crate::deck::GENERATE_DECK,
    crate::media_image::PREPARE_IMAGE,
    crate::produce::static_insert::CAPTURE_ACTION,
    crate::produce::static_insert::RENDER_ACTION,
    crate::media_verify_recording::ACTION,
];

/// `produce.demo_film` — the detached composed demo-film action (#2711 U2/P2). It spends the
/// tenant's money (narration synthesis and media jobs), and the media probe advertises it beside
/// the timeline actions it composes.
pub const DEMO_FILM_KIND: &str = "produce.demo_film";

/// The non-`media.*` kinds the media probe advertises alongside its own.
pub const COMPOSED_KINDS: [&str; 1] = [DEMO_FILM_KIND];

/// One dispatch plus the single infrastructure retry the runner ledger allows.
const MAX_ATTEMPTS: i32 = 2;

/// The page-segmentation modes the OCR executor serves (`apps/media/src/ffmpeg/ocr.rs`).
const OCR_PSM: [u32; 6] = [3, 6, 7, 11, 12, 13];

/// The languages the OCR image installs.
const OCR_LANGS: [&str; 1] = ["eng"];

/// The runner input name the run's attached music bed is downloaded to
/// (`<work_dir>/inputs/music`). Reserved: a caller-named `music` document is refused, because
/// the bed is resolved from the tenant's attachment, never from a caller-named file.
const MUSIC_INPUT: &str = "music";

fn invalid(field: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: "invalid_value".into(),
        detail: detail.into(),
    }])
}

/// Every declared artefact name must be one `runner_artefact.name` can hold.
///
/// The database CHECK `runner_artefact_name_format` accepts only
/// `^[a-z][a-z0-9_.-]{0,63}$` (`migrations/0041_runner.sql`), and the pod upload route validates
/// the same rule. Refusing a bad declaration here is a field-scoped 422 before any job row exists,
/// instead of a 500 the first time the executor uploads the file.
fn validate_declared_output_names(outputs: &[Output]) -> Result<(), ActionError> {
    for output in outputs {
        if !conveyor_domain::runner::artefact_name_is_well_formed(&output.name) {
            return Err(invalid(
                "outputs",
                format!(
                    "declared artefact name {:?} must match {} (the runner_artefact name format)",
                    output.name,
                    conveyor_domain::runner::ARTEFACT_NAME_RULE
                ),
            ));
        }
    }
    Ok(())
}

/// The typed refusal code for a headed recording request, shared with the executor
/// (`apps/media/src/browser/record.rs::code::HEADFUL`). Owner decision 2026-12-17 narrowed #2438
/// to this typed refusal instead of implementing a window.
const HEADFUL_REFUSAL: &str = "headful_not_supported";

/// A field-scoped refusal carrying a stable typed code rather than the generic `invalid_value`.
fn refused_field(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// A bare file name: what the executor may place directly in its work or output directory.
///
/// The executors resolve names inside the job's own directories; accepting a path separator here
/// would turn the broker into a way to name a file the job was never given.
fn require_file_name(field: &str, value: &str) -> Result<(), ActionError> {
    if value.is_empty()
        || value.len() > 128
        || value == "."
        || value == ".."
        || !value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | '-')
        })
    {
        return Err(invalid(
            field,
            "must match ^[A-Za-z0-9_.-]+$ and be at most 128 characters",
        ));
    }
    Ok(())
}

/// An input the executor reads from its work directory: a bare name, or the `inputs/<name>` path
/// the runner downloads a declared input to.
fn require_input_name(field: &str, value: &str) -> Result<(), ActionError> {
    match value.strip_prefix("inputs/") {
        Some(leaf) => require_file_name(field, leaf),
        None => require_file_name(field, value),
    }
}

/// A media source reference. `concat_audio` and `thumbnail` strip a `file://` prefix and refuse a
/// remote URL by name; the other kinds take a work-directory path directly.
fn require_media_source(field: &str, value: &str) -> Result<(), ActionError> {
    if value.starts_with("http://") || value.starts_with("https://") {
        return Err(invalid(
            field,
            "a media job has no network egress; pass a file in the job's work directory",
        ));
    }
    require_input_name(field, value.strip_prefix("file://").unwrap_or(value))
}

/// The largest body this build accepts for one media artefact.
///
/// `runner/v1` makes the executor check its own `Output.max_bytes` and the route check the same
/// number again, so this is the one place a kind's ceiling is chosen. 256 MiB is the ceiling the
/// compress/record kinds were captured with; a kind that can exceed it must say so here.
const MAX_ARTEFACT_BYTES: i64 = 256 * 1024 * 1024;

/// The runner limits a media job declares, restated from
/// `apps/server/src/runner_dispatch.rs::default_limits`.
///
/// A payload that declares `limits` must state every one of them, so a media envelope cannot
/// declare only `max_output_bytes` and leave the rest at a zero the executor would read as
/// "unbounded". These three mirror the dispatcher's defaults and every non-heavy kind declares
/// them; a heavy ffmpeg kind ([`heavy_kind`]) declares the `HEAVY_*` caps instead. The output
/// total is widened in both cases, to cover the whole declared artefact set.
const JOB_CPU_MILLIS: u32 = 500;
/// `runner_dispatch::default_limits`' memory default, restated.
const JOB_MEMORY_BYTES: i64 = 512 * 1024 * 1024;
/// `runner_dispatch::default_limits`' wall-clock default, restated.
const JOB_WALL_SECS: i64 = 900;

/// The limits the ffmpeg render kinds declare instead of the dispatcher defaults.
///
/// Measured 2026-12-13 on the runner node: a render job was memcg-OOM-killed with `task=ffmpeg` and
/// `anon-rss 517752 kB`, already past the 512 MiB `JOB_MEMORY_BYTES` default before the render
/// finished. 2 GiB is the first cap with headroom for a 1080p two-segment render; the CPU and
/// wall-clock caps rise with it so the runner does not kill a render the larger memory allows.
const HEAVY_CPU_MILLIS: u32 = 2000;
const HEAVY_MEMORY_BYTES: i64 = 2 * 1024 * 1024 * 1024;
const HEAVY_WALL_SECS: i64 = 1800;

/// The media kinds whose executor runs ffmpeg over whole segments and therefore needs `HEAVY_*`.
///
/// The runner's defaults cap every job at 512 MiB. A timeline render decodes and concatenates
/// every segment, and a segment/compile/produce render re-encodes a whole stream; ffmpeg's frame
/// buffers for that work do not fit the default (measured `anon-rss 517752 kB`, 2026-12-13).
/// Probe, analysis and OCR kinds keep the dispatcher defaults.
fn heavy_kind(kind: &str) -> bool {
    kind == RENDER_TIMELINE
        || kind == RENDER_SEGMENT
        || kind == COMPILE_VIDEO
        || kind == PRODUCE_VIDEO
}

/// The CPU cap of a kind that starts Chromium.
const BROWSER_CPU_MILLIS: u32 = 1000;
/// The memory cap of a kind that starts Chromium.
///
/// Measured 2026-12-28 on the runner node: `media.run_gherkin` pods were memcg-OOM-killed with
/// `task=chromium` at the 512 MiB default. The pod's memory request equals this limit
/// (`crates/runner/src/spec.rs`), so the scheduler reserves it before a browser starts.
pub(crate) const BROWSER_MEMORY_BYTES: i64 = 2 * 1024 * 1024 * 1024;

/// The kinds whose executor starts Chromium: exactly what the browser image implements, so a new
/// browser kind cannot be left at the 512 MiB default.
fn browser_kind(kind: &str) -> bool {
    conveyor_media::browser::KINDS.contains(&kind)
}

/// The typed envelope the runner dispatch reads: the params, the inputs and the closed output set.
///
/// `JobEnvelope` is the SAME type `apps/server/src/runner_dispatch.rs::instruction_for`
/// deserializes, so a key cannot be written here and ignored there (the #185 defect: `params` went
/// out, `inputs`/`outputs` never did). The byte lists are always serialized, empty included, so the
/// dispatcher sees a declared empty set rather than an absent key.
///
/// The declared `limits` carry a `max_output_bytes` covering the WHOLE declared output set, not
/// one artefact: `media.render_timeline` declares the final render plus a `segment-<index>.mp4` per
/// segment, and the dispatcher refuses a job whose declared total exceeds `max_output_bytes`
/// (`crates/domain/src/runner.rs`). With every artefact at `MAX_ARTEFACT_BYTES`, the total is the
/// sum of the declared set — one artefact's worth when the set is empty, so an empty declaration
/// still states the same ceiling it was built with.
fn job_payload(kind: &str, params: Value, inputs: Vec<Input>, outputs: Vec<Output>) -> JobEnvelope {
    let max_output_bytes = MAX_ARTEFACT_BYTES.saturating_mul(outputs.len().max(1) as i64);
    let (cpu_millis, memory_bytes, wall_secs) = if heavy_kind(kind) {
        (HEAVY_CPU_MILLIS, HEAVY_MEMORY_BYTES, HEAVY_WALL_SECS)
    } else if browser_kind(kind) {
        (BROWSER_CPU_MILLIS, BROWSER_MEMORY_BYTES, JOB_WALL_SECS)
    } else {
        (JOB_CPU_MILLIS, JOB_MEMORY_BYTES, JOB_WALL_SECS)
    };
    JobEnvelope {
        params: Some(params),
        inputs,
        outputs,
        limits: Some(Limits {
            cpu_millis,
            memory_bytes,
            wall_secs,
            max_output_bytes,
        }),
        correlation_id: None,
    }
}

/// Resolve the caller's `documents` map into `runner/v1` inputs.
///
/// A document must be `active` and carry bytes — the same three conditions
/// `crate::documents::actions::fetch_bytes` enforces, because the route the pod then calls applies
/// them again and a job that starts only to fail `404` on its first download is worse than a 400
/// here. The hash is the document's own, so the executor can refuse a download that does not
/// match before it renders anything.
async fn declared_inputs(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    documents: Option<std::collections::BTreeMap<String, Uuid>>,
) -> Result<Vec<Input>, ActionError> {
    let Some(documents) = documents else {
        return Ok(Vec::new());
    };
    let mut inputs = Vec::with_capacity(documents.len());
    for (name, document_id) in documents {
        require_input_name("documents", &name)?;
        let record = store::document::get_document_tx(&mut *tx, tenant, document_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, %document_id, "media: read the input document");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                invalid(
                    "documents",
                    "names a document this tenant does not have, or that has no bytes",
                )
            })?;
        let (hash, content_type) = match (record.status.as_str(), record.object_key.as_deref()) {
            ("active", Some(_)) => (
                record
                    .content_hash
                    .clone()
                    .ok_or_else(ActionError::internal)?,
                record
                    .meta
                    .get("content_type")
                    .and_then(Value::as_str)
                    .unwrap_or("application/octet-stream")
                    .to_owned(),
            ),
            _ => {
                return Err(invalid(
                    "documents",
                    "names a document that is not active or has no stored bytes",
                ));
            }
        };
        let bytes = record
            .meta
            .get("size_bytes")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        inputs.push(Input {
            name,
            document_id,
            sha256: hash,
            content_type,
            bytes,
        });
    }
    Ok(inputs)
}

/// One artefact a kind writes, as the executor will name it in `out_dir`.
#[derive(Debug)]
struct Declared {
    name: String,
    content_type: &'static str,
}

/// What a kind writes, derived from the params the executor will receive.
///
/// Every arm mirrors a specific executor line; the name must match byte for byte or the executor
/// fails `output_missing` after doing the work. A kind that legitimately writes nothing returns
/// an empty set, and the reason is stated — `outputs: []` is always a decision here.
fn declared_outputs(kind: &str, params: &Value) -> Vec<Declared> {
    let text = |field: &str| params.get(field).and_then(Value::as_str);
    match kind {
        // browser/mermaid.rs writes `{name}.svg`, name `diagram`.
        RENDER_MERMAID => vec![Declared {
            name: format!("{}.svg", text("name").unwrap_or("diagram")),
            content_type: "image/svg+xml",
        }],
        // browser/render.rs:78 — `format!("{name}.{format}")`, name `render`, format `pdf`.
        RENDER_HTML => {
            let name = text("name").unwrap_or("render");
            let format = text("format").unwrap_or("pdf");
            let content_type = if format == "png" {
                "image/png"
            } else {
                "application/pdf"
            };
            vec![Declared {
                name: format!("{name}.{format}"),
                content_type,
            }]
        }
        // ffmpeg/compile.rs:92 — `DEFAULT_NAME = "compile.mp4"`, the param verbatim otherwise.
        COMPILE_VIDEO => vec![Declared {
            name: text("name").unwrap_or("compile.mp4").to_owned(),
            content_type: "video/mp4",
        }],
        // browser/produce.rs:1892 reads `params.name`, which ProduceVideoIn never emits, so the
        // artefact is always its DEFAULT_NAME.
        PRODUCE_VIDEO => vec![Declared {
            name: "produce.mp4".to_owned(),
            content_type: "video/mp4",
        }],
        // browser/record.rs `output_name`: `<base>.<ext>` where the base is `part_id` (or
        // `recording`), an already-known media suffix stripped, and the extension is the chosen
        // container (`recording_config.output_format` wins over top-level `output_format`,
        // default `mp4`). Legacy screen-capture steps (`capture_id`, no `kind`) write
        // `<capture_id>.png` and, with `record_clips`, `<capture_id>.mp4`; live steps declare
        // their `screenshot` (`<name>.png` plus `<stem>.mp4` with `record_clips`) and
        // `capture_document` (`<name>.html`) files.
        RECORD_BROWSER => {
            let base_raw = text("part_id").unwrap_or("recording");
            let format = params
                .get("recording_config")
                .and_then(|config| config.get("output_format"))
                .and_then(Value::as_str)
                .or_else(|| params.get("output_format").and_then(Value::as_str))
                .unwrap_or("mp4");
            let (extension, content_type) = match format {
                "webm" => ("webm", "video/webm"),
                "gif" => ("gif", "image/gif"),
                _ => ("mp4", "video/mp4"),
            };
            let lowered = base_raw.to_ascii_lowercase();
            let base = [".mp4", ".webm", ".gif"]
                .iter()
                .find(|suffix| lowered.ends_with(**suffix))
                .map(|suffix| &base_raw[..base_raw.len() - suffix.len()])
                .unwrap_or(base_raw);
            let name = format!("{base}.{extension}");
            let mut declared = vec![Declared { name, content_type }];
            let record_clips = params
                .get("record_clips")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            if let Some(steps) = params.get("steps").and_then(Value::as_array) {
                for step in steps {
                    if step.get("kind").is_none() {
                        if let Some(capture_id) = step.get("capture_id").and_then(Value::as_str) {
                            declared.push(Declared {
                                name: format!("{capture_id}.png"),
                                content_type: "image/png",
                            });
                            if record_clips {
                                declared.push(Declared {
                                    name: format!("{capture_id}.mp4"),
                                    content_type: "video/mp4",
                                });
                            }
                        }
                        continue;
                    }
                    match step.get("kind").and_then(Value::as_str) {
                        Some("screenshot") => {
                            if let Some(raw) = step.get("name").and_then(Value::as_str) {
                                let png_name = if raw.to_ascii_lowercase().ends_with(".png") {
                                    raw.to_owned()
                                } else {
                                    format!("{raw}.png")
                                };
                                declared.push(Declared {
                                    name: png_name,
                                    content_type: "image/png",
                                });
                                if record_clips {
                                    let stem = if raw.to_ascii_lowercase().ends_with(".png") {
                                        &raw[..raw.len() - 4]
                                    } else {
                                        raw
                                    };
                                    declared.push(Declared {
                                        name: format!("{stem}.mp4"),
                                        content_type: "video/mp4",
                                    });
                                }
                            }
                        }
                        // browser/record.rs (record_live) and browser/gherkin.rs both write a
                        // `capture_document` step to `<out_dir>/<name>.html` via
                        // `poll::write_capture` (`capture_file_name`).
                        Some("capture_document") => {
                            if let Some(raw) = step.get("name").and_then(Value::as_str) {
                                let name = if raw.to_ascii_lowercase().ends_with(".html") {
                                    raw.to_owned()
                                } else {
                                    format!("{raw}.html")
                                };
                                declared.push(Declared {
                                    name,
                                    content_type: "text/html",
                                });
                            }
                        }
                        _ => {}
                    }
                }
            }
            declared
        }
        // browser/gherkin.rs writes the per-scenario report to `report.json`; a failing scenario
        // now fails the job, so this fixed file is the run's durable verdict. The per-scenario
        // screenshots/traces stay undeclared: their names are not enumerable up front and they
        // are optional debug files. When `video` is requested the executor also writes
        // `video.mp4`, and each `I capture document "<name>"` step writes `<name>.html`.
        RUN_GHERKIN => {
            let mut declared = vec![Declared {
                name: GHERKIN_REPORT.to_owned(),
                content_type: "application/json",
            }];
            if params
                .get("video")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                declared.push(Declared {
                    name: "video.mp4".to_owned(),
                    content_type: "video/mp4",
                });
            }
            if let Some(feature) = params.get("feature").and_then(Value::as_str) {
                for line in feature.lines() {
                    let lowered = line.to_ascii_lowercase();
                    let mut search_from = 0usize;
                    while let Some(relative) = lowered[search_from..].find("capture document \"") {
                        let name_start = search_from + relative + "capture document \"".len();
                        let Some(close) = lowered[name_start..].find('"') else {
                            break;
                        };
                        let name = &line[name_start..name_start + close];
                        if !name.is_empty() {
                            let file = if name.to_ascii_lowercase().ends_with(".html") {
                                name.to_owned()
                            } else {
                                format!("{name}.html")
                            };
                            declared.push(Declared {
                                name: file,
                                content_type: "text/html",
                            });
                        }
                        search_from = name_start + close + 1;
                    }
                }
            }
            declared
        }
        // `verify.command` writes the same per-scenario report for a non-browser command; the
        // kind is registered in `crate::scenario_executor` as the second executor (conveyor#1693).
        crate::verify::VERIFY_COMMAND => vec![Declared {
            name: crate::verify::VERIFY_REPORT.to_owned(),
            content_type: "application/json",
        }],
        // timeline/mod.rs: the final render is `settings.name` (default `render.mp4`). The
        // executor ALSO writes one `segment-<index>.mp4` per plan segment into `out_dir`, but the
        // segment list lives in the plan document, not in these closed params;
        // [`plan_segment_outputs`] appends those declarations at enqueue time (§6.2/§6.6).
        RENDER_TIMELINE => vec![Declared {
            name: params
                .get("settings")
                .and_then(|settings| settings.get("name"))
                .and_then(Value::as_str)
                .unwrap_or("render.mp4")
                .to_owned(),
            content_type: "video/mp4",
        }],
        // timeline/segment.rs: `segment-<index>.mp4`, derived from the segment the job carries.
        RENDER_SEGMENT => vec![Declared {
            name: format!(
                "segment-{}.mp4",
                params
                    .get("segment")
                    .and_then(|segment| segment.get("index"))
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
            ),
            content_type: "video/mp4",
        }],
        // timeline/mod.rs: `captions.<format>`.
        EXPORT_CAPTIONS => vec![Declared {
            name: format!("captions.{}", text("format").unwrap_or("srt")),
            content_type: if text("format") == Some("vtt") {
                "text/vtt"
            } else {
                "application/x-subrip"
            },
        }],
        // ffmpeg/proxy.rs: one cached `proxy.mp4` per source.
        PROXY => vec![Declared {
            name: "proxy.mp4".to_owned(),
            content_type: "video/mp4",
        }],
        // ffmpeg/waveform.rs: one cached `waveform.json` per source.
        WAVEFORM => vec![Declared {
            name: "waveform.json".to_owned(),
            content_type: "application/json",
        }],
        // apps/media's browser crawler archives one `screenshots.zip` for every run: the job
        // always writes it, so it is always declared. The runner refuses a declared-but-missing
        // output, and a crawl's individual screen count is unknown at enqueue; one fixed archive
        // name is the honest declaration.
        INSPECT_APP => vec![Declared {
            name: "screenshots.zip".to_owned(),
            content_type: "application/zip",
        }],
        // browser/qa_page.rs writes the deterministic report and the screenshots archive.
        QA_PAGE => vec![
            Declared {
                name: conveyor_media::browser::qa_page::REPORT_NAME.to_owned(),
                content_type: "application/json",
            },
            Declared {
                name: conveyor_media::browser::qa_page::SCREENSHOTS_NAME.to_owned(),
                content_type: "application/zip",
            },
        ],
        // media_selectors.rs writes the selector corpus, the browser-pass document and one
        // screenshot per requested scene/page id; action and executor share one name derivation.
        crate::media_selectors::ACTION => crate::media_selectors::declared_outputs(params)
            .into_iter()
            .map(|(name, content_type)| Declared { name, content_type })
            .collect(),
        // ⛔ NOT DECLARED, with the reason, because a silent `[]` is how an artefact goes missing:
        //
        // `media.thumbnail` and `media.concat_audio` write under `{namespace}/` (thumbnail.rs:88,
        // concat.rs:173) and `POST /api/jobs/{id}/outputs/{name}` is ONE path segment, so no route
        // can carry that name. `media.probe_video`, `media.analyze_video`, `media.analyze_audio`
        // and `media.ocr` write no artefact at all — their answer IS the result document.
        // Flattening the first two is a follow-up unit; see the deviation table in #185.
        _ => Vec::new(),
    }
}

/// Whether `name` is one of the per-segment artefact names a `media.render_timeline` job writes
/// (`segment-<index>.mp4`, from `apps/media/src/timeline/segment.rs::segment_name`).
///
/// The final render and the segment artefacts share one `out_dir`, so a final output named like a
/// segment would overwrite that segment before the runner reads it. Both output-name validators
/// refuse the reserved shape.
pub(crate) fn is_segment_artefact_name(name: &str) -> bool {
    name.strip_prefix("segment-")
        .and_then(|rest| rest.strip_suffix(".mp4"))
        .is_some_and(|index| {
            !index.is_empty() && index.chars().all(|character| character.is_ascii_digit())
        })
}

/// The per-segment artefacts a `media.render_timeline` job writes, read from the plan document.
///
/// The executor writes `segment-<index>.mp4` into `out_dir` for every plan segment (a rendered
/// one directly, a cache hit by copying its `cached-<key>.mp4` input), and the runner stores only
/// what the instruction declares. The indices are not in the params — the executor's
/// `RenderTimelineParams` denies unknown fields and §6.3 closes that set — so the action reads
/// the plan document it already requires as the reserved `plan` input and declares one artefact
/// per segment. The plan's `index` is what the executor names the file with, so the names match
/// byte for byte; a segment list the action cannot read is refused here rather than surfacing as
/// the executor's `output_missing` after the whole render.
async fn plan_segment_outputs(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    kind: &str,
    params: &Value,
) -> Result<Vec<Declared>, ActionError> {
    if kind != RENDER_TIMELINE {
        return Ok(Vec::new());
    }
    let plan_id = params
        .pointer("/plan/document_id")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("plan.document_id", "must name the plan document"))?;
    let plan_id: Uuid = plan_id
        .parse()
        .map_err(|_| invalid("plan.document_id", "must be a UUID"))?;
    let loaded = crate::documents::actions::fetch_bytes(&mut *tx, tenant, plan_id, kind).await?;
    let plan: Value = serde_json::from_slice(&loaded.bytes)
        .map_err(|_| invalid("plan", "the plan document is not JSON"))?;
    let segments = plan
        .get("segments")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("plan", "the plan document carries no segments"))?;
    let mut declared = Vec::with_capacity(segments.len());
    for segment in segments {
        let index = segment
            .get("index")
            .and_then(Value::as_u64)
            .ok_or_else(|| invalid("plan", "a plan segment carries no integer index"))?;
        declared.push(Declared {
            name: format!("segment-{index}.mp4"),
            content_type: "video/mp4",
        });
    }
    Ok(declared)
}

/// Enqueue one job of `kind` and return its id, or the id of the live job this call joined.
///
/// The dedupe key is the SHA-256 of the exact payload the dispatcher will read. Two calls that
/// differ in one parameter therefore produce two jobs, and two identical calls made while the
/// first is live produce one.
///
/// Shared with `verify.command` ([`crate::verify`]): the one enqueue path, so the dedupe key and
/// the payload shape cannot drift between runner actions (conveyor#1693).
pub(crate) async fn enqueue_job(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    kind: &'static str,
    params: Value,
    documents: Option<std::collections::BTreeMap<String, Uuid>>,
) -> Result<MediaJobOut, ActionError> {
    enqueue_job_at(tx, ctx, kind, params, documents, None).await
}

/// Enqueue one job of `kind`, optionally held in the queue until `run_after` (the scheduled-wait
/// spelling: a `wait_until` timestamp on `media.record_browser` / `media.run_gherkin`).
///
/// The `run_after` instant is part of the dedupe key so two calls with the same payload but
/// different windows are not silently collapsed into the earlier/later job; the instant itself
/// never enters the job payload.
pub(crate) async fn enqueue_job_at(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    kind: &'static str,
    params: Value,
    documents: Option<std::collections::BTreeMap<String, Uuid>>,
    run_after: Option<chrono::DateTime<chrono::Utc>>,
) -> Result<MediaJobOut, ActionError> {
    let inputs = declared_inputs(&mut *tx, ctx.tenant, documents).await?;
    let mut declared = declared_outputs(kind, &params);
    declared.extend(plan_segment_outputs(&mut *tx, ctx.tenant, kind, &params).await?);
    let outputs: Vec<Output> = declared
        .into_iter()
        .map(|declared| Output {
            name: declared.name,
            content_type: declared.content_type.to_owned(),
            max_bytes: MAX_ARTEFACT_BYTES,
        })
        .collect();
    validate_declared_output_names(&outputs)?;
    let envelope = job_payload(kind, params, inputs, outputs);
    let payload = serde_json::to_value(envelope).map_err(|error| {
        tracing::error!(%error, kind, "media: the job payload does not serialise");
        ActionError::internal()
    })?;
    let encoded = serde_json::to_vec(&payload).map_err(|error| {
        tracing::error!(%error, kind, "media: the job payload does not serialise");
        ActionError::internal()
    })?;
    let dedupe = match run_after {
        Some(at) => {
            let mut buffer = encoded.clone();
            buffer.extend_from_slice(b"\nrun_after=");
            buffer.extend_from_slice(at.to_rfc3339().as_bytes());
            sha256_hex(&buffer)
        }
        None => sha256_hex(&encoded),
    };
    let enqueued = store::jobs::enqueue_tx(
        &mut *tx,
        ctx.tenant,
        kind,
        &dedupe,
        payload,
        run_after,
        MAX_ATTEMPTS,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, kind, "media: enqueue");
        ActionError::internal()
    })?;
    let job_id = match enqueued {
        Some(job_id) => job_id,
        // A live job already holds this key. The newest row is the live one; the store's partial
        // unique index is what makes this a read rather than a race.
        None => store::jobs::by_dedupe(&mut *tx, ctx.tenant, kind, &dedupe)
            .await
            .map_err(|error| {
                tracing::error!(%error, kind, "media: read the live job");
                ActionError::internal()
            })?
            .into_iter()
            .next()
            .map(|job| job.id)
            .ok_or_else(ActionError::internal)?,
    };
    Ok(MediaJobOut {
        job_id,
        kind: kind.to_owned(),
    })
}

// ── deliverable video documents ──────────────────────────────────────────────────────────

/// A 422 on the delivery list, named by the action that asked for the document.
fn delivery_refusal(code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: "documents".to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// The stored document's title for one job's video artefact.
///
/// The kind names what the job did; the artefact's own file name keeps the output identifiable.
fn video_document_title(kind: &str, artefact_name: &str) -> String {
    let label = if kind == crate::media_mux::MUX_VIDEO {
        "Narrated video"
    } else if kind == COMPILE_VIDEO {
        "Compiled video"
    } else if kind == RECORD_BROWSER {
        "Recorded video"
    } else if kind == PRODUCE_VIDEO {
        "Produced video"
    } else if kind == RENDER_TIMELINE {
        "Rendered video"
    } else if kind == RENDER_SEGMENT {
        "Rendered segment"
    } else {
        "Video"
    };
    format!("{label} {artefact_name}")
}

/// One job's rendered video artefact, whether read from the runner's stored artefact row or
/// from the capability result document the job carries on `payload.result`.
struct DeliverableVideo {
    name: String,
    sha256: String,
    bytes: i64,
    content_type: String,
    object_key: String,
}

/// The capability's own result document on a job payload, when it carries one.
///
/// A runner report stores the result document bare (`payload.result.output`, ...); a recorded
/// run-result wrapper nests it under `result` beside a `status` of `succeeded`/`failed`.
fn capability_result(payload: &Value) -> Option<&Value> {
    let result = payload.get("result")?;
    let wrapped = result
        .get("result")
        .filter(|inner| inner.is_object())
        .filter(|_| {
            matches!(
                result.get("status").and_then(Value::as_str),
                Some("succeeded") | Some("failed")
            )
        });
    if wrapped.is_some() {
        wrapped
    } else if result.is_object() {
        Some(result)
    } else {
        None
    }
}

/// Store one succeeded media job's rendered video as an active tenant document.
///
/// The bytes already live in conveyor's own object store: the runner wrote them and bound a
/// `runner_artefact` row to the job's latest succeeded attempt. This function writes a `document`
/// row naming that object key and hash — it never copies the bytes — with `content_type =
/// video/mp4`, and carries the job id, the job kind and the artefact name in the document's
/// metadata. The artefact is the job's first declared `video/mp4` output the attempt stored, so a
/// `media.render_timeline` job's final render wins over its per-segment files.
///
/// A job completed through the store's result channel without a runner attempt carries the
/// executor's result document on `payload.result`; its `output`, `sha256`, `bytes` and content
/// type identify the artefact and the object key follows the runner's upload-path convention for
/// the job's attempt (the first attempt when the job was never claimed).
///
/// The document id is derived from the tenant, the job and the artefact's sha256, so a re-run
/// reuses the same active row instead of writing a second copy. Every refusal is a typed 422 on
/// `documents`: an unknown id (the same `not_found` refusal a missing document gets), a job that
/// has not succeeded, a failed latest attempt, or a job that stored no video/mp4 artefact.
pub async fn store_video_artefact_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    job_id: Uuid,
    action: &'static str,
) -> Result<store::document::DocumentRecord, ActionError> {
    let job = store::jobs::get_tx(&mut *tx, ctx.tenant, job_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, action, "media: read the delivery job");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            delivery_refusal(
                "not_found",
                format!("document {job_id} is not in this tenant"),
            )
        })?;
    if job.status != "succeeded" {
        return Err(delivery_refusal(
            "not_succeeded",
            format!(
                "job {job_id} has status {}; only a succeeded job can be delivered",
                job.status
            ),
        ));
    }
    let run = store::runner::latest_tx(&mut *tx, ctx.tenant, job_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, action, "media: read the delivery job's attempt");
            ActionError::internal()
        })?;
    if let Some(run) = &run
        && !matches!(run.status.as_str(), "succeeded" | "reported")
    {
        return Err(delivery_refusal(
            "not_succeeded",
            format!(
                "job {job_id}'s latest attempt has status {}, not succeeded",
                run.status
            ),
        ));
    }
    let declared_video_names: Vec<&str> = job
        .payload
        .get("outputs")
        .and_then(Value::as_array)
        .map(|outputs| {
            outputs
                .iter()
                .filter(|output| {
                    output
                        .get("content_type")
                        .and_then(Value::as_str)
                        .is_some_and(|content_type| content_type.eq_ignore_ascii_case("video/mp4"))
                })
                .filter_map(|output| output.get("name").and_then(Value::as_str))
                .collect()
        })
        .unwrap_or_default();
    let mut artefact: Option<DeliverableVideo> = None;
    if let Some(run) = &run {
        let artefacts = store::runner::artefacts_tx(&mut *tx, run.id)
            .await
            .map_err(|error| {
                tracing::error!(%error, %job_id, action, "media: read the delivery job's artefacts");
                ActionError::internal()
            })?;
        let stored = declared_video_names
            .iter()
            .find_map(|name| {
                artefacts.iter().find(|artefact| {
                    artefact.name.as_str() == *name
                        && artefact.content_type.eq_ignore_ascii_case("video/mp4")
                })
            })
            .or_else(|| {
                artefacts
                    .iter()
                    .find(|artefact| artefact.content_type.eq_ignore_ascii_case("video/mp4"))
            });
        if let Some(row) = stored {
            artefact = Some(DeliverableVideo {
                name: row.name.clone(),
                sha256: row.sha256.clone(),
                bytes: row.bytes,
                content_type: row.content_type.clone(),
                object_key: row.object_key.clone(),
            });
        }
    }
    // A job completed through the store's result channel without a runner attempt (the test
    // harness' `complete_job`, or an in-process capability) carries the executor's result
    // document on `payload.result`: its `output`, `sha256`, `bytes` and content type are the
    // artefact's identity, and the object key is the runner's own upload-path convention for the
    // job's attempt (the first attempt when the job was never claimed).
    let result = if artefact.is_none() {
        capability_result(&job.payload)
    } else {
        None
    };
    if let Some(result) = result {
        let name = result
            .get("output")
            .or_else(|| result.get("name"))
            .and_then(Value::as_str)
            .filter(|name| {
                !name.is_empty()
                    && *name != "."
                    && *name != ".."
                    && !name.contains('/')
                    && !name.contains('\\')
            });
        let sha256 = result
            .get("sha256")
            .and_then(Value::as_str)
            .filter(|sha| sha.len() == 64 && sha.chars().all(|c| c.is_ascii_hexdigit()));
        let bytes = result
            .get("bytes")
            .and_then(Value::as_i64)
            .filter(|bytes| *bytes > 0);
        if let (Some(name), Some(sha256), Some(bytes)) = (name, sha256, bytes) {
            let content_type = result
                .get("content_type")
                .and_then(Value::as_str)
                .or_else(|| {
                    job.payload
                        .get("outputs")
                        .and_then(Value::as_array)
                        .and_then(|outputs| {
                            outputs.iter().find(|output| {
                                output.get("name").and_then(Value::as_str) == Some(name)
                            })
                        })
                        .and_then(|output| output.get("content_type").and_then(Value::as_str))
                })
                .unwrap_or("video/mp4");
            if content_type.eq_ignore_ascii_case("video/mp4") {
                let attempt = run
                    .as_ref()
                    .map(|run| run.attempt)
                    .unwrap_or(if job.attempts > 0 { job.attempts } else { 1 });
                let object_key = format!(
                    "tenant/{}/jobs/{job_id}/{attempt}/{name}",
                    ctx.tenant.as_uuid()
                );
                artefact = Some(DeliverableVideo {
                    name: name.to_owned(),
                    sha256: sha256.to_owned(),
                    bytes,
                    content_type: content_type.to_owned(),
                    object_key,
                });
            }
        }
    }
    let artefact = artefact.ok_or_else(|| {
        delivery_refusal(
            "no_video_artefact",
            format!("job {job_id} ({}) stored no video/mp4 artefact", job.kind),
        )
    })?;

    let job_text = job_id.to_string();
    let document_id = Uuid::new_v5(
        &Uuid::NAMESPACE_URL,
        format!(
            "conveyor:media-video:{}:{job_id}:{}",
            ctx.tenant.as_uuid(),
            artefact.sha256
        )
        .as_bytes(),
    );
    let recorded_by = (!ctx.actor_id.is_nil()).then_some(ctx.actor_id);
    if let Some(existing) = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, action, "media: read the existing video document");
            ActionError::internal()
        })?
    {
        let same_job = existing
            .meta
            .get("job_id")
            .and_then(Value::as_str)
            .is_some_and(|id| id == job_text.as_str());
        let same_hash = existing.content_hash.as_deref() == Some(artefact.sha256.as_str());
        if existing.status == "active" && same_job && same_hash {
            return Ok(existing);
        }
        return Err(delivery_refusal(
            "document_conflict",
            format!(
                "the video document for job {job_id} already exists as {} ({})",
                existing.id, existing.status
            ),
        ));
    }

    let title = video_document_title(&job.kind, &artefact.name);
    let meta = serde_json::json!({
        "content_type": artefact.content_type.clone(),
        "size_bytes": artefact.bytes,
        "sha256": artefact.sha256.clone(),
        "job_id": job_text,
        "job_kind": job.kind.clone(),
        "artefact": artefact.name.clone(),
        "action": action,
    });
    let record = store::document::create_document_tx(
        &mut *tx,
        ctx.tenant,
        &store::document::NewDocument {
            id: document_id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title,
            status: "active".to_owned(),
            object_key: Some(artefact.object_key.clone()),
            content_hash: Some(artefact.sha256.clone()),
            body: None,
            external_ref: None,
            meta,
            publishable: false,
            category: None,
            unit: None,
            created_by: recorded_by,
            updated_by: recorded_by,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, %job_id, action, "media: store the video document");
        ActionError::internal()
    })?;
    store::document::write_document_revision_tx(
        &mut *tx,
        ctx.tenant,
        &record,
        "created",
        recorded_by,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, %job_id, action, "media: append the video document revision");
        ActionError::internal()
    })?;
    Ok(record)
}

// ── views ────────────────────────────────────────────────────────────────────────────────

/// What a media action returns: the job the broker polls, and the kind it will execute.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MediaJobOut {
    /// The `job` row; the runner dispatch claims it and turns it into a pod.
    pub job_id: Uuid,
    /// The capability kind, exactly the action's own name.
    pub kind: String,
}

/// One kind in the probe's answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MediaCapabilityView {
    /// The kind, e.g. `media.render_html`.
    pub kind: String,
    /// `read`, `write` or `spend`: the action's declared effect, or `write` for an
    /// executor-only kind (§6.3) that has no public action.
    pub effect: String,
    /// Input fields this build accepts for the kind, when the probe advertises them. Additive:
    /// absent/empty for kinds whose schema is discovered through the action registry.
    #[serde(default)]
    pub inputs: Vec<String>,
}

/// The `media.record_browser` input fields the probe advertises (the #2438 capture options plus
/// the scripted `steps` flow). `headful` is listed because the schema names it; its only accepted
/// value is `false`/absent — `true` is refused with the typed code `headful_not_supported`.
const RECORD_BROWSER_INPUTS: [&str; 32] = [
    "documents",
    "session",
    "login",
    "html",
    "input",
    "url",
    "part_id",
    "duration_ms",
    "fps",
    "width",
    "height",
    "allow_network",
    "allow_private_network",
    "steps",
    "crf",
    "quality_preset",
    "output_format",
    "recording_config",
    "capture_scale",
    "color_scheme",
    "headful",
    "slow_mo",
    "slow_mo_ms",
    "timeout_ms",
    "scroll_config",
    "record_clips",
    "clip_dwell_ms",
    "webhook_url",
    "bypass_csp",
    "hide_css",
    "hide_selectors",
    "wait_until",
];

/// The `produce.demo_film` input fields the probe advertises: its top-level inputs plus the
/// `output` contract members (geometry, encoder, caption mode and loudness target).
const DEMO_FILM_INPUTS: [&str; 11] = [
    "chapters",
    "timeline_document",
    "deck",
    "output",
    "width",
    "height",
    "fps",
    "caption_mode",
    "loudness_lufs",
    "true_peak_db",
    "subtitle_language",
];

/// The `media.verify_selectors` input fields the probe advertises (#2745).
const VERIFY_SELECTORS_INPUTS: [&str; 10] = [
    "pages",
    "selectors",
    "hidden_selectors",
    "hide_css",
    "bypass_csp",
    "allow_network",
    "allow_private_network",
    "session",
    "login",
    "deployed_sha",
];

/// `media.capabilities` output — this build's media catalogue.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MediaCapabilitiesOut {
    /// Every media kind this build publishes, sorted by kind.
    pub kinds: Vec<MediaCapabilityView>,
}

/// The probe document, read from this process's own registry plus the executor-only kinds.
///
/// An executor-only kind has no `ActionSpec`, so its effect is the effect of running a job that
/// writes bytes: `write`. Listing it here is §6.3's "the probe cannot disagree".
pub fn capabilities() -> MediaCapabilitiesOut {
    let mut kinds: Vec<MediaCapabilityView> = crate::registry::registry()
        .iter()
        .filter(|spec| {
            (spec.name.starts_with("media.") || spec.name.as_ref() == DEMO_FILM_KIND)
                && spec.name != CAPABILITIES
        })
        .map(|spec| MediaCapabilityView {
            kind: spec.name.to_string(),
            effect: spec.effect.as_str().to_owned(),
            inputs: if spec.name == RECORD_BROWSER {
                RECORD_BROWSER_INPUTS
                    .iter()
                    .map(|field| (*field).to_owned())
                    .collect()
            } else if spec.name == crate::media_selectors::ACTION {
                VERIFY_SELECTORS_INPUTS
                    .iter()
                    .map(|field| (*field).to_owned())
                    .collect()
            } else if spec.name == DEMO_FILM_KIND {
                DEMO_FILM_INPUTS
                    .iter()
                    .map(|field| (*field).to_owned())
                    .collect()
            } else {
                Vec::new()
            },
        })
        .chain(EXECUTOR_ONLY_KINDS.iter().map(|kind| MediaCapabilityView {
            kind: (*kind).to_owned(),
            effect: "write".to_owned(),
            inputs: Vec::new(),
        }))
        .collect();
    kinds.sort_by(|left, right| left.kind.cmp(&right.kind));
    MediaCapabilitiesOut { kinds }
}

// ── shared parameter shapes ──────────────────────────────────────────────────────────────

/// The `tags` object the concat and thumbnail executors read. Only `run_id` is honoured; it
/// namespaces the output directory.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MediaTagsIn {
    /// The run identifier the executor sanitises into an output namespace.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
}

// ── media.render_html ────────────────────────────────────────────────────────────────────

/// `pdf` or `png`. The executor's default is `pdf`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum RenderFormat {
    Png,
    Pdf,
}

/// One bounded clip rectangle for `media.render_html`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenderClipIn {
    /// Left edge in CSS pixels.
    pub x: f64,
    /// Top edge in CSS pixels.
    pub y: f64,
    /// Width in CSS pixels.
    pub width: f64,
    /// Height in CSS pixels.
    pub height: f64,
}

/// `media.render_html` input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenderHtmlIn {
    /// Stored documents this job's work directory must contain, keyed by the bare file name
    /// the params reference under `inputs/` (the document keyed `"clip.mp4"` is named by a
    /// param as `inputs/clip.mp4`). Read by the action, resolved to a hash and content type,
    /// and sent to the executor as `runner/v1` inputs — never echoed back into `params`.
    #[serde(default, skip_serializing)]
    pub documents: Option<std::collections::BTreeMap<String, Uuid>>,
    /// `pdf` (default) or `png`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<RenderFormat>,
    /// The PNG viewport width; defaults to 1280.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// The PNG viewport height; defaults to 720.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Virtual-time budget in milliseconds; absent means no budget.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_ms: Option<u64>,
    /// The output file stem; defaults to `render`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The document itself. Pass exactly one of `html` and `input`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// A document already in the job's work directory. Pass exactly one of `html` and `input`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    /// Device scale factor (1–3); defaults to 1.
    #[serde(default, alias = "scale", skip_serializing_if = "Option::is_none")]
    pub device_scale_factor: Option<f64>,
    /// Capture the full scrollable page for a PNG.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub full_page: Option<bool>,
    /// Clip the render to a bounded CSS-pixel rectangle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip: Option<RenderClipIn>,
    /// Omit the page background (transparent PNG).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub omit_background: Option<bool>,
}

impl RenderHtmlIn {
    fn params(self) -> Result<Value, ActionError> {
        match (&self.html, &self.input) {
            (Some(html), None) if html.is_empty() => {
                return Err(invalid("html", "must have at least 1 character"));
            }
            (Some(_), None) => {}
            (None, Some(input)) => require_input_name("input", input)?,
            (Some(_), Some(_)) => {
                return Err(invalid(
                    "input",
                    "pass exactly one of html or input, not both",
                ));
            }
            (None, None) => return Err(invalid("html", "one of html or input is required")),
        }
        if let Some(name) = &self.name {
            require_file_name("name", name)?;
        }
        let width = self.width.unwrap_or(1280);
        let height = self.height.unwrap_or(720);
        let scale = self.device_scale_factor.unwrap_or(1.0);
        let clip = self
            .clip
            .map(|clip| conveyor_media::browser::render::RenderClip {
                x: clip.x,
                y: clip.y,
                width: clip.width,
                height: clip.height,
            });
        if let Err(error) = conveyor_media::browser::render::validate_render_budget(
            width,
            height,
            scale,
            clip.as_ref(),
        ) {
            return Err(refused_field(error.field, error.code, error.detail));
        }
        serde_json::to_value(self).map_err(|_| ActionError::internal())
    }
}

// ── media.render_mermaid ─────────────────────────────────────────────────────────────────

/// `media.render_mermaid` input: a stored Mermaid source document (or inline source) rendered to
/// a static SVG with the pinned renderer version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenderMermaidIn {
    /// Stored documents keyed by an input file name, when the source is named through `input`.
    #[serde(default, skip_serializing)]
    pub documents: Option<std::collections::BTreeMap<String, Uuid>>,
    /// A document already in the job's work directory naming the Mermaid source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    /// The active document holding the Mermaid source text.
    #[serde(
        default,
        alias = "document_id",
        alias = "document",
        alias = "source_document",
        skip_serializing_if = "Option::is_none"
    )]
    pub source_document_id: Option<Uuid>,
    /// Inline Mermaid source. Pass exactly one of `source` and `source_document_id`.
    #[serde(default, alias = "mermaid", skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The output file stem; defaults to `diagram` (writing `diagram.svg`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Fallback width when the rendered SVG carries no measurable size; defaults to 960.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Fallback height when the rendered SVG carries no measurable size; defaults to 600.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Must be false/absent: a media job has no egress. `true` is refused typed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_network: Option<bool>,
}

impl RenderMermaidIn {
    async fn prepare(
        self,
        conn: &mut PgConnection,
        tenant: conveyor_domain::TenantId,
    ) -> Result<Value, ActionError> {
        let action = RENDER_MERMAID;
        if self.allow_network == Some(true) {
            return Err(refused_field(
                "allow_network",
                "egress_not_permitted",
                "media.render_mermaid renders offline; allow_network must be false",
            ));
        }
        let mut source_document_id = self.source_document_id;
        if self.source.is_none() && source_document_id.is_none() {
            if let Some(input_name) = self.input.as_deref() {
                let leaf = input_name.strip_prefix("inputs/").unwrap_or(input_name);
                source_document_id = self.documents.as_ref().and_then(|documents| {
                    documents
                        .get(input_name)
                        .or_else(|| documents.get(leaf))
                        .copied()
                });
                if source_document_id.is_none() {
                    return Err(invalid(
                        "documents",
                        "the input document is not declared in `documents`",
                    ));
                }
            } else if let Some(documents) = self.documents.as_ref()
                && documents.len() == 1
            {
                source_document_id = documents.values().next().copied();
            }
        }
        let (source, source_document_id) = match (self.source, source_document_id) {
            (Some(source), None) => (source, None),
            (None, Some(document_id)) => {
                let (_, bytes) = crate::content::common::document_bytes_tx(
                    &mut *conn,
                    tenant,
                    document_id,
                    action,
                )
                .await?;
                let text = String::from_utf8(bytes).map_err(|_| {
                    refused_field(
                        "source_document_id",
                        "not_text",
                        "the Mermaid source document is not UTF-8 text",
                    )
                })?;
                (text, Some(document_id))
            }
            (Some(_), Some(_)) => {
                return Err(invalid(
                    "source",
                    "pass exactly one of source or source_document_id, not both",
                ));
            }
            (None, None) => {
                return Err(invalid(
                    "source",
                    "one of source or source_document_id is required",
                ));
            }
        };
        if source.trim().is_empty() {
            return Err(refused_field(
                "source",
                "required",
                "the Mermaid source is empty",
            ));
        }
        if let Err(error) = conveyor_media::svg_safety::validate_mermaid_source(&source) {
            return Err(refused_field("source", error.code, error.detail));
        }
        let width = self.width.unwrap_or(MERMAID_DEFAULT_WIDTH);
        let height = self.height.unwrap_or(MERMAID_DEFAULT_HEIGHT);
        for (field, value) in [("width", width), ("height", height)] {
            if !(64..=4096).contains(&value) {
                return Err(invalid(
                    field,
                    format!("{field} must be between 64 and 4096"),
                ));
            }
        }
        let name = self.name.unwrap_or_else(|| "diagram".to_owned());
        require_file_name("name", &name)?;
        let mut params = serde_json::Map::new();
        params.insert(
            "source_sha256".to_owned(),
            serde_json::json!(sha256_hex(source.as_bytes())),
        );
        params.insert("source".to_owned(), serde_json::json!(source));
        params.insert(
            "renderer".to_owned(),
            serde_json::json!(MERMAID_RENDERER_NAME),
        );
        params.insert(
            "renderer_version".to_owned(),
            serde_json::json!(MERMAID_CLI_VERSION),
        );
        params.insert("output_format".to_owned(), serde_json::json!("svg"));
        params.insert("allow_network".to_owned(), serde_json::json!(false));
        params.insert("width".to_owned(), serde_json::json!(width));
        params.insert("height".to_owned(), serde_json::json!(height));
        params.insert("name".to_owned(), serde_json::json!(name));
        if let Some(document_id) = source_document_id {
            params.insert(
                "source_document_id".to_owned(),
                serde_json::json!(document_id.to_string()),
            );
        }
        Ok(Value::Object(params))
    }
}

// ── media.compile_video ─────────────────────────────────────────────────────────────────

/// How a shot's source fills the canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum CompileFit {
    Contain,
    Cover,
}

/// One shot of a compile request.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CompileShotIn {
    /// The shot id, `^[A-Za-z0-9_.-]+$`, at most 128 characters.
    pub id: String,
    /// The shot's seconds on the timeline, in `(0, 3600]`.
    pub seconds: f64,
    /// Footage in the job's work directory, e.g. `inputs/clip.mp4` for a document declared in
    /// `documents` as `{"clip.mp4": <document id>}`. At most one of `video_url` and `image_url`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_url: Option<String>,
    /// A still in the job's work directory, e.g. `inputs/card.png` for a document declared in
    /// `documents` as `{"card.png": <document id>}`. At most one of `video_url` and `image_url`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// Seconds skipped at the head of the footage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip_lead_seconds: Option<f64>,
    /// Seconds consumed from the footage; must exceed `clip_lead_seconds`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip_out_seconds: Option<f64>,
    /// Playback speed in `[0.25, 4.0]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    /// How the source fills the canvas; `contain` by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fit: Option<CompileFit>,
    /// The shot's declared source rate; the master cadence selector reads it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_fps: Option<f64>,
    /// The line this shot belongs to; only emitted when `emit_shot_timeline` is true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_id: Option<String>,
}

impl CompileShotIn {
    fn validate(&self, index: usize) -> Result<(), ActionError> {
        let id = format!("shots.{index}.id");
        if self.id.is_empty()
            || self.id.len() > 128
            || !self.id.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | '-')
            })
        {
            return Err(invalid(
                &id,
                "must match ^[A-Za-z0-9_.-]+$ and be at most 128 characters",
            ));
        }
        if !(self.seconds > 0.0 && self.seconds <= 3600.0) {
            return Err(invalid(
                &format!("shots.{index}.seconds"),
                "must be a number in (0, 3600]",
            ));
        }
        match (&self.video_url, &self.image_url) {
            (Some(_), Some(_)) => {
                return Err(invalid(
                    &format!("shots.{index}"),
                    "pass at most one of video_url or image_url",
                ));
            }
            (Some(video), None) => {
                require_input_name(&format!("shots.{index}.video_url"), video)?;
            }
            (None, Some(image)) => {
                require_input_name(&format!("shots.{index}.image_url"), image)?;
            }
            (None, None) => {}
        }
        if let Some(lead) = self.clip_lead_seconds
            && lead < 0.0
        {
            return Err(invalid(
                &format!("shots.{index}.clip_lead_seconds"),
                "must be a non-negative number",
            ));
        }
        if let Some(out) = self.clip_out_seconds
            && out <= 0.0
        {
            return Err(invalid(
                &format!("shots.{index}.clip_out_seconds"),
                "must be a positive number",
            ));
        }
        if let (Some(out), lead) = (self.clip_out_seconds, self.clip_lead_seconds.unwrap_or(0.0))
            && out <= lead
        {
            return Err(invalid(
                &format!("shots.{index}.clip_out_seconds"),
                "must be greater than clip_lead_seconds",
            ));
        }
        if let Some(speed) = self.speed
            && !(0.25..=4.0).contains(&speed)
        {
            return Err(invalid(
                &format!("shots.{index}.speed"),
                "must be a number in [0.25, 4.0]",
            ));
        }
        if let Some(fps) = self.target_fps
            && fps <= 0.0
        {
            return Err(invalid(
                &format!("shots.{index}.target_fps"),
                "must be a positive number",
            ));
        }
        Ok(())
    }
}

/// `media.compile_video` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CompileVideoIn {
    /// Stored documents this job's work directory must contain, keyed by the bare file name
    /// the params reference under `inputs/` (the document keyed `"clip.mp4"` is named by a
    /// param as `inputs/clip.mp4`). Read by the action, resolved to a hash and content type,
    /// and sent to the executor as `runner/v1` inputs — never echoed back into `params`.
    #[serde(default, skip_serializing)]
    pub documents: Option<std::collections::BTreeMap<String, Uuid>>,
    /// The run whose attached attested music bed this compile carries. The bed is resolved from
    /// the tenant's attachment for this run, never from a caller-named file, so the id is read
    /// by the action and never echoed into the executor params.
    #[serde(default, skip_serializing)]
    pub run_id: Option<Uuid>,
    /// The shots to join, in timeline order; at least one.
    pub shots: Vec<CompileShotIn>,
    /// The master cadence; snapped to the executor's legal set. Defaults to 30.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cadence: Option<u32>,
    /// Emit the per-shot timeline in the result document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emit_shot_timeline: Option<bool>,
    /// The output file name; defaults to `compile.mp4`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Canvas width; a positive even integer. Defaults to 1920.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Canvas height; a positive even integer. Defaults to 1080.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
}

impl CompileVideoIn {
    fn params(self) -> Result<Value, ActionError> {
        if self.shots.is_empty() {
            return Err(invalid("shots", "must contain at least 1 shot"));
        }
        for (index, shot) in self.shots.iter().enumerate() {
            shot.validate(index)?;
        }
        if let Some(cadence) = self.cadence
            && cadence == 0
        {
            return Err(invalid("cadence", "must be positive"));
        }
        for (field, value) in [("width", self.width), ("height", self.height)] {
            if let Some(value) = value
                && (value == 0 || !value.is_multiple_of(2))
            {
                return Err(invalid(field, "must be a positive even integer"));
            }
        }
        if let Some(name) = &self.name {
            require_file_name("name", name)?;
        }
        serde_json::to_value(self).map_err(|_| ActionError::internal())
    }
}

// ── media.thumbnail ─────────────────────────────────────────────────────────────────────

/// `media.thumbnail` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ThumbnailIn {
    /// Stored documents this job's work directory must contain, keyed by the bare file name
    /// the params reference under `inputs/` (the document keyed `"clip.mp4"` is named by a
    /// param as `inputs/clip.mp4`). Read by the action, resolved to a hash and content type,
    /// and sent to the executor as `runner/v1` inputs — never echoed back into `params`.
    #[serde(default, skip_serializing)]
    pub documents: Option<std::collections::BTreeMap<String, Uuid>>,
    /// The video in the job's work directory.
    pub video_url: String,
    /// How many candidates to sample; clamped by the executor to 1–12, default 3.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    /// A deliverable aspect (`16x9`, `9x16`, `1x1`, `4x5`); anything else keeps the source size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// The output namespace.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<MediaTagsIn>,
}

impl ThumbnailIn {
    fn params(self) -> Result<Value, ActionError> {
        require_media_source("video_url", &self.video_url)?;
        serde_json::to_value(self).map_err(|_| ActionError::internal())
    }
}

// ── media.concat_audio ──────────────────────────────────────────────────────────────────

/// The containers the concat executor can write.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ConcatFormat {
    Wav,
    Mp3,
    M4b,
}

/// One clip of a concat request. `seconds` is deliberately absent: the executor validates and
/// carries it as billing metadata but never reads it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConcatClipIn {
    /// The clip id, `^[A-Za-z0-9_.-]+$`, at most 128 characters.
    pub id: String,
    /// The audio file in the job's work directory.
    pub audio_url: String,
}

/// `media.concat_audio` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConcatAudioIn {
    /// Stored documents this job's work directory must contain, keyed by the bare file name
    /// the params reference under `inputs/` (the document keyed `"clip.mp4"` is named by a
    /// param as `inputs/clip.mp4`). Read by the action, resolved to a hash and content type,
    /// and sent to the executor as `runner/v1` inputs — never echoed back into `params`.
    #[serde(default, skip_serializing)]
    pub documents: Option<std::collections::BTreeMap<String, Uuid>>,
    /// The clips to join, in order; at least one, at most 10 000.
    pub clips: Vec<ConcatClipIn>,
    /// `wav` (default), `mp3` or `m4b`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_format: Option<ConcatFormat>,
    /// Silence between clips, in milliseconds; at most 5 000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap_ms: Option<u64>,
    /// The output namespace.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<MediaTagsIn>,
}

impl ConcatAudioIn {
    fn params(self) -> Result<Value, ActionError> {
        if self.clips.is_empty() {
            return Err(invalid("clips", "must contain at least one clip"));
        }
        if self.clips.len() > 10_000 {
            return Err(invalid("clips", "must contain at most 10 000 entries"));
        }
        for (index, clip) in self.clips.iter().enumerate() {
            let id = format!("clips[{index}].id");
            if clip.id.is_empty()
                || clip.id.len() > 128
                || !clip.id.chars().all(|character| {
                    character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | '-')
                })
            {
                return Err(invalid(
                    &id,
                    "must match ^[A-Za-z0-9_.-]+$ and be at most 128 characters",
                ));
            }
            require_media_source(&format!("clips[{index}].audio_url"), &clip.audio_url)?;
        }
        if let Some(gap) = self.gap_ms
            && gap > 5_000
        {
            return Err(invalid("gap_ms", "must be at most 5000"));
        }
        serde_json::to_value(self).map_err(|_| ActionError::internal())
    }
}

// ── media.probe_video ───────────────────────────────────────────────────────────────────

/// `media.probe_video` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProbeVideoIn {
    /// Stored documents this job's work directory must contain, keyed by the bare file name
    /// the params reference under `inputs/` (the document keyed `"clip.mp4"` is named by a
    /// param as `inputs/clip.mp4`). Read by the action, resolved to a hash and content type,
    /// and sent to the executor as `runner/v1` inputs — never echoed back into `params`.
    #[serde(default, skip_serializing)]
    pub documents: Option<std::collections::BTreeMap<String, Uuid>>,
    /// The file in the job's work directory to probe.
    pub input: String,
}

impl ProbeVideoIn {
    fn params(self) -> Result<Value, ActionError> {
        require_input_name("input", &self.input)?;
        serde_json::to_value(self).map_err(|_| ActionError::internal())
    }
}

// ── media.analyze_video ─────────────────────────────────────────────────────────────────

/// `media.analyze_video` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnalyzeVideoIn {
    /// Stored documents this job's work directory must contain, keyed by the bare file name
    /// the params reference under `inputs/` (the document keyed `"clip.mp4"` is named by a
    /// param as `inputs/clip.mp4`). Read by the action, resolved to a hash and content type,
    /// and sent to the executor as `runner/v1` inputs — never echoed back into `params`.
    #[serde(default, skip_serializing)]
    pub documents: Option<std::collections::BTreeMap<String, Uuid>>,
    /// The video in the job's work directory.
    pub input: String,
    /// The frame-sampling interval in seconds; a positive number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_interval_seconds: Option<f64>,
    /// The frame cap; a non-positive value means no cap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_frames: Option<i64>,
    /// The `scdet` scene threshold on its 0–100 scale; defaults to 10.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_threshold: Option<f64>,
}

impl AnalyzeVideoIn {
    fn params(self) -> Result<Value, ActionError> {
        require_input_name("input", &self.input)?;
        if let Some(interval) = self.frame_interval_seconds
            && interval <= 0.0
        {
            return Err(invalid(
                "frame_interval_seconds",
                "must be a positive number",
            ));
        }
        if let Some(threshold) = self.scene_threshold
            && !(0.0..=100.0).contains(&threshold)
        {
            return Err(invalid("scene_threshold", "must be a number in 0..=100"));
        }
        serde_json::to_value(self).map_err(|_| ActionError::internal())
    }
}

// ── media.analyze_audio ─────────────────────────────────────────────────────────────────

/// `media.analyze_audio` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnalyzeAudioIn {
    /// Stored documents this job's work directory must contain, keyed by the bare file name
    /// the params reference under `inputs/` (the document keyed `"clip.mp4"` is named by a
    /// param as `inputs/clip.mp4`). Read by the action, resolved to a hash and content type,
    /// and sent to the executor as `runner/v1` inputs — never echoed back into `params`.
    #[serde(default, skip_serializing)]
    pub documents: Option<std::collections::BTreeMap<String, Uuid>>,
    /// The audio file in the job's work directory.
    pub input: String,
}

impl AnalyzeAudioIn {
    fn params(self) -> Result<Value, ActionError> {
        require_input_name("input", &self.input)?;
        serde_json::to_value(self).map_err(|_| ActionError::internal())
    }
}

// ── media.ocr ───────────────────────────────────────────────────────────────────────────

/// `media.ocr` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OcrIn {
    /// Stored documents this job's work directory must contain, keyed by the bare file name
    /// the params reference under `inputs/` (the document keyed `"clip.mp4"` is named by a
    /// param as `inputs/clip.mp4`). Read by the action, resolved to a hash and content type,
    /// and sent to the executor as `runner/v1` inputs — never echoed back into `params`.
    #[serde(default, skip_serializing)]
    pub documents: Option<std::collections::BTreeMap<String, Uuid>>,
    /// The image in the job's work directory.
    pub input: String,
    /// The installed language; this image serves `eng` only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Tesseract's page-segmentation mode: 3, 6, 7, 11, 12 or 13.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub psm: Option<u32>,
}

impl OcrIn {
    fn params(self) -> Result<Value, ActionError> {
        require_input_name("input", &self.input)?;
        if let Some(lang) = &self.lang
            && !OCR_LANGS.contains(&lang.as_str())
        {
            return Err(invalid(
                "lang",
                format!(
                    "{lang:?} is not installed in this image; available: {}",
                    OCR_LANGS.join(", ")
                ),
            ));
        }
        if let Some(psm) = self.psm
            && !OCR_PSM.contains(&psm)
        {
            return Err(invalid(
                "psm",
                format!("must be one of {OCR_PSM:?}, not {psm}"),
            ));
        }
        serde_json::to_value(self).map_err(|_| ActionError::internal())
    }
}

// ── media.produce_video ─────────────────────────────────────────────────────────────────

/// `media.produce_video` input — three captured request shapes, discriminated by which required
/// field is present.
///
/// The nested documents (`shot_list`, `theme`, `params`) are carried as JSON: their schemas are the
/// capture's own and the executor validates them. The **top level** is closed here, which is what
/// stops a broker call from smuggling a field the capability never sees.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProduceVideoIn {
    /// Stored documents this job's work directory must contain, keyed by the bare file name
    /// the params reference under `inputs/` (the document keyed `"clip.mp4"` is named by a
    /// param as `inputs/clip.mp4`). Read by the action, resolved to a hash and content type,
    /// and sent to the executor as `runner/v1` inputs — never echoed back into `params`.
    #[serde(default, skip_serializing)]
    pub documents: Option<std::collections::BTreeMap<String, Uuid>>,
    /// Shot-list mode: the request's own shot definitions and supplied recordings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_list: Option<Value>,
    /// Shot-list mode: the supplied recordings (the capture's `RecordingInput` list), carried
    /// verbatim for the executor's strict validation. A `video_path` names a work-directory input
    /// the job's `documents` map materialises (`inputs/<name>`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recordings: Option<Value>,
    /// Shot-list mode: the per-shot edit decisions (`trim_start_s`, `trim_end_s`, `speed_factor`,
    /// `remove_dead_time`), carried verbatim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edit_decisions: Option<Value>,
    /// Shot-list mode: the recorded part ids in assembly order (the top-level spelling; the
    /// captured `shot_list.recording_order` is equally accepted by the executor).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recording_order: Option<Value>,
    /// Shot-list mode: `cut`, `fade`/`smart`, or an ffmpeg `xfade` name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transition_type: Option<String>,
    /// Shot-list mode: an explicit ffmpeg `xfade` transition name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xfade_transition: Option<String>,
    /// Shot-list mode: the crossfade length in seconds (0 is a cut).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crossfade_duration: Option<f64>,
    /// Shot-list mode: the caption track (`file_path`, `mode`, `font_size`, `font_color`,
    /// `position`), carried verbatim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitles: Option<Value>,
    /// Shot-list mode: the watermark overlay (`image_path`, `opacity`, `position`, `scale`),
    /// carried verbatim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watermark: Option<Value>,
    /// Shot-list mode: the caller's catalogue document for `preset`/`template`/`theme_name`
    /// (`{presets?, templates?, themes?}`), carried verbatim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub catalogue: Option<Value>,
    /// Animation mode: the part identifier (also the output stem).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_id: Option<String>,
    /// Animation mode: the page the frames are rendered from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// Animation mode: the clip's length in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// Title-card mode: the card's heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Title-card mode: the line under the heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// Title-card mode: the bullet list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bullet_points: Option<Vec<String>>,
    /// Title-card mode: the card's colours.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<Value>,
    /// Title-card mode: how long the still is held, in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    /// Animation and title-card mode: a named theme resolved from the request's `catalogue`
    /// (`catalogue.themes.<name>`). Applied to every rendered frame.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme_name: Option<String>,
    /// Animation and title-card mode: the motion preset applied to the rendered page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<String>,
    /// The canvas width.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// The canvas height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// The compile canvas width (shot-list mode).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_width: Option<u32>,
    /// The compile canvas height (shot-list mode).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_height: Option<u32>,
    /// The master cadence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<u32>,
    /// The encoder's constant-rate factor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crf: Option<u32>,
    /// Animation mode: the page's own render parameters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

impl ProduceVideoIn {
    fn params(self) -> Result<Value, ActionError> {
        if let Some(part_id) = &self.part_id {
            require_file_name("part_id", part_id)?;
        }
        let shot_list = self.shot_list.is_some();
        let animation = self.part_id.is_some() || self.html.is_some();
        let title = self.title.is_some();
        if [shot_list, animation, title]
            .iter()
            .filter(|set| **set)
            .count()
            != 1
        {
            return Err(invalid(
                "shot_list",
                "pass exactly one of a shot_list, an animation (part_id + html), or a title card",
            ));
        }
        serde_json::to_value(self).map_err(|_| ActionError::internal())
    }
}

// ── media.inspect_app ───────────────────────────────────────────────────────────────────

/// `media.inspect_app` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InspectAppIn {
    /// The app's entry page; a crawl starts here and follows the app's own links.
    pub url: String,
    /// The crawl's page budget. The executor applies its own default when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_pages: Option<u32>,
}

impl InspectAppIn {
    fn params(self) -> Result<Value, ActionError> {
        let parsed =
            url::Url::parse(&self.url).map_err(|_| invalid("url", "must be an absolute URL"))?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(invalid("url", "must be an http or https URL"));
        }
        Ok(serde_json::json!({"url": self.url, "max_pages": self.max_pages}))
    }
}

// ── media.record_browser ────────────────────────────────────────────────────────────────

/// `media.record_browser` input.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecordBrowserIn {
    /// Stored documents this job's work directory must contain, keyed by the bare file name
    /// the params reference under `inputs/` (the document keyed `"clip.mp4"` is named by a
    /// param as `inputs/clip.mp4`). Read by the action, resolved to a hash and content type,
    /// and sent to the executor as `runner/v1` inputs — never echoed back into `params`.
    #[serde(default, skip_serializing)]
    pub documents: Option<std::collections::BTreeMap<String, Uuid>>,
    /// The browser session: a Playwright `storageState` JSON object applied to the recording
    /// browser. Write-only and never a tenant document — the action seals it in the tenant secret
    /// store under a generated [`SESSION_SECRET_PREFIX`] name, and only that NAME (plus the
    /// work-directory path `session: "inputs/session.storage-state.json"`) reaches the job. The
    /// pod materialises the file from the byte route, which deletes the secret as it serves it.
    /// A malformed payload is refused; a session that cannot be applied never becomes a silent
    /// unauthenticated recording.
    #[serde(default, skip_serializing)]
    #[schemars(extend("x-secret" = true))]
    pub session: Option<Value>,
    /// The tenant's login: a JSON object `{url, username, password, username_selector,
    /// password_selector, submit_selector, success_selector?, timeout_ms?, otp?}` the executor
    /// drives over CDP before the first frame. `otp` — `{otp_selector, submit_selector?,
    /// wait_ms?, totp_secret?}` — declares a one-time-code challenge. Without `totp_secret` the
    /// code itself never travels in this object: the job reserves an `inputs/otp.json` transfer
    /// and a `media.otp.<uuid>` secret NAME, the pod reports `awaiting_otp`, and a person's
    /// answer is sealed under that name and served once. With `totp_secret` (a Base32 RFC 4648
    /// secret) the executor generates the RFC 6238 code at submit time and no human answer, no
    /// `otp` transfer and no approval gate is reserved. A malformed secret is refused by field
    /// without echoing its value. Write-only and never a tenant document — the action seals the
    /// login in the tenant secret store under a generated [`LOGIN_SECRET_PREFIX`] name, and only
    /// that NAME (plus the work-directory path `login: "inputs/login.json"`) reaches the job. The
    /// pod materialises the file from the byte route, which deletes the secret as it serves it,
    /// and the executor deletes the work-directory copy as it reads it.
    #[serde(default, skip_serializing)]
    #[schemars(extend("x-secret" = true))]
    pub login: Option<Value>,
    /// The page, as inline HTML. Pass exactly one page source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// The page, as a document already in the job's work directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    /// The page, as a `file://` document or — with `allow_network` — an `http(s)` URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The output stem; the captured part id when the request carries one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_id: Option<String>,
    /// The clip's length in milliseconds. Required for the virtual-time path; for a scripted
    /// `steps` recording it is the wall-clock ceiling (defaults to the maximum when omitted).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// The cadence; defaults to the capture's measured 25.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<u32>,
    /// The viewport width.
    pub width: u32,
    /// The viewport height.
    pub height: u32,
    /// Scripted interactions executed while recording live-time video. Each step is
    /// `{"kind": "<kind>", ...}` with a closed kind set (`goto`, `click`, `fill`, `type`, `press`,
    /// `select`, `scroll`, `hover`, `wait_for_selector`, `wait_for_text`, `wait_ms`, `screenshot`,
    /// `mark`, `set_viewport`, `poll_http`, `extract_regex`, `capture_document`). An unknown kind
    /// is refused with a field-scoped code. The legacy screen-capture shape (`capture_id` /
    /// `action`, no `kind`) is also accepted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<Value>>,
    /// The encoder's constant-rate factor (`0..=51`); defaults to the quality preset or 23.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crf: Option<u32>,
    /// A named encoder preset (`preview`, `standard`, `high_quality`, `2k`, `4k`) selecting the
    /// default CRF; an explicit `crf` wins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality_preset: Option<String>,
    /// The output container: `mp4` (H.264, the default), `webm` (VP9) or `gif`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_format: Option<String>,
    /// The recording-config block (the captured shape): viewport, headless, color scheme,
    /// capture scale, quality preset, crf, slow-mo, timeout, wait-for-selector, interaction
    /// steps, retries, post-load delay, output format, webhook URL/secret, CSP bypass and
    /// hide-CSS options. `headless: false` is refused with the typed code
    /// `headful_not_supported` (the image has no display; #2438 narrowed 2026-12-17).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recording_config: Option<Value>,
    /// The device scale factor (`1.0..=3.0`) used for the capture; output dimensions stay
    /// `width × height`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capture_scale: Option<f64>,
    /// `light` (default) or `dark`, emulated for a scripted `steps` recording.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_scheme: Option<String>,
    /// Run the browser with a window; refused with the field-scoped typed code
    /// `headful_not_supported` because the image has no display and no window is produced
    /// (#2438 narrowed to a typed refusal by owner decision 2026-12-17).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headful: Option<bool>,
    /// Extra pause after each scripted step, in milliseconds (`0..=10000`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slow_mo: Option<u64>,
    /// `slow_mo` in the recording-config spelling, in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slow_mo_ms: Option<u64>,
    /// The default wait timeout for step waits, in milliseconds (`1000..=600000`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
    /// The captured auto-scroll block (`enabled`, `speed_px_per_second`,
    /// `start_delay_seconds`, `end_delay_seconds`), honoured by both the virtual-time and live
    /// recordings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scroll_config: Option<Value>,
    /// Write a short `<name>.mp4` clip beside each captured screenshot (scripted steps and live
    /// recordings).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_clips: Option<bool>,
    /// How long each recorded clip holds its still, in milliseconds (`0..=30000`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip_dwell_ms: Option<u64>,
    /// A completion webhook: the finished result document is POSTed here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// Let the page load despite its CSP header (scripted `steps` recordings).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bypass_csp: Option<bool>,
    /// Extra CSS injected into every document (scripted `steps` recordings).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hide_css: Option<String>,
    /// Selectors hidden with `display: none !important` in every document (scripted `steps`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hide_selectors: Option<Vec<String>>,
    /// The deployment's explicit permission to reach an `http(s)` URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_network: Option<bool>,
    /// The in-estate/test spelling for a deliberate private, loopback or link-local capture. The
    /// owner's public-capture grant excludes those ranges; the executor refuses them unless this
    /// flag is set, and a link-local metadata endpoint stays refused with either flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_private_network: Option<bool>,
    /// Hold the job in the queue until this RFC 3339 instant (at most 7 days ahead) by enqueueing
    /// it with `run_after`. Consumed by the action; never sent in the job payload.
    #[serde(default, skip_serializing)]
    pub wait_until: Option<String>,
}

/// The session is a secret: no `{:?}`, log line or error may print a cookie.
impl std::fmt::Debug for RecordBrowserIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RecordBrowserIn")
            .field("documents", &self.documents)
            .field("session", &self.session.as_ref().map(|_| "[redacted]"))
            .field("login", &self.login.as_ref().map(|_| "[redacted]"))
            .field("html", &self.html)
            .field("input", &self.input)
            .field("url", &self.url)
            .field("part_id", &self.part_id)
            .field("duration_ms", &self.duration_ms)
            .field("fps", &self.fps)
            .field("width", &self.width)
            .field("height", &self.height)
            .field("steps", &self.steps)
            .field("crf", &self.crf)
            .field("quality_preset", &self.quality_preset)
            .field("output_format", &self.output_format)
            .field("capture_scale", &self.capture_scale)
            .field("color_scheme", &self.color_scheme)
            .field("headful", &self.headful)
            .field("slow_mo", &self.slow_mo)
            .field("timeout_ms", &self.timeout_ms)
            .field("scroll_config", &self.scroll_config)
            .field("record_clips", &self.record_clips)
            .field("webhook_url", &self.webhook_url)
            .field("bypass_csp", &self.bypass_csp)
            .field("hide_css", &self.hide_css)
            .field("hide_selectors", &self.hide_selectors)
            .field("allow_network", &self.allow_network)
            .field("allow_private_network", &self.allow_private_network)
            .field("wait_until", &self.wait_until)
            .finish()
    }
}

impl RecordBrowserIn {
    /// Validate the input exactly as the action does before sealing or enqueuing a job.
    ///
    /// Public so the integration contract test (`DF-U1.3`) can prove the field-scoped refusals
    /// without opening a database or enqueuing anything.
    pub fn params(self) -> Result<Value, ActionError> {
        let steps = self.steps.as_deref().unwrap_or(&[]);
        let has_steps = !steps.is_empty();
        if has_steps {
            validate_record_steps(steps, self.allow_network, self.allow_private_network)?;
        }
        let sources = [
            self.html.is_some(),
            self.input.is_some(),
            self.url.is_some(),
        ]
        .iter()
        .filter(|set| **set)
        .count();
        if has_steps {
            if sources > 1 {
                return Err(invalid("html", "pass at most one of html, input or url"));
            }
        } else if sources != 1 {
            return Err(invalid("html", "pass exactly one of html, input or url"));
        }
        if let Some(input) = &self.input {
            require_input_name("input", input)?;
        }
        if let Some(part_id) = &self.part_id {
            require_file_name("part_id", part_id)?;
        }
        if let Some(url) = &self.url {
            let remote = url.starts_with("http://") || url.starts_with("https://");
            if remote && self.allow_network != Some(true) {
                return Err(invalid(
                    "url",
                    "a network URL requires allow_network: true; the deployment grants it per kind",
                ));
            }
        }
        if let Some(crf) = self.crf
            && crf > 51
        {
            return Err(invalid("crf", "must be an integer in [0, 51]"));
        }
        if let Some(preset) = &self.quality_preset
            && !matches!(
                preset.as_str(),
                "preview" | "standard" | "high_quality" | "2k" | "4k"
            )
        {
            return Err(invalid(
                "quality_preset",
                "must be one of preview, standard, high_quality, 2k, 4k",
            ));
        }
        if let Some(format) = &self.output_format
            && !matches!(format.as_str(), "mp4" | "webm" | "gif")
        {
            return Err(invalid(
                "output_format",
                "must be \"mp4\", \"webm\" or \"gif\"",
            ));
        }
        if let Some(scale) = self.capture_scale
            && !(scale.is_finite() && (1.0..=3.0).contains(&scale))
        {
            return Err(invalid("capture_scale", "must be a number in [1.0, 3.0]"));
        }
        if let Some(scheme) = &self.color_scheme
            && !matches!(scheme.as_str(), "light" | "dark")
        {
            return Err(invalid("color_scheme", "must be \"light\" or \"dark\""));
        }
        if let Some(slow_mo) = self.slow_mo
            && slow_mo > 10_000
        {
            return Err(invalid("slow_mo", "must be an integer in [0, 10000]"));
        }
        if let Some(slow_mo) = self.slow_mo_ms
            && slow_mo > 10_000
        {
            return Err(invalid("slow_mo_ms", "must be an integer in [0, 10000]"));
        }
        if let Some(timeout) = self.timeout_ms
            && !(1_000..=600_000).contains(&timeout)
        {
            return Err(invalid(
                "timeout_ms",
                "must be an integer in [1000, 600000]",
            ));
        }
        if self.headful == Some(true) {
            return Err(refused_field(
                "headful",
                HEADFUL_REFUSAL,
                "headful is not supported (headful_not_supported): the image has no display and \
                 no window is produced (#2438 narrowed to a typed refusal, owner decision \
                 2026-12-17)",
            ));
        }
        if let Some(recording_config) = &self.recording_config
            && let Some(headless) = recording_config.get("headless")
            && headless == &Value::Bool(false)
        {
            return Err(refused_field(
                "recording_config.headless",
                HEADFUL_REFUSAL,
                "a headed recording is not supported (headful_not_supported): \
                 recording_config.headless is false and the image has no display (#2438 narrowed \
                 to a typed refusal, owner decision 2026-12-17)",
            ));
        }
        if let Some(session) = &self.session
            && !session.is_object()
        {
            return Err(invalid(
                "session",
                "must be the Playwright storageState JSON object",
            ));
        }
        if let Some(login) = &self.login
            && !login.is_object()
        {
            return Err(invalid(
                "login",
                "must be the login object the executor drives",
            ));
        }
        // An OTP block is validated to the depth the enqueue side owns — an object with a
        // `wait_ms` the pod may wait inside the job's wall clock (optional when a `totp_secret`
        // is supplied) and a well-formed Base32 TOTP secret when present. The executor validates
        // the rest of the document (selectors, unknown fields) when the pod reads it.
        let otp_needs_answer =
            login_otp(self.login.as_ref())?.is_some_and(|otp| !otp_declares_totp(otp));
        // The executor receives the session, the login and the one-time code as work-directory
        // files the pod materialises from the sealed job secrets — never the payloads, never the
        // secrets' bytes.
        let session = self.session.is_some();
        let login = self.login.is_some();
        let mut params = serde_json::to_value(self).map_err(|_| ActionError::internal())?;
        if session {
            params["session"] = Value::String(format!("inputs/{SESSION_DOCUMENT}"));
        }
        if login {
            params["login"] = Value::String(format!("inputs/{LOGIN_DOCUMENT}"));
        }
        if otp_needs_answer {
            // The declaration the pod waits on: the work-directory file the executor reads once a
            // person has answered. The generated secret NAME (`otp_secret`) is added at enqueue,
            // not here — this builder carries no generated name.
            params["otp"] = Value::String(format!("inputs/{OTP_DOCUMENT}"));
        }
        Ok(params)
    }
}

/// The closed set of `media.record_browser` step kinds (also parsed by the executor's shared
/// `conveyor_media::browser::steps` module).
const RECORD_STEP_KINDS: [&str; 17] = [
    "goto",
    "click",
    "fill",
    "type",
    "press",
    "select",
    "scroll",
    "hover",
    "wait_for_selector",
    "wait_for_text",
    "wait_ms",
    "screenshot",
    "mark",
    "set_viewport",
    "poll_http",
    "extract_regex",
    "capture_document",
];

fn record_step_string<'a>(
    map: &'a Map<String, Value>,
    index: usize,
    field: &str,
) -> Result<&'a str, ActionError> {
    match map.get(field) {
        Some(Value::String(text)) if !text.is_empty() => Ok(text.as_str()),
        Some(Value::String(_)) => Err(invalid(
            &format!("steps.{index}.{field}"),
            "must not be empty",
        )),
        Some(_) => Err(invalid(
            &format!("steps.{index}.{field}"),
            "must be a string",
        )),
        None => Err(invalid(&format!("steps.{index}.{field}"), "is required")),
    }
}

fn record_step_optional_string<'a>(
    map: &'a Map<String, Value>,
    index: usize,
    field: &str,
) -> Result<Option<&'a str>, ActionError> {
    match map.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if !text.is_empty() => Ok(Some(text.as_str())),
        Some(Value::String(_)) => Err(invalid(
            &format!("steps.{index}.{field}"),
            "must not be empty",
        )),
        Some(_) => Err(invalid(
            &format!("steps.{index}.{field}"),
            "must be a string",
        )),
    }
}

/// Whether a URL or poll target is a valid `{{variable}}` template (with balanced valid names).
fn validate_url_template(template: &str) -> Result<(), String> {
    let mut rest = template;
    while let Some(open) = rest.find("{{") {
        let before = &rest[..open];
        if before.contains("}}") {
            return Err("stray '}}' before '{{'".to_string());
        }
        let after_open = &rest[open + 2..];
        let Some(close) = after_open.find("}}") else {
            return Err("unclosed '{{' in template".to_string());
        };
        let name = after_open[..close].trim();
        let valid = {
            let mut chars = name.chars();
            match chars.next() {
                Some(first) if first.is_ascii_alphabetic() || first == '_' => {
                    chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
                }
                _ => false,
            }
        };
        if !valid {
            return Err(format!(
                "invalid variable name {name:?}; expected [A-Za-z_][A-Za-z0-9_]*"
            ));
        }
        rest = &after_open[close + 2..];
    }
    if rest.contains("}}") {
        return Err("stray '}}' in template".to_string());
    }
    Ok(())
}

/// Validate a step `url`: an http(s) URL or a `{{variable}}` URL template. Returns whether the
/// URL is a template (which the executor cannot pre-validate for egress, so the action requires
/// `allow_network: true` for it).
fn validate_step_url(index: usize, url: &str) -> Result<bool, ActionError> {
    let field = format!("steps.{index}.url");
    if url.contains("{{") || url.contains("}}") {
        validate_url_template(url).map_err(|error| invalid(&field, error))?;
        if !url.starts_with("http://") && !url.starts_with("https://") && !url.starts_with("{{") {
            return Err(invalid(
                &field,
                "must be an http(s) URL or a {{variable}} URL template",
            ));
        }
        Ok(true)
    } else if url.starts_with("http://") || url.starts_with("https://") {
        Ok(false)
    } else {
        Err(invalid(
            &field,
            "must be an http(s) URL or a {{variable}} URL template",
        ))
    }
}

fn step_is_metadata_host(host: &str) -> bool {
    if matches!(host, "169.254.169.254" | "169.254.170.2" | "fd00:ec2::254") {
        return true;
    }
    let internal = concat!(".", "internal");
    host == "metadata"
        || host == "instance-data"
        || (host.ends_with(internal)
            && (host.starts_with("metadata.") || host.starts_with("instance-data.")))
}

fn step_is_private_host(host: &str) -> bool {
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(ip) => {
                ip.is_private()
                    || ip.is_loopback()
                    || ip.is_link_local()
                    || ip.is_unspecified()
                    || ip.is_multicast()
                    || ip.is_broadcast()
            }
            std::net::IpAddr::V6(ip) => {
                let segments = ip.segments();
                ip.is_loopback()
                    || ip.is_unspecified()
                    || ip.is_multicast()
                    || (segments[0] & 0xffc0) == 0xfe80
                    || (segments[0] & 0xfe00) == 0xfc00
            }
        };
    }
    let internal = concat!(".", "internal");
    host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(internal)
        || host.ends_with(".home.arpa")
        || host.ends_with(".in-addr.arpa")
        || host.ends_with(".ip6.arpa")
}

/// The action-side egress check for a literal `poll_http` URL, mirroring the executor policy.
fn check_poll_url(
    index: usize,
    url: &str,
    allow_private_network: Option<bool>,
) -> Result<(), ActionError> {
    let field = format!("steps.{index}.url");
    let parsed =
        url::Url::parse(url).map_err(|error| invalid(&field, format!("is not a URL: {error}")))?;
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(invalid(
            &field,
            "must not carry embedded credentials; pass the credential through the sealed login or \
             session document",
        ));
    }
    let host = parsed
        .host_str()
        .filter(|host| !host.is_empty())
        .ok_or_else(|| invalid(&field, "names no host"))?;
    let bare = host
        .strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
        .unwrap_or(host);
    let lowered = bare.trim_end_matches('.').to_ascii_lowercase();
    if step_is_metadata_host(&lowered) {
        return Err(invalid(
            &field,
            "a link-local metadata endpoint is refused in every case",
        ));
    }
    if step_is_private_host(&lowered) && allow_private_network != Some(true) {
        return Err(invalid(
            &field,
            "a private, loopback or link-local target needs allow_private_network: true; the \
             public capture grant excludes it",
        ));
    }
    Ok(())
}

fn validate_record_steps(
    steps: &[Value],
    allow_network: Option<bool>,
    allow_private_network: Option<bool>,
) -> Result<(), ActionError> {
    // The captured screen-capture shape (`capture_id` / `action`) is parsed by the executor's
    // `parse_screen_steps`; accept its closed key set here so the action accepts both schemas.
    if steps.iter().all(|step| {
        step.as_object()
            .is_some_and(|object| !object.contains_key("kind"))
    }) {
        for (index, step) in steps.iter().enumerate() {
            let Some(map) = step.as_object() else {
                return Err(invalid(&format!("steps.{index}"), "must be a JSON object"));
            };
            for key in map.keys() {
                if !matches!(
                    key.as_str(),
                    "action"
                        | "capture_id"
                        | "goto"
                        | "scroll_to"
                        | "selector"
                        | "settle_ms"
                        | "viewport"
                        | "wait_for"
                ) {
                    return Err(invalid(
                        &format!("steps.{index}.{key}"),
                        format!("unknown field {key:?} for a screen-capture step"),
                    ));
                }
            }
            if let Some(action) = map.get("action")
                && !matches!(action.as_str(), Some("click" | "wait"))
            {
                return Err(invalid(
                    &format!("steps.{index}.action"),
                    "must be \"click\" or \"wait\"",
                ));
            }
        }
        return Ok(());
    }
    for (index, step) in steps.iter().enumerate() {
        let Some(map) = step.as_object() else {
            return Err(invalid(&format!("steps.{index}"), "must be a JSON object"));
        };
        let Some(kind) = map.get("kind").and_then(Value::as_str) else {
            return Err(invalid(
                &format!("steps.{index}.kind"),
                "is required and must be a string naming a step kind",
            ));
        };
        if !RECORD_STEP_KINDS.contains(&kind) {
            return Err(invalid(
                &format!("steps.{index}.kind"),
                format!(
                    "unknown step kind {kind:?}; expected one of {}",
                    RECORD_STEP_KINDS.join(", ")
                ),
            ));
        }
        for key in map.keys() {
            let allowed = match kind {
                "goto" => matches!(key.as_str(), "kind" | "url"),
                "click" | "hover" => matches!(key.as_str(), "kind" | "selector"),
                "fill" | "type" => matches!(
                    key.as_str(),
                    "kind" | "selector" | "text" | "value" | "delay_ms"
                ),
                "press" => matches!(key.as_str(), "kind" | "key" | "selector"),
                "select" => matches!(key.as_str(), "kind" | "selector" | "value"),
                "scroll" => matches!(key.as_str(), "kind" | "dy" | "pixels"),
                "wait_for_selector" => {
                    matches!(key.as_str(), "kind" | "selector" | "timeout_ms")
                }
                "wait_for_text" => matches!(key.as_str(), "kind" | "text" | "timeout_ms"),
                "wait_ms" => matches!(key.as_str(), "kind" | "ms"),
                "screenshot" => matches!(key.as_str(), "kind" | "name"),
                "mark" => matches!(key.as_str(), "kind" | "key"),
                "set_viewport" => matches!(key.as_str(), "kind" | "width" | "height"),
                "poll_http" => matches!(
                    key.as_str(),
                    "kind" | "url" | "until_jsonpath" | "until_text" | "interval_ms" | "timeout_ms"
                ),
                "extract_regex" => {
                    matches!(
                        key.as_str(),
                        "kind" | "pattern" | "group" | "source" | "variable"
                    )
                }
                "capture_document" => matches!(key.as_str(), "kind" | "name" | "source"),
                _ => false,
            };
            if !allowed {
                return Err(invalid(
                    &format!("steps.{index}.{key}"),
                    format!("unknown field {key:?} for step kind {kind:?}"),
                ));
            }
        }
        let optional_u64 = |field: &str| -> Result<Option<u64>, ActionError> {
            match map.get(field) {
                None | Some(Value::Null) => Ok(None),
                Some(value) => value.as_u64().map(Some).ok_or_else(|| {
                    invalid(
                        &format!("steps.{index}.{field}"),
                        "must be a non-negative integer",
                    )
                }),
            }
        };
        match kind {
            "goto" => {
                let url = record_step_string(map, index, "url")?;
                let is_template = validate_step_url(index, url)?;
                if is_template && allow_network != Some(true) {
                    return Err(invalid(
                        &format!("steps.{index}.url"),
                        "a {{variable}} URL template needs network egress; pass allow_network: \
                         true only when the deployment grants this kind egress",
                    ));
                }
            }
            "click" | "hover" => {
                let _ = record_step_string(map, index, "selector")?;
            }
            "fill" | "type" => {
                let _ = record_step_string(map, index, "selector")?;
                match (map.get("text"), map.get("value")) {
                    (Some(Value::String(_)), _) => {}
                    (None | Some(Value::Null), Some(Value::String(_))) => {}
                    (Some(Value::Null) | None, Some(_)) => {
                        return Err(invalid(&format!("steps.{index}.value"), "must be a string"));
                    }
                    (Some(_), _) => {
                        return Err(invalid(&format!("steps.{index}.text"), "must be a string"));
                    }
                    (None, None) => {
                        return Err(invalid(&format!("steps.{index}.text"), "is required"));
                    }
                }
                if let Some(delay) = optional_u64("delay_ms")?
                    && delay > 10_000
                {
                    return Err(invalid(
                        &format!("steps.{index}.delay_ms"),
                        "must be at most 10000",
                    ));
                }
            }
            "press" => {
                let _ = record_step_string(map, index, "key")?;
                let _ = record_step_optional_string(map, index, "selector")?;
            }
            "select" => {
                let _ = record_step_string(map, index, "selector")?;
                match map.get("value") {
                    Some(Value::String(_)) => {}
                    Some(_) => {
                        return Err(invalid(&format!("steps.{index}.value"), "must be a string"));
                    }
                    None => {
                        return Err(invalid(&format!("steps.{index}.value"), "is required"));
                    }
                }
            }
            "scroll" => match (map.get("dy"), map.get("pixels")) {
                (Some(value), _) => {
                    if value.as_i64().is_none() {
                        return Err(invalid(&format!("steps.{index}.dy"), "must be an integer"));
                    }
                }
                (None, Some(value)) => {
                    if value.as_i64().is_none() {
                        return Err(invalid(
                            &format!("steps.{index}.pixels"),
                            "must be an integer",
                        ));
                    }
                }
                (None, None) => {
                    return Err(invalid(&format!("steps.{index}.dy"), "is required"));
                }
            },
            "wait_for_selector" => {
                let _ = record_step_string(map, index, "selector")?;
                if let Some(timeout) = optional_u64("timeout_ms")?
                    && !(1..=600_000).contains(&timeout)
                {
                    return Err(invalid(
                        &format!("steps.{index}.timeout_ms"),
                        "must be an integer in [1, 600000]",
                    ));
                }
            }
            "wait_for_text" => {
                let _ = record_step_string(map, index, "text")?;
                if let Some(timeout) = optional_u64("timeout_ms")?
                    && !(1..=600_000).contains(&timeout)
                {
                    return Err(invalid(
                        &format!("steps.{index}.timeout_ms"),
                        "must be an integer in [1, 600000]",
                    ));
                }
            }
            "wait_ms" => {
                let ms = optional_u64("ms")?
                    .ok_or_else(|| invalid(&format!("steps.{index}.ms"), "is required"))?;
                if ms > 600_000 {
                    return Err(invalid(
                        &format!("steps.{index}.ms"),
                        "must be at most 600000",
                    ));
                }
            }
            "screenshot" => {
                let name = record_step_string(map, index, "name")?;
                require_file_name(&format!("steps.{index}.name"), name)?;
            }
            "mark" => {
                let _ = record_step_string(map, index, "key")?;
            }
            "set_viewport" => {
                for (field, max) in [("width", 7680_u64), ("height", 4320_u64)] {
                    let raw = map.get(field).and_then(Value::as_u64).ok_or_else(|| {
                        invalid(
                            &format!("steps.{index}.{field}"),
                            "is required and must be an integer",
                        )
                    })?;
                    if raw < 2 || !raw.is_multiple_of(2) || raw > max {
                        return Err(invalid(
                            &format!("steps.{index}.{field}"),
                            format!("must be an even integer in [2, {max}]"),
                        ));
                    }
                }
            }
            "poll_http" => {
                let url = record_step_string(map, index, "url")?;
                let is_template = validate_step_url(index, url)?;
                if allow_network != Some(true) {
                    return Err(invalid(
                        &format!("steps.{index}.url"),
                        "a poll_http URL needs network egress; pass allow_network: true only \
                         when the deployment grants this kind egress",
                    ));
                }
                if !is_template {
                    check_poll_url(index, url, allow_private_network)?;
                }
                let until_text = record_step_optional_string(map, index, "until_text")?;
                let until_jsonpath = record_step_optional_string(map, index, "until_jsonpath")?;
                if until_text.is_none() && until_jsonpath.is_none() {
                    return Err(invalid(
                        &format!("steps.{index}.until_text"),
                        "one of until_text or until_jsonpath is required",
                    ));
                }
                if let Some(interval) = optional_u64("interval_ms")?
                    && !(1..=600_000).contains(&interval)
                {
                    return Err(invalid(
                        &format!("steps.{index}.interval_ms"),
                        "must be an integer in [1, 600000]",
                    ));
                }
                if let Some(timeout) = optional_u64("timeout_ms")?
                    && !(1..=600_000).contains(&timeout)
                {
                    return Err(invalid(
                        &format!("steps.{index}.timeout_ms"),
                        "must be an integer in [1, 600000]",
                    ));
                }
            }
            "extract_regex" => {
                let _ = record_step_string(map, index, "pattern")?;
                let variable = record_step_string(map, index, "variable")?;
                let valid = {
                    let mut chars = variable.chars();
                    match chars.next() {
                        Some(first) if first.is_ascii_alphabetic() || first == '_' => {
                            chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
                        }
                        _ => false,
                    }
                };
                if !valid {
                    return Err(invalid(
                        &format!("steps.{index}.variable"),
                        "must match ^[A-Za-z_][A-Za-z0-9_]*$",
                    ));
                }
                if let Some(group) = optional_u64("group")?
                    && group > 1024
                {
                    return Err(invalid(
                        &format!("steps.{index}.group"),
                        "must be an integer in [0, 1024]",
                    ));
                }
                if let Some(source) = record_step_optional_string(map, index, "source")?
                    && !matches!(source, "poll" | "document")
                {
                    return Err(invalid(
                        &format!("steps.{index}.source"),
                        "must be \"poll\" or \"document\"",
                    ));
                }
            }
            "capture_document" => {
                let name = record_step_string(map, index, "name")?;
                require_file_name(&format!("steps.{index}.name"), name)?;
                if let Some(source) = record_step_optional_string(map, index, "source")?
                    && !matches!(source, "page" | "poll")
                {
                    return Err(invalid(
                        &format!("steps.{index}.source"),
                        "must be \"page\" or \"poll\"",
                    ));
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// The OTP block a login declares, or `None` when it declares none.
///
/// The action owns exactly one rule here — the wait is capped inside the job's wall clock
/// ([`OTP_WAIT_MAX_MS`]) — because the reservation below depends on the declaration and an
/// uncapped wait would let a job outlive the dispatcher's own clock. The block's full shape
/// (the challenge and submit selectors, the refusal of unknown fields) is validated by the
/// executor when it reads the login document.
pub(crate) fn login_otp(login: Option<&Value>) -> Result<Option<&Value>, ActionError> {
    let Some(otp) = login
        .and_then(|login| login.get("otp"))
        .filter(|otp| !otp.is_null())
    else {
        return Ok(None);
    };
    let Some(object) = otp.as_object() else {
        return Err(invalid(
            "login",
            "otp must be the object {otp_selector, submit_selector?, wait_ms?, totp_secret?}",
        ));
    };
    if let Some(secret) = object.get("totp_secret").filter(|secret| !secret.is_null()) {
        validate_totp_secret(secret)?;
    }
    match object.get("wait_ms").filter(|value| !value.is_null()) {
        Some(value) => {
            let wait = value.as_u64().ok_or_else(|| {
                invalid(
                    "login",
                    format!("otp.wait_ms must be an integer in [1, {OTP_WAIT_MAX_MS}]"),
                )
            })?;
            if !(1..=OTP_WAIT_MAX_MS).contains(&wait) {
                return Err(invalid(
                    "login",
                    format!("otp.wait_ms must be an integer in [1, {OTP_WAIT_MAX_MS}]"),
                ));
            }
        }
        None if otp_declares_totp(otp) => {}
        None => {
            return Err(invalid(
                "login",
                format!("otp.wait_ms is required and must be an integer in [1, {OTP_WAIT_MAX_MS}]"),
            ));
        }
    }
    Ok(Some(otp))
}

/// Whether an `otp` block declares a Base32 `totp_secret` (a non-null value). A TOTP login
/// generates its code at submit time and needs no human answer, so no OTP transfer is reserved.
pub(crate) fn otp_declares_totp(otp: &Value) -> bool {
    otp.get("totp_secret")
        .is_some_and(|secret| !secret.is_null())
}

/// Validate a sealed TOTP secret's shape at input time: a non-empty RFC 4648 Base32 string
/// (A-Z, 2-7, optional trailing padding, ignored whitespace/hyphens). A refusal names the field
/// only and never echoes the secret.
fn validate_totp_secret(secret: &Value) -> Result<(), ActionError> {
    let Some(text) = secret.as_str() else {
        return Err(invalid(
            "login.otp.totp_secret",
            "login.otp.totp_secret must be a base32 string",
        ));
    };
    if !totp_base32_shape_ok(text) {
        return Err(invalid(
            "login.otp.totp_secret",
            "login.otp.totp_secret must be a non-empty RFC 4648 base32 secret (A-Z, 2-7)",
        ));
    }
    Ok(())
}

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

// ── media.run_gherkin ───────────────────────────────────────────────────────────────────

/// The viewport the Gherkin browser runs at: even pixels within the documented bounds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GherkinViewportIn {
    pub width: u32,
    pub height: u32,
}

/// `media.run_gherkin` input — a Gherkin document and the page it runs against.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunGherkinIn {
    /// Stored documents this job's work directory must contain, keyed by the bare file name
    /// the params reference under `inputs/` (the document keyed `"clip.mp4"` is named by a
    /// param as `inputs/clip.mp4`). Read by the action, resolved to a hash and content type,
    /// and sent to the executor as `runner/v1` inputs — never echoed back into `params`.
    #[serde(default, skip_serializing)]
    pub documents: Option<std::collections::BTreeMap<String, Uuid>>,
    /// The card whose stored work-package spec supplies the feature and the scenario. It travels
    /// in the job's params so the close gate binds the attempt to the card that asked for it
    /// (conveyor#1693 `exec-foreign-card`); the executor ignores it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
    /// The scenario to run when `card_id` is supplied, cited by its scenario key or its
    /// `@verify` id. Resolution replaces it with the scenario's own name — the string the
    /// executor filters on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario: Option<String>,
    /// The Gherkin feature document, when a card does not supply it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feature: Option<String>,
    /// The page under test: a `file://` document, or an `http(s)` URL with `allow_network`.
    pub target_url: String,
    /// Per-scenario ceiling in milliseconds (1000–600000); absent means the executor's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_per_test_ms: Option<u64>,
    /// How many times a failed scenario is re-run (0–10).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retries: Option<u32>,
    /// Write a screenshot into the job's output directory when a scenario fails.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screenshot_on_failure: Option<bool>,
    /// Write the step-by-step trace of a failed scenario into the job's output directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_on_failure: Option<bool>,
    /// The deployment's explicit permission to reach an `http(s)` URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_network: Option<bool>,
    /// A Playwright `storageState` JSON object applied to the shared browser context. Write-only:
    /// sealed under a generated [`SESSION_SECRET_PREFIX`] name and only the work-directory path
    /// (`inputs/session.storage-state.json`) plus the secret name reach the job.
    #[serde(default, skip_serializing)]
    #[schemars(extend("x-secret" = true))]
    pub session: Option<Value>,
    /// The login object `{url, username, password, username_selector, password_selector,
    /// submit_selector, success_selector?, timeout_ms?}` driven once before the first scenario.
    /// Write-only: sealed under a generated [`LOGIN_SECRET_PREFIX`] name; only the work-directory
    /// path (`inputs/login.json`) and the secret name reach the job.
    #[serde(default, skip_serializing)]
    #[schemars(extend("x-secret" = true))]
    pub login: Option<Value>,
    /// The browser viewport `{width, height}`; alias `set_viewport` is accepted on input.
    #[serde(
        default,
        alias = "set_viewport",
        skip_serializing_if = "Option::is_none"
    )]
    pub viewport: Option<GherkinViewportIn>,
    /// Request the executor's optional video output (accepted and validated).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<bool>,
    /// Report the scenario marks emitted by `I mark "<key>"` steps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marks: Option<bool>,
    /// Hold the job in the queue until this RFC 3339 instant (at most 7 days ahead) by enqueueing
    /// it with `run_after`. Consumed by the action; never sent in the job payload.
    #[serde(default, skip_serializing)]
    pub wait_until: Option<String>,
}

/// The session and login are secrets: no `{:?}`, log line or error may print a cookie or password.
impl std::fmt::Debug for RunGherkinIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RunGherkinIn")
            .field("documents", &self.documents)
            .field("card_id", &self.card_id)
            .field("scenario", &self.scenario)
            .field("feature", &self.feature)
            .field("target_url", &self.target_url)
            .field("timeout_per_test_ms", &self.timeout_per_test_ms)
            .field("retries", &self.retries)
            .field("screenshot_on_failure", &self.screenshot_on_failure)
            .field("trace_on_failure", &self.trace_on_failure)
            .field("allow_network", &self.allow_network)
            .field("session", &self.session.as_ref().map(|_| "[redacted]"))
            .field("login", &self.login.as_ref().map(|_| "[redacted]"))
            .field("viewport", &self.viewport)
            .field("video", &self.video)
            .field("marks", &self.marks)
            .field("wait_until", &self.wait_until)
            .finish()
    }
}

impl RunGherkinIn {
    /// Resolve a card-supplied feature and scenario into the request the executor receives.
    ///
    /// Exactly one source is allowed: a raw `feature`, or a `card_id` + `scenario` naming a
    /// scenario of that card's stored spec. The card mode resolves the citation (key or
    /// `@verify` id) to the scenario's own name, which is what the executor filters on, and
    /// fails with `work_package_scenario_unknown` before anything is enqueued — no browser
    /// session opens for a scenario the card does not declare.
    async fn resolve(
        &mut self,
        tx: &mut PgConnection,
        tenant: conveyor_domain::TenantId,
    ) -> Result<(), ActionError> {
        let feature = self.feature.clone();
        let card_id = self.card_id;
        let scenario = self.scenario.clone();
        match (feature.as_deref(), card_id, scenario.as_deref()) {
            (Some(_), None, None) => Ok(()),
            (None, Some(card_id), Some(cited)) => {
                let resolved = crate::board::work_package_specs::resolve_card_scenario(
                    tx,
                    tenant,
                    card_id,
                    cited,
                    RUN_GHERKIN,
                )
                .await?;
                // The executor's grammar is a closed plain Feature/Scenario document: it refuses
                // `Scenario Outline` by name, while the domain validator accepts and expands
                // outlines. Send the selected scenario as its own plain document — the expanded
                // steps, the same name the selector matches, and the @verify tag for provenance —
                // so a valid §5.8 spec cannot enqueue a job that can never run.
                self.feature =
                    Some(conveyor_domain::work_package_spec::selected_scenario_feature(&resolved));
                self.scenario = Some(resolved.name);
                Ok(())
            }
            _ => Err(invalid(
                "feature",
                "name a raw feature, or a card_id with the scenario it should run — never a mix",
            )),
        }
    }

    fn params(self) -> Result<Value, ActionError> {
        if self.feature.as_deref().unwrap_or("").trim().is_empty() {
            return Err(invalid("feature", "must contain at least one scenario"));
        }
        let remote =
            self.target_url.starts_with("http://") || self.target_url.starts_with("https://");
        if !remote && !self.target_url.starts_with("file://") {
            return Err(invalid(
                "target_url",
                "must be a file:// document or an http(s) URL",
            ));
        }
        if remote && self.allow_network != Some(true) {
            return Err(invalid(
                "target_url",
                "a network URL requires allow_network: true; the deployment grants it per kind",
            ));
        }
        if let Some(session) = &self.session
            && !session.is_object()
        {
            return Err(invalid(
                "session",
                "must be the Playwright storageState JSON object",
            ));
        }
        if let Some(login) = &self.login {
            if !login.is_object() {
                return Err(invalid(
                    "login",
                    "must be the login object the executor drives",
                ));
            }
            if login.get("otp").is_some_and(|otp| !otp.is_null()) {
                let otp = login_otp(Some(login))?;
                if !otp.is_some_and(otp_declares_totp) {
                    return Err(invalid(
                        "login.otp",
                        "an interactive OTP challenge is not supported by media.run_gherkin; \
                         declare otp.totp_secret or drive the challenge with steps",
                    ));
                }
            }
        }
        if let Some(viewport) = &self.viewport {
            if viewport.width < 2 || !viewport.width.is_multiple_of(2) || viewport.width > 7680 {
                return Err(invalid(
                    "viewport.width",
                    "must be an even integer in [2, 7680]",
                ));
            }
            if viewport.height < 2 || !viewport.height.is_multiple_of(2) || viewport.height > 4320 {
                return Err(invalid(
                    "viewport.height",
                    "must be an even integer in [2, 4320]",
                ));
            }
        }
        let session = self.session.is_some();
        let login = self.login.is_some();
        let mut params = serde_json::to_value(self).map_err(|_| ActionError::internal())?;
        if session {
            params["session"] = Value::String(format!("inputs/{SESSION_DOCUMENT}"));
        }
        if login {
            params["login"] = Value::String(format!("inputs/{LOGIN_DOCUMENT}"));
        }
        Ok(params)
    }
}

// ── media.render_timeline / media.render_segment / media.export_captions (M5V W5) ──────

/// `final` (authoritative, mastered) or `preview` (proxy quality, unmastered).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum TimelineQuality {
    Final,
    Preview,
}

/// The project and encoder settings a timeline render request names. The plan document's own
/// settings govern the pixels and the cache keys; this object contributes the output `name`
/// (without it the executor writes `render.mp4`), and its other fields are validated when sent.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TimelineSettingsIn {
    /// Frame width; a positive even integer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Frame height; a positive even integer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Frames per second.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<u32>,
    /// Audio sample rate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_rate: Option<u32>,
    /// The final render's output name; the executor's default is `render.mp4`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The integrated loudness target in LUFS the plan's audio contract masters to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub master_lufs: Option<f64>,
    /// The true-peak ceiling in dBTP the plan's audio contract enforces.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub true_peak_db: Option<f64>,
}

impl TimelineSettingsIn {
    fn validate(&self) -> Result<(), ActionError> {
        for (field, value) in [
            ("settings.width", self.width),
            ("settings.height", self.height),
        ] {
            if let Some(value) = value
                && (value == 0 || !value.is_multiple_of(2))
            {
                return Err(invalid(field, "must be a positive even integer"));
            }
        }
        if let Some(fps) = self.fps
            && !(1..=240).contains(&fps)
        {
            return Err(invalid("settings.fps", "must be in [1, 240]"));
        }
        if let Some(rate) = self.sample_rate
            && !(8_000..=192_000).contains(&rate)
        {
            return Err(invalid("settings.sample_rate", "must be in [8000, 192000]"));
        }
        if let Some(name) = &self.name {
            require_file_name("settings.name", name)?;
        }
        if let Some(master_lufs) = self.master_lufs
            && (!master_lufs.is_finite() || !(-70.0..=-5.0).contains(&master_lufs))
        {
            return Err(invalid(
                "settings.master_lufs",
                "must be a finite loudness target in [-70, -5] LUFS",
            ));
        }
        if let Some(true_peak_db) = self.true_peak_db
            && (!true_peak_db.is_finite() || !(-9.0..=0.0).contains(&true_peak_db))
        {
            return Err(invalid(
                "settings.true_peak_db",
                "must be a finite true-peak ceiling in [-9, 0] dBTP",
            ));
        }
        if let (Some(master_lufs), Some(true_peak_db)) = (self.master_lufs, self.true_peak_db)
            && true_peak_db <= master_lufs
        {
            return Err(invalid(
                "settings.true_peak_db",
                "must be above settings.master_lufs",
            ));
        }
        Ok(())
    }
}

/// The render plan document reference: the plan's stored id and the exact bytes it was built from.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanRefIn {
    /// The plan document's id. The job must also carry it as the reserved input `plan`.
    pub document_id: Uuid,
    /// The SHA-256 of the plan document's bytes; the executor refuses a mismatched input.
    pub sha256: String,
}

/// A tick range on the timeline (90 000 ticks per second).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TickRangeIn {
    pub start_ticks: u64,
    pub end_ticks: u64,
}

fn require_sha256(field: &str, value: &str) -> Result<(), ActionError> {
    if value.len() != 64 || !value.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(invalid(field, "must be a 64-character SHA-256 hex string"));
    }
    Ok(())
}

/// `media.render_timeline` input — the plan document plus the render-quality knobs.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenderTimelineIn {
    /// Stored documents this job's work directory must contain, keyed by the name the params
    /// reference. The plan document MUST be carried under the reserved name `plan`; the plan's
    /// own sources and cached segment artefacts are carried under the names its EDLs use
    /// (`cached-<key>.mp4` for a cache hit). Read by the action, resolved to hashes and sent to
    /// the executor as `runner/v1` inputs — never echoed back into `params`.
    #[serde(default, skip_serializing)]
    pub documents: Option<std::collections::BTreeMap<String, Uuid>>,
    /// The render plan this job executes.
    pub plan: PlanRefIn,
    /// A partial render: only segments intersecting this range are rendered from sources; every
    /// other segment must be a cache hit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<TickRangeIn>,
    /// Project and encoder settings; the plan's settings are the authority on a conflict.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<TimelineSettingsIn>,
    /// `final` (default) or `preview`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<TimelineQuality>,
}

impl RenderTimelineIn {
    fn params(self) -> Result<Value, ActionError> {
        require_sha256("plan.sha256", &self.plan.sha256)?;
        if let Some(range) = &self.range
            && range.end_ticks <= range.start_ticks
        {
            return Err(invalid("range", "end_ticks must exceed start_ticks"));
        }
        if let Some(settings) = &self.settings {
            settings.validate()?;
            // The executor writes the final render beside one `segment-<index>.mp4` per plan
            // segment; a final render named like a segment would overwrite it.
            if let Some(name) = &settings.name
                && is_segment_artefact_name(name)
            {
                return Err(invalid(
                    "settings.name",
                    "must not name a per-segment artefact (segment-<index>.mp4); the executor \
                     writes one segment artefact per plan segment",
                ));
            }
        }
        // The plan is an input the runner fetches; a job without it fails at the executor with
        // no plan. Refuse at the action boundary instead, naming the exact input name.
        let carries_plan = self
            .documents
            .as_ref()
            .and_then(|documents| documents.get("plan"))
            .map(|id| *id == self.plan.document_id)
            .unwrap_or(false);
        if !carries_plan {
            return Err(invalid(
                "documents",
                "must carry the plan document under the reserved input name \"plan\", \
                 with the id plan.document_id names",
            ));
        }
        serde_json::to_value(self).map_err(|_| ActionError::internal())
    }
}

/// The segment one `media.render_segment` job renders: the plan's own segment shape.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenderSegmentSpecIn {
    /// Position in the plan; also the concat order and the artefact name.
    pub index: u32,
    /// Timeline start tick.
    pub start_ticks: u64,
    /// Timeline end tick.
    pub end_ticks: u64,
    /// The segment's cache key (SHA-256 hex).
    pub key: String,
    /// The work-dir input name of a cached artefact for this key, when one is offered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cached_input: Option<String>,
    /// The segment's EDL (tracks and caption cues); the executor validates it.
    pub edl: Value,
}

/// `media.render_segment` input — one segment's EDL, rendered on its own.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenderSegmentIn {
    /// Stored documents this job's work directory must contain, keyed by the source names the
    /// segment's EDL references.
    #[serde(default, skip_serializing)]
    pub documents: Option<std::collections::BTreeMap<String, Uuid>>,
    /// The segment to render.
    pub segment: RenderSegmentSpecIn,
    /// Project and encoder settings; defaults when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<TimelineSettingsIn>,
    /// `final` (default) or `preview`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<TimelineQuality>,
}

impl RenderSegmentIn {
    fn params(self) -> Result<Value, ActionError> {
        if self.segment.end_ticks <= self.segment.start_ticks {
            return Err(invalid(
                "segment.end_ticks",
                "must exceed segment.start_ticks",
            ));
        }
        if self.segment.index > 1999 {
            return Err(invalid("segment.index", "must be at most 1999"));
        }
        require_sha256("segment.key", &self.segment.key)?;
        if !self.segment.edl.is_object() {
            return Err(invalid("segment.edl", "must be an object"));
        }
        if let Some(settings) = &self.settings {
            settings.validate()?;
        }
        serde_json::to_value(self).map_err(|_| ActionError::internal())
    }
}

/// The sidecar format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum CaptionFormat {
    Srt,
    Vtt,
}

/// One word's timing inside a caption cue.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CaptionWordIn {
    pub text: String,
    pub start_ticks: u64,
    pub end_ticks: u64,
}

/// One caption cue (optionally word-timed), on the timeline's tick clock.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CaptionCueIn {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub start_ticks: u64,
    pub end_ticks: u64,
    pub text: String,
    #[serde(default)]
    pub words: Vec<CaptionWordIn>,
}

/// `media.export_captions` — the caption track as an SRT or WebVTT sidecar.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExportCaptionsIn {
    /// Stored documents this job's work directory must contain. When `document_id` names the
    /// caption document, it MUST be carried under the reserved input name `captions`.
    #[serde(default, skip_serializing)]
    pub documents: Option<std::collections::BTreeMap<String, Uuid>>,
    /// The cues to export, when they are supplied inline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cues: Option<Vec<CaptionCueIn>>,
    /// The caption document to export, when the cues live in a stored document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// `srt` or `vtt`.
    pub format: CaptionFormat,
}

impl ExportCaptionsIn {
    fn params(self) -> Result<Value, ActionError> {
        match (&self.cues, &self.document_id) {
            (Some(cues), None) => {
                if cues.is_empty() {
                    return Err(invalid("cues", "must contain at least one cue"));
                }
                for (index, cue) in cues.iter().enumerate() {
                    if cue.end_ticks <= cue.start_ticks {
                        return Err(invalid(
                            &format!("cues.{index}.end_ticks"),
                            "must exceed start_ticks",
                        ));
                    }
                    if cue.text.trim().is_empty() {
                        return Err(invalid(&format!("cues.{index}.text"), "must not be blank"));
                    }
                }
            }
            (None, Some(document_id)) => {
                let carried = self
                    .documents
                    .as_ref()
                    .and_then(|documents| documents.get("captions"))
                    .map(|id| id == document_id)
                    .unwrap_or(false);
                if !carried {
                    return Err(invalid(
                        "documents",
                        "must carry the caption document under the reserved input name \
                         \"captions\" when document_id is used",
                    ));
                }
            }
            _ => {
                return Err(invalid("cues", "pass exactly one of cues or document_id"));
            }
        }
        serde_json::to_value(self).map_err(|_| ActionError::internal())
    }
}

// ── actions ──────────────────────────────────────────────────────────────────────────────

/// The probe the broker calls before binding: every media kind and its effect class.
///
/// This answers from the compiled registry, so it can never advertise a kind this build does not
/// declare, or disagree with an action about its effect. Whether an image is configured for a kind
/// is the dispatcher's own fail-closed gate (`runner_image(kind)`); the probe describes the
/// catalogue, not the deployment.
#[crate::action(
    name = "media.capabilities",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_capabilities(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    _input: CapabilitiesIn,
) -> Result<MediaCapabilitiesOut, ActionError> {
    Ok(capabilities())
}

/// Render an HTML document to a PDF or a PNG.
#[crate::action(
    name = "media.render_html",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_render_html(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RenderHtmlIn,
) -> Result<MediaJobOut, ActionError> {
    enqueue_render_html(tx, &ctx, input).await
}

/// Render a Mermaid source document to one static SVG through the pinned renderer.
#[crate::action(
    name = "media.render_mermaid",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_render_mermaid(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RenderMermaidIn,
) -> Result<MediaJobOut, ActionError> {
    let params = input.prepare(&mut *tx, ctx.tenant).await?;
    enqueue_job(tx, &ctx, RENDER_MERMAID, params, None).await
}

/// Enqueue a `media.render_html` job from outside this action family — the `produce.still` seam
/// (#1725 P7).
///
/// `produce.still` composes its own HTML and rides this executor; sharing this function keeps the
/// job's declared inputs, outputs and dedupe key identical to the `media.render_html` action's, so
/// one executor has one enqueue path.
pub(crate) async fn enqueue_render_html(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    input: RenderHtmlIn,
) -> Result<MediaJobOut, ActionError> {
    let documents = input.documents.clone();
    enqueue_job(tx, ctx, RENDER_HTML, input.params()?, documents).await
}

/// Enqueue a `media.thumbnail` job from outside this action family — the `analyse.extract_frames`
/// seam (#1725 S11).
///
/// `analyse.extract_frames` resolves a stored video to a declared input and rides this executor;
/// sharing this function keeps the job's declared inputs, outputs and dedupe key identical to the
/// `media.thumbnail` action's, so one executor has one enqueue path.
pub(crate) async fn enqueue_thumbnail(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    input: ThumbnailIn,
) -> Result<MediaJobOut, ActionError> {
    let documents = input.documents.clone();
    enqueue_job(tx, ctx, THUMBNAIL, input.params()?, documents).await
}

/// Compile shots into one encoded video.
#[crate::action(
    name = "media.compile_video",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_compile_video(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CompileVideoIn,
) -> Result<MediaJobOut, ActionError> {
    // Read before `params()` consumes the input; both fields are skipped in serialisation, so
    // neither reaches the executor's params.
    let run_id = input.run_id;
    let mut documents = input.documents.clone();
    let mut params = input.params()?;
    // The name is reserved unconditionally: the bed's input is the one document slot this
    // action creates itself, and a caller document of the same name would either collide with
    // it or ride along unused. Refusing it always makes the rule a property of the action, not
    // of whether this particular run happens to carry a bed.
    if documents
        .as_ref()
        .is_some_and(|documents| documents.contains_key(MUSIC_INPUT))
    {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "documents".to_owned(),
            code: "reserved".to_owned(),
            detail: format!(
                "`{MUSIC_INPUT}` is reserved for the run's attached music bed; name the \
                 document something else"
            ),
        }]));
    }
    if let Some(run_id) = run_id {
        let attached = store::music::music_attachment_for_run_tx(&mut *tx, ctx.tenant, run_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, %run_id, "media: read the run's attached music bed");
                ActionError::internal()
            })?;
        if let Some((_, track)) = attached {
            documents
                .get_or_insert_with(Default::default)
                .insert(MUSIC_INPUT.to_owned(), track.document_id);
            params
                .as_object_mut()
                .ok_or_else(ActionError::internal)?
                .insert(
                    MUSIC_INPUT.to_owned(),
                    serde_json::json!({ "url": format!("inputs/{MUSIC_INPUT}") }),
                );
        }
    }
    let documents = documents.filter(|documents| !documents.is_empty());
    enqueue_job(tx, &ctx, COMPILE_VIDEO, params, documents).await
}

/// `produce.render` — §10.4's name for the render primitive (#2331): the shot list compiled into
/// one encoded video, over `media.compile_video`'s enqueue path.
///
/// The M5T tool-estate spec (§3, owner 2026-12-07) names the compile kind as the render
/// primitive; the payload, the shot validation and the dedupe are the enqueue's. This action
/// adds §10.4's name, never a second renderer or scheduler.
#[crate::action(
    name = "produce.render",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_render(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CompileVideoIn,
) -> Result<MediaJobOut, ActionError> {
    media_compile_video(tx, ctx, input).await
}

/// Extract poster candidates from a video.
#[crate::action(
    name = "media.thumbnail",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_thumbnail(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ThumbnailIn,
) -> Result<MediaJobOut, ActionError> {
    let documents = input.documents.clone();
    enqueue_job(tx, &ctx, THUMBNAIL, input.params()?, documents).await
}

/// Join audio clips into one track.
#[crate::action(
    name = "media.concat_audio",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_concat_audio(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ConcatAudioIn,
) -> Result<MediaJobOut, ActionError> {
    let documents = input.documents.clone();
    enqueue_job(tx, &ctx, CONCAT_AUDIO, input.params()?, documents).await
}

/// Report what a media file is.
#[crate::action(
    name = "media.probe_video",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_probe_video(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProbeVideoIn,
) -> Result<MediaJobOut, ActionError> {
    let documents = input.documents.clone();
    enqueue_job(tx, &ctx, PROBE_VIDEO, input.params()?, documents).await
}

/// Measure a video: duration, dimensions, frame rate, brightness and scene changes.
#[crate::action(
    name = "media.analyze_video",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_analyze_video(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnalyzeVideoIn,
) -> Result<MediaJobOut, ActionError> {
    let documents = input.documents.clone();
    enqueue_job(tx, &ctx, ANALYZE_VIDEO, input.params()?, documents).await
}

/// Measure an audio track: its exact decoded duration and stream layout.
#[crate::action(
    name = "media.analyze_audio",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_analyze_audio(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnalyzeAudioIn,
) -> Result<MediaJobOut, ActionError> {
    let documents = input.documents.clone();
    enqueue_job(tx, &ctx, ANALYZE_AUDIO, input.params()?, documents).await
}

/// Read text out of an image.
#[crate::action(
    name = "media.ocr",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_ocr(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OcrIn,
) -> Result<MediaJobOut, ActionError> {
    let documents = input.documents.clone();
    enqueue_job(tx, &ctx, OCR, input.params()?, documents).await
}

/// Assemble one deliverable from explicit shot definitions.
#[crate::action(
    name = "media.produce_video",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_produce_video(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProduceVideoIn,
) -> Result<MediaJobOut, ActionError> {
    let documents = input.documents.clone();
    enqueue_job(tx, &ctx, PRODUCE_VIDEO, input.params()?, documents).await
}

/// Record a browser page into a video.
#[crate::action(
    name = "media.record_browser",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_record_browser(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RecordBrowserIn,
) -> Result<MediaJobOut, ActionError> {
    // Validate the optional scheduled wait before sealing any secret or enqueueing anything.
    let run_after = parse_wait_until(input.wait_until.as_deref())?;
    // The work-directory names the executor reads are reserved for the sealed session, login and
    // one-time code. A document routed to one would be a second, tenant-readable way to pass a
    // credential — exactly what this action removed.
    for reserved in [SESSION_DOCUMENT, LOGIN_DOCUMENT, OTP_DOCUMENT] {
        if input
            .documents
            .as_ref()
            .is_some_and(|documents| documents.contains_key(reserved))
        {
            return Err(invalid(
                "documents",
                format!("{reserved:?} is reserved for a sealed input"),
            ));
        }
    }
    let session = input.session.clone();
    let login = input.login.clone();
    // Whether the login pauses on a human-answered one-time-code challenge. `params()` validated
    // the block's shape; a TOTP challenge needs no late transfer and opens no approval gate.
    let otp = login_otp(input.login.as_ref())?.is_some_and(|otp| !otp_declares_totp(otp));
    let documents = input.documents.clone();
    let mut params = input.params()?;
    if let Some(session) = session {
        // Seal before the job exists: the store is the only holder of the payload, and the
        // generated name below is the only thing that enters the job. The byte route deletes the
        // row when the pod materialises the work-directory file.
        let name = format!("{SESSION_SECRET_PREFIX}{}", Uuid::now_v7());
        let bytes = serde_json::to_vec(&session).map_err(|_| ActionError::internal())?;
        store::secret::create_secret_tx(&mut *tx, ctx.tenant, &name, &bytes, SESSION_SECRET_SCOPE)
            .await
            .map_err(|error| crate::documents::secret_error(error, RECORD_BROWSER))?;
        params["session_secret"] = Value::String(name);
    }
    if let Some(login) = login {
        // The same transfer for the login: a per-request sealed secret, the name in the job, the
        // byte route opens and deletes it as the pod materialises `inputs/login.json`.
        let name = format!("{LOGIN_SECRET_PREFIX}{}", Uuid::now_v7());
        let bytes = serde_json::to_vec(&login).map_err(|_| ActionError::internal())?;
        store::secret::create_secret_tx(&mut *tx, ctx.tenant, &name, &bytes, SESSION_SECRET_SCOPE)
            .await
            .map_err(|error| crate::documents::secret_error(error, RECORD_BROWSER))?;
        params["login_secret"] = Value::String(name);
    }
    if otp {
        // The late transfer: `params()` declared the file the pod waits for; here the secret NAME
        // the answer will be sealed under is reserved. No row exists yet. The pod reports
        // `awaiting_otp`, a person answers the approval gate, and the composer seals the answer
        // under this name; the pod's fetch of `inputs/otp.json` is the same serve-and-delete
        // route the session and login ride.
        params["otp_secret"] = Value::String(format!("{OTP_SECRET_PREFIX}{}", Uuid::now_v7()));
    }
    enqueue_job_at(tx, &ctx, RECORD_BROWSER, params, documents, run_after).await
}

/// Crawl an app's pages through a browser and archive a screenshot of each.
#[crate::action(
    name = "media.inspect_app",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_inspect_app(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: InspectAppIn,
) -> Result<MediaJobOut, ActionError> {
    let params = input.params()?;
    enqueue_job(tx, &ctx, INSPECT_APP, params, None).await
}

/// Run a Gherkin feature against one page.
#[crate::action(
    name = "media.run_gherkin",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_run_gherkin(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    mut input: RunGherkinIn,
) -> Result<MediaJobOut, ActionError> {
    // Validate the optional scheduled wait before resolving the card or sealing any secret.
    let run_after = parse_wait_until(input.wait_until.as_deref())?;
    input.resolve(tx, ctx.tenant).await?;
    for reserved in [SESSION_DOCUMENT, LOGIN_DOCUMENT] {
        if input
            .documents
            .as_ref()
            .is_some_and(|documents| documents.contains_key(reserved))
        {
            return Err(invalid(
                "documents",
                format!("{reserved:?} is reserved for a sealed input"),
            ));
        }
    }
    let session = input.session.clone();
    let login = input.login.clone();
    let documents = input.documents.clone();
    let mut params = input.params()?;
    if let Some(session) = session {
        let name = format!("{SESSION_SECRET_PREFIX}{}", Uuid::now_v7());
        let bytes = serde_json::to_vec(&session).map_err(|_| ActionError::internal())?;
        store::secret::create_secret_tx(&mut *tx, ctx.tenant, &name, &bytes, SESSION_SECRET_SCOPE)
            .await
            .map_err(|error| crate::documents::secret_error(error, RUN_GHERKIN))?;
        params["session_secret"] = Value::String(name);
    }
    if let Some(login) = login {
        let name = format!("{LOGIN_SECRET_PREFIX}{}", Uuid::now_v7());
        let bytes = serde_json::to_vec(&login).map_err(|_| ActionError::internal())?;
        store::secret::create_secret_tx(&mut *tx, ctx.tenant, &name, &bytes, SESSION_SECRET_SCOPE)
            .await
            .map_err(|error| crate::documents::secret_error(error, RUN_GHERKIN))?;
        params["login_secret"] = Value::String(name);
    }
    enqueue_job_at(tx, &ctx, RUN_GHERKIN, params, documents, run_after).await
}

/// Render a timeline-derived render plan: segments, concat and the audio master (M5V W5).
#[crate::action(
    name = "media.render_timeline",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_render_timeline(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RenderTimelineIn,
) -> Result<MediaJobOut, ActionError> {
    let documents = input.documents.clone();
    enqueue_job(tx, &ctx, RENDER_TIMELINE, input.params()?, documents).await
}

/// Render one segment of a render plan; a one-clip edit re-renders only the changed segment.
#[crate::action(
    name = "media.render_segment",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_render_segment(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RenderSegmentIn,
) -> Result<MediaJobOut, ActionError> {
    let documents = input.documents.clone();
    enqueue_job(tx, &ctx, RENDER_SEGMENT, input.params()?, documents).await
}

/// Export the caption track as an SRT or WebVTT sidecar.
#[crate::action(
    name = "media.export_captions",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_export_captions(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ExportCaptionsIn,
) -> Result<MediaJobOut, ActionError> {
    let documents = input.documents.clone();
    enqueue_job(tx, &ctx, EXPORT_CAPTIONS, input.params()?, documents).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::Effect;
    use conveyor_auth::Role;
    use serde_json::json;

    #[test]
    // @verify=DSO.P1.1
    fn a_multi_output_envelope_declares_its_total() {
        let outputs = vec![
            Output {
                name: "render.mp4".to_owned(),
                content_type: "video/mp4".to_owned(),
                max_bytes: MAX_ARTEFACT_BYTES,
            },
            Output {
                name: "segment-0.mp4".to_owned(),
                content_type: "video/mp4".to_owned(),
                max_bytes: MAX_ARTEFACT_BYTES,
            },
        ];
        let envelope = job_payload(RENDER_TIMELINE, json!({}), Vec::new(), outputs.clone());
        let max_output_bytes = envelope.limits.expect("limits declared").max_output_bytes;
        assert_eq!(max_output_bytes, 2 * MAX_ARTEFACT_BYTES);
        assert!(
            max_output_bytes >= outputs.iter().map(|o| o.max_bytes).sum::<i64>(),
            "the declared total must cover every artefact: {max_output_bytes}"
        );

        let empty = job_payload(RENDER_TIMELINE, json!({}), Vec::new(), Vec::new());
        assert_eq!(empty.limits.unwrap().max_output_bytes, MAX_ARTEFACT_BYTES);
    }

    #[test]
    // @verify=MEM.P1.1
    fn the_render_kinds_declare_their_memory() {
        let output = Output {
            name: "render.mp4".to_owned(),
            content_type: "video/mp4".to_owned(),
            max_bytes: MAX_ARTEFACT_BYTES,
        };
        let render = job_payload(RENDER_TIMELINE, json!({}), Vec::new(), vec![output]);
        let limits = render.limits.expect("limits declared");
        assert_eq!(limits.memory_bytes, 2 * 1024 * 1024 * 1024);
        assert_eq!(limits.wall_secs, 1800);
        assert_eq!(limits.cpu_millis, 2000);

        let light = job_payload(OCR, json!({}), Vec::new(), Vec::new());
        let limits = light.limits.expect("limits declared");
        assert_eq!(limits.memory_bytes, 512 * 1024 * 1024);
        assert_eq!(limits.wall_secs, 900);
    }

    #[test]
    // @verify=WALK-BROWSER.1
    fn every_browser_kind_declares_limits_that_fit_chromium() {
        for kind in [
            RENDER_HTML,
            RENDER_MERMAID,
            PRODUCE_VIDEO,
            RECORD_BROWSER,
            RUN_GHERKIN,
            INSPECT_APP,
            QA_PAGE,
            crate::media_selectors::ACTION,
        ] {
            assert!(browser_kind(kind), "{kind} runs in the browser image");
        }
        for kind in conveyor_media::browser::KINDS {
            let limits = job_payload(kind, json!({}), Vec::new(), Vec::new())
                .limits
                .expect("limits declared");
            assert!(limits.memory_bytes >= 2 * 1024 * 1024 * 1024, "{kind}");
            assert!(limits.cpu_millis >= 1000, "{kind}");
            assert!(limits.wall_secs >= 900, "{kind}");
        }
    }

    #[test]
    fn the_input_debug_never_prints_the_session() {
        let input: RecordBrowserIn = serde_json::from_value(json!({
            "html": "<p>a page</p>",
            "duration_ms": 1000,
            "width": 1280,
            "height": 720,
            "session": {"cookies": [{"name": "sid", "value": "cookie-secret-value"}]},
        }))
        .expect("a valid record_browser input");
        let printed = format!("{input:?}");
        assert!(
            !printed.contains("cookie-secret-value"),
            "a Debug line printed the session: {printed}"
        );
        assert!(printed.contains("[redacted]"), "{printed}");
    }

    #[test]
    fn the_input_debug_never_prints_the_login() {
        let input: RecordBrowserIn = serde_json::from_value(json!({
            "html": "<p>a page</p>",
            "duration_ms": 1000,
            "width": 1280,
            "height": 720,
            "login": {
                "url": "https://app.example.test/login",
                "username": "user@example.test",
                "password": "password-secret-value",
                "username_selector": "#email",
                "password_selector": "#password",
                "submit_selector": "button[type=submit]",
            },
        }))
        .expect("a valid record_browser input");
        let printed = format!("{input:?}");
        assert!(
            !printed.contains("password-secret-value") && !printed.contains("user@example.test"),
            "a Debug line printed the login: {printed}"
        );
        assert!(printed.contains("[redacted]"), "{printed}");
    }

    #[test]
    fn the_params_carry_the_login_path_never_the_credentials() {
        let input: RecordBrowserIn = serde_json::from_value(json!({
            "html": "<p>a page</p>",
            "duration_ms": 1000,
            "width": 1280,
            "height": 720,
            "login": {
                "url": "https://app.example.test/login",
                "username": "user@example.test",
                "password": "password-secret-value",
                "username_selector": "#email",
                "password_selector": "#password",
                "submit_selector": "button[type=submit]",
            },
        }))
        .expect("a valid record_browser input");
        let params = input.params().expect("the input serialises");
        assert_eq!(params["login"], json!("inputs/login.json"), "{params}");
        let serialised = params.to_string();
        assert!(
            !serialised.contains("password-secret-value")
                && !serialised.contains("user@example.test")
                && !serialised.contains("\"password\""),
            "the credentials reached the params: {serialised}"
        );
    }

    fn login_with_otp(wait_ms: u64) -> serde_json::Value {
        json!({
            "url": "https://app.example.test/login",
            "username": "user@example.test",
            "password": "password-secret-value",
            "username_selector": "#email",
            "password_selector": "#password",
            "submit_selector": "button[type=submit]",
            "otp": {
                "otp_selector": "#code",
                "submit_selector": "#verify",
                "wait_ms": wait_ms,
            },
        })
    }

    #[test]
    fn the_params_declare_the_otp_pair_when_the_login_asks_for_a_code() {
        let input: RecordBrowserIn = serde_json::from_value(json!({
            "html": "<p>a page</p>",
            "duration_ms": 1000,
            "width": 1280,
            "height": 720,
            "login": login_with_otp(120_000),
        }))
        .expect("a valid record_browser input");
        let params = input.params().expect("the input serialises");
        assert_eq!(params["login"], json!("inputs/login.json"), "{params}");
        assert_eq!(params["otp"], json!("inputs/otp.json"), "{params}");
        // The pair is the declaration: the action reserves the file and the secret NAME, and the
        // name is not yet a row (the composer seals the answer under it later).
        assert!(
            params.get("otp_secret").is_none(),
            "the params() shape carries no generated name; the action adds it at enqueue: {params}"
        );
        let serialised = params.to_string();
        assert!(
            !serialised.contains("123456") && !serialised.contains("password-secret-value"),
            "no credential or code may reach the params: {serialised}"
        );

        // A login without `otp` declares no late transfer at all.
        let input: RecordBrowserIn = serde_json::from_value(json!({
            "html": "<p>a page</p>",
            "duration_ms": 1000,
            "width": 1280,
            "height": 720,
            "login": {
                "url": "https://app.example.test/login",
                "username": "user@example.test",
                "password": "password-secret-value",
                "username_selector": "#email",
                "password_selector": "#password",
                "submit_selector": "button[type=submit]",
            },
        }))
        .expect("a valid record_browser input");
        let params = input.params().expect("the input serialises");
        assert!(params.get("otp").is_none(), "{params}");
        assert!(params.get("otp_secret").is_none(), "{params}");
    }

    #[test]
    fn an_otp_wait_outside_the_wall_clock_is_refused_before_the_job_exists() {
        // The default runner wall clock is 900 s; an uncapped wait would outlive it and the
        // dispatcher would reclaim the job while the browser still held the challenge.
        for otp in [
            json!({"otp_selector": "#code", "wait_ms": OTP_WAIT_MAX_MS + 1}),
            json!({"otp_selector": "#code", "wait_ms": 0}),
            json!({"otp_selector": "#code"}),
            json!(true),
        ] {
            let input: RecordBrowserIn = serde_json::from_value(json!({
                "html": "<p>a page</p>",
                "duration_ms": 1000,
                "width": 1280,
                "height": 720,
                "login": {
                    "url": "https://app.example.test/login",
                    "username": "user@example.test",
                    "password": "password-secret-value",
                    "username_selector": "#email",
                    "password_selector": "#password",
                    "submit_selector": "button[type=submit]",
                    "otp": otp,
                },
            }))
            .expect("the outer login shape is valid");
            let error = input.params().expect_err("the otp block is refused");
            assert_eq!(error.status, 422, "{otp}: {}", error.detail);
            // The field-level message rides `errors[]` (#2164): `detail` is the shared schema
            // refusal, so the block's own name is asserted where it is carried.
            assert!(
                error
                    .errors
                    .iter()
                    .any(|field| field.detail.contains("otp")),
                "the refusal names the block: {otp}: {:?}",
                error.errors
            );
            assert!(
                error
                    .errors
                    .iter()
                    .all(|field| !field.detail.contains("password-secret-value")),
                "no refusal may echo the password: {:?}",
                error.errors
            );
        }
    }

    fn spec(name: &str) -> &'static crate::spec::ActionSpec {
        crate::registry::registry()
            .get(name)
            .unwrap_or_else(|| panic!("{name} is not registered"))
    }

    #[test]
    fn every_media_kind_has_an_action_with_its_declared_effect() {
        for kind in KINDS {
            let action = spec(kind);
            assert_eq!(action.kind, crate::spec::ActionKind::Internal, "{kind}");
            let expected = if WRITE_KINDS.contains(&kind) {
                Effect::Write
            } else {
                Effect::Read
            };
            assert_eq!(action.effect, expected, "{kind} declares the wrong effect");
            assert!(action.idempotent, "{kind} must declare the store's dedupe");
        }
    }

    #[test]
    fn a_write_kind_is_not_callable_without_the_write_scope() {
        for kind in WRITE_KINDS {
            let action = spec(kind);
            assert_eq!(
                action.scope_names(),
                vec!["capabilities:write"],
                "{kind} must require the write scope"
            );
            assert!(
                !action.permits(Role::Viewer),
                "{kind}: a viewer holds no capabilities:write"
            );
            assert!(action.permits(Role::Member), "{kind}: a member may run it");
        }
        // The measuring kinds stay available to every role: they write nothing.
        for kind in [PROBE_VIDEO, ANALYZE_VIDEO, ANALYZE_AUDIO, OCR] {
            assert!(
                spec(kind).permits(Role::Viewer),
                "{kind}: a read must stay open"
            );
        }
    }

    #[test]
    fn the_probe_lists_every_kind_with_its_effect() {
        let probe = capabilities();
        assert_eq!(
            probe.kinds.len(),
            KINDS.len()
                + DIRECT_KINDS.len()
                + EXECUTOR_ONLY_KINDS.len()
                + STORED_KINDS.len()
                + COMPOSED_KINDS.len(),
            "{:?}",
            probe.kinds
        );
        let mut kinds: Vec<&str> = probe.kinds.iter().map(|view| view.kind.as_str()).collect();
        kinds.sort_unstable();
        let mut expected: Vec<&str> = KINDS
            .iter()
            .chain(DIRECT_KINDS.iter())
            .chain(EXECUTOR_ONLY_KINDS.iter())
            .chain(STORED_KINDS.iter())
            .chain(COMPOSED_KINDS.iter())
            .copied()
            .collect();
        expected.sort_unstable();
        assert_eq!(kinds, expected);
        for view in &probe.kinds {
            // A directly served capability owns its own effect: `media.generate_image` spends the
            // tenant's money rather than enqueueing an executor job. An executor-only kind writes
            // bytes and has no action of its own, and `media.generate_deck` writes a stored
            // document without spending.
            let expected = if DIRECT_KINDS.contains(&view.kind.as_str())
                || COMPOSED_KINDS.contains(&view.kind.as_str())
            {
                "spend"
            } else if WRITE_KINDS.contains(&view.kind.as_str())
                || EXECUTOR_ONLY_KINDS.contains(&view.kind.as_str())
                || STORED_KINDS.contains(&view.kind.as_str())
            {
                "write"
            } else {
                "read"
            };
            assert_eq!(view.effect, expected, "{}", view.kind);
        }
        assert!(
            !kinds.contains(&CAPABILITIES),
            "the probe must not list itself as a capability"
        );
    }

    /// §6.3: the proxy and waveform kinds are executor rows, not public actions. A caller that
    /// wants one invokes the studio action that owns the authorization and version check.
    #[test]
    fn the_executor_only_kinds_have_no_public_action() {
        for kind in EXECUTOR_ONLY_KINDS {
            assert!(
                crate::registry::registry().get(kind).is_none(),
                "{kind} must stay an executor kind, not a public action"
            );
            assert!(
                !KINDS.contains(&kind),
                "{kind} is listed as a probe capability, not as a dispatched action"
            );
        }
    }

    #[test]
    fn every_media_input_schema_is_closed() {
        for name in KINDS.iter().chain(&[CAPABILITIES]) {
            let schema = spec(name).input_schema();
            assert_eq!(
                schema["additionalProperties"],
                json!(false),
                "{name}: the input schema must refuse unknown fields"
            );
        }
    }

    #[test]
    fn render_html_requires_exactly_one_document() {
        let both = RenderHtmlIn {
            html: Some("<p>x</p>".into()),
            input: Some("inputs/source".into()),
            ..Default::default()
        };
        assert!(both.params().is_err(), "two documents must be refused");
        let neither = RenderHtmlIn::default();
        assert!(neither.params().is_err(), "no document must be refused");
        let empty = RenderHtmlIn {
            html: Some(String::new()),
            ..Default::default()
        };
        assert!(empty.params().is_err(), "an empty document must be refused");
    }

    #[test]
    fn compile_refuses_an_empty_shot_list() {
        let input = CompileVideoIn {
            documents: None,
            run_id: None,
            shots: Vec::new(),
            cadence: None,
            emit_shot_timeline: None,
            name: None,
            width: None,
            height: None,
        };
        assert!(input.params().is_err(), "a compile needs at least one shot");
    }

    #[test]
    fn ocr_refuses_a_language_and_a_mode_the_image_does_not_serve() {
        let language = OcrIn {
            documents: None,
            input: "inputs/page.png".into(),
            lang: Some("deu".into()),
            psm: None,
        };
        assert!(
            language.params().is_err(),
            "an uninstalled language is refused"
        );
        let psm = OcrIn {
            documents: None,
            input: "inputs/page.png".into(),
            lang: None,
            psm: Some(4),
        };
        assert!(psm.params().is_err(), "an unserved psm is refused");
    }
}

#[cfg(test)]
mod declared {
    use super::*;
    use serde_json::json;

    /// The kinds that write exactly one artefact, and the ones that write none.
    ///
    /// This table is the decision, so a new kind cannot arrive without someone choosing a side:
    /// `declared_outputs` returns an empty set for anything unlisted, and an artefact that is
    /// written but not declared is silently discarded by the executor.
    ///
    /// M5V W5 added the three timeline kinds below; each declares the one file §6.3 names, so
    /// this table had to grow with them. W6 adds the proxy and waveform kinds, whose executors
    /// write one file each. `media.inspect_app` archives one `screenshots.zip` per run, so it
    /// writes exactly one artefact too.
    const ONE_ARTEFACT: [&str; 12] = [
        RENDER_HTML,
        RENDER_MERMAID,
        COMPILE_VIDEO,
        PRODUCE_VIDEO,
        RECORD_BROWSER,
        RUN_GHERKIN,
        RENDER_TIMELINE,
        RENDER_SEGMENT,
        EXPORT_CAPTIONS,
        PROXY,
        WAVEFORM,
        INSPECT_APP,
    ];

    #[test]
    fn every_kind_is_accounted_for() {
        for kind in KINDS.iter().chain(EXECUTOR_ONLY_KINDS.iter()) {
            let outputs = declared_outputs(kind, &json!({}));
            let expected = if *kind == crate::media_selectors::ACTION || *kind == QA_PAGE {
                2
            } else {
                usize::from(ONE_ARTEFACT.contains(kind))
            };
            assert_eq!(outputs.len(), expected, "{kind} declares {outputs:?}");
        }
    }

    #[test]
    fn the_proxy_and_waveform_name_the_files_their_executors_write() {
        let proxy = declared_outputs(PROXY, &json!({}));
        assert_eq!(proxy.len(), 1);
        assert_eq!(proxy[0].name, "proxy.mp4");
        assert_eq!(proxy[0].content_type, "video/mp4");

        let waveform = declared_outputs(WAVEFORM, &json!({}));
        assert_eq!(waveform.len(), 1);
        assert_eq!(waveform[0].name, "waveform.json");
        assert_eq!(waveform[0].content_type, "application/json");
    }

    #[test]
    fn render_names_the_file_the_executor_writes() {
        // browser/render.rs:78 — `format!("{name}.{format}")`.
        let default = declared_outputs(RENDER_HTML, &json!({}));
        assert_eq!(default.len(), 1);
        assert_eq!(default[0].name, "render.pdf");
        assert_eq!(default[0].content_type, "application/pdf");

        let png = declared_outputs(RENDER_HTML, &json!({"name": "poster", "format": "png"}));
        assert_eq!(png[0].name, "poster.png");
        assert_eq!(png[0].content_type, "image/png");
    }

    #[test]
    fn run_gherkin_names_the_report_the_executor_writes() {
        let declared = declared_outputs(RUN_GHERKIN, &json!({}));
        assert_eq!(declared.len(), 1);
        assert_eq!(declared[0].name, "report.json");
        assert_eq!(declared[0].content_type, "application/json");
    }

    #[test]
    fn compile_names_the_file_the_executor_writes() {
        // ffmpeg/compile.rs:92 — `DEFAULT_NAME = "compile.mp4"`, the param verbatim otherwise.
        assert_eq!(
            declared_outputs(COMPILE_VIDEO, &json!({}))[0].name,
            "compile.mp4"
        );
        assert_eq!(
            declared_outputs(COMPILE_VIDEO, &json!({"name": "film.mp4"}))[0].name,
            "film.mp4"
        );
    }

    #[test]
    fn produce_and_record_name_the_files_their_executors_write() {
        // browser/produce.rs:1892 reads `params.name`, which ProduceVideoIn never emits.
        assert_eq!(
            declared_outputs(PRODUCE_VIDEO, &json!({"part_id": "p1"}))[0].name,
            "produce.mp4"
        );
        // browser/record.rs:182 — `{base}.mp4`, base = `part_id` else `recording`.
        assert_eq!(
            declared_outputs(RECORD_BROWSER, &json!({}))[0].name,
            "recording.mp4"
        );
        assert_eq!(
            declared_outputs(RECORD_BROWSER, &json!({"part_id": "anim001"}))[0].name,
            "anim001.mp4"
        );
        assert_eq!(
            declared_outputs(RECORD_BROWSER, &json!({"part_id": "anim001.mp4"}))[0].name,
            "anim001.mp4",
            "an already-suffixed stem is not doubled"
        );
    }

    #[test]
    fn record_clips_and_capture_documents_declare_their_files() {
        let declared = declared_outputs(
            RECORD_BROWSER,
            &json!({
                "part_id": "opts001",
                "record_clips": true,
                "steps": [
                    {"kind": "screenshot", "name": "ready"},
                    {"kind": "screenshot", "name": "done.png"},
                    {"kind": "capture_document", "name": "captured"},
                    {"kind": "capture_document", "name": "page.html"},
                ],
            }),
        );
        let names: Vec<&str> = declared
            .iter()
            .map(|declared| declared.name.as_str())
            .collect();
        assert_eq!(
            names,
            vec![
                "opts001.mp4",
                "ready.png",
                "ready.mp4",
                "done.png",
                "done.mp4",
                "captured.html",
                "page.html",
            ]
        );
        assert_eq!(declared[2].content_type, "video/mp4");
        assert_eq!(declared[5].content_type, "text/html");
        assert_eq!(declared[6].content_type, "text/html");
    }

    #[test]
    fn record_browser_honours_the_output_container() {
        let webm = declared_outputs(
            RECORD_BROWSER,
            &json!({"part_id": "opts001", "output_format": "webm"}),
        );
        assert_eq!(webm.len(), 1);
        assert_eq!(webm[0].name, "opts001.webm");
        assert_eq!(webm[0].content_type, "video/webm");

        let gif = declared_outputs(
            RECORD_BROWSER,
            &json!({
                "part_id": "anim001.mp4",
                "recording_config": {"output_format": "gif"},
            }),
        );
        assert_eq!(gif.len(), 1);
        assert_eq!(
            gif[0].name, "anim001.gif",
            "the known media suffix is replaced by the chosen container"
        );
        assert_eq!(gif[0].content_type, "image/gif");

        // `recording_config.output_format` wins over the top-level field, as in record.rs.
        let nested = declared_outputs(
            RECORD_BROWSER,
            &json!({
                "part_id": "both",
                "output_format": "webm",
                "recording_config": {"output_format": "gif"},
            }),
        );
        assert_eq!(nested[0].name, "both.gif");
        assert_eq!(nested[0].content_type, "image/gif");
    }

    #[test]
    fn record_browser_declares_legacy_screen_capture_steps() {
        let steps = json!([
            {"capture_id": "before"},
            {"action": "click", "selector": "#go", "capture_id": "after", "settle_ms": 100},
        ]);
        let plain = declared_outputs(
            RECORD_BROWSER,
            &json!({"part_id": "screens", "steps": steps.clone()}),
        );
        let names: Vec<(&str, &str)> = plain
            .iter()
            .map(|declared| (declared.name.as_str(), declared.content_type))
            .collect();
        assert_eq!(
            names,
            vec![
                ("screens.mp4", "video/mp4"),
                ("before.png", "image/png"),
                ("after.png", "image/png"),
            ]
        );

        let with_clips = declared_outputs(
            RECORD_BROWSER,
            &json!({
                "part_id": "screens",
                "record_clips": true,
                "steps": steps,
            }),
        );
        let names: Vec<(&str, &str)> = with_clips
            .iter()
            .map(|declared| (declared.name.as_str(), declared.content_type))
            .collect();
        assert_eq!(
            names,
            vec![
                ("screens.mp4", "video/mp4"),
                ("before.png", "image/png"),
                ("before.mp4", "video/mp4"),
                ("after.png", "image/png"),
                ("after.mp4", "video/mp4"),
            ]
        );
    }

    #[test]
    fn run_gherkin_declares_the_video_and_captured_documents() {
        let declared = declared_outputs(
            RUN_GHERKIN,
            &json!({
                "video": true,
                "feature": "Feature: demo\n  Scenario: a\n    Given I goto \"/\"\n    When I Capture Document \"captured\"\n    Then I see \"x\"\n    And I capture document \"page.HTML\"\n",
            }),
        );
        let names: Vec<(&str, &str)> = declared
            .iter()
            .map(|declared| (declared.name.as_str(), declared.content_type))
            .collect();
        assert_eq!(
            names,
            vec![
                ("report.json", "application/json"),
                ("video.mp4", "video/mp4"),
                ("captured.html", "text/html"),
                ("page.HTML", "text/html"),
            ]
        );
    }

    #[test]
    fn the_kinds_that_write_no_artefact_declare_none() {
        // Their answer IS the result document, or their name is not expressible as one route
        // segment (`thumbnail`/`concat_audio` write under `{namespace}/`) — see the comment on
        // `declared_outputs`. Either way the empty set is deliberate.
        for kind in [
            PROBE_VIDEO,
            ANALYZE_VIDEO,
            ANALYZE_AUDIO,
            OCR,
            THUMBNAIL,
            CONCAT_AUDIO,
        ] {
            assert!(
                declared_outputs(kind, &json!({})).is_empty(),
                "{kind} must declare no artefact"
            );
        }
    }

    #[test]
    fn a_document_map_never_leaks_into_params() {
        // `documents` is read by the action and sent as `runner/v1` inputs; the executor receives
        // it as a downloaded file, so echoing the ids back into `params` would be a second,
        // unchecked source of truth.
        let input: RenderHtmlIn = serde_json::from_value(json!({
            "html": "<p>x</p>",
            "documents": {"page.html": Uuid::new_v4()},
        }))
        .expect("the map is accepted");
        assert!(input.documents.is_some());
        let params = input.params().expect("params");
        assert!(
            params.get("documents").is_none(),
            "params must not carry the document map: {params}"
        );
    }

    #[test]
    fn headful_and_headless_false_are_refused_with_the_typed_code() {
        let base = json!({
            "html": "<p>a page</p>",
            "duration_ms": 1000,
            "width": 320,
            "height": 240,
        });
        // Mutation control: if the action layer accepted a headed request, `params()` would be
        // Ok and each `expect_err` below would fail.
        for (field, extra) in [
            ("headful", json!({"headful": true})),
            (
                "recording_config.headless",
                json!({"recording_config": {"headless": false}}),
            ),
        ] {
            let mut value = base.clone();
            for (key, item) in extra.as_object().expect("an object") {
                value[key.as_str()] = item.clone();
            }
            let input: RecordBrowserIn =
                serde_json::from_value(value).expect("the outer input shape deserializes");
            let error = input.params().expect_err("a headed request is refused");
            assert_eq!(error.status, 422, "{}", error.detail);
            assert!(
                error.errors.iter().any(|entry| {
                    entry.field == field
                        && entry.code == HEADFUL_REFUSAL
                        && entry.detail.contains("headful_not_supported")
                }),
                "{field}: {:?}",
                error.errors
            );
        }
        // `headful: false` and `recording_config.headless: true` are the headless defaults.
        let mut value = base;
        value["headful"] = json!(false);
        value["recording_config"] = json!({"headless": true});
        let input: RecordBrowserIn =
            serde_json::from_value(value).expect("the headless input deserializes");
        let params = input.params().expect("a headless request is accepted");
        assert_eq!(params["headful"], json!(false));
    }

    #[test]
    fn produce_video_exposes_theme_name_and_animation() {
        let schema =
            serde_json::to_value(schemars::schema_for!(ProduceVideoIn)).expect("a schema document");
        let properties = schema
            .get("properties")
            .and_then(Value::as_object)
            .expect("the input schema carries properties");
        assert!(properties.contains_key("theme_name"), "{schema}");
        assert!(properties.contains_key("animation"), "{schema}");
        let input: ProduceVideoIn = serde_json::from_value(json!({
            "part_id": "p1",
            "html": "<p>x</p>",
            "theme_name": "brand",
            "animation": "fade",
        }))
        .expect("a valid animation input");
        let params = input.params().expect("the input serialises");
        assert_eq!(params["theme_name"], json!("brand"));
        assert_eq!(params["animation"], json!("fade"));
    }
}
