//! `media.render_timeline`, `media.render_segment` and `media.export_captions` — the timeline
//! render executor (M5V W5, video-editor-design §6).
//!
//! The action layer derives the plan from the timeline document and enqueues these kinds; the
//! executor never invents a cut. `render_segment` composes one segment's EDL; `render_timeline`
//! orchestrates the segments (reusing a cached artefact whose key the plan names), joins them by
//! stream copy, masters the audio to the loudness contract, and reports which segments were
//! reused and which were rendered. `export_captions` writes the sidecar (§6.3).
//!
//! Inputs are work-directory files the runner fetched before dispatch, i.e. under
//! `<work_dir>/inputs/` (the runner writes every declared input name there). Three names are
//! reserved: `plan` (the render plan document), `captions` (a caption document for the export)
//! and `cached-<key>.mp4` (a cached segment artefact the plan may name via `cached_input`).
//! Outputs are `<out_dir>/<name>`; `render_timeline` writes the final render AND one
//! `segment-<index>.mp4` per plan segment there, because the runner stores only what the
//! instruction declared and the next render's cache hits are those stored artefacts.

pub mod audio;
pub mod captions;
pub mod concat;
pub mod plan;
pub mod preview;
pub mod segment;
pub mod transition;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::common::{CapabilityError, Config};
use plan::{Plan, Range, Segment, Settings};
use segment::Quality;

/// The kind slugs this module implements.
pub const RENDER_TIMELINE: &str = "media.render_timeline";
pub const RENDER_SEGMENT: &str = "media.render_segment";
pub const EXPORT_CAPTIONS: &str = "media.export_captions";

/// The default final render name.
pub const DEFAULT_RENDER_NAME: &str = "render.mp4";
/// The default sidecar stem.
pub const DEFAULT_CAPTIONS_NAME: &str = "captions";

/// The reserved work-dir input name of the render plan document.
pub const PLAN_INPUT: &str = "plan";

fn invalid(message: impl Into<String>) -> CapabilityError {
    CapabilityError::Invalid(message.into())
}

fn failed(message: impl Into<String>) -> CapabilityError {
    CapabilityError::Failed(message.into())
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn sha256(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// The plan document reference the action carries.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanRef {
    pub document_id: String,
    pub sha256: String,
}

/// The settings a timeline render REQUEST names. Each field is optional so "absent" means "no
/// opinion": the plan document's settings govern the pixels and the cache keys, and a field the
/// request does send but which disagrees with the plan is refused rather than silently ignored.
/// `name` alone selects the output file (`render.mp4` when absent).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequestedSettings {
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
    #[serde(default)]
    pub fps: Option<u32>,
    #[serde(default)]
    pub sample_rate: Option<u32>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub master_lufs: Option<f64>,
    #[serde(default)]
    pub true_peak_db: Option<f64>,
}

/// `media.render_timeline` params.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenderTimelineParams {
    pub plan: PlanRef,
    #[serde(default)]
    pub range: Option<Range>,
    #[serde(default)]
    pub settings: Option<RequestedSettings>,
    #[serde(default)]
    pub quality: Quality,
}

/// `media.render_segment` params.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenderSegmentParams {
    pub segment: Segment,
    #[serde(default)]
    pub settings: Settings,
    #[serde(default)]
    pub quality: Quality,
}

/// `media.export_captions` params.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportCaptionsParams {
    #[serde(default)]
    pub cues: Option<Vec<plan::Cue>>,
    #[serde(default)]
    pub document_id: Option<String>,
    pub format: String,
}

/// The directory the runner materialises every declared input into.
fn inputs_dir(work_dir: &Path) -> PathBuf {
    work_dir.join("inputs")
}

/// Read the reserved plan input.
fn read_plan_input(work_dir: &Path) -> Result<PathBuf, CapabilityError> {
    let inputs = inputs_dir(work_dir);
    for name in ["plan", "plan.json"] {
        let path = inputs.join(name);
        if path.is_file() {
            return Ok(path);
        }
    }
    Err(invalid(
        "the work directory carries no plan input; the job must name the plan document under the reserved input \"plan\"",
    ))
}

/// One segment's outcome in the render report.
#[derive(Clone, Debug, Serialize)]
struct SegmentReport {
    index: u32,
    key: String,
    reused: bool,
}

/// The result document both render kinds return.
///
/// One call site per kind; every parameter is one field of the result document itself, so a
/// wrapper struct would only move the list.
#[allow(clippy::too_many_arguments)]
fn render_result(
    output: &Path,
    width: u32,
    height: u32,
    fps: u32,
    duration_seconds: f64,
    quality: Quality,
    segments: Vec<SegmentReport>,
    loudness: Option<audio::Loudness>,
) -> Result<Value, CapabilityError> {
    let bytes = std::fs::read(output)
        .map_err(|error| failed(format!("the render wrote no file at {output:?}: {error}")))?;
    if bytes.is_empty() {
        return Err(failed(format!(
            "the render wrote an empty file at {output:?}"
        )));
    }
    let reused: Vec<u32> = segments
        .iter()
        .filter(|segment| segment.reused)
        .map(|segment| segment.index)
        .collect();
    let rendered: Vec<u32> = segments
        .iter()
        .filter(|segment| !segment.reused)
        .map(|segment| segment.index)
        .collect();
    Ok(json!({
        "status": "completed",
        "output": output.file_name().and_then(|name| name.to_str()).unwrap_or_default(),
        "content_type": "video/mp4",
        "bytes": bytes.len() as u64,
        "sha256": sha256(&bytes),
        "width": width,
        "height": height,
        "fps": fps,
        "duration_seconds": (duration_seconds * 1000.0).round() / 1000.0,
        "quality": quality,
        "segments": segments,
        "reused": reused,
        "rendered": rendered,
        "loudness": loudness.map(|loudness| {
            let silent = loudness.is_silent();
            json!({
                "silent": silent,
                "integrated_lufs": loudness
                    .integrated_lufs
                    .is_finite()
                    .then(|| (loudness.integrated_lufs * 10.0).round() / 10.0),
                "true_peak_db": loudness
                    .true_peak_db
                    .is_finite()
                    .then(|| (loudness.true_peak_db * 10.0).round() / 10.0),
            })
        }),
    }))
}

/// Execute `media.render_segment`.
pub async fn render_segment(params: &Value, config: &Config) -> Result<Value, CapabilityError> {
    let request: RenderSegmentParams = serde_json::from_value(params.clone())
        .map_err(|error| invalid(format!("render_segment: {error}")))?;
    request.settings.validate()?;
    request.segment.validate(&[])?;
    let output = config
        .out_dir
        .join(segment::segment_name(request.segment.index));
    match request.quality {
        // A preview segment composes the overlays for a scrub (§6.4/§7.6); the final segment path
        // draws the same overlay tracks in `segment::encode_film`.
        Quality::Preview => {
            preview::compose(&request.segment, &request.settings, config, &output).await?;
        }
        Quality::Final => {
            segment::render_one(
                &request.segment,
                &request.settings,
                request.quality,
                config,
                &output,
            )
            .await?;
        }
    }
    let encoder = segment::Encoder::for_quality(&request.settings, request.quality);
    render_result(
        &output,
        encoder.width,
        encoder.height,
        request.settings.fps,
        request.segment.seconds(),
        request.quality,
        vec![SegmentReport {
            index: request.segment.index,
            key: request.segment.key.clone(),
            reused: false,
        }],
        None,
    )
}

/// Execute `media.render_timeline`: plan → segments (cache-aware) → concat → master.
pub async fn render_timeline(params: &Value, config: &Config) -> Result<Value, CapabilityError> {
    let request: RenderTimelineParams = serde_json::from_value(params.clone())
        .map_err(|error| invalid(format!("render_timeline: {error}")))?;
    let plan_path = read_plan_input(&config.work_dir)?;
    let bytes = std::fs::read(&plan_path)
        .map_err(|error| failed(format!("cannot read the plan input {plan_path:?}: {error}")))?;
    let digested = sha256(&bytes);
    if request.plan.sha256 != digested {
        return Err(invalid(format!(
            "the plan input hashes {digested}, not the declared {}",
            request.plan.sha256
        )));
    }
    let plan = Plan::parse(&bytes)?;
    // The plan is the authority for pixels and encoder settings — the action layer derived it,
    // and its settings are what the cache keys were computed with. A request may name the output
    // (`render.mp4` by default) and may repeat a plan setting, but a repeated setting that
    // DISAGREES is refused, never silently ignored.
    let settings = plan.settings.clone();
    settings.validate()?;
    if let Some(requested) = &request.settings {
        for (field, requested_value, planned) in [
            ("width", requested.width, settings.width),
            ("height", requested.height, settings.height),
            ("fps", requested.fps, settings.fps),
            ("sample_rate", requested.sample_rate, settings.sample_rate),
        ] {
            if let Some(value) = requested_value
                && value != planned
            {
                return Err(invalid(format!(
                    "settings.{field} is {value}, but the plan's cache keys were computed with {planned}; the plan governs the render"
                )));
            }
        }
        for (field, requested_value, planned) in [
            ("master_lufs", requested.master_lufs, settings.master_lufs),
            (
                "true_peak_db",
                requested.true_peak_db,
                settings.true_peak_db,
            ),
        ] {
            if let Some(value) = requested_value
                && (value - planned).abs() > 1e-9
            {
                return Err(invalid(format!(
                    "settings.{field} is {value}, but the plan's audio contract is {planned}; the plan governs the render"
                )));
            }
        }
    }

    std::fs::create_dir_all(&config.out_dir)
        .map_err(|error| failed(format!("cannot create {:?}: {error}", config.out_dir)))?;

    // The final render's name. It shares `out_dir` with the per-segment artefacts, so a name that
    // is itself a segment artefact would overwrite that segment before the runner reads it.
    let name = request
        .settings
        .as_ref()
        .and_then(|settings| settings.name.clone())
        .unwrap_or_else(|| DEFAULT_RENDER_NAME.to_string());
    if plan
        .segments
        .iter()
        .any(|segment| segment::segment_name(segment.index) == name)
    {
        return Err(invalid(format!(
            "the output name {name:?} collides with a per-segment artefact; render one segment \
             to name a segment file"
        )));
    }

    let original_segments = plan.segments.clone();
    let plan = plan.frame_aligned();
    let mut parts: Vec<PathBuf> = Vec::with_capacity(plan.segments.len());
    let mut reports: Vec<SegmentReport> = Vec::with_capacity(plan.segments.len());
    for segment in &plan.segments {
        let expected_key = Plan::segment_key(&settings, &segment.edl)?;
        if expected_key != segment.key {
            return Err(invalid(format!(
                "segment {}: key {} does not match its EDL's canonical key {expected_key}",
                segment.index, segment.key
            )));
        }
        // The segment artefact lives in `out_dir` so the runner stores it; the next render's
        // cache hit is that stored document, fetched back as a `cached-<key>.mp4` input. A
        // cached segment rendered from a fractional boundary would not carry the frame alignment
        // this render applies, so only reuse it when the segment duration did not move.
        let output = config.out_dir.join(segment::segment_name(segment.index));
        let cached_name = segment
            .cached_input
            .clone()
            .unwrap_or_else(|| format!("cached-{}.mp4", segment.key));
        let cached = inputs_dir(&config.work_dir).join(&cached_name);
        let duration_unchanged =
            original_segments
                .get(segment.index as usize)
                .is_none_or(|original| {
                    original.start_ticks == segment.start_ticks
                        && original.end_ticks == segment.end_ticks
                });
        let cached_ok = duration_unchanged
            && cached.is_file()
            && std::fs::metadata(&cached)
                .map(|meta| meta.len() > 0)
                .unwrap_or(false);
        if cached_ok {
            std::fs::copy(&cached, &output).map_err(|error| {
                failed(format!(
                    "cannot place cached segment {} at {output:?}: {error}",
                    segment.index
                ))
            })?;
            parts.push(output);
            reports.push(SegmentReport {
                index: segment.index,
                key: segment.key.clone(),
                reused: true,
            });
            continue;
        }
        if let Some(range) = &request.range
            && !range.intersects(segment)
        {
            return Err(CapabilityError::refused(
                "segment_cache_miss",
                format!(
                    "segment {} is outside the requested range and has no cached artefact for key {}",
                    segment.index, segment.key
                ),
            ));
        }
        segment::render_one(segment, &settings, request.quality, config, &output).await?;
        parts.push(output);
        reports.push(SegmentReport {
            index: segment.index,
            key: segment.key.clone(),
            reused: false,
        });
    }

    let list = config.work_dir.join("timeline-concat.txt");
    let joined = config.work_dir.join("timeline-concat.mp4");
    if plan
        .segments
        .iter()
        .any(|segment| segment.transition_in.is_some())
    {
        transition::join(
            &plan,
            &parts,
            &settings,
            request.quality,
            &config.work_dir,
            &joined,
        )
        .await?;
    } else {
        concat::join(&parts, &list, &joined).await?;
    }

    let output = config.out_dir.join(&name);
    let loudness = match request.quality {
        // A preview is never mastered (§6.4) and never authoritative.
        Quality::Preview => {
            std::fs::copy(&joined, &output)
                .map_err(|error| failed(format!("cannot move the preview into place: {error}")))?;
            None
        }
        Quality::Final => Some(
            audio::master_with_contract(
                &joined,
                &output,
                config,
                settings.master_lufs,
                settings.true_peak_db,
                plan.duration_seconds(),
            )
            .await?,
        ),
    };

    let encoder = segment::Encoder::for_quality(&settings, request.quality);
    let duration = plan.duration_seconds();
    render_result(
        &output,
        encoder.width,
        encoder.height,
        settings.fps,
        duration,
        request.quality,
        reports,
        loudness,
    )
}

/// Execute `media.export_captions`: cue JSON in, `captions.srt|vtt` out.
pub async fn export_captions(params: &Value, config: &Config) -> Result<Value, CapabilityError> {
    let request: ExportCaptionsParams = serde_json::from_value(params.clone())
        .map_err(|error| invalid(format!("export_captions: {error}")))?;
    let format = captions::Format::parse(&request.format)
        .ok_or_else(|| invalid("format must be \"srt\" or \"vtt\""))?;
    let cues = match (&request.cues, &request.document_id) {
        (Some(cues), None) => {
            if cues.is_empty() {
                return Err(invalid("cues must contain at least one cue"));
            }
            cues.clone()
        }
        (None, Some(_)) => {
            let mut path = None;
            for name in ["captions", "captions.json"] {
                let candidate = inputs_dir(&config.work_dir).join(name);
                if candidate.is_file() {
                    path = Some(candidate);
                    break;
                }
            }
            let path = path.ok_or_else(|| {
                invalid(
                    "document_id was given but the work directory carries no caption input; \
                     the job must name the caption document under the reserved input \"captions\"",
                )
            })?;
            let raw = std::fs::read(&path).map_err(|error| {
                failed(format!("cannot read the caption input {path:?}: {error}"))
            })?;
            let value: Value = serde_json::from_slice(&raw)
                .map_err(|error| invalid(format!("the caption input is not JSON: {error}")))?;
            captions::cues_from_document(&value)?
        }
        (Some(_), Some(_)) => {
            return Err(invalid("pass exactly one of cues or document_id"));
        }
        (None, None) => {
            return Err(invalid("pass exactly one of cues or document_id"));
        }
    };
    let text = captions::export(&cues, format);
    std::fs::create_dir_all(&config.out_dir)
        .map_err(|error| failed(format!("cannot create {:?}: {error}", config.out_dir)))?;
    let name = format!("{DEFAULT_CAPTIONS_NAME}.{}", format.extension());
    let output = config.out_dir.join(&name);
    captions::write(&output, &text)?;
    let bytes = std::fs::read(&output)
        .map_err(|error| failed(format!("the export wrote no file: {error}")))?;
    Ok(json!({
        "status": "completed",
        "output": name,
        "content_type": if format == captions::Format::Srt { "application/x-subrip" } else { "text/vtt" },
        "bytes": bytes.len() as u64,
        "sha256": sha256(&bytes),
        "cues": cues.len(),
    }))
}
