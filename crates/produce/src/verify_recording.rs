//! Pure judging for `media.verify_recording` (#2935 P4).
//!
//! The action in `conveyor-actions` owns document loading, the `ffprobe` invocation and the
//! stored verification report; this module owns every verdict. It takes the evidence the action
//! collected — the artifact documents, the expected marks/screenshots/duration, the ffprobe
//! document and the optional cleanup statement — and returns a deterministic list of typed
//! findings. No IO, no clock, no network.
//!
//! ## Acceptance shape
//!
//! A demo film is accepted when its ffprobe document reports: 1920×1080 at 16:9, 30 fps, H.264
//! High with `yuv420p`, AAC 48 kHz stereo, and a duration within one frame (1/30 s) of the
//! expected total. The subtitle requirement follows the film's caption mode: a soft-caption film
//! requires a `mov_text` subtitle stream, while a burn-in film renders its captions into the
//! picture and must not require one. Every mismatch is a `malformed_shape` or `wrong_duration`
//! finding.
//!
//! ## Scanning
//!
//! Every text artifact — captions, marks, selector/DOM evidence and any named text file — goes
//! through `conveyor_produce::package::scan`, so the secret and private-reference rules are the
//! same ones `produce.package` enforces. A finding maps to the typed code `secret` or
//! `private_reference` and never echoes the matched value.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::package;

/// The schema identifier every stored verification report carries.
pub const SCHEMA: &str = "conveyor.verify_recording/1";

/// Acceptance geometry and cadence.
pub const EXPECTED_WIDTH: u32 = 1920;
pub const EXPECTED_HEIGHT: u32 = 1080;
pub const EXPECTED_FPS: f64 = 30.0;
/// The duration tolerance: one frame at 30 fps.
pub const FRAME_SECONDS: f64 = 1.0 / EXPECTED_FPS;

/// Acceptance codecs and stream shape.
pub const EXPECTED_VIDEO_CODEC: &str = "h264";
pub const EXPECTED_VIDEO_PROFILE: &str = "High";
pub const EXPECTED_PIX_FMT: &str = "yuv420p";
pub const EXPECTED_AUDIO_CODEC: &str = "aac";
pub const EXPECTED_AUDIO_SAMPLE_RATE: u32 = 48_000;
pub const EXPECTED_AUDIO_CHANNELS: u32 = 2;
pub const EXPECTED_SUBTITLE_CODEC: &str = "mov_text";

/// The frame rate comparison tolerance (ffprobe rationals round to nearby decimals).
const FPS_EPSILON: f64 = 0.01;
/// The default tolerance for an expected mark's time when the caller states none.
const DEFAULT_MARK_TOLERANCE_SECONDS: f64 = 0.05;

/// The typed finding codes the action refuses by.
pub mod code {
    /// The ffprobe evidence is missing, unreadable, or its stream shape is not the acceptance
    /// shape.
    pub const MALFORMED_SHAPE: &str = "malformed_shape";
    /// An expected mark key is absent from the marks document.
    pub const MISSING_MARK: &str = "missing_mark";
    /// An expected mark exists but its time is outside its tolerance.
    pub const WRONG_MARK_TIME: &str = "wrong_mark_time";
    /// A named artifact document is absent, inactive or has no stored bytes.
    pub const MISSING_FILE: &str = "missing_file";
    /// A named artifact document exists but its bytes/type are not the expected kind.
    pub const INVALID_FILE: &str = "invalid_file";
    /// An expected screenshot name was not supplied.
    pub const MISSING_SCREENSHOT: &str = "missing_screenshot";
    /// The film's measured duration does not equal the expected total within one frame.
    pub const WRONG_DURATION: &str = "wrong_duration";
    /// A text artifact carries a credential or secret literal.
    pub const SECRET: &str = "secret";
    /// A text artifact carries a private hostname, address or path.
    pub const PRIVATE_REFERENCE: &str = "private_reference";
    /// The cleanup statement reports a residual artifact.
    pub const CLEANUP_RESIDUAL: &str = "cleanup_residual";
    /// The restore statement reports the recording's state was not restored.
    pub const RESTORE_FAILED: &str = "restore_failed";
}

/// One typed finding of a verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    /// One of the [`code`] constants.
    pub code: String,
    /// The field or artifact the finding is about.
    pub field: String,
    /// One human sentence; never the matched secret value.
    pub detail: String,
}

impl Finding {
    pub fn new(code: &str, field: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            field: field.into(),
            detail: detail.into(),
        }
    }
}

/// One loaded artifact document, addressed by its declared role.
#[derive(Debug, Clone)]
pub struct Document {
    /// `film`, `captions`, `marks`, `deck`, `selector_evidence`, `screenshot:<name>` or
    /// `file:<name>`.
    pub role: String,
    /// The entry name used in findings and the scan.
    pub name: String,
    /// The declared MIME type.
    pub content_type: String,
    /// The stored bytes.
    pub bytes: Vec<u8>,
}

/// One declared artifact document the action could not load.
#[derive(Debug, Clone)]
pub struct MissingDocument {
    /// The expected role, matching the roles [`Document`] uses.
    pub role: String,
    /// The caller-facing field the missing document came from.
    pub field: String,
    /// Why the document could not be used.
    pub detail: String,
}

/// One expected mark from the caller.
#[derive(Debug, Clone)]
pub struct ExpectedMark {
    pub key: String,
    pub at_seconds: Option<f64>,
    pub tolerance_seconds: Option<f64>,
}

/// The cleanup/restore evidence a caller may supply.
#[derive(Debug, Clone, Default)]
pub struct CleanupEvidence {
    /// Residual artifacts the recording left behind; must be empty.
    pub residual_artifacts: Vec<String>,
    /// Whether the state the recording changed was restored. `None` means not applicable.
    pub restored: Option<bool>,
}

/// Everything the action collected for judging.
#[derive(Debug, Clone, Default)]
pub struct Evidence {
    pub documents: Vec<Document>,
    pub missing: Vec<MissingDocument>,
    pub expected_duration_seconds: Option<f64>,
    pub expected_marks: Vec<ExpectedMark>,
    pub expected_screenshots: Vec<String>,
    /// The ffprobe JSON evidence, either supplied or produced by the action.
    pub probe: Option<Value>,
    /// Why the probe could not be read, when it failed after the film loaded.
    pub probe_error: Option<String>,
    /// Cleanup/restore evidence when applicable.
    pub cleanup: Option<CleanupEvidence>,
    /// Whether the film is expected to carry soft subtitles, burn captions into the picture, or
    /// carry no captions.
    pub caption_mode: CaptionMode,
}

/// How the film carries its captions. A soft-caption film has a `mov_text` subtitle stream; a
/// burn-in film draws captions into the picture and has no subtitle stream to require; a
/// no-caption film has neither.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptionMode {
    /// Soft `mov_text` subtitles muxed as a selectable stream (the default).
    #[default]
    Soft,
    /// Captions burned into the rendered picture; no subtitle stream is required.
    BurnIn,
    /// A film with no captions; no subtitle stream is required.
    None,
}

/// The stream shape parsed from an ffprobe document.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Shape {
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

impl Shape {
    /// Whether the shape matches the acceptance contract (duration is judged separately).
    pub fn is_acceptable(&self) -> bool {
        judge_shape(self).is_empty()
    }

    /// Whether the shape matches the acceptance contract for the given caption mode.
    pub fn is_acceptable_for(&self, caption_mode: CaptionMode) -> bool {
        judge_shape_for(self, caption_mode).is_empty()
    }
}

/// The scan summary recorded in the report.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanSummary {
    pub scanned_entries: usize,
    pub findings: usize,
}

/// The judged verification.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Report {
    pub findings: Vec<Finding>,
    pub shape: Option<Shape>,
    pub duration_seconds: Option<f64>,
    pub expected_duration_seconds: Option<f64>,
    pub scan: ScanSummary,
    pub checked_documents: Vec<String>,
}

/// Parse the stream shape from an ffprobe `-show_format -show_streams` JSON document.
///
/// Every missing or unparseable field stays `None`: an absent measure is never zero, and the
/// shape judge reports it as malformed rather than accepting a default.
pub fn probe_shape(probe: &Value) -> Shape {
    let streams: &[Value] = probe
        .get("streams")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let video = first_stream(streams, "video");
    let audio = first_stream(streams, "audio");
    let subtitle = streams
        .iter()
        .find(|stream| {
            stream.get("codec_type").and_then(Value::as_str) == Some("subtitle")
                && stream.get("codec_name").and_then(Value::as_str) == Some(EXPECTED_SUBTITLE_CODEC)
        })
        .or_else(|| first_stream(streams, "subtitle"));

    let width = video.and_then(|stream| field_u32(stream.get("width")));
    let height = video.and_then(|stream| field_u32(stream.get("height")));
    let display_aspect_ratio = video
        .and_then(|stream| stream.get("display_aspect_ratio"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|ratio| !ratio.is_empty() && *ratio != "0:1")
        .map(str::to_owned);
    let aspect = display_aspect_ratio
        .clone()
        .or_else(|| match (width, height) {
            (Some(width), Some(height)) if height > 0 => Some(ratio_string(width, height)),
            _ => None,
        });
    let fps = video.and_then(|stream| {
        parse_rate(stream.get("avg_frame_rate")).or_else(|| parse_rate(stream.get("r_frame_rate")))
    });

    let format = probe.get("format");
    let duration_seconds = format
        .and_then(|format| parse_seconds(format.get("duration")))
        .or_else(|| video.and_then(|stream| parse_seconds(stream.get("duration"))))
        .or_else(|| {
            let frames = video.and_then(|stream| parse_seconds(stream.get("nb_frames")));
            match (frames, fps) {
                (Some(frames), Some(fps)) if fps > 0.0 => Some(frames / fps),
                _ => None,
            }
        });

    Shape {
        width,
        height,
        display_aspect_ratio,
        aspect,
        fps,
        video_codec: video.and_then(|stream| text(stream, "codec_name")),
        video_profile: video.and_then(|stream| text(stream, "profile")),
        pix_fmt: video.and_then(|stream| text(stream, "pix_fmt")),
        audio_codec: audio.and_then(|stream| text(stream, "codec_name")),
        audio_sample_rate: audio.and_then(|stream| field_u32(stream.get("sample_rate"))),
        audio_channels: audio.and_then(|stream| field_u32(stream.get("channels"))),
        subtitle_codec: subtitle.and_then(|stream| text(stream, "codec_name")),
        duration_seconds,
    }
}

fn first_stream<'a>(streams: &'a [Value], kind: &str) -> Option<&'a Value> {
    streams
        .iter()
        .find(|stream| stream.get("codec_type").and_then(Value::as_str) == Some(kind))
}

fn text(stream: &Value, key: &str) -> Option<String> {
    stream
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn field_u32(value: Option<&Value>) -> Option<u32> {
    let value = value?;
    if let Some(number) = value.as_u64() {
        return u32::try_from(number).ok();
    }
    if let Some(number) = value.as_f64() {
        return (number.is_finite() && (0.0..=f64::from(u32::MAX)).contains(&number))
            .then_some(number as u32);
    }
    value
        .as_str()
        .and_then(|raw| raw.trim().parse::<u32>().ok())
}

fn parse_seconds(value: Option<&Value>) -> Option<f64> {
    let value = value?;
    let parsed = if let Some(number) = value.as_f64() {
        number
    } else {
        value.as_str()?.trim().parse::<f64>().ok()?
    };
    (parsed.is_finite() && parsed >= 0.0).then_some(parsed)
}

/// Parse ffprobe's `avg_frame_rate`/`r_frame_rate` (`"30/1"`, `"30000/1001"` or `"30"`).
fn parse_rate(value: Option<&Value>) -> Option<f64> {
    let raw = match value? {
        Value::String(raw) => raw.as_str(),
        Value::Number(number) => return number.as_f64().filter(|rate| *rate > 0.0),
        _ => return None,
    };
    let rate = match raw.trim().split_once('/') {
        Some((numerator, denominator)) => {
            let numerator = numerator.trim().parse::<f64>().ok()?;
            let denominator = denominator.trim().parse::<f64>().ok()?;
            if denominator == 0.0 {
                return None;
            }
            numerator / denominator
        }
        None => raw.trim().parse::<f64>().ok()?,
    };
    (rate.is_finite() && rate > 0.0).then_some(rate)
}

fn ratio_string(width: u32, height: u32) -> String {
    fn gcd(mut left: u32, mut right: u32) -> u32 {
        while right != 0 {
            let remainder = left % right;
            left = right;
            right = remainder;
        }
        left.max(1)
    }
    let divisor = gcd(width, height);
    format!("{}:{}", width / divisor, height / divisor)
}

/// Normalise an aspect ratio string (`"16:9"`, `"16/9"`) to its reduced tuple.
fn parse_aspect(raw: &str) -> Option<(u32, u32)> {
    let (left, right) = raw.trim().split_once([':', '/'])?;
    let left: u32 = left.trim().parse().ok()?;
    let right: u32 = right.trim().parse().ok()?;
    if left == 0 || right == 0 {
        return None;
    }
    fn gcd(mut a: u32, mut b: u32) -> u32 {
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        a.max(1)
    }
    let divisor = gcd(left, right);
    Some((left / divisor, right / divisor))
}

/// Judge the ffprobe shape against the recording acceptance contract with soft captions required.
pub fn judge_shape(shape: &Shape) -> Vec<Finding> {
    judge_shape_for(shape, CaptionMode::Soft)
}

/// Judge the ffprobe shape against the recording acceptance contract for `caption_mode`. A soft
/// caption film requires the `mov_text` subtitle stream; a burn-in film has burned its captions
/// into the picture and must not be required to carry one.
pub fn judge_shape_for(shape: &Shape, caption_mode: CaptionMode) -> Vec<Finding> {
    let mut findings = Vec::new();
    match (shape.width, shape.height) {
        (Some(width), Some(height)) => {
            if width != EXPECTED_WIDTH || height != EXPECTED_HEIGHT {
                findings.push(Finding::new(
                    code::MALFORMED_SHAPE,
                    "shape.resolution",
                    format!("expected {EXPECTED_WIDTH}x{EXPECTED_HEIGHT}, found {width}x{height}"),
                ));
            }
            if u64::from(width) * 9 != u64::from(height) * 16 {
                findings.push(Finding::new(
                    code::MALFORMED_SHAPE,
                    "shape.aspect",
                    format!("expected a 16:9 picture, found {width}x{height}"),
                ));
            }
        }
        _ => findings.push(Finding::new(
            code::MALFORMED_SHAPE,
            "shape.video",
            "the probe carries no video dimensions",
        )),
    }
    if let Some(display) = &shape.display_aspect_ratio
        && parse_aspect(display) != Some((16, 9))
    {
        findings.push(Finding::new(
            code::MALFORMED_SHAPE,
            "shape.aspect",
            format!("expected display aspect ratio 16:9, found {display:?}"),
        ));
    }
    match shape.fps {
        Some(fps) if (fps - EXPECTED_FPS).abs() <= FPS_EPSILON => {}
        Some(fps) => findings.push(Finding::new(
            code::MALFORMED_SHAPE,
            "shape.fps",
            format!("expected {EXPECTED_FPS} fps, found {fps}"),
        )),
        None => findings.push(Finding::new(
            code::MALFORMED_SHAPE,
            "shape.fps",
            "the probe carries no frame rate",
        )),
    }
    check_codec(
        &mut findings,
        "shape.video_codec",
        shape.video_codec.as_deref(),
        EXPECTED_VIDEO_CODEC,
    );
    check_codec(
        &mut findings,
        "shape.video_profile",
        shape.video_profile.as_deref(),
        EXPECTED_VIDEO_PROFILE,
    );
    check_codec(
        &mut findings,
        "shape.pix_fmt",
        shape.pix_fmt.as_deref(),
        EXPECTED_PIX_FMT,
    );
    if shape.audio_codec.is_none()
        && shape.audio_sample_rate.is_none()
        && shape.audio_channels.is_none()
    {
        findings.push(Finding::new(
            code::MALFORMED_SHAPE,
            "shape.audio",
            "the probe carries no audio stream",
        ));
    } else {
        check_codec(
            &mut findings,
            "shape.audio_codec",
            shape.audio_codec.as_deref(),
            EXPECTED_AUDIO_CODEC,
        );
        if shape.audio_sample_rate != Some(EXPECTED_AUDIO_SAMPLE_RATE) {
            findings.push(Finding::new(
                code::MALFORMED_SHAPE,
                "shape.audio_sample_rate",
                format!(
                    "expected {EXPECTED_AUDIO_SAMPLE_RATE} Hz, found {:?}",
                    shape.audio_sample_rate
                ),
            ));
        }
        if shape.audio_channels != Some(EXPECTED_AUDIO_CHANNELS) {
            findings.push(Finding::new(
                code::MALFORMED_SHAPE,
                "shape.audio_channels",
                format!(
                    "expected {EXPECTED_AUDIO_CHANNELS} channels, found {:?}",
                    shape.audio_channels
                ),
            ));
        }
    }
    if caption_mode == CaptionMode::Soft
        && shape.subtitle_codec.as_deref() != Some(EXPECTED_SUBTITLE_CODEC)
    {
        findings.push(Finding::new(
            code::MALFORMED_SHAPE,
            "shape.subtitle",
            format!(
                "expected a {EXPECTED_SUBTITLE_CODEC} subtitle stream, found {:?}",
                shape.subtitle_codec
            ),
        ));
    }
    findings
}

fn check_codec(findings: &mut Vec<Finding>, field: &str, actual: Option<&str>, expected: &str) {
    match actual {
        Some(value) if value.eq_ignore_ascii_case(expected) => {}
        Some(value) => findings.push(Finding::new(
            code::MALFORMED_SHAPE,
            field,
            format!("expected {expected:?}, found {value:?}"),
        )),
        None => findings.push(Finding::new(
            code::MALFORMED_SHAPE,
            field,
            format!("expected {expected:?}, found no stream field"),
        )),
    }
}

/// Judge the duration against the expected total: equal within one frame.
pub fn judge_duration(shape: &Shape, expected: Option<f64>) -> Vec<Finding> {
    let Some(expected) = expected else {
        return Vec::new();
    };
    let Some(actual) = shape.duration_seconds else {
        return vec![Finding::new(
            code::WRONG_DURATION,
            "duration_seconds",
            format!("expected {expected:.3}s, but the probe carries no duration"),
        )];
    };
    if (actual - expected).abs() > FRAME_SECONDS + 1e-6 {
        return vec![Finding::new(
            code::WRONG_DURATION,
            "duration_seconds",
            format!("expected {expected:.3}s ±1 frame ({FRAME_SECONDS:.4}s), found {actual:.3}s"),
        )];
    }
    Vec::new()
}

/// Judge a marks document against the expected marks.
pub fn judge_marks(value: &Value, expected: &[ExpectedMark]) -> Vec<Finding> {
    let Some(entries) = mark_entries(value) else {
        return vec![Finding::new(
            code::INVALID_FILE,
            "marks_document",
            "the marks document is not a list of {key, at_seconds} marks",
        )];
    };
    let mut findings = Vec::new();
    for want in expected {
        let key = want.key.trim();
        let found: Vec<&(String, Option<f64>)> = entries
            .iter()
            .filter(|(entry_key, _)| entry_key == key)
            .collect();
        if found.is_empty() {
            findings.push(Finding::new(
                code::MISSING_MARK,
                format!("marks.{key}"),
                format!("expected mark {key:?} is absent from the marks document"),
            ));
            continue;
        }
        if let Some(expected_at) = want.at_seconds {
            let tolerance = want
                .tolerance_seconds
                .unwrap_or(DEFAULT_MARK_TOLERANCE_SECONDS);
            let aligned = found.iter().any(|(_, at)| {
                at.is_some_and(|actual| (actual - expected_at).abs() <= tolerance + 1e-9)
            });
            if !aligned {
                let actual: Vec<Option<f64>> = found.iter().map(|(_, at)| *at).collect();
                findings.push(Finding::new(
                    code::WRONG_MARK_TIME,
                    format!("marks.{key}"),
                    format!(
                        "expected mark {key:?} at {expected_at:.3}s ±{tolerance:.3}s, found {actual:?}"
                    ),
                ));
            }
        }
    }
    findings
}

fn mark_entries(value: &Value) -> Option<Vec<(String, Option<f64>)>> {
    let entries = value
        .as_array()
        .or_else(|| value.get("marks").and_then(Value::as_array))?;
    let mut marks = Vec::with_capacity(entries.len());
    for entry in entries {
        let object = entry.as_object()?;
        let key = object
            .get("key")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|key| !key.is_empty())?;
        let at_seconds = object
            .get("at_seconds")
            .and_then(Value::as_f64)
            .or_else(|| object.get("at").and_then(Value::as_f64))
            .or_else(|| object.get("seconds").and_then(Value::as_f64));
        marks.push((key.to_owned(), at_seconds));
    }
    Some(marks)
}

fn is_text_type(content_type: &str) -> bool {
    matches!(
        content_type,
        "application/json" | "application/xml" | "application/x-subrip" | "image/svg+xml"
    ) || content_type.starts_with("text/")
}

/// Judge the whole evidence set and produce one report.
pub fn verify(evidence: &Evidence) -> Report {
    let mut findings = Vec::new();
    let mut checked_documents = Vec::new();

    // 1. Declared documents that could not be loaded.
    for missing in &evidence.missing {
        findings.push(Finding::new(
            code::MISSING_FILE,
            missing.field.clone(),
            missing.detail.clone(),
        ));
    }
    let missing_roles: Vec<&str> = evidence.missing.iter().map(|m| m.role.as_str()).collect();
    let find = |role: &str| {
        evidence
            .documents
            .iter()
            .find(|document| document.role == role)
    };

    // 2. The required film.
    match find("film") {
        Some(document) => {
            checked_documents.push("film".to_owned());
            if document.content_type != "video/mp4" {
                findings.push(Finding::new(
                    code::INVALID_FILE,
                    "film_document",
                    format!("expected video/mp4, found {:?}", document.content_type),
                ));
            } else if document.bytes.is_empty() {
                findings.push(Finding::new(
                    code::INVALID_FILE,
                    "film_document",
                    "the film document carries no bytes",
                ));
            }
        }
        None if !missing_roles.contains(&"film") => {
            findings.push(Finding::new(
                code::MISSING_FILE,
                "film_document",
                "the film document is required",
            ));
        }
        None => {}
    }

    // 3. Optional artifact documents.
    if let Some(document) = find("captions") {
        checked_documents.push("captions".to_owned());
        check_document_type(
            &mut findings,
            document,
            "captions_document",
            &["application/x-subrip", "text/vtt"],
        );
    }
    if let Some(document) = find("deck") {
        checked_documents.push("deck".to_owned());
        check_document_type(
            &mut findings,
            document,
            "deck_document",
            &[
                "application/vnd.openxmlformats-officedocument.presentationml.presentation",
                "application/pdf",
            ],
        );
        if document.content_type
            == "application/vnd.openxmlformats-officedocument.presentationml.presentation"
            && !document.bytes.starts_with(b"PK\x03\x04")
        {
            findings.push(Finding::new(
                code::INVALID_FILE,
                "deck_document",
                "the pptx deck does not start with a ZIP header",
            ));
        } else if document.content_type == "application/pdf"
            && !document.bytes.starts_with(b"%PDF-")
        {
            findings.push(Finding::new(
                code::INVALID_FILE,
                "deck_document",
                "the pdf deck does not start with %PDF-",
            ));
        }
    }
    if let Some(document) = find("selector_evidence") {
        checked_documents.push("selector_evidence".to_owned());
        check_document_type(
            &mut findings,
            document,
            "selector_evidence_document",
            &["application/json"],
        );
        if document.content_type == "application/json"
            && serde_json::from_slice::<Value>(&document.bytes).is_err()
        {
            findings.push(Finding::new(
                code::INVALID_FILE,
                "selector_evidence_document",
                "the selector/DOM evidence is not valid JSON",
            ));
        }
    }
    match find("marks") {
        Some(document) => {
            checked_documents.push("marks".to_owned());
            check_document_type(
                &mut findings,
                document,
                "marks_document",
                &["application/json"],
            );
            if document.content_type == "application/json" {
                match serde_json::from_slice::<Value>(&document.bytes) {
                    Ok(value) => findings.extend(judge_marks(&value, &evidence.expected_marks)),
                    Err(error) => findings.push(Finding::new(
                        code::INVALID_FILE,
                        "marks_document",
                        format!("the marks document is not valid JSON: {error}"),
                    )),
                }
            }
        }
        None if !evidence.expected_marks.is_empty() && !missing_roles.contains(&"marks") => {
            for expected in &evidence.expected_marks {
                let key = expected.key.trim();
                findings.push(Finding::new(
                    code::MISSING_MARK,
                    format!("marks.{key}"),
                    format!("expected mark {key:?}, but no marks document was supplied"),
                ));
            }
        }
        None => {}
    }

    // Screenshots: validate supplied image documents and check expected names.
    let mut supplied_screenshots: Vec<String> = Vec::new();
    for document in evidence
        .documents
        .iter()
        .filter(|document| document.role.starts_with("screenshot:"))
    {
        checked_documents.push(document.role.clone());
        let name = document
            .role
            .strip_prefix("screenshot:")
            .unwrap_or(&document.name)
            .to_owned();
        check_document_type(
            &mut findings,
            document,
            &format!("screenshots.{name}"),
            &["image/png", "image/jpeg"],
        );
        let png = document
            .bytes
            .starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
        let jpeg = document.bytes.starts_with(&[0xff, 0xd8, 0xff]);
        if document.content_type == "image/png" && !png && !document.bytes.is_empty() {
            findings.push(Finding::new(
                code::INVALID_FILE,
                format!("screenshots.{name}"),
                "the png screenshot does not carry a PNG signature",
            ));
        } else if document.content_type == "image/jpeg" && !jpeg && !document.bytes.is_empty() {
            findings.push(Finding::new(
                code::INVALID_FILE,
                format!("screenshots.{name}"),
                "the jpeg screenshot does not carry a JPEG signature",
            ));
        }
        supplied_screenshots.push(name);
    }
    for expected in &evidence.expected_screenshots {
        let role = format!("screenshot:{expected}");
        if !supplied_screenshots.iter().any(|name| name == expected)
            && !missing_roles.contains(&role.as_str())
        {
            findings.push(Finding::new(
                code::MISSING_SCREENSHOT,
                format!("screenshots.{expected}"),
                format!("expected screenshot {expected:?} was not supplied"),
            ));
        }
    }

    // Named expected files.
    for document in evidence
        .documents
        .iter()
        .filter(|document| document.role.starts_with("file:"))
    {
        checked_documents.push(document.role.clone());
        if document.content_type.trim().is_empty() || document.bytes.is_empty() {
            findings.push(Finding::new(
                code::INVALID_FILE,
                document.role.clone(),
                "the named file document is empty or has no content type",
            ));
        }
    }

    // 4. The ffprobe shape and the duration.
    let mut shape = None;
    let mut duration_seconds = None;
    if let Some(error) = &evidence.probe_error {
        findings.push(Finding::new(
            code::MALFORMED_SHAPE,
            "shape.probe",
            error.clone(),
        ));
    } else if let Some(probe) = &evidence.probe {
        if !probe.is_object() {
            findings.push(Finding::new(
                code::MALFORMED_SHAPE,
                "shape.probe",
                "the ffprobe evidence is not a JSON object",
            ));
        } else {
            let observed = probe_shape(probe);
            findings.extend(judge_shape_for(&observed, evidence.caption_mode));
            findings.extend(judge_duration(
                &observed,
                evidence.expected_duration_seconds,
            ));
            duration_seconds = observed.duration_seconds;
            shape = Some(observed);
        }
    }

    // 5. Secret and private-reference scan over every text artifact.
    let mut scan = ScanSummary::default();
    for document in &evidence.documents {
        if !is_text_type(&document.content_type) {
            continue;
        }
        scan.scanned_entries += 1;
        let text = String::from_utf8_lossy(&document.bytes);
        let entry = if document.name.is_empty() {
            document.role.clone()
        } else {
            document.name.clone()
        };
        for found in package::scan(&entry, text.as_ref()) {
            let finding_code = match found.category.as_str() {
                "private_reference" => code::PRIVATE_REFERENCE,
                _ => code::SECRET,
            };
            scan.findings += 1;
            findings.push(Finding::new(
                finding_code,
                format!("scan.{}", found.entry),
                format!(
                    "{} finding `{}` in `{}` line {}",
                    found.category, found.rule, found.entry, found.line
                ),
            ));
        }
    }

    // 6. Cleanup and restore when applicable.
    if let Some(cleanup) = &evidence.cleanup {
        for residual in &cleanup.residual_artifacts {
            let trimmed = residual.trim();
            if !trimmed.is_empty() {
                findings.push(Finding::new(
                    code::CLEANUP_RESIDUAL,
                    "cleanup.residual_artifacts",
                    format!("residual artifact {trimmed:?} was not cleaned up"),
                ));
            }
        }
        if cleanup.restored == Some(false) {
            findings.push(Finding::new(
                code::RESTORE_FAILED,
                "cleanup.restored",
                "the recording's changed state was not restored",
            ));
        }
    }

    Report {
        findings,
        shape,
        duration_seconds,
        expected_duration_seconds: evidence.expected_duration_seconds,
        scan,
        checked_documents,
    }
}

fn check_document_type(
    findings: &mut Vec<Finding>,
    document: &Document,
    field: &str,
    allowed: &[&str],
) {
    if !allowed.contains(&document.content_type.as_str()) {
        findings.push(Finding::new(
            code::INVALID_FILE,
            field.to_owned(),
            format!(
                "expected one of {allowed:?}, found {:?}",
                document.content_type
            ),
        ));
    } else if document.bytes.is_empty() {
        findings.push(Finding::new(
            code::INVALID_FILE,
            field.to_owned(),
            "the document carries no bytes",
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn clean_probe() -> Value {
        json!({
            "streams": [
                {
                    "index": 0,
                    "codec_type": "video",
                    "codec_name": "h264",
                    "profile": "High",
                    "pix_fmt": "yuv420p",
                    "width": 1920,
                    "height": 1080,
                    "display_aspect_ratio": "16:9",
                    "avg_frame_rate": "30/1",
                    "r_frame_rate": "30/1",
                    "duration": "4.000000"
                },
                {
                    "index": 1,
                    "codec_type": "audio",
                    "codec_name": "aac",
                    "sample_rate": "48000",
                    "channels": 2,
                    "duration": "4.000000"
                },
                {
                    "index": 2,
                    "codec_type": "subtitle",
                    "codec_name": "mov_text"
                }
            ],
            "format": {"duration": "4.000000"}
        })
    }

    fn doc(role: &str, name: &str, content_type: &str, bytes: &[u8]) -> Document {
        Document {
            role: role.to_owned(),
            name: name.to_owned(),
            content_type: content_type.to_owned(),
            bytes: bytes.to_vec(),
        }
    }

    fn clean_evidence() -> Evidence {
        Evidence {
            documents: vec![
                doc("film", "film", "video/mp4", b"\x00\x00\x00\x18ftypisom"),
                doc(
                    "captions",
                    "captions",
                    "application/x-subrip",
                    b"1\n00:00:00,000 --> 00:00:02,000\nWelcome to the demo\n",
                ),
                doc(
                    "marks",
                    "marks",
                    "application/json",
                    br#"[{"chapter":0,"key":"intro","at_seconds":1.0}]"#,
                ),
                doc("deck", "deck", "application/pdf", b"%PDF-1.4 demo"),
                doc(
                    "screenshot:home",
                    "home",
                    "image/png",
                    &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a],
                ),
                doc(
                    "selector_evidence",
                    "selector-evidence",
                    "application/json",
                    br#"{"pages":[{"id":"home","url":"https://demo.example.com"}]}"#,
                ),
                doc(
                    "file:README.md",
                    "README.md",
                    "text/markdown",
                    b"Role: operator. Demo URL https://demo.example.com/watch",
                ),
            ],
            expected_duration_seconds: Some(4.0),
            expected_marks: vec![ExpectedMark {
                key: "intro".to_owned(),
                at_seconds: Some(1.0),
                tolerance_seconds: None,
            }],
            expected_screenshots: vec!["home".to_owned()],
            probe: Some(clean_probe()),
            probe_error: None,
            cleanup: Some(CleanupEvidence {
                residual_artifacts: Vec::new(),
                restored: Some(true),
            }),
            missing: Vec::new(),
            caption_mode: CaptionMode::Soft,
        }
    }

    #[test]
    fn a_clean_film_set_passes_with_no_findings() {
        let report = verify(&clean_evidence());
        assert!(report.findings.is_empty(), "{:?}", report.findings);
        assert_eq!(report.scan.findings, 0);
        assert_eq!(report.scan.scanned_entries, 4);
        let shape = report.shape.expect("the shape was parsed");
        assert!(shape.is_acceptable());
        assert_eq!(shape.width, Some(1920));
        assert_eq!(shape.height, Some(1080));
        assert_eq!(shape.fps, Some(30.0));
        assert_eq!(shape.video_profile.as_deref(), Some("High"));
        assert_eq!(shape.subtitle_codec.as_deref(), Some("mov_text"));
        assert!(report.checked_documents.contains(&"film".to_owned()));
    }

    #[test]
    fn burn_in_accepts_a_film_with_no_subtitle_stream_while_soft_requires_mov_text() {
        let mut probe = clean_probe();
        let streams = probe["streams"]
            .as_array_mut()
            .expect("the clean probe streams");
        streams.retain(|stream| stream["codec_type"] != json!("subtitle"));
        let shape = probe_shape(&probe);
        assert_eq!(shape.subtitle_codec, None);
        let soft = judge_shape_for(&shape, CaptionMode::Soft);
        assert!(
            soft.iter()
                .any(|finding| finding.code == code::MALFORMED_SHAPE
                    && finding.field == "shape.subtitle"),
            "a soft-caption film still requires mov_text: {soft:?}"
        );
        assert!(
            judge_shape_for(&shape, CaptionMode::BurnIn).is_empty(),
            "a burn-in film must not require a subtitle stream"
        );
        assert!(judge_shape_for(&shape, CaptionMode::None).is_empty());

        // The rest of the shape contract still applies to burn-in films.
        let mut wrong = probe.clone();
        wrong["streams"][0]["width"] = json!(1280);
        wrong["streams"][0]["height"] = json!(720);
        let findings = judge_shape_for(&probe_shape(&wrong), CaptionMode::BurnIn);
        assert!(
            findings
                .iter()
                .any(|finding| finding.field == "shape.resolution"),
            "{findings:?}"
        );

        let mut evidence = clean_evidence();
        evidence
            .documents
            .retain(|document| document.role != "captions");
        evidence.probe = Some(probe);
        evidence.caption_mode = CaptionMode::BurnIn;
        let report = verify(&evidence);
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    #[test]
    fn every_shape_mismatch_is_malformed_shape() {
        let shape = probe_shape(&clean_probe());
        assert!(judge_shape(&shape).is_empty());
        let mut wrong = clean_probe();
        wrong["streams"][0]["width"] = json!(1280);
        wrong["streams"][0]["height"] = json!(720);
        let findings = judge_shape(&probe_shape(&wrong));
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].code, code::MALFORMED_SHAPE);
        assert_eq!(findings[0].field, "shape.resolution");

        for (pointer, value, field) in [
            ("/streams/0/avg_frame_rate", json!("25/1"), "shape.fps"),
            ("/streams/0/codec_name", json!("vp9"), "shape.video_codec"),
            ("/streams/0/profile", json!("Main"), "shape.video_profile"),
            ("/streams/0/pix_fmt", json!("yuv444p"), "shape.pix_fmt"),
            ("/streams/1/codec_name", json!("mp3"), "shape.audio_codec"),
            (
                "/streams/1/sample_rate",
                json!("44100"),
                "shape.audio_sample_rate",
            ),
            ("/streams/1/channels", json!(1), "shape.audio_channels"),
            ("/streams/2/codec_name", json!("subrip"), "shape.subtitle"),
        ] {
            let mut probe = clean_probe();
            *probe.pointer_mut(pointer).expect("pointer resolves") = value;
            let findings = judge_shape(&probe_shape(&probe));
            assert!(
                findings
                    .iter()
                    .any(|finding| finding.code == code::MALFORMED_SHAPE && finding.field == field),
                "{pointer}: expected {field} in {findings:?}"
            );
        }

        let mut wrong_aspect = clean_probe();
        wrong_aspect["streams"][0]["display_aspect_ratio"] = json!("4:3");
        let findings = judge_shape(&probe_shape(&wrong_aspect));
        assert!(
            findings
                .iter()
                .any(|finding| finding.field == "shape.aspect")
        );
    }

    #[test]
    fn duration_must_equal_the_expected_sum_within_one_frame() {
        let shape = probe_shape(&clean_probe());
        assert!(judge_duration(&shape, Some(4.0)).is_empty());
        let one_frame_over = probe_shape(
            &json!({"format": {"duration": format!("{:.6}", 4.0 + FRAME_SECONDS * 0.9)}}),
        );
        assert!(judge_duration(&one_frame_over, Some(4.0)).is_empty());
        let wrong = probe_shape(&json!({"format": {"duration": "4.200000"}}));
        let findings = judge_duration(&wrong, Some(4.0));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].code, code::WRONG_DURATION);
    }

    #[test]
    fn marks_are_checked_for_presence_and_time() {
        let marks = json!([
            {"chapter": 0, "key": "intro", "at_seconds": 1.0},
            {"chapter": 1, "key": "screen", "at_seconds": 3.0}
        ]);
        let expected = vec![
            ExpectedMark {
                key: "intro".to_owned(),
                at_seconds: Some(1.0),
                tolerance_seconds: None,
            },
            ExpectedMark {
                key: "screen".to_owned(),
                at_seconds: Some(3.0),
                tolerance_seconds: None,
            },
        ];
        assert!(judge_marks(&marks, &expected).is_empty());
        let missing = judge_marks(
            &marks,
            &[ExpectedMark {
                key: "ghost".to_owned(),
                at_seconds: None,
                tolerance_seconds: None,
            }],
        );
        assert_eq!(missing[0].code, code::MISSING_MARK);
        let shifted = judge_marks(
            &marks,
            &[ExpectedMark {
                key: "intro".to_owned(),
                at_seconds: Some(2.5),
                tolerance_seconds: None,
            }],
        );
        assert_eq!(shifted[0].code, code::WRONG_MARK_TIME);
    }

    #[test]
    fn secrets_and_private_references_refuse_and_never_echo_the_value() {
        let mut evidence = clean_evidence();
        evidence.documents.push(doc(
            "file:notes.md",
            "notes.md",
            "text/markdown",
            b"The admin password: hunter2 is for the demo",
        ));
        let report = verify(&evidence);
        let secret = report
            .findings
            .iter()
            .find(|finding| finding.code == code::SECRET)
            .expect("a secret finding");
        assert!(!secret.detail.contains("hunter2"), "{}", secret.detail);
        assert!(
            secret.detail.contains("password_literal"),
            "{}",
            secret.detail
        );

        let mut evidence = clean_evidence();
        evidence.documents.push(doc(
            "file:host.md",
            "host.md",
            "text/markdown",
            b"The database runs at localhost:5432 for the demo",
        ));
        let report = verify(&evidence);
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.code == code::PRIVATE_REFERENCE)
        );
    }

    #[test]
    fn missing_documents_and_cleanup_failures_are_typed() {
        let mut evidence = clean_evidence();
        evidence.missing.push(MissingDocument {
            role: "deck".to_owned(),
            field: "deck_document".to_owned(),
            detail: "document not found".to_owned(),
        });
        let report = verify(&evidence);
        assert_eq!(report.findings[0].code, code::MISSING_FILE);
        assert_eq!(report.findings[0].field, "deck_document");

        let mut evidence = clean_evidence();
        evidence.cleanup = Some(CleanupEvidence {
            residual_artifacts: vec!["/tmp/leftover.wav".to_owned()],
            restored: Some(false),
        });
        let report = verify(&evidence);
        let codes: Vec<&str> = report
            .findings
            .iter()
            .map(|finding| finding.code.as_str())
            .collect();
        assert!(codes.contains(&code::CLEANUP_RESIDUAL), "{codes:?}");
        assert!(codes.contains(&code::RESTORE_FAILED), "{codes:?}");
    }

    #[test]
    fn each_isolated_finding_type_refuses_by_its_own_code() {
        let mut malformed = clean_evidence();
        let mut probe = clean_probe();
        probe["streams"][0]["width"] = json!(640);
        malformed.probe = Some(probe);
        assert_eq!(verify(&malformed).findings[0].code, code::MALFORMED_SHAPE);

        let mut missing_mark = clean_evidence();
        missing_mark.expected_marks.push(ExpectedMark {
            key: "ghost".to_owned(),
            at_seconds: None,
            tolerance_seconds: None,
        });
        assert_eq!(verify(&missing_mark).findings[0].code, code::MISSING_MARK);

        let mut missing_file = clean_evidence();
        missing_file.missing.push(MissingDocument {
            role: "captions".to_owned(),
            field: "captions_document".to_owned(),
            detail: "document not found".to_owned(),
        });
        assert_eq!(verify(&missing_file).findings[0].code, code::MISSING_FILE);

        let mut invalid_file = clean_evidence();
        invalid_file
            .documents
            .iter_mut()
            .find(|document| document.role == "deck")
            .expect("the clean evidence carries a deck")
            .bytes = b"not-a-pdf-package".to_vec();
        assert_eq!(verify(&invalid_file).findings[0].code, code::INVALID_FILE);

        let mut wrong_duration = clean_evidence();
        let mut probe = clean_probe();
        probe["format"]["duration"] = json!("9.000000");
        wrong_duration.probe = Some(probe);
        assert_eq!(
            verify(&wrong_duration).findings[0].code,
            code::WRONG_DURATION
        );

        let mut secret = clean_evidence();
        secret.documents.push(doc(
            "file:notes.md",
            "notes.md",
            "text/markdown",
            b"access_token=abcdef123456",
        ));
        assert_eq!(verify(&secret).findings[0].code, code::SECRET);

        let mut private = clean_evidence();
        private.documents.push(doc(
            "selector_evidence",
            "selector-evidence",
            "application/json",
            br#"{"url":"http://localhost:3000"}"#,
        ));
        assert_eq!(verify(&private).findings[0].code, code::PRIVATE_REFERENCE);
    }
}
