//! `media.verify_recording` — the generalised recording and demo-film verification action
//! (#2935 P4).
//!
//! One invocation loads the artifact documents the caller names — the film, the caption sidecar,
//! the marks document, the standalone deck, the screenshots, the selector/DOM evidence and any
//! additional named files — and judges them through [`conveyor_produce::verify_recording`]:
//!
//! * every named document must exist, be active and carry the expected content type;
//! * the marks document must contain every expected mark at its expected time;
//! * every expected screenshot must be supplied and be a real PNG/JPEG;
//! * the film's ffprobe shape must be 1920×1080 at 16:9, 30 fps, H.264 High yuv420p, AAC 48 kHz
//!   stereo, a duration equal to the expected total ±1 frame, and a `mov_text` subtitle stream
//!   when `caption_mode` is `soft` (the default); a `burn_in` film draws its captions into the
//!   picture and needs no subtitle stream;
//! * every text artifact is scanned for secrets and private infrastructure references with the
//!   same rules `produce.package` applies;
//! * optional cleanup/restore evidence must be clean.
//!
//! An ffprobe document may be supplied as `probe_evidence` (offline judging or re-judging stored
//! evidence); when absent, the action writes the film bytes to a temporary file and runs
//! `ffprobe -print_format json -show_format -show_streams` itself. The temporary film is removed
//! by an RAII guard on every exit (success, ffprobe failure, write failure, cancellation, timeout
//! and panic), and the scratch directory is selected by `CONVEYOR_PROBE_SCRATCH_DIR` when set,
//! otherwise by the process temp dir, `/dev/shm` and `/var/tmp` in that order.
//!
//! A clean set stores one `conveyor.verify_recording/1` `application/json` report document (via
//! the shared `create_from_bytes` path) and returns its id. Any finding refuses the invocation
//! with HTTP 422, the first finding's typed code in the problem `type`, and every finding in
//! `errors[]`; a refused invocation writes no report document.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_domain::TenantId;
use conveyor_produce::verify_recording as pure;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::documents::actions::{NewBytesDocument, create_from_bytes, fetch_bytes};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::FieldError;

/// The action's registered name.
pub const ACTION: &str = "media.verify_recording";

/// The stored report's display title.
const REPORT_TITLE: &str = "Recording verification report";

// ── input ──────────────────────────────────────────────────────────────────────────────────

/// One stored screenshot document, named by its scene id or file stem.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScreenshotIn {
    /// The screenshot's scene id or file name; unique in the request.
    pub name: String,
    /// The stored PNG/JPEG document.
    pub document: Uuid,
}

/// One mark the caller expects in the marks document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExpectedMarkIn {
    /// The mark key.
    pub key: String,
    /// The expected time on the final timeline, in seconds; absent checks presence only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_seconds: Option<f64>,
    /// How far the stored mark may sit from `at_seconds`; defaults to 0.05 s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance_seconds: Option<f64>,
}

/// How the verified film carries its captions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum VerifyCaptionModeIn {
    /// Soft `mov_text` subtitles: the probe must carry a `mov_text` subtitle stream (the default).
    #[default]
    Soft,
    /// Captions burned into the picture: no subtitle stream is required.
    BurnIn,
    /// A film with no captions: no subtitle stream is required.
    None,
}

/// Optional cleanup/restore evidence for a recording that changed state.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CleanupIn {
    /// Residual artifacts left behind; must be empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub residual_artifacts: Vec<String>,
    /// Whether the state the recording changed was restored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restored: Option<bool>,
}

/// `media.verify_recording` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VerifyRecordingIn {
    /// The stored `video/mp4` film to verify.
    pub film_document: Uuid,
    /// An optional stored caption sidecar (`application/x-subrip` or `text/vtt`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captions_document: Option<Uuid>,
    /// An optional stored marks JSON document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marks_document: Option<Uuid>,
    /// An optional stored standalone deck (`pptx` or `pdf`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck_document: Option<Uuid>,
    /// Stored screenshot documents (`image/png` or `image/jpeg`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub screenshots: Vec<ScreenshotIn>,
    /// An optional stored selector/DOM evidence JSON document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector_evidence_document: Option<Uuid>,
    /// Additional expected files: name → stored document id. Each must exist, be active and
    /// carry non-empty bytes.
    #[serde(default)]
    pub expected_files: BTreeMap<String, Uuid>,
    /// The marks the marks document must contain, with optional expected times.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub expected_marks: Vec<ExpectedMarkIn>,
    /// Screenshot names that must appear among `screenshots`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub expected_screenshots: Vec<String>,
    /// The expected total duration in seconds; wins over `chapters_seconds`. One of the two is
    /// required.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_duration_seconds: Option<f64>,
    /// Per-chapter expected durations in seconds; their sum is the expected total duration.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chapters_seconds: Vec<f64>,
    /// Optional ffprobe JSON evidence (`-print_format json -show_format -show_streams`). When
    /// supplied it is judged directly and no `ffprobe` process is started; when absent the action
    /// probes the stored film bytes with `ffprobe`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub probe_evidence: Option<Value>,
    /// How the film carries captions: `soft` (the default) requires a `mov_text` subtitle stream,
    /// `burn_in` requires none because the captions are rendered into the picture, and `none`
    /// expects no captions at all.
    #[serde(default)]
    pub caption_mode: VerifyCaptionModeIn,
    /// Optional cleanup/restore evidence to check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cleanup: Option<CleanupIn>,
}

// ── output ─────────────────────────────────────────────────────────────────────────────────

/// One finding in the wire result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct VerifyRecordingFindingOut {
    pub code: String,
    pub field: String,
    pub detail: String,
}

impl From<pure::Finding> for VerifyRecordingFindingOut {
    fn from(finding: pure::Finding) -> Self {
        Self {
            code: finding.code,
            field: finding.field,
            detail: finding.detail,
        }
    }
}

/// The observed ffprobe shape, as the report records it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct VerifyRecordingShapeOut {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub display_aspect_ratio: Option<String>,
    pub aspect: Option<String>,
    pub fps: Option<f64>,
    pub video_codec: Option<String>,
    pub video_profile: Option<String>,
    pub pix_fmt: Option<String>,
    pub audio_codec: Option<String>,
    pub audio_sample_rate: Option<u32>,
    pub audio_channels: Option<u32>,
    pub subtitle_codec: Option<String>,
    pub duration_seconds: Option<f64>,
}

impl From<pure::Shape> for VerifyRecordingShapeOut {
    fn from(shape: pure::Shape) -> Self {
        Self {
            width: shape.width,
            height: shape.height,
            display_aspect_ratio: shape.display_aspect_ratio,
            aspect: shape.aspect,
            fps: shape.fps,
            video_codec: shape.video_codec,
            video_profile: shape.video_profile,
            pix_fmt: shape.pix_fmt,
            audio_codec: shape.audio_codec,
            audio_sample_rate: shape.audio_sample_rate,
            audio_channels: shape.audio_channels,
            subtitle_codec: shape.subtitle_codec,
            duration_seconds: shape.duration_seconds,
        }
    }
}

/// `media.verify_recording` output: a passing verdict and the stored report document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct VerifyRecordingOut {
    /// Always `pass`; a finding refuses the invocation instead.
    pub verdict: String,
    /// The stored `application/json` verification report document.
    pub report_document_id: Uuid,
    /// SHA-256 of the stored report bytes.
    pub report_content_hash: String,
    /// The stored report byte length.
    pub report_size_bytes: i64,
    /// Findings, empty on a pass.
    pub findings: Vec<VerifyRecordingFindingOut>,
    /// The observed ffprobe shape.
    pub shape: Option<VerifyRecordingShapeOut>,
    /// The film's measured duration in seconds.
    pub duration_seconds: Option<f64>,
    /// The expected total duration in seconds.
    pub expected_duration_seconds: Option<f64>,
    /// The artifact roles the verification checked.
    pub checked_documents: Vec<String>,
    /// Secret/private-reference findings (zero on a pass).
    pub scan_findings: u32,
    /// `supplied` when `probe_evidence` was judged, `ffprobe` when the action probed the film.
    pub probe_source: String,
}

// ── helpers ────────────────────────────────────────────────────────────────────────────────

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

enum Loaded {
    Document(pure::Document),
    Missing(String),
}

async fn load_document(
    tx: &mut PgConnection,
    tenant: TenantId,
    document_id: Uuid,
    role: &str,
    name: &str,
    field: &str,
) -> Result<Loaded, ActionError> {
    match fetch_bytes(&mut *tx, tenant, document_id, ACTION).await {
        Ok(loaded) => Ok(Loaded::Document(pure::Document {
            role: role.to_owned(),
            name: name.to_owned(),
            content_type: loaded.content_type,
            bytes: loaded.bytes,
        })),
        Err(error) if error.status == 404 => Ok(Loaded::Missing(format!(
            "{field}: document {document_id} is absent, inactive or has no stored bytes ({})",
            error.detail
        ))),
        Err(error) => Err(error),
    }
}

fn push_loaded(evidence: &mut pure::Evidence, role: &str, field: &str, lookup: Loaded) {
    match lookup {
        Loaded::Document(document) => evidence.documents.push(document),
        Loaded::Missing(detail) => evidence.missing.push(pure::MissingDocument {
            role: role.to_owned(),
            field: field.to_owned(),
            detail,
        }),
    }
}

fn expected_duration(input: &VerifyRecordingIn) -> Result<f64, ActionError> {
    if let Some(seconds) = input.expected_duration_seconds {
        if !seconds.is_finite() || seconds < 0.0 {
            return Err(invalid(
                "expected_duration_seconds",
                "invalid_value",
                "must be a non-negative finite number of seconds",
            ));
        }
        return Ok(seconds);
    }
    if input.chapters_seconds.is_empty() {
        return Err(invalid(
            "expected_duration_seconds",
            "required",
            "supply expected_duration_seconds or chapters_seconds",
        ));
    }
    let mut total = 0.0;
    for (index, seconds) in input.chapters_seconds.iter().enumerate() {
        if !seconds.is_finite() || *seconds <= 0.0 {
            return Err(invalid(
                &format!("chapters_seconds.{index}"),
                "invalid_value",
                "must be a positive finite number of seconds",
            ));
        }
        total += seconds;
    }
    Ok(total)
}

fn refusal_code(code: &str) -> &'static str {
    match code {
        "malformed_shape" => "malformed_shape",
        "missing_mark" => "missing_mark",
        "wrong_mark_time" => "wrong_mark_time",
        "missing_file" => "missing_file",
        "invalid_file" => "invalid_file",
        "missing_screenshot" => "missing_screenshot",
        "wrong_duration" => "wrong_duration",
        "secret" => "secret",
        "private_reference" => "private_reference",
        "cleanup_residual" => "cleanup_residual",
        "restore_failed" => "restore_failed",
        _ => "verification_failed",
    }
}

enum ProbeFailure {
    Unavailable(String),
    /// No candidate scratch directory could hold the film bytes. `candidates` names every
    /// attempted directory and why it failed; `capacity` records whether at least one failure
    /// was ENOSPC/EDQUOT rather than a permission or directory error.
    InsufficientSpace {
        film_bytes: usize,
        candidates: Vec<String>,
        capacity: bool,
    },
    Malformed(String),
}

/// Where ffprobe lives: the explicit override, the standard absolute locations (including the
/// Homebrew prefix used on developer machines) and finally `PATH`.
fn ffprobe_binary() -> String {
    if let Ok(configured) = std::env::var("CONVEYOR_FFPROBE_BIN") {
        let trimmed = configured.trim();
        if !trimmed.is_empty() && std::path::Path::new(trimmed).is_file() {
            return trimmed.to_owned();
        }
    }
    for candidate in [
        "/usr/bin/ffprobe",
        "/usr/local/bin/ffprobe",
        "/opt/homebrew/bin/ffprobe",
        "/opt/homebrew/opt/ffmpeg-full/bin/ffprobe",
    ] {
        if std::path::Path::new(candidate).is_file() {
            return candidate.to_owned();
        }
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for directory in std::env::split_paths(&paths) {
            let candidate = directory.join("ffprobe");
            if candidate.is_file() {
                return candidate.display().to_string();
            }
        }
    }
    "ffprobe".to_owned()
}

/// The documented environment override naming the scratch directory (or platform-separated list
/// of candidate scratch directories) that may hold the temporary film. When set and non-empty it
/// takes precedence over the fixed defaults (`TMPDIR`, `/dev/shm`, `/var/tmp`), so a deployed pod
/// with a read-only root filesystem can point the probe at its mounted writable scratch volume.
pub const PROBE_SCRATCH_DIR_ENV: &str = "CONVEYOR_PROBE_SCRATCH_DIR";

/// The directories `run_ffprobe` may hold the film in, in order: the configured/mounted scratch
/// directory (`CONVEYOR_PROBE_SCRATCH_DIR`, when set), then the process temp dir, then `/dev/shm`
/// and `/var/tmp` (#3286: the deployed serve pod runs with a read-only root filesystem, so `/tmp`
/// is not writable and the probe must fall back to a writable mount).
fn probe_temp_dirs() -> Vec<std::path::PathBuf> {
    if let Ok(configured) = std::env::var(PROBE_SCRATCH_DIR_ENV) {
        let trimmed = configured.trim();
        if !trimmed.is_empty() {
            let dirs: Vec<std::path::PathBuf> = std::env::split_paths(trimmed)
                .filter(|path| !path.as_os_str().is_empty())
                .collect();
            if !dirs.is_empty() {
                return dirs;
            }
        }
    }
    vec![
        std::env::temp_dir(),
        std::path::PathBuf::from("/dev/shm"),
        std::path::PathBuf::from("/var/tmp"),
    ]
}

/// Removes the probe's temporary film when it leaves scope: on success, ffprobe error, partial
/// write error, cancellation, timeout and panic alike.
struct ProbeTempFile {
    path: std::path::PathBuf,
}

impl ProbeTempFile {
    fn new(path: std::path::PathBuf) -> Self {
        Self { path }
    }
}

impl Drop for ProbeTempFile {
    fn drop(&mut self) {
        match std::fs::remove_file(&self.path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => tracing::warn!(
                path = %self.path.display(),
                %error,
                "media.verify_recording: could not remove the probe temp film"
            ),
        }
    }
}

/// Whether an I/O error is a capacity failure (ENOSPC / EDQUOT / `StorageFull`), the case the
/// verifier must report as a typed space refusal instead of a bare `ffprobe_unavailable`.
fn is_capacity_error(error: &std::io::Error) -> bool {
    if error.kind() == std::io::ErrorKind::StorageFull {
        return true;
    }
    #[cfg(unix)]
    {
        // ENOSPC is 28 on Linux and macOS; EDQUOT is 122 on Linux and 69 on macOS.
        matches!(error.raw_os_error(), Some(28 | 122 | 69))
    }
    #[cfg(not(unix))]
    {
        false
    }
}

/// Run ffprobe over the film bytes through one bounded temporary file. The RAII guard removes
/// the temporary film on every exit path, including a partially written candidate and a dropped
/// (cancelled) future.
async fn run_ffprobe(bytes: &[u8]) -> Result<Value, ProbeFailure> {
    let mut guard: Option<ProbeTempFile> = None;
    let mut errors: Vec<String> = Vec::new();
    let mut capacity_failure = false;
    for directory in probe_temp_dirs() {
        if !directory.is_dir() {
            errors.push(format!(
                "{}: not a writable directory ({} bytes film)",
                directory.display(),
                bytes.len()
            ));
            continue;
        }
        let candidate = directory.join(format!("conveyor-verify-recording-{}.mp4", Uuid::now_v7()));
        let pending = ProbeTempFile::new(candidate);
        match std::fs::write(&pending.path, bytes) {
            Ok(()) => {
                guard = Some(pending);
                break;
            }
            Err(error) => {
                // `pending` drops here and removes any partial candidate left by the failed write.
                if is_capacity_error(&error) {
                    capacity_failure = true;
                }
                errors.push(format!(
                    "{}: could not hold the {} bytes film: {error}",
                    directory.display(),
                    bytes.len()
                ));
            }
        }
    }
    let Some(guard) = guard else {
        // Both a capacity failure and an unwritable candidate set are a typed scratch refusal
        // naming the film size and each failed directory; never a bare ffprobe_unavailable.
        return Err(ProbeFailure::InsufficientSpace {
            film_bytes: bytes.len(),
            candidates: errors,
            capacity: capacity_failure,
        });
    };
    let tool = ffprobe_binary();
    let args = vec![
        "-v".to_owned(),
        "error".to_owned(),
        "-print_format".to_owned(),
        "json".to_owned(),
        "-show_format".to_owned(),
        "-show_streams".to_owned(),
        guard.path.display().to_string(),
    ];
    let finished = conveyor_media::common::process::run(&tool, &args).await;
    // `guard` drops at the end of this function (and on cancellation/panic), removing the film.
    let finished = finished
        .map_err(|error| ProbeFailure::Unavailable(format!("ffprobe could not run: {error}")))?;
    if !finished.ok() {
        return Err(ProbeFailure::Malformed(format!(
            "ffprobe failed: {}",
            finished.tail()
        )));
    }
    serde_json::from_slice(&finished.stdout).map_err(|error| {
        ProbeFailure::Malformed(format!("ffprobe emitted unreadable JSON: {error}"))
    })
}

// ── the handler ───────────────────────────────────────────────────────────────────────────

#[crate::action(
    name = "media.verify_recording",
    version = 1,
    kind = "internal",
    scopes = ["documents:read", "documents:write"],
    idempotent = false,
    timeout_ms = 60_000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_verify_recording(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: VerifyRecordingIn,
) -> Result<VerifyRecordingOut, ActionError> {
    let expected_duration_seconds = expected_duration(&input)?;
    for (index, mark) in input.expected_marks.iter().enumerate() {
        if mark.key.trim().is_empty() {
            return Err(invalid(
                &format!("expected_marks.{index}.key"),
                "too_short",
                "an expected mark needs a non-empty key",
            ));
        }
        if let Some(at) = mark.at_seconds
            && (!at.is_finite() || at < 0.0)
        {
            return Err(invalid(
                &format!("expected_marks.{index}.at_seconds"),
                "invalid_value",
                "must be a non-negative finite number of seconds",
            ));
        }
        if let Some(tolerance) = mark.tolerance_seconds
            && (!tolerance.is_finite() || tolerance < 0.0)
        {
            return Err(invalid(
                &format!("expected_marks.{index}.tolerance_seconds"),
                "invalid_value",
                "must be a non-negative finite number of seconds",
            ));
        }
    }

    let mut evidence = pure::Evidence {
        expected_duration_seconds: Some(expected_duration_seconds),
        expected_marks: input
            .expected_marks
            .iter()
            .map(|mark| pure::ExpectedMark {
                key: mark.key.trim().to_owned(),
                at_seconds: mark.at_seconds,
                tolerance_seconds: mark.tolerance_seconds,
            })
            .collect(),
        expected_screenshots: input.expected_screenshots.clone(),
        cleanup: input.cleanup.as_ref().map(|cleanup| pure::CleanupEvidence {
            residual_artifacts: cleanup.residual_artifacts.clone(),
            restored: cleanup.restored,
        }),
        caption_mode: match input.caption_mode {
            VerifyCaptionModeIn::Soft => pure::CaptionMode::Soft,
            VerifyCaptionModeIn::BurnIn => pure::CaptionMode::BurnIn,
            VerifyCaptionModeIn::None => pure::CaptionMode::None,
        },
        ..Default::default()
    };

    // Film (required).
    let film = load_document(
        tx,
        ctx.tenant,
        input.film_document,
        "film",
        "film",
        "film_document",
    )
    .await?;
    let film_bytes = match film {
        Loaded::Document(document) => {
            let bytes = document.bytes.clone();
            evidence.documents.push(document);
            Some(bytes)
        }
        Loaded::Missing(detail) => {
            evidence.missing.push(pure::MissingDocument {
                role: "film".to_owned(),
                field: "film_document".to_owned(),
                detail,
            });
            None
        }
    };

    // Optional single-document artifacts.
    let optional = [
        (
            input.captions_document,
            "captions",
            "captions",
            "captions_document",
        ),
        (input.marks_document, "marks", "marks", "marks_document"),
        (input.deck_document, "deck", "deck", "deck_document"),
        (
            input.selector_evidence_document,
            "selector_evidence",
            "selector-evidence",
            "selector_evidence_document",
        ),
    ];
    for (document_id, role, name, field) in optional {
        let Some(document_id) = document_id else {
            continue;
        };
        let lookup = load_document(tx, ctx.tenant, document_id, role, name, field).await?;
        push_loaded(&mut evidence, role, field, lookup);
    }

    // Screenshots: named documents.
    let mut seen_screenshots = BTreeSet::new();
    for (index, screenshot) in input.screenshots.iter().enumerate() {
        let name = screenshot.name.trim();
        if name.is_empty() {
            return Err(invalid(
                &format!("screenshots.{index}.name"),
                "too_short",
                "a screenshot needs a non-empty name",
            ));
        }
        if !seen_screenshots.insert(name.to_owned()) {
            return Err(invalid(
                &format!("screenshots.{index}.name"),
                "duplicate",
                format!("screenshot {name:?} is listed more than once"),
            ));
        }
        let role = format!("screenshot:{name}");
        let field = format!("screenshots.{name}");
        let lookup =
            load_document(tx, ctx.tenant, screenshot.document, &role, name, &field).await?;
        push_loaded(&mut evidence, &role, &field, lookup);
    }

    // Expected named files.
    for (name, document_id) in &input.expected_files {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(invalid(
                "expected_files",
                "too_short",
                "an expected file needs a non-empty name",
            ));
        }
        let role = format!("file:{trimmed}");
        let field = format!("expected_files.{trimmed}");
        let lookup = load_document(tx, ctx.tenant, *document_id, &role, trimmed, &field).await?;
        push_loaded(&mut evidence, &role, &field, lookup);
    }

    // Probe evidence: supplied, or obtained by probing the stored film.
    let probe_source = if let Some(probe) = input.probe_evidence {
        evidence.probe = Some(probe);
        "supplied"
    } else if let Some(bytes) = film_bytes {
        match run_ffprobe(&bytes).await {
            Ok(probe) => {
                evidence.probe = Some(probe);
                "ffprobe"
            }
            Err(ProbeFailure::Unavailable(message)) => {
                return Err(ActionError::new(
                    500,
                    "ffprobe_unavailable",
                    format!(
                        "{message}; supply probe_evidence to judge a stored film without a host ffprobe"
                    ),
                ));
            }
            Err(ProbeFailure::InsufficientSpace {
                film_bytes,
                candidates,
                capacity,
            }) => {
                let detail = if capacity {
                    format!(
                        "insufficient scratch space for the {film_bytes}-byte film in every \
                         probe scratch directory: {}",
                        candidates.join("; ")
                    )
                } else {
                    format!(
                        "cannot write the {film_bytes}-byte film to any probe scratch directory: {}",
                        candidates.join("; ")
                    )
                };
                return Err(ActionError::new(
                    507,
                    "insufficient_scratch_space",
                    format!(
                        "{detail}; supply probe_evidence or a writable \
                         {PROBE_SCRATCH_DIR_ENV} directory"
                    ),
                ));
            }
            Err(ProbeFailure::Malformed(message)) => {
                evidence.probe_error = Some(message);
                "ffprobe"
            }
        }
    } else {
        "none"
    };

    let report = pure::verify(&evidence);
    if let Some(first) = report.findings.first() {
        let errors: Vec<FieldError> = report
            .findings
            .iter()
            .map(|finding| FieldError {
                field: finding.field.clone(),
                code: finding.code.clone(),
                detail: finding.detail.clone(),
            })
            .collect();
        let detail = format!(
            "media.verify_recording: {} finding(s); first {} at {}: {}",
            report.findings.len(),
            first.code,
            first.field,
            first.detail
        );
        return Err(ActionError::new(422, refusal_code(&first.code), detail).with_errors(errors));
    }

    let findings_out: Vec<VerifyRecordingFindingOut> = report
        .findings
        .iter()
        .cloned()
        .map(VerifyRecordingFindingOut::from)
        .collect();
    let shape_out = report.shape.clone().map(VerifyRecordingShapeOut::from);
    let checked_out = report.checked_documents.clone();
    let scan_findings = u32::try_from(report.scan.findings).unwrap_or(0);
    let stored = json!({
        "schema": pure::SCHEMA,
        "verdict": "pass",
        "film_document_id": input.film_document,
        "probe_source": probe_source,
        "findings": report.findings,
        "shape": report.shape,
        "duration_seconds": report.duration_seconds,
        "expected_duration_seconds": report.expected_duration_seconds,
        "scan": report.scan,
        "checked_documents": report.checked_documents,
    });
    let bytes = serde_json::to_vec_pretty(&stored).map_err(ActionError::serialize)?;
    let (document, _version) = create_from_bytes(
        &mut *tx,
        &ctx.call(),
        NewBytesDocument {
            action: ACTION,
            title: REPORT_TITLE,
            content_type: "application/json",
            kind: "report",
            project_id: None,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: Some(json!({
                "action": ACTION,
                "schema": pure::SCHEMA,
                "verdict": "pass",
                "film_document_id": input.film_document.to_string(),
                "probe_source": probe_source,
            })),
        },
        bytes,
    )
    .await?;
    let report_document_id = Uuid::parse_str(&document.id).map_err(|error| {
        tracing::error!(%error, document = %document.id, "verify_recording: report id is not a uuid");
        ActionError::internal()
    })?;
    let report_content_hash = document.content_hash.clone().unwrap_or_default();
    let report_size_bytes = document.size_bytes.unwrap_or(0);

    Ok(VerifyRecordingOut {
        verdict: "pass".to_owned(),
        report_document_id,
        report_content_hash,
        report_size_bytes,
        findings: findings_out,
        shape: shape_out,
        duration_seconds: report.duration_seconds,
        expected_duration_seconds: report.expected_duration_seconds,
        checked_documents: checked_out,
        scan_findings,
        probe_source: probe_source.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The guard removes a partially written candidate on a normal drop and on panic unwinding.
    #[test]
    fn probe_temp_file_guard_removes_partial_candidate_on_drop_and_panic() {
        let dir =
            std::env::temp_dir().join(format!("conveyor-probe-guard-{}", Uuid::now_v7().simple()));
        std::fs::create_dir_all(&dir).expect("create the guard test directory");
        let dropped = dir.join("conveyor-verify-recording-drop.mp4");
        {
            let _guard = ProbeTempFile::new(dropped.clone());
            std::fs::write(&dropped, b"partial-film-bytes").expect("write the partial candidate");
        }
        assert!(
            !dropped.exists(),
            "the guard removes the candidate on scope exit: {}",
            dropped.display()
        );

        let panicked = dir.join("conveyor-verify-recording-panic.mp4");
        let outcome = std::panic::catch_unwind({
            let panicked = panicked.clone();
            move || {
                let _guard = ProbeTempFile::new(panicked.clone());
                std::fs::write(&panicked, b"partial").expect("write the partial candidate");
                panic!("simulated panic while the probe temp film is alive");
            }
        });
        assert!(outcome.is_err(), "the simulated panic unwinds");
        assert!(
            !panicked.exists(),
            "the guard removes the candidate on panic: {}",
            panicked.display()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
