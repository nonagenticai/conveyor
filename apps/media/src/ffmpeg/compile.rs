//! `media.compile_video` — shots to one encoded video.
//!
//! The reference's own request document is the schema: `CompileRequest` in
//! `contract/video_compiler_service/openapi.lock.json`, with its `Shot` objects carrying every
//! field the capture pins. This port renders the captured request: each shot's source, in-point
//! and duration, the master cadence, the concat (or xfade) join, the request-level music bed and
//! ambient cues, burned-in or overlay captions, drawn text, callouts, synthetic cursor and focus
//! tracks, alpha overlay clips, per-shot colour adjustments and audio, narration, SFX, split
//! screen, the two retimers, scroll fits, end anchors, transitions, the loudness master and
//! container tags.
//!
//! A branch this port cannot render is refused **by name** with a stable
//! [`CapabilityError::refused`] code, never accepted and silently ignored: callouts, cursor and
//! focus tracks and alpha-video overlay clips are rendered by the compositors below, karaoke
//! `{\k}` highlight renders in burned-in mode, and every captured `mastering.bitrate_mode` and the
//! `finish.grade.glow` bloom render.
//!
//! Every input is already a file in the job's work directory (the runner fetches named inputs
//! before dispatch), so `video_url` and `image_url` are read as **file names** inside
//! [`Config::work_dir`], never as URLs. A shot with neither a video nor an image is the reference's
//! solid card; its `description` is drawn as text.
//!
//! ## The output and the captured contract
//!
//! The encoded file is written to `config.out_dir/<name>` (`name` defaults to `compile.mp4`), and
//! the result document is the **terminal** form of the captured compile job:
//!
//! ```json
//! {"status":"completed","output":"film.mp4","content_type":"video/mp4","bytes":1234,
//!  "sha256":"…","width":1920,"height":1080,"fps":30,"duration_seconds":2.0,
//!  "shot_timeline":null}
//! ```
//!
//! When a loudness master ran, the result also carries the measured integrated loudness
//! (`mastered_lufs`) the render landed on.
//!
//! Tolerated differences from the captured bodies (all named here, none hidden):
//!
//! * `job_id` and `poll_url` — minted per submission by the reference's durable ledger
//!   (`contract/video_compiler_service/README.md`, "Tolerance"). The executor has neither.
//! * `request_id` and `timestamp` — generated per request in every captured error envelope
//!   (same README section). The executor's failures are [`CapabilityError`]s, not envelopes.
//! * `status` — the captured `compile_submit.body` pins the **submit-time** value `processing`;
//!   this synchronous executor reports the same field at the terminal state the captured
//!   `JobStatus` enum calls `completed` (lock: `JobStatus.status`).
//! * absolute temporary paths — never emitted; `output` is a bare file name.
//! * `bitrate_mode` — the effective rate-control mode this executor applied (`auto|vbv|cbr|
//!   capped`); the captured `CompileResult` carries no such field, and this port does not emit
//!   its `mastering` report.
//!
//! Everything else in the result (`output`, `bytes`, `sha256`, `width`, `height`, `fps`,
//! `duration_seconds`, `bitrate_mode`, `shot_timeline`, `mastered_lufs`) is deterministic and
//! asserted by the tests below.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use super::{ambient, music};
use crate::common::{CapabilityError, Config, process};

/// The kind slug this module implements.
pub const KIND: &str = "media.compile_video";

/// The stable refusal codes. A request that uses a branch this port does not render refuses with
/// one of these, so a caller can branch on the code instead of reading a sentence. Codes for
/// branches this unit made renderable are retained: a caller may still branch on them, but no
/// request is refused under them any more.
pub mod code {
    pub const GRADING: &str = "grading_not_supported";
    pub const CAPTIONS: &str = "captions_not_supported";
    pub const AMBIENT_BED: &str = "ambient_bed_not_supported";
    pub const CURSOR_TRACK: &str = "cursor_track_not_supported";
    pub const FOCUS_TRACK: &str = "focus_track_not_supported";
    pub const CALLOUTS: &str = "callouts_not_supported";
    pub const OVERLAY_CLIPS: &str = "overlay_clips_not_supported";
    pub const TEXT_OVERLAYS: &str = "text_overlays_not_supported";
    pub const TEXT_CARD: &str = "text_card_not_supported";
    pub const NARRATION: &str = "narration_not_supported";
    pub const SHOT_AUDIO: &str = "shot_audio_not_supported";
    pub const SFX: &str = "sfx_not_supported";
    pub const SPLIT_SCREEN: &str = "split_screen_not_supported";
    pub const TRANSITION: &str = "transition_not_supported";
    pub const MAX_SECONDS: &str = "max_seconds_not_supported";
    pub const TAGS: &str = "tags_not_supported";
    pub const CLIP_ANCHOR_END: &str = "clip_anchor_end_not_supported";
    pub const FIT_SCROLL: &str = "fit_scroll_not_supported";
    pub const RETIME_MOTION: &str = "retime_motion_not_supported";
    pub const RETIME_BUDGET: &str = "retime_budget_not_supported";
    /// The captured `music` measurement knobs (`music_offset_lu`, `duck_open_lu_below_vo`) need a
    /// measured narration level; the render measures it and derives the gain/threshold. Kept for
    /// callers that branch on it; no request is refused under it any more.
    pub const MUSIC_MEASUREMENT: &str = "music_measurement_not_supported";
}

/// The render canvas when the caller does not name one. The captured `CompileRequest` does not
/// carry a canvas: it is a property of the delivery tier, supplied here as a job parameter.
const DEFAULT_WIDTH: u32 = 1920;
const DEFAULT_HEIGHT: u32 = 1080;

/// The master cadence when neither `cadence` nor any `target_fps` names one.
const DEFAULT_CADENCE: u32 = 30;

/// The cadences `cadence` snaps to (the captured field's own description).
const LEGAL_CADENCES: [u32; 5] = [24, 25, 30, 50, 60];

/// The brand navy the reference pads with when no `finish.letterbox_color` overrides it.
const PAD_COLOUR: &str = "0x0B1F3A";

/// The output file name when the request does not name one.
const DEFAULT_NAME: &str = "compile.mp4";

/// The loudness master's default true-peak ceiling (dBTP) when `mastering.true_peak` is unset.
const DEFAULT_TRUE_PEAK: f64 = -1.5;

/// The loudness master's default loudness range (LU) when `mastering` names none.
pub(crate) const DEFAULT_LRA: f64 = 11.0;

/// The tint the callout badges/arrows and the synthetic cursor draw (brand amber).
const CALLOUT_TINT: &str = "0xF5A623";

/// The focus punch-in's peak zoom and the seconds it eases in (and out) over.
const FOCUS_ZOOM: f64 = 1.4;
const FOCUS_EASE: f64 = 0.4;

/// The captured per-shot limits (`Callout` maxItems 6, `OverlayClip` maxItems 2).
const MAX_CALLOUTS: usize = 6;
const MAX_OVERLAY_CLIPS: usize = 2;

/// Compile one request into the video it names.
pub async fn compile(params: &Value, config: &Config) -> Result<Value, CapabilityError> {
    let mut plan = Plan::parse(params, &config.work_dir)?;
    plan.prepare().await?;

    std::fs::create_dir_all(&config.work_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create {:?}: {error}", config.work_dir))
    })?;
    std::fs::create_dir_all(&config.out_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create {:?}: {error}", config.out_dir))
    })?;
    write_caption_tracks(&plan, &config.work_dir)?;

    // One intermediate per shot, all encoded with identical parameters, so the final stream-copy
    // concat path works when no transition re-encodes the join.
    let mut parts = Vec::with_capacity(plan.shots.len());
    for (index, shot) in plan.shots.iter().enumerate() {
        let part = config.work_dir.join(format!("compile-part-{index}.mp4"));
        encode_shot(shot, &plan, &part).await?;
        parts.push(part);
    }

    let output = config.out_dir.join(&plan.name);
    let features = plan.features();
    let mut current = if features.is_empty() {
        output.clone()
    } else {
        config.work_dir.join("compile-join.mp4")
    };

    // The join: the fast stream-copy concat, or the two-pass xfade join when any non-first shot
    // declares a transition. The stage that writes the requested file carries its tags.
    // The xfade/acrossfade join is two passes: ffmpeg 4.4's acrossfade in the same filtergraph
    // as an xfade corrupts the video transition (measured: the picture jumps to the second input
    // at the audio overlap), so the video join is encoded first and the audio crossfade is muxed
    // onto it. Both passes run before any measured feature is built.
    if plan.has_transitions() {
        let video = config.work_dir.join("compile-join-video.mp4");
        run_pass(
            Pass {
                what: "join the shots with transitions",
                args: transition_video_args(&plan, &parts, &video),
            },
            &output,
            &plan,
        )
        .await?;
        run_pass(
            Pass {
                what: "crossfade the joined audio",
                args: transition_audio_args(&plan, &parts, &video, &current),
            },
            &output,
            &plan,
        )
        .await?;
    } else {
        let list = config.work_dir.join("compile-concat.txt");
        write_concat_list(&list, &parts)?;
        run_pass(
            Pass {
                what: "join the shots",
                args: concat_args(&list, &current),
            },
            &output,
            &plan,
        )
        .await?;
    }

    // Every measured feature reads its input at build time, so the join has already run.
    let total = features.len();
    for (index, feature) in features.iter().enumerate() {
        let is_last = index + 1 == total;
        let stage_output = if is_last {
            output.clone()
        } else {
            config.work_dir.join(format!("compile-stage-{index}.mp4"))
        };
        let pass = stage_args(&plan, config, *feature, &current, &stage_output).await?;
        run_pass(pass, &output, &plan).await?;
        current = stage_output;
    }

    let bytes = std::fs::read(&output).map_err(|error| {
        CapabilityError::Failed(format!(
            "ffmpeg reported success but wrote no video at {output:?}: {error}"
        ))
    })?;
    if bytes.is_empty() {
        return Err(CapabilityError::Failed(
            "ffmpeg wrote an empty video".to_string(),
        ));
    }

    let (mastered_lufs, master_silent) = match plan.master_target() {
        Some(_) => match measure_loudness(&output).await? {
            Some(measured) if measured.is_silent() => (None, true),
            Some(measured) => {
                let lufs = measured
                    .input_i
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|value| value.is_finite())
                    .ok_or_else(|| {
                        CapabilityError::Failed(
                            "the loudness master ran but the delivered file could not be measured"
                                .to_string(),
                        )
                    })?;
                (Some(lufs), false)
            }
            None => {
                return Err(CapabilityError::Failed(
                    "the loudness master ran but the delivered file could not be measured"
                        .to_string(),
                ));
            }
        },
        None => (None, false),
    };
    Ok(result_document(
        &plan,
        bytes.len() as u64,
        &hex(&Sha256::digest(&bytes)),
        mastered_lufs,
        master_silent,
    ))
}

/// Run one pass, decorating the stage that writes the requested file with the request's tags
/// and delivery colourspace.
async fn run_pass(pass: Pass, output: &Path, plan: &Plan) -> Result<(), CapabilityError> {
    let args = if pass
        .args
        .last()
        .is_some_and(|last| Path::new(last) == output)
    {
        decorate_output(pass.args, plan)
    } else {
        pass.args
    };
    let finished = process::run("ffmpeg", &args).await?;
    if !finished.ok() {
        return Err(CapabilityError::Failed(format!(
            "ffmpeg could not {}: {}",
            pass.what,
            finished.tail()
        )));
    }
    Ok(())
}

/// One ffmpeg invocation. `what` completes "ffmpeg could not …", so a failure names the step
/// rather than only echoing stderr.
struct Pass {
    what: &'static str,
    args: Vec<String>,
}

/// A post-join feature, in render order. Video features run before the loudness master so the
/// master is the last thing that touches the audio.
#[derive(Clone, Copy, PartialEq)]
enum Feature {
    Finish,
    Music,
    Ambient,
    Burn,
    Master,
    CaptionsOverlay,
}

/// Assemble one feature's pass over `input`, writing `output`.
async fn stage_args(
    plan: &Plan,
    config: &Config,
    feature: Feature,
    input: &Path,
    output: &Path,
) -> Result<Pass, CapabilityError> {
    match feature {
        Feature::Finish => {
            let chain = plan.finish_chain.clone().ok_or_else(|| {
                CapabilityError::Failed("the finish pass ran with no filter chain".to_string())
            })?;
            Ok(Pass {
                what: "apply the finish",
                args: finish_args(plan, input, output, &chain),
            })
        }
        Feature::Music => {
            let bed = plan
                .music
                .as_ref()
                .ok_or_else(|| CapabilityError::Failed("no music bed to mix".to_string()))?;
            let voice = if bed.needs_measurement() {
                measure_lufs(input).await?
            } else {
                None
            };
            let duration: f64 = plan.shots.iter().map(|shot| shot.duration).sum::<f64>()
                - plan.overlaps.iter().sum::<f64>();
            Ok(Pass {
                what: "mix the music bed",
                args: music::mix_args(input, bed, duration, voice, output),
            })
        }
        Feature::Ambient => {
            let voice = if plan.ambient_needs_measurement() {
                measure_lufs(input).await?
            } else {
                None
            };
            let duration: f64 = plan.shots.iter().map(|shot| shot.duration).sum::<f64>()
                - plan.overlaps.iter().sum::<f64>();
            Ok(Pass {
                what: "mix the ambient beds",
                args: ambient::mix_args(input, &plan.ambient, duration, voice, output),
            })
        }
        Feature::Burn => {
            let captions = config.work_dir.join("compile-captions.ass");
            Ok(Pass {
                what: "burn the captions",
                args: caption_burn_args(plan, input, &captions, output),
            })
        }
        Feature::Master => {
            let target = plan.master_target().ok_or_else(|| {
                CapabilityError::Failed("the master pass ran with no target".to_string())
            })?;
            let measured = measure_loudness(input).await?.ok_or_else(|| {
                CapabilityError::Failed(
                    "the loudness master could not measure its input".to_string(),
                )
            })?;
            Ok(Pass {
                what: "master the loudness",
                args: master_args(
                    input,
                    output,
                    target,
                    plan.mastering.true_peak.unwrap_or(DEFAULT_TRUE_PEAK),
                    &measured,
                ),
            })
        }
        Feature::CaptionsOverlay => {
            let captions = config.work_dir.join("compile-captions.srt");
            Ok(Pass {
                what: "mux the captions",
                args: caption_mux_args(input, &captions, output),
            })
        }
    }
}

/// Write the concat demuxer's list.
fn write_concat_list(list: &Path, parts: &[PathBuf]) -> Result<(), CapabilityError> {
    let mut listing = String::new();
    for part in parts {
        listing.push_str("file '");
        listing.push_str(&part.to_string_lossy().replace('\'', "'\\''"));
        listing.push_str("'\n");
    }
    std::fs::write(list, listing).map_err(|error| {
        CapabilityError::Failed(format!("cannot write the concat list {list:?}: {error}"))
    })
}

/// The exact stage names [`compile`] will run for `params` (test-only). It exists so a
/// request-level no-op (`music: null` or `music: {}`) can be proven to leave the executor's
/// pipeline unchanged without running ffmpeg.
#[cfg(test)]
pub(crate) fn plan_stages(
    params: &Value,
    config: &Config,
) -> Result<(bool, Vec<&'static str>), CapabilityError> {
    let plan = Plan::parse(params, &config.work_dir)?;
    let mut names = vec!["join"];
    for feature in plan.features() {
        names.push(match feature {
            Feature::Finish => "finish",
            Feature::Music => "music",
            Feature::Ambient => "ambient",
            Feature::Burn => "burn",
            Feature::Master => "master",
            Feature::CaptionsOverlay => "captions-overlay",
        });
    }
    Ok((plan.music.is_some(), names))
}

/// One parsed `CompileRequest`, reduced to what this port honours.
struct Plan {
    width: u32,
    height: u32,
    cadence: u32,
    emit_shot_timeline: bool,
    name: String,
    shots: Vec<Shot>,
    /// The parsed `captions` entries; empty when the request carries none.
    captions: Vec<ShotCaptions>,
    captions_render: CaptionsRender,
    /// `captions_karaoke`: render each cue's per-word `words` as ASS `{\k}` highlight. Only the
    /// burned-in track carries karaoke; overlay mode is unaffected (the contract's rule).
    karaoke: bool,
    caption_style: CaptionStyle,
    /// The parsed request-level music bed; absent when the request carries none.
    music: Option<music::MusicBed>,
    /// The parsed request-level ambient cues; empty when the request carries none.
    ambient: Vec<ambient::AmbientCue>,
    finish: Finish,
    mastering: Mastering,
    /// `finish` + `mastering.deband` reduced to one whole-film video chain when it moves a knob.
    finish_chain: Option<String>,
    master_lufs: Option<f64>,
    tags: BTreeMap<String, String>,
    /// `overlaps[i]` is the xfade overlap INTO shot `i` (0 for the first shot).
    overlaps: Vec<f64>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CaptionsRender {
    Overlay,
    BurnedIn,
}

/// The burned-in caption style keys.
#[derive(Default)]
struct CaptionStyle {
    text_colour: Option<String>,
    box_colour: Option<String>,
    box_opacity: Option<f64>,
    font_family: Option<String>,
    mood: Option<String>,
}

/// The captured `finish` profile (the letterbox colour and the whole-film grade).
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Finish {
    letterbox_color: Option<String>,
    grade: Option<GradeSpec>,
}

/// The captured `mastering` profile's honoured subset.
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Mastering {
    crf: Option<u32>,
    loudness_target: Option<f64>,
    true_peak: Option<f64>,
    colorspace: Option<String>,
    deband: Option<String>,
    bitrate_mode: Option<String>,
    /// The captured VBV peak ("12M"), consumed under `vbv`/`cbr`/`capped`.
    maxrate: Option<String>,
    platform: Option<String>,
}

impl Mastering {
    fn validate(&self) -> Result<(), CapabilityError> {
        if let Some(crf) = self.crf
            && crf > 51
        {
            return Err(CapabilityError::Invalid(
                "mastering.crf: must be an integer in [0, 51]".to_string(),
            ));
        }
        if let Some(peak) = self.true_peak
            && !(peak.is_finite() && (-9.0..=0.0).contains(&peak))
        {
            return Err(CapabilityError::Invalid(
                "mastering.true_peak: must be a number in [-9, 0]".to_string(),
            ));
        }
        if let Some(target) = self.loudness_target
            && !(target.is_finite() && (-30.0..=-5.0).contains(&target))
        {
            return Err(CapabilityError::Invalid(
                "mastering.loudness_target: must be a number in [-30, -5]".to_string(),
            ));
        }
        match self.deband.as_deref() {
            None | Some("auto" | "on" | "off") => {}
            Some(other) => {
                return Err(CapabilityError::Invalid(format!(
                    "mastering.deband: {other:?} is not one of auto, on, off"
                )));
            }
        }
        // `bitrate_mode` is validated by `effective_bitrate_mode`: an unknown or unusable value
        // degrades to `auto` (the profile's own degrade rule), so there is no refusal here.
        if let Some(colour) = self.colorspace.as_deref()
            && !matches!(colour, "bt709" | "bt601" | "bt2020" | "srgb" | "none")
        {
            return Err(CapabilityError::Invalid(
                "mastering.colorspace: must be one of bt709, bt601, bt2020, srgb, none".to_string(),
            ));
        }
        Ok(())
    }

    fn deband_on(&self) -> bool {
        matches!(self.deband.as_deref(), Some("auto" | "on"))
    }

    /// The rate-control mode after the captured profile's degrade rule: `auto`, `vbv`, `cbr` or
    /// `capped`. An unknown value, or a VBV mode with no usable `maxrate`, degrades to `auto` —
    /// the profile contract makes every optional field degrade to the service default rather
    /// than fail.
    fn effective_bitrate_mode(&self) -> &'static str {
        match (self.maxrate_bits(), self.bitrate_mode.as_deref()) {
            (Some(_), Some("vbv")) => "vbv",
            (Some(_), Some("cbr")) => "cbr",
            (Some(_), Some("capped")) => "capped",
            _ => "auto",
        }
    }

    /// `mastering.maxrate` ("12M", "800k", "1500000") in bits per second.
    fn maxrate_bits(&self) -> Option<u64> {
        let raw = self.maxrate.as_deref()?.trim();
        let (digits, scale) = match raw.chars().last()? {
            'k' | 'K' => (raw.get(..raw.len() - 1)?, 1_000_u64),
            'm' | 'M' => (raw.get(..raw.len() - 1)?, 1_000_000_u64),
            'g' | 'G' => (raw.get(..raw.len() - 1)?, 1_000_000_000_u64),
            _ => (raw, 1_u64),
        };
        digits
            .parse::<u64>()
            .ok()
            .filter(|bits| *bits > 0)
            .and_then(|bits| bits.checked_mul(scale))
    }

    /// The ffmpeg encoder rate-control options for the effective mode. `auto` is the unchanged
    /// CRF-only default; the others add the captured VBV peak:
    /// - `vbv`: CRF inside a two-second peak window (`bufsize = 2 * maxrate`);
    /// - `capped`: CRF under a one-second ceiling (`bufsize = maxrate`), the tighter cap;
    /// - `cbr`: a constant bitrate (min = max = target) with x264's HRD filler, so the encoder
    ///   holds the rate instead of merely capping it.
    fn rate_control_options(&self, crf: u32) -> Vec<String> {
        let Some(bits) = self.maxrate_bits() else {
            return vec!["-crf".to_string(), crf.to_string()];
        };
        let rate = bits.to_string();
        let doubled = bits.saturating_mul(2).to_string();
        match self.effective_bitrate_mode() {
            "vbv" => vec![
                "-crf".to_string(),
                crf.to_string(),
                "-maxrate".to_string(),
                rate,
                "-bufsize".to_string(),
                doubled,
            ],
            "capped" => vec![
                "-crf".to_string(),
                crf.to_string(),
                "-maxrate".to_string(),
                rate.clone(),
                "-bufsize".to_string(),
                rate,
            ],
            "cbr" => vec![
                "-b:v".to_string(),
                rate.clone(),
                "-minrate".to_string(),
                rate.clone(),
                "-maxrate".to_string(),
                rate,
                "-bufsize".to_string(),
                doubled,
                "-x264-params".to_string(),
                "nal-hrd=cbr".to_string(),
            ],
            _ => vec!["-crf".to_string(), crf.to_string()],
        }
    }

    /// The ffmpeg delivery colour options, when the profile names a colourspace. All three are
    /// written: an mp4 stream-copy pass drops a partial colour description (measured on ffmpeg
    /// 4.4), so the matrix alone would silently deliver `unknown`.
    fn color_options(&self) -> Vec<(&'static str, &'static str)> {
        match self.colorspace.as_deref() {
            Some("bt709") => vec![
                ("-colorspace", "bt709"),
                ("-color_primaries", "bt709"),
                ("-color_trc", "bt709"),
            ],
            Some("bt601") => vec![
                ("-colorspace", "bt470bg"),
                ("-color_primaries", "bt470bg"),
                ("-color_trc", "smpte170m"),
            ],
            Some("bt2020") => vec![
                ("-colorspace", "bt2020nc"),
                ("-color_primaries", "bt2020"),
                ("-color_trc", "bt2020-10"),
            ],
            Some("srgb") => vec![
                ("-colorspace", "bt709"),
                ("-color_primaries", "bt709"),
                ("-color_trc", "iec61966-2-1"),
            ],
            _ => Vec::new(),
        }
    }

    /// The captured platform token: delivered as a container tag, never silently dropped.
    fn platform_tag(&self) -> Option<&str> {
        self.platform.as_deref().filter(|value| !value.is_empty())
    }
}

/// The captured `GradeSpec`: a whole-film grade applied as one post-join re-encode.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct GradeSpec {
    enabled: bool,
    contrast: f64,
    gamma: f64,
    saturation: f64,
    temperature: f64,
    glow: f64,
    grain: f64,
    sharpen: f64,
    vignette: f64,
    grade_intensity: f64,
    broadcast_safe: bool,
    look: String,
    highlight_tint: String,
    shadow_tint: String,
    /// Captured forward-compat references this port accepts but does not apply: the capture
    /// itself says LUT application and source matching are not performed.
    #[allow(dead_code)]
    lut_url: Option<String>,
    #[allow(dead_code)]
    match_sources: bool,
}

impl Default for GradeSpec {
    fn default() -> Self {
        Self {
            enabled: false,
            contrast: 1.0,
            gamma: 1.0,
            saturation: 1.0,
            temperature: 0.0,
            glow: 0.0,
            grain: 0.0,
            sharpen: 0.0,
            vignette: 0.0,
            grade_intensity: 1.0,
            broadcast_safe: false,
            look: "none".to_string(),
            highlight_tint: "#ffffff".to_string(),
            shadow_tint: "#000000".to_string(),
            lut_url: None,
            match_sources: false,
        }
    }
}

/// The captured per-shot `ColorAdjust`.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ColorAdjust {
    brightness: f64,
    contrast: f64,
    gamma: f64,
    saturation: f64,
    preset: Option<String>,
}

impl Default for ColorAdjust {
    fn default() -> Self {
        Self {
            brightness: 0.0,
            contrast: 1.0,
            gamma: 1.0,
            saturation: 1.0,
            preset: None,
        }
    }
}

/// The captured per-shot `ShotAudio`.
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ShotAudio {
    fade_in_s: f64,
    fade_out_s: f64,
    gain_db: f64,
    mute: bool,
}

/// The captured `TextOverlay` (a burned-in `drawtext` title).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TextOverlay {
    text: String,
    #[serde(default = "default_overlay_colour")]
    color: String,
    #[serde(default)]
    end: Option<f64>,
    #[serde(default = "default_overlay_size")]
    font_size: u32,
    #[serde(default = "default_overlay_position")]
    position: String,
    #[serde(default)]
    start: Option<f64>,
    #[serde(default)]
    x: Option<i64>,
    #[serde(default)]
    y: Option<i64>,
}

fn default_overlay_colour() -> String {
    "white".to_string()
}

fn default_overlay_size() -> u32 {
    48
}

fn default_overlay_position() -> String {
    "bottom-center".to_string()
}

/// The captured `Transition` into a shot.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Transition {
    #[serde(rename = "type")]
    kind: String,
    duration: f64,
}

impl Default for Transition {
    fn default() -> Self {
        Self {
            kind: "fade".to_string(),
            duration: 0.5,
        }
    }
}

/// The captured `Callout`: a per-shot marker bound to a recorded element.
///
/// `bbox` is `(x, y, w, h)` in **recorded source pixels** — the same convention as
/// `FocusKey.bbox` — so [`map_bbox`] remaps it through the shot's fit transform before the
/// compositor draws it. Callouts ride the pre-zoom canvas, so a focus punch-in magnifies them with
/// the element they name.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Callout {
    /// Shot-local onset seconds.
    at: f64,
    /// `badge`, `label`, `spotlight` or `arrow`.
    #[serde(rename = "type")]
    kind: String,
    /// Clicked-element region, recorded source pixels.
    bbox: [f64; 4],
    /// The badge number or the label copy.
    #[serde(default)]
    label: String,
}

impl Callout {
    fn validate(&self, index: usize, callout_index: usize) -> Result<(), CapabilityError> {
        let field = |name: &str| format!("shots.{index}.callouts.{callout_index}.{name}");
        if !(self.at.is_finite() && self.at >= 0.0 && self.at <= 3600.0) {
            return Err(CapabilityError::Invalid(format!(
                "{}: must be a number in [0, 3600]",
                field("at")
            )));
        }
        if !matches!(
            self.kind.as_str(),
            "badge" | "label" | "spotlight" | "arrow"
        ) {
            return Err(CapabilityError::Invalid(format!(
                "{}: {:?} is not one of badge, label, spotlight, arrow",
                field("type"),
                self.kind
            )));
        }
        if self.bbox.iter().any(|value| !value.is_finite())
            || self.bbox[2] < 0.0
            || self.bbox[3] < 0.0
        {
            return Err(CapabilityError::Invalid(format!(
                "{}: must be four finite numbers with non-negative width and height",
                field("bbox")
            )));
        }
        if self.label.len() > 120 {
            return Err(CapabilityError::Invalid(format!(
                "{}: must be at most 120 characters",
                field("label")
            )));
        }
        Ok(())
    }
}

/// The captured `CursorKey`: one keyframe of the synthetic cursor path.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CursorKey {
    /// Shot-local time of this keyframe, seconds.
    t: f64,
    /// Cursor-tip x in render-frame pixels.
    x: f64,
    /// Cursor-tip y in render-frame pixels.
    y: f64,
    /// A click fires here: a click-pulse ring is drawn.
    #[serde(default)]
    click: bool,
}

impl CursorKey {
    fn validate(&self, index: usize, key_index: usize) -> Result<(), CapabilityError> {
        let field = |name: &str| format!("shots.{index}.cursor_track.{key_index}.{name}");
        if !(self.t.is_finite() && self.t >= 0.0 && self.t <= 3600.0) {
            return Err(CapabilityError::Invalid(format!(
                "{}: must be a number in [0, 3600]",
                field("t")
            )));
        }
        // The captured key allows the tip off-frame; only a non-finite coordinate is refused.
        for (name, value) in [("x", self.x), ("y", self.y)] {
            if !value.is_finite() {
                return Err(CapabilityError::Invalid(format!(
                    "{}: must be a finite number",
                    field(name)
                )));
            }
        }
        Ok(())
    }
}

/// The captured `FocusKey`: one keyframe of the auto-zoom track.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FocusKey {
    /// Shot-local time of this keyframe, seconds.
    t: f64,
    /// Focus region `(x, y, w, h)` in render-frame pixels.
    bbox: [f64; 4],
}

impl FocusKey {
    fn validate(&self, index: usize, key_index: usize) -> Result<(), CapabilityError> {
        let field = |name: &str| format!("shots.{index}.focus_track.{key_index}.{name}");
        if !(self.t.is_finite() && self.t >= 0.0 && self.t <= 3600.0) {
            return Err(CapabilityError::Invalid(format!(
                "{}: must be a number in [0, 3600]",
                field("t")
            )));
        }
        if self.bbox.iter().any(|value| !value.is_finite())
            || self.bbox[2] < 0.0
            || self.bbox[3] < 0.0
        {
            return Err(CapabilityError::Invalid(format!(
                "{}: must be four finite numbers with non-negative width and height",
                field("bbox")
            )));
        }
        Ok(())
    }
}

/// The captured `OverlayClip`: an alpha graphic composited on the shot after grade and titles.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OverlayClip {
    /// The asset, as a file name inside the job's work directory.
    url: String,
    /// Shot-local onset seconds (on the source timeline when `retime_with_speed`).
    #[serde(default)]
    start_seconds: f64,
    /// How long the overlay stays on screen; absent means its natural length.
    #[serde(default)]
    duration_seconds: Option<f64>,
    /// Uniform multiplier on the graphic's own alpha.
    #[serde(default = "default_overlay_opacity")]
    opacity: f64,
    /// Whether `start_seconds`/`duration_seconds` are on the source (pre-`speed`) timeline.
    #[serde(default = "default_true")]
    retime_with_speed: bool,
    /// `fit` scales the graphic inside the canvas; `native` keeps its authored size.
    #[serde(default = "default_overlay_scale")]
    scale: String,
    /// ffmpeg overlay x expression, canvas pixels; the captured charset is enforced.
    #[serde(default = "default_overlay_origin")]
    x: String,
    /// ffmpeg overlay y expression, canvas pixels; the captured charset is enforced.
    #[serde(default = "default_overlay_origin")]
    y: String,
    /// Resolved by `parse` from `url`; absent when the asset could not be fetched (the captured
    /// contract drops such an overlay rather than failing the compile).
    #[serde(skip)]
    path: Option<PathBuf>,
    /// The asset's codec (`vp9` needs the libvpx decoder to read its alpha side stream).
    #[serde(skip)]
    codec: Option<String>,
    /// The asset's natural duration, probed in `prepare`; a still has none.
    #[serde(skip)]
    natural_seconds: Option<f64>,
}

fn default_overlay_opacity() -> f64 {
    1.0
}

fn default_true() -> bool {
    true
}

fn default_overlay_scale() -> String {
    "fit".to_string()
}

fn default_overlay_origin() -> String {
    "0".to_string()
}

impl OverlayClip {
    fn validate(&self, index: usize, clip_index: usize) -> Result<(), CapabilityError> {
        let field = |name: &str| format!("shots.{index}.overlay_clips.{clip_index}.{name}");
        if self.url.trim().is_empty() {
            return Err(CapabilityError::Invalid(format!(
                "{}: must not be empty",
                field("url")
            )));
        }
        if !(self.opacity.is_finite() && (0.0..=1.0).contains(&self.opacity)) {
            return Err(CapabilityError::Invalid(format!(
                "{}: must be a number in [0, 1]",
                field("opacity")
            )));
        }
        if !(self.start_seconds.is_finite()
            && self.start_seconds >= 0.0
            && self.start_seconds <= 3600.0)
        {
            return Err(CapabilityError::Invalid(format!(
                "{}: must be a number in [0, 3600]",
                field("start_seconds")
            )));
        }
        if let Some(duration) = self.duration_seconds
            && !(duration.is_finite() && duration > 0.0 && duration <= 3600.0)
        {
            return Err(CapabilityError::Invalid(format!(
                "{}: must be a number in (0, 3600]",
                field("duration_seconds")
            )));
        }
        if !matches!(self.scale.as_str(), "fit" | "native") {
            return Err(CapabilityError::Invalid(format!(
                "{}: {:?} is not one of fit, native",
                field("scale"),
                self.scale
            )));
        }
        for (name, expression) in [("x", &self.x), ("y", &self.y)] {
            if expression.len() > 64
                || !expression.chars().all(|character| {
                    character.is_ascii_alphanumeric()
                        || matches!(
                            character,
                            ' ' | '_' | '.' | '(' | ')' | '+' | '*' | '/' | '-'
                        )
                })
            {
                return Err(CapabilityError::Invalid(format!(
                    "{}: must match ^[A-Za-z0-9_ .()+*/-]*$ and be at most 64 characters",
                    field(name)
                )));
            }
        }
        Ok(())
    }

    /// The overlay's window on the shot's delivered timeline.
    ///
    /// `retime_with_speed` defaults true, and the capture's rule is explicit: the overlay is a
    /// separate input that the shot's `speed` retime does not touch, so source-timeline times are
    /// divided by the speed; `false` pins the window to the delivered wall-clock time instead.
    fn delivered_window(&self, shot: &Shot) -> (f64, f64) {
        let divisor = if self.retime_with_speed && shot.speed > 0.0 {
            shot.speed
        } else {
            1.0
        };
        let start = (self.start_seconds / divisor).max(0.0);
        let natural = match self.duration_seconds {
            Some(seconds) => Some(seconds),
            None => self.natural_seconds,
        };
        let duration = match natural {
            Some(seconds) => seconds / divisor,
            // A still has no natural length; hold it to the shot's cut.
            None => (shot.duration - start).max(0.0),
        };
        (start, duration.clamp(0.001, shot.duration.max(0.001)))
    }
}

/// A resolved `AccentCue` (SFX at an offset within the shot).
struct AccentCue {
    path: PathBuf,
    at_seconds: f64,
    gain_db: f64,
}

/// A resolved `SoundCue` (one-shot SFX at the shot's cut-in).
struct SoundCue {
    path: PathBuf,
    gain_db: f64,
}

/// A resolved `SplitScreen`: the second source and the stack layout.
struct SplitSource {
    layout: SplitLayout,
    path: PathBuf,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SplitLayout {
    Horizontal,
    Vertical,
}

/// The captured `clip_anchor`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Anchor {
    Start,
    End,
}

/// The captured `retime` hint.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Retime {
    Clean,
    Motion,
    Budget,
}

/// One shot, with the window it reads from its source and the duration it contributes.
struct Shot {
    id: String,
    line_id: Option<String>,
    source: Source,
    /// The declared `seconds`: the span the shot's caption cues address (shot-local seconds).
    seconds: f64,
    /// Seconds skipped at the head of a footage clip (`clip_lead_seconds`, or the settled tail's
    /// in-point when `clip_anchor=end`).
    lead: f64,
    /// Seconds consumed from the source (`seconds * speed`, or the explicit window).
    window: f64,
    /// Seconds the shot occupies on the final timeline (after `speed`, narration and `max_seconds`).
    duration: f64,
    speed: f64,
    fit: Fit,
    /// The declared source rate; only the master-cadence selector and the retimers consume it.
    target_fps: Option<f64>,
    anchor: Anchor,
    retime: Retime,
    /// The explicit captured OUT point, when the shot names one.
    clip_out: Option<f64>,
    adjust: Option<ColorAdjust>,
    audio: Option<ShotAudio>,
    /// Narration `audio_url`, resolved. It replaces the source's own audio and sets the duration.
    narration: Option<PathBuf>,
    /// The captured `max_seconds`: the film is cut at this shot's bound.
    max_seconds: Option<f64>,
    /// A burned-in lower-third caption.
    caption: Option<String>,
    /// A solid card's drawn description.
    description: Option<String>,
    /// Burned-in text titles drawn on the shot.
    overlays: Vec<TextOverlay>,
    /// Accent SFX mixed at offsets within the shot.
    sfx: Vec<AccentCue>,
    /// The transition INTO this shot from the previous one.
    transition: Option<Transition>,
    /// One-shot SFX mixed at this shot's cut-in.
    transition_sfx: Option<SoundCue>,
    /// A second source composited beside the primary.
    split: Option<SplitSource>,
    /// The captured callouts, drawn from their onset on the pre-zoom canvas.
    callouts: Vec<Callout>,
    /// The callouts' bboxes, mapped from recorded source pixels into canvas pixels by `prepare`.
    callout_boxes: Vec<[f64; 4]>,
    /// The synthetic cursor path, sorted by time.
    cursor_track: Vec<CursorKey>,
    /// The auto-zoom track, sorted by time.
    focus_track: Vec<FocusKey>,
    /// Alpha graphics composited on the shot after the grade and titles.
    overlay_clips: Vec<OverlayClip>,
}

/// One shot's caption cues (captured `ShotCaptions`), timed on the shot's local timeline.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShotCaptions {
    /// 0-based position of the shot in `shots`.
    shot_index: usize,
    /// The cue list; absent or empty renders nothing for this shot.
    #[serde(default)]
    cues: Vec<CaptionCue>,
}

/// One caption cue (captured `CaptionCue`), in the shot's local timeline (seconds).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CaptionCue {
    start: f64,
    end: f64,
    text: String,
    /// Optional per-word karaoke timings (shot-local, seconds). Consumed only when the compile
    /// sets `captions_karaoke` and renders `burned_in`; a cue with no words highlights as one
    /// phrase.
    #[serde(default)]
    words: Option<Vec<CaptionWord>>,
}

/// One word's shot-local `[start, end)` timing (captured `CaptionWord`), for karaoke `{\k}`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CaptionWord {
    text: String,
    start: f64,
    end: f64,
}

enum Source {
    Video(PathBuf),
    Image(PathBuf),
    /// No visual input: the reference's solid card (`description` text is drawn).
    Card,
}

#[derive(Clone, Copy)]
enum Fit {
    Contain,
    Cover,
    Scroll,
}

impl Plan {
    fn parse(params: &Value, work_dir: &Path) -> Result<Self, CapabilityError> {
        let map = params
            .as_object()
            .ok_or_else(|| CapabilityError::Invalid("params must be a JSON object".to_string()))?;

        let mut music: Option<music::MusicBed> = None;
        let mut ambient: Vec<ambient::AmbientCue> = Vec::new();
        let mut captions_render = CaptionsRender::Overlay;
        let mut karaoke = false;
        let mut caption_style = CaptionStyle::default();
        let mut finish = Finish::default();
        let mut mastering = Mastering::default();
        let mut master_lufs: Option<f64> = None;
        let mut tags: BTreeMap<String, String> = BTreeMap::new();

        for (key, value) in map {
            match key.as_str() {
                "shots" | "cadence" | "emit_shot_timeline" | "name" | "width" | "height" => {}
                "ambient" => {
                    if !value.is_null() {
                        let cues = value.as_array().ok_or_else(|| {
                            CapabilityError::Invalid(
                                "ambient: Input should be a valid list".to_string(),
                            )
                        })?;
                        for cue in cues {
                            ambient.push(ambient::AmbientCue::parse(cue, work_dir)?);
                        }
                    }
                }
                // A bed is parsed and resolved here; `null` and `{}` are the reference's no-ops.
                "music" => {
                    if !value.is_null() && !is_empty_object(value) {
                        music = Some(music::MusicBed::parse(value, work_dir)?);
                    }
                }
                "captions" => {}
                "captions_karaoke" => match value {
                    Value::Null => {}
                    Value::Bool(false) => {}
                    Value::Bool(true) => {
                        karaoke = true;
                    }
                    _ => {
                        return Err(CapabilityError::Invalid(
                            "captions_karaoke must be a boolean".to_string(),
                        ));
                    }
                },
                "captions_render" => match value {
                    Value::Null => {}
                    Value::String(render) if render == "overlay" => {
                        captions_render = CaptionsRender::Overlay;
                    }
                    Value::String(render) if render == "burned_in" => {
                        captions_render = CaptionsRender::BurnedIn;
                    }
                    Value::String(other) => {
                        return Err(CapabilityError::Invalid(format!(
                            "captions_render must be \"overlay\" or \"burned_in\", not {other:?}"
                        )));
                    }
                    _ => {
                        return Err(CapabilityError::Invalid(
                            "captions_render must be a string".to_string(),
                        ));
                    }
                },
                "caption_text_colour" => {
                    caption_style.text_colour = optional_colour(value, key)?;
                }
                "caption_box_colour" => {
                    caption_style.box_colour = optional_colour(value, key)?;
                }
                "caption_box_opacity" => {
                    caption_style.box_opacity = match value {
                        Value::Null => None,
                        Value::Number(number) => {
                            let opacity = number.as_f64().filter(|v| (0.0..=1.0).contains(v));
                            Some(opacity.ok_or_else(|| {
                                CapabilityError::Invalid(
                                    "caption_box_opacity must be a number in [0, 1]".to_string(),
                                )
                            })?)
                        }
                        _ => {
                            return Err(CapabilityError::Invalid(
                                "caption_box_opacity must be a number".to_string(),
                            ));
                        }
                    };
                }
                "caption_font_family" => {
                    caption_style.font_family = match value {
                        Value::Null => None,
                        Value::String(font) if matches!(font.as_str(), "DejaVu Sans" | "Inter") => {
                            Some(font.clone())
                        }
                        Value::String(other) => {
                            return Err(CapabilityError::Invalid(format!(
                                "caption_font_family: {other:?} is not one of DejaVu Sans, Inter"
                            )));
                        }
                        _ => {
                            return Err(CapabilityError::Invalid(
                                "caption_font_family must be a string".to_string(),
                            ));
                        }
                    };
                }
                "caption_mood" => {
                    caption_style.mood = match value {
                        Value::Null => None,
                        Value::String(mood) => Some(mood.clone()),
                        _ => {
                            return Err(CapabilityError::Invalid(
                                "caption_mood must be a string".to_string(),
                            ));
                        }
                    };
                }
                "finish" => {
                    if !value.is_null() {
                        finish = serde_json::from_value(value.clone()).map_err(|error| {
                            CapabilityError::Invalid(format!("finish: {error}"))
                        })?;
                    }
                }
                "mastering" => {
                    if !value.is_null() {
                        mastering = serde_json::from_value(value.clone()).map_err(|error| {
                            CapabilityError::Invalid(format!("mastering: {error}"))
                        })?;
                        mastering.validate()?;
                    }
                }
                "master_lufs" => {
                    master_lufs = match value {
                        Value::Null => None,
                        Value::Number(number) => number.as_f64(),
                        _ => {
                            return Err(CapabilityError::Invalid(
                                "master_lufs must be a number".to_string(),
                            ));
                        }
                    };
                }
                "tags" => {
                    if !value.is_null() {
                        let entries = value.as_object().ok_or_else(|| {
                            CapabilityError::Invalid("tags must be an object".to_string())
                        })?;
                        for (tag, tagged) in entries {
                            let text = tagged.as_str().ok_or_else(|| {
                                CapabilityError::Invalid(format!("tags.{tag}: must be a string"))
                            })?;
                            tags.insert(tag.clone(), text.to_string());
                        }
                    }
                }
                other => {
                    return Err(CapabilityError::Invalid(format!(
                        "unknown parameter {other:?}"
                    )));
                }
            }
        }

        let raw_shots = map
            .get("shots")
            .ok_or_else(|| CapabilityError::Invalid("shots: Field required".to_string()))?;
        let raw_shots = raw_shots.as_array().ok_or_else(|| {
            CapabilityError::Invalid("shots: Input should be a valid list".to_string())
        })?;
        if raw_shots.is_empty() {
            return Err(CapabilityError::Invalid(
                "shots: List should have at least 1 item after validation, not 0".to_string(),
            ));
        }
        if raw_shots.len() > 2000 {
            return Err(CapabilityError::Invalid(
                "shots: List should have at most 2000 items after validation".to_string(),
            ));
        }

        let mut shots = Vec::with_capacity(raw_shots.len());
        for (index, raw) in raw_shots.iter().enumerate() {
            shots.push(Shot::parse(index, raw, work_dir)?);
        }

        let captions = match map.get("captions").filter(|value| !value.is_null()) {
            None => Vec::new(),
            Some(value) => {
                let entries = value.as_array().ok_or_else(|| {
                    CapabilityError::Invalid("captions: Input should be a valid list".to_string())
                })?;
                let mut captions = Vec::with_capacity(entries.len());
                for (index, entry) in entries.iter().enumerate() {
                    captions.push(ShotCaptions::parse(index, entry, &shots)?);
                }
                captions
            }
        };

        let cadence = match map.get("cadence").filter(|value| !value.is_null()) {
            Some(value) => {
                let cadence = value.as_u64().ok_or_else(|| {
                    CapabilityError::Invalid("cadence must be an integer".to_string())
                })?;
                if cadence == 0 {
                    return Err(CapabilityError::Invalid(
                        "cadence must be positive".to_string(),
                    ));
                }
                snap_cadence(cadence as f64)
            }
            None => {
                let declared = shots
                    .iter()
                    .filter_map(|shot| shot.target_fps)
                    .fold(0.0_f64, f64::max);
                if declared > 0.0 {
                    snap_cadence(declared)
                } else {
                    DEFAULT_CADENCE
                }
            }
        };

        let emit_shot_timeline = match map.get("emit_shot_timeline") {
            None => false,
            Some(value) => value.as_bool().ok_or_else(|| {
                CapabilityError::Invalid("emit_shot_timeline must be a boolean".to_string())
            })?,
        };

        let mut plan = Self {
            width: dimension(map, "width", DEFAULT_WIDTH)?,
            height: dimension(map, "height", DEFAULT_HEIGHT)?,
            cadence,
            emit_shot_timeline,
            name: output_name(map)?,
            shots,
            captions,
            captions_render,
            karaoke,
            caption_style,
            music,
            ambient,
            finish,
            mastering,
            finish_chain: None,
            master_lufs,
            tags,
            overlaps: Vec::new(),
        };
        plan.overlaps = vec![0.0; plan.shots.len()];
        plan.finish_chain = plan.build_finish_chain()?;
        // ffmpeg's loudnorm requires the true-peak ceiling to sit above the integrated target.
        if let Some(target) = plan.master_target() {
            let peak = plan.mastering.true_peak.unwrap_or(DEFAULT_TRUE_PEAK);
            if peak <= target {
                return Err(CapabilityError::Invalid(format!(
                    "mastering.true_peak ({peak}) must be above the loudness target ({target})"
                )));
            }
        }
        Ok(plan)
    }

    /// Resolve what needs the media itself: narration lengths, end-anchored in-points, the
    /// `max_seconds` bound and the transition overlaps.
    async fn prepare(&mut self) -> Result<(), CapabilityError> {
        for index in 0..self.shots.len() {
            let (narration, anchor, source, window, clip_out, max_seconds, seconds) = {
                let shot = &self.shots[index];
                (
                    shot.narration.clone(),
                    shot.anchor,
                    match &shot.source {
                        Source::Video(path) => Some(path.clone()),
                        _ => None,
                    },
                    shot.window,
                    shot.clip_out,
                    shot.max_seconds,
                    shot.seconds,
                )
            };
            if let Some(narration) = narration {
                let length = probe_duration(&narration).await?;
                let base = if max_seconds.is_some() {
                    length.max(seconds)
                } else {
                    length
                };
                self.shots[index].duration = base;
            }
            if let Some(cap) = max_seconds {
                self.shots[index].duration = self.shots[index].duration.min(cap);
            }
            if anchor == Anchor::End
                && let Some(source) = source
            {
                let length = probe_duration(&source).await?;
                let end = clip_out.unwrap_or(length);
                self.shots[index].lead = (end - window).max(0.0);
            }
        }

        // An xfade overlap can never exceed either adjacent segment; clamp deterministically.
        for index in 1..self.shots.len() {
            if let Some(transition) = &self.shots[index].transition {
                let declared = transition.duration.max(0.0);
                let previous = self.shots[index - 1].duration;
                let current = self.shots[index].duration;
                self.overlaps[index] = declared.min(previous).min(current);
            }
        }

        // The callout bboxes are recorded in source pixels: map them through the same fit
        // transform the picture takes so the compositor draws them over the element they name.
        for index in 0..self.shots.len() {
            if !self.shots[index].callouts.is_empty() {
                let source_size = match &self.shots[index].source {
                    Source::Video(path) | Source::Image(path) => probe_dimensions(path).await?,
                    Source::Card => (self.width, self.height),
                };
                let fit = self.shots[index].fit;
                let (width, height) = (self.width, self.height);
                let boxes = self.shots[index]
                    .callouts
                    .iter()
                    .map(|callout| map_bbox(callout.bbox, source_size, fit, width, height))
                    .collect();
                self.shots[index].callout_boxes = boxes;
            }
            // The overlay's alpha decoder and natural length are properties of the asset.
            for clip in &mut self.shots[index].overlay_clips {
                let Some(path) = clip.path.clone() else {
                    continue;
                };
                let info = probe_media_info(&path).await?;
                clip.codec = Some(info.codec);
                clip.natural_seconds = info.duration;
            }
        }
        Ok(())
    }

    /// The post-join features, in render order.
    fn features(&self) -> Vec<Feature> {
        let mut features = Vec::new();
        if self.finish_chain.is_some() {
            features.push(Feature::Finish);
        }
        if self.music.is_some() {
            features.push(Feature::Music);
        }
        if !self.ambient.is_empty() {
            features.push(Feature::Ambient);
        }
        if self.burns_captions() {
            features.push(Feature::Burn);
        }
        if self.master_target().is_some() {
            features.push(Feature::Master);
        }
        if self.muxes_captions() {
            features.push(Feature::CaptionsOverlay);
        }
        features
    }

    fn has_cues(&self) -> bool {
        self.captions.iter().any(|entry| !entry.cues.is_empty())
    }

    fn burns_captions(&self) -> bool {
        self.captions_render == CaptionsRender::BurnedIn && self.has_cues()
    }

    fn muxes_captions(&self) -> bool {
        self.captions_render == CaptionsRender::Overlay && self.has_cues()
    }

    fn has_transitions(&self) -> bool {
        self.overlaps.iter().skip(1).any(|overlap| *overlap > 0.0)
    }

    fn ambient_needs_measurement(&self) -> bool {
        self.ambient.iter().any(|cue| cue.needs_measurement())
    }

    /// The loudness target the master lands on: the explicit `master_lufs`, the mastering profile's
    /// `loudness_target`, or the `tags['master_lufs']` string; a value outside [-30, -5] is ignored
    /// (the captured clamp path).
    fn master_target(&self) -> Option<f64> {
        let from_tags = self
            .tags
            .get("master_lufs")
            .and_then(|raw| raw.parse::<f64>().ok());
        [self.master_lufs, self.mastering.loudness_target, from_tags]
            .into_iter()
            .flatten()
            .find(|target| target.is_finite() && (-30.0..=-5.0).contains(target))
    }

    /// The encoder CRF: the mastering override, else the service default.
    fn crf(&self) -> u32 {
        self.mastering.crf.unwrap_or(23).min(51)
    }

    /// The encoder rate-control mode recorded in the result (`auto|vbv|cbr|capped`).
    fn rate_control_mode(&self) -> &'static str {
        self.mastering.effective_bitrate_mode()
    }

    /// The ffmpeg encoder rate-control options (see `Mastering::rate_control_options`).
    fn rate_control_options(&self) -> Vec<String> {
        self.mastering.rate_control_options(self.crf())
    }

    /// The letterbox/pillarbox colour, as the ffmpeg filter's `color=` value.
    fn letterbox(&self) -> String {
        self.finish
            .letterbox_color
            .as_deref()
            .and_then(parse_hex_colour)
            .map(|(r, g, b)| format!("0x{r:02X}{g:02X}{b:02X}"))
            .unwrap_or_else(|| PAD_COLOUR.to_string())
    }

    /// The film start of every shot: cumulative encoded durations minus the overlaps.
    fn film_starts(&self) -> Vec<f64> {
        let mut starts = vec![0.0; self.shots.len()];
        let mut at = 0.0_f64;
        for index in 0..self.shots.len() {
            starts[index] = at;
            at += self.shots[index].duration;
            at -= self.overlaps.get(index + 1).copied().unwrap_or(0.0);
        }
        starts
    }

    /// The whole-film duration after the transition overlaps.
    fn duration(&self) -> f64 {
        self.shots.iter().map(|shot| shot.duration).sum::<f64>() - self.overlaps.iter().sum::<f64>()
    }

    fn build_finish_chain(&self) -> Result<Option<String>, CapabilityError> {
        let mut parts = Vec::new();
        if let Some(grade) = &self.finish.grade
            && let Some(chain) = grade.filter()?
        {
            parts.push(chain);
        }
        if self.mastering.deband_on() {
            parts.push("deband".to_string());
        }
        // The glow bloom runs last: a blurred copy of the finished picture is screen-blended
        // back over it. The blur radius scales with the canvas so a 320p and a 1080p render look
        // alike, and `glow = 0` (or a disabled grade) leaves the chain byte-identical.
        if let Some(grade) = &self.finish.grade
            && grade.enabled
            && grade.glow > 0.0
        {
            let glow = grade.glow.clamp(0.0, 1.0);
            let sigma = (glow * f64::from(self.width.min(self.height)) / 40.0).max(0.1);
            parts.push(format!(
                "split[bloom_a][bloom_b];[bloom_b]gblur=sigma={sigma:.3}[bloom_blur];\
                 [bloom_a][bloom_blur]blend=all_mode=screen:all_opacity={glow:.3}"
            ));
        }
        Ok(if parts.is_empty() {
            None
        } else {
            Some(parts.join(","))
        })
    }
}

impl Shot {
    fn parse(index: usize, raw: &Value, work_dir: &Path) -> Result<Self, CapabilityError> {
        let map = raw.as_object().ok_or_else(|| {
            CapabilityError::Invalid(format!(
                "shots.{index}: Input should be a valid dictionary or object"
            ))
        })?;

        // The field pass runs before any path is resolved, so an unsupported parameter is
        // reported even when the named source is not present.
        for key in map.keys() {
            match key.as_str() {
                "id" | "seconds" | "video_url" | "image_url" | "clip_lead_seconds"
                | "clip_out_seconds" | "speed" | "fit" | "target_fps" | "retime"
                | "clip_anchor" | "line_id" | "footage_viewport" | "adjust" | "audio"
                | "audio_url" | "caption" | "description" | "max_seconds" | "overlays" | "sfx"
                | "split" | "transition" | "transition_sfx" | "callouts" | "cursor_track"
                | "focus_track" | "overlay_clips" => {}
                other => {
                    return Err(CapabilityError::Invalid(format!(
                        "shots.{index}: unknown field {other:?}"
                    )));
                }
            }
        }

        let id = map
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| CapabilityError::Invalid(format!("shots.{index}.id: Field required")))?;
        if id.is_empty()
            || id.len() > 128
            || !id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
        {
            return Err(CapabilityError::Invalid(format!(
                "shots.{index}.id: must match ^[A-Za-z0-9_.-]+$ and be at most 128 characters"
            )));
        }

        let seconds = map
            .get("seconds")
            .and_then(Value::as_f64)
            .filter(|seconds| *seconds > 0.0 && *seconds <= 3600.0)
            .ok_or_else(|| {
                CapabilityError::Invalid(format!(
                    "shots.{index}.seconds: must be a number in (0, 3600]"
                ))
            })?;

        let speed = match map.get("speed").filter(|value| !value.is_null()) {
            None => 1.0,
            Some(value) => value
                .as_f64()
                .filter(|speed| (0.25..=4.0).contains(speed))
                .ok_or_else(|| {
                    CapabilityError::Invalid(format!(
                        "shots.{index}.speed: must be a number in [0.25, 4.0]"
                    ))
                })?,
        };

        let fit = match map.get("fit").filter(|value| !value.is_null()) {
            None => Fit::Contain,
            Some(value) => match value.as_str() {
                Some("contain") => Fit::Contain,
                Some("cover") => Fit::Cover,
                Some("scroll") => Fit::Scroll,
                Some(other) => {
                    return Err(CapabilityError::Invalid(format!(
                        "shots.{index}.fit: {other:?} is not one of contain, cover, scroll"
                    )));
                }
                None => {
                    return Err(CapabilityError::Invalid(format!(
                        "shots.{index}.fit: must be a string"
                    )));
                }
            },
        };

        let anchor = match map
            .get("clip_anchor")
            .filter(|value| !value.is_null())
            .map(|value| {
                value.as_str().ok_or_else(|| {
                    CapabilityError::Invalid(format!("shots.{index}.clip_anchor: must be a string"))
                })
            }) {
            None => Anchor::Start,
            Some(Ok("start")) => Anchor::Start,
            Some(Ok("end")) => Anchor::End,
            Some(Ok(other)) => {
                return Err(CapabilityError::Invalid(format!(
                    "shots.{index}.clip_anchor: {other:?} is not one of start, end"
                )));
            }
            Some(Err(error)) => return Err(error),
        };

        let retime = match map.get("retime").filter(|value| !value.is_null()) {
            None => Retime::Clean,
            Some(value) => match value.as_str() {
                Some("motion") => Retime::Motion,
                Some("budget") => Retime::Budget,
                Some(_) => Retime::Clean,
                None => {
                    return Err(CapabilityError::Invalid(format!(
                        "shots.{index}.retime: must be a string"
                    )));
                }
            },
        };

        let clip_lead = match map
            .get("clip_lead_seconds")
            .filter(|value| !value.is_null())
        {
            None => 0.0,
            Some(value) => value.as_f64().filter(|lead| *lead >= 0.0).ok_or_else(|| {
                CapabilityError::Invalid(format!(
                    "shots.{index}.clip_lead_seconds: must be a non-negative number"
                ))
            })?,
        };

        let clip_out = match map.get("clip_out_seconds").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => Some(value.as_f64().filter(|out| *out > 0.0).ok_or_else(|| {
                CapabilityError::Invalid(format!(
                    "shots.{index}.clip_out_seconds: must be a positive number"
                ))
            })?),
        };

        let target_fps = match map.get("target_fps").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => Some(value.as_f64().filter(|fps| *fps > 0.0).ok_or_else(|| {
                CapabilityError::Invalid(format!(
                    "shots.{index}.target_fps: must be a positive number"
                ))
            })?),
        };

        let line_id = match map.get("line_id").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => Some(
                value
                    .as_str()
                    .ok_or_else(|| {
                        CapabilityError::Invalid(format!("shots.{index}.line_id: must be a string"))
                    })?
                    .to_string(),
            ),
        };

        let max_seconds = match map.get("max_seconds").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => Some(value.as_f64().filter(|cap| *cap > 0.0).ok_or_else(|| {
                CapabilityError::Invalid(format!(
                    "shots.{index}.max_seconds: must be a positive number"
                ))
            })?),
        };

        let adjust = match map.get("adjust").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => {
                let adjust: ColorAdjust =
                    serde_json::from_value(value.clone()).map_err(|error| {
                        CapabilityError::Invalid(format!("shots.{index}.adjust: {error}"))
                    })?;
                adjust.validate(index)?;
                if adjust.is_identity() {
                    None
                } else {
                    Some(adjust)
                }
            }
        };

        let audio = match map.get("audio").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => {
                let audio: ShotAudio = serde_json::from_value(value.clone()).map_err(|error| {
                    CapabilityError::Invalid(format!("shots.{index}.audio: {error}"))
                })?;
                audio.validate(index)?;
                Some(audio)
            }
        };

        let narration = optional_file(map, "audio_url", index)?
            .map(|name| process::resolve_input(work_dir, name))
            .transpose()?;

        let caption = match map.get("caption").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => {
                let text = value
                    .as_str()
                    .filter(|text| !text.is_empty())
                    .ok_or_else(|| {
                        CapabilityError::Invalid(format!(
                            "shots.{index}.caption: must be a non-empty string"
                        ))
                    })?;
                Some(text.to_string())
            }
        };

        let description = match map.get("description").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => {
                let text = value
                    .as_str()
                    .filter(|text| !text.is_empty())
                    .ok_or_else(|| {
                        CapabilityError::Invalid(format!(
                            "shots.{index}.description: must be a non-empty string"
                        ))
                    })?;
                Some(text.to_string())
            }
        };

        let overlays = parse_list::<TextOverlay>(map, "overlays", index)?;
        for (overlay_index, overlay) in overlays.iter().enumerate() {
            overlay.validate(index, overlay_index)?;
        }

        let callouts = parse_list::<Callout>(map, "callouts", index)?;
        if callouts.len() > MAX_CALLOUTS {
            return Err(CapabilityError::Invalid(format!(
                "shots.{index}.callouts: at most {MAX_CALLOUTS} items are composited"
            )));
        }
        for (callout_index, callout) in callouts.iter().enumerate() {
            callout.validate(index, callout_index)?;
        }

        let mut cursor_track = parse_list::<CursorKey>(map, "cursor_track", index)?;
        for (key_index, key) in cursor_track.iter().enumerate() {
            key.validate(index, key_index)?;
        }
        // The path eases between keys in time order, whatever order the request declared them in.
        cursor_track.sort_by(|left, right| left.t.total_cmp(&right.t));

        let mut focus_track = parse_list::<FocusKey>(map, "focus_track", index)?;
        for (key_index, key) in focus_track.iter().enumerate() {
            key.validate(index, key_index)?;
        }
        focus_track.sort_by(|left, right| left.t.total_cmp(&right.t));

        let mut overlay_clips = parse_list::<OverlayClip>(map, "overlay_clips", index)?;
        if overlay_clips.len() > MAX_OVERLAY_CLIPS {
            return Err(CapabilityError::Invalid(format!(
                "shots.{index}.overlay_clips: at most {MAX_OVERLAY_CLIPS} items are composited"
            )));
        }
        for (clip_index, clip) in overlay_clips.iter_mut().enumerate() {
            clip.validate(index, clip_index)?;
            // The captured contract drops an unfetchable overlay and logs; it never fails the
            // compile over one graphic.
            match process::resolve_input(work_dir, &clip.url) {
                Ok(path) => clip.path = Some(path),
                Err(error) => {
                    tracing::warn!(
                        shot = %id,
                        overlay = %clip.url,
                        %error,
                        "media: dropping an unfetchable overlay clip"
                    );
                }
            }
        }
        overlay_clips.retain(|clip| clip.path.is_some());

        let sfx = match map.get("sfx").filter(|value| !value.is_null()) {
            None => Vec::new(),
            Some(value) => {
                let cues = value.as_array().ok_or_else(|| {
                    CapabilityError::Invalid(format!("shots.{index}.sfx: must be a list"))
                })?;
                let mut resolved = Vec::with_capacity(cues.len());
                for (cue_index, cue) in cues.iter().enumerate() {
                    resolved.push(AccentCue::parse(index, cue_index, cue, work_dir)?);
                }
                resolved
            }
        };

        let transition = match map.get("transition").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => {
                let transition: Transition =
                    serde_json::from_value(value.clone()).map_err(|error| {
                        CapabilityError::Invalid(format!("shots.{index}.transition: {error}"))
                    })?;
                transition.validate(index)?;
                Some(transition)
            }
        };

        let transition_sfx = match map.get("transition_sfx").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => Some(SoundCue::parse(index, value, work_dir)?),
        };

        let split = match map.get("split").filter(|value| !value.is_null()) {
            None => None,
            Some(value) => Some(SplitSource::parse(index, value, work_dir)?),
        };

        let video = optional_file(map, "video_url", index)?;
        let image = optional_file(map, "image_url", index)?;
        let source = match (video, image) {
            (Some(_), Some(_)) => {
                return Err(CapabilityError::Invalid(format!(
                    "shots.{index}: pass at most one of video_url or image_url"
                )));
            }
            (Some(name), None) => Source::Video(process::resolve_input(work_dir, name)?),
            (None, Some(name)) => Source::Image(process::resolve_input(work_dir, name)?),
            (None, None) => Source::Card,
        };

        if split.is_some() && matches!(source, Source::Card) {
            return Err(CapabilityError::Invalid(format!(
                "shots.{index}.split: needs a primary video or image"
            )));
        }

        let (lead, window, duration) = match &source {
            Source::Video(_) | Source::Image(_) => match clip_out {
                Some(out) => {
                    if out <= clip_lead {
                        return Err(CapabilityError::Invalid(format!(
                            "shots.{index}.clip_out_seconds must be greater than clip_lead_seconds"
                        )));
                    }
                    let window = out - clip_lead;
                    match &source {
                        Source::Video(_) => (clip_lead, window, window / speed),
                        Source::Image(_) => (0.0, 0.0, seconds),
                        Source::Card => unreachable!(),
                    }
                }
                None => match &source {
                    Source::Video(_) => (clip_lead, seconds * speed, seconds),
                    _ => (0.0, 0.0, seconds),
                },
            },
            Source::Card => (0.0, 0.0, seconds),
        };

        Ok(Self {
            id: id.to_string(),
            line_id,
            source,
            seconds,
            lead,
            window,
            duration,
            speed,
            fit,
            target_fps,
            anchor,
            retime,
            clip_out,
            adjust,
            audio,
            narration,
            max_seconds,
            caption,
            description,
            overlays,
            sfx,
            transition,
            transition_sfx,
            split,
            callouts,
            callout_boxes: Vec::new(),
            cursor_track,
            focus_track,
            overlay_clips,
        })
    }
}

impl ShotCaptions {
    /// Parse one `captions` entry and validate its cues against the shot they address.
    fn parse(index: usize, raw: &Value, shots: &[Shot]) -> Result<Self, CapabilityError> {
        let parsed: Self = serde_json::from_value(raw.clone())
            .map_err(|error| CapabilityError::Invalid(format!("captions.{index}: {error}")))?;
        let shot = shots.get(parsed.shot_index).ok_or_else(|| {
            CapabilityError::Invalid(format!(
                "captions.{index}.shot_index: {} does not address one of the {} shots",
                parsed.shot_index,
                shots.len()
            ))
        })?;
        for (cue_index, cue) in parsed.cues.iter().enumerate() {
            let field = format!("captions.{index}.cues.{cue_index}");
            if cue.start < 0.0 {
                return Err(CapabilityError::Invalid(format!(
                    "{field}.start: must be a non-negative number"
                )));
            }
            // `!(end > start)` is the NaN-safe form (a NaN cue is refused, not ordered); the
            // `matches!` spelling keeps clippy's `neg_cmp_op_on_partial_ord` quiet without
            // admitting the NaN case that `end <= start` would let through.
            if !matches!(
                cue.end.partial_cmp(&cue.start),
                Some(std::cmp::Ordering::Greater)
            ) {
                return Err(CapabilityError::Invalid(format!(
                    "{field}.end: must be greater than start"
                )));
            }
            if cue.end > shot.seconds {
                return Err(CapabilityError::Invalid(format!(
                    "{field}.end: must not exceed the shot's seconds ({})",
                    shot.seconds
                )));
            }
            if cue.text.is_empty() {
                return Err(CapabilityError::Invalid(format!(
                    "{field}.text: must not be empty"
                )));
            }
            if let Some(words) = &cue.words {
                for (word_index, word) in words.iter().enumerate() {
                    let word_field = format!("{field}.words.{word_index}");
                    if !(word.start.is_finite() && word.end.is_finite()) || word.start < 0.0 {
                        return Err(CapabilityError::Invalid(format!(
                            "{word_field}.start: must be a non-negative number"
                        )));
                    }
                    if !matches!(
                        word.end.partial_cmp(&word.start),
                        Some(std::cmp::Ordering::Greater)
                    ) {
                        return Err(CapabilityError::Invalid(format!(
                            "{word_field}.end: must be greater than start"
                        )));
                    }
                    if word.end > shot.seconds {
                        return Err(CapabilityError::Invalid(format!(
                            "{word_field}.end: must not exceed the shot's seconds ({})",
                            shot.seconds
                        )));
                    }
                    if word.text.is_empty() {
                        return Err(CapabilityError::Invalid(format!(
                            "{word_field}.text: must not be empty"
                        )));
                    }
                }
            }
        }
        Ok(parsed)
    }
}

impl ColorAdjust {
    fn validate(&self, index: usize) -> Result<(), CapabilityError> {
        let field = |name: &str| format!("shots.{index}.adjust.{name}");
        let check = |name: &str, value: f64, min: f64, max: f64| {
            if value.is_finite() && (min..=max).contains(&value) {
                Ok(())
            } else {
                Err(CapabilityError::Invalid(format!(
                    "{}: must be a number in [{min}, {max}]",
                    field(name)
                )))
            }
        };
        check("brightness", self.brightness, -1.0, 1.0)?;
        check("contrast", self.contrast, 0.0, 2.0)?;
        check("gamma", self.gamma, 0.1, 10.0)?;
        check("saturation", self.saturation, 0.0, 3.0)?;
        if let Some(preset) = self.preset.as_deref()
            && !matches!(preset, "warm" | "cool" | "bw" | "vivid" | "cinematic")
        {
            return Err(CapabilityError::Invalid(format!(
                "{}: {preset:?} is not one of warm, cool, bw, vivid, cinematic",
                field("preset")
            )));
        }
        Ok(())
    }

    fn is_identity(&self) -> bool {
        self.preset.is_none()
            && self.brightness == 0.0
            && self.contrast == 1.0
            && self.gamma == 1.0
            && self.saturation == 1.0
    }

    /// The ffmpeg `eq` chain, or `None` for the identity.
    fn filter(&self) -> Option<String> {
        let (mut brightness, mut contrast, mut gamma, mut saturation) =
            (self.brightness, self.contrast, self.gamma, self.saturation);
        if let Some(preset) = self.preset.as_deref() {
            let (p_b, p_c, p_g, p_s) = match preset {
                "warm" => (0.02, 1.02, 1.0, 1.1),
                "cool" => (0.0, 1.0, 1.05, 0.95),
                "bw" => (0.0, 1.05, 1.0, 0.0),
                "vivid" => (0.0, 1.05, 1.0, 1.3),
                "cinematic" => (-0.02, 1.1, 1.0, 0.9),
                _ => (0.0, 1.0, 1.0, 1.0),
            };
            // An explicitly-set numeric field overrides the preset component.
            if self.brightness == 0.0 {
                brightness = p_b;
            }
            if self.contrast == 1.0 {
                contrast = p_c;
            }
            if self.gamma == 1.0 {
                gamma = p_g;
            }
            if self.saturation == 1.0 {
                saturation = p_s;
            }
        }
        if (brightness - 0.0).abs() < 1e-9
            && (contrast - 1.0).abs() < 1e-9
            && (gamma - 1.0).abs() < 1e-9
            && (saturation - 1.0).abs() < 1e-9
        {
            return None;
        }
        Some(format!(
            "eq=brightness={brightness}:contrast={contrast}:gamma={gamma}:\
             saturation={saturation}"
        ))
    }
}

impl ShotAudio {
    fn validate(&self, index: usize) -> Result<(), CapabilityError> {
        let field = |name: &str| format!("shots.{index}.audio.{name}");
        for (name, value, min, max) in [
            ("gain_db", self.gain_db, -60.0, 12.0),
            ("fade_in_s", self.fade_in_s, 0.0, 30.0),
            ("fade_out_s", self.fade_out_s, 0.0, 30.0),
        ] {
            if !(value.is_finite() && (min..=max).contains(&value)) {
                return Err(CapabilityError::Invalid(format!(
                    "{}: must be a number in [{min}, {max}]",
                    field(name)
                )));
            }
        }
        Ok(())
    }

    fn is_identity(&self) -> bool {
        !self.mute && self.gain_db == 0.0 && self.fade_in_s == 0.0 && self.fade_out_s == 0.0
    }
}

impl TextOverlay {
    fn validate(&self, index: usize, overlay_index: usize) -> Result<(), CapabilityError> {
        let field = format!("shots.{index}.overlays.{overlay_index}");
        if self.text.is_empty() {
            return Err(CapabilityError::Invalid(format!(
                "{field}.text: must not be empty"
            )));
        }
        if !(8..=200).contains(&self.font_size) {
            return Err(CapabilityError::Invalid(format!(
                "{field}.font_size: must be an integer in [8, 200]"
            )));
        }
        if !matches!(
            self.position.as_str(),
            "top-left"
                | "top-center"
                | "top-right"
                | "middle-left"
                | "middle-center"
                | "middle-right"
                | "bottom-left"
                | "bottom-center"
                | "bottom-right"
        ) {
            return Err(CapabilityError::Invalid(format!(
                "{field}.position: {:?} is not one of the nine safe-area anchors",
                self.position
            )));
        }
        if let Some(start) = self.start
            && !(start.is_finite() && start >= 0.0)
        {
            return Err(CapabilityError::Invalid(format!(
                "{field}.start: must be a non-negative number"
            )));
        }
        if let Some(end) = self.end
            && !(end.is_finite() && end > 0.0)
        {
            return Err(CapabilityError::Invalid(format!(
                "{field}.end: must be a positive number"
            )));
        }
        if let (Some(start), Some(end)) = (self.start, self.end)
            && end <= start
        {
            return Err(CapabilityError::Invalid(format!(
                "{field}.end: must be greater than start"
            )));
        }
        Ok(())
    }

    fn drawtext(&self) -> String {
        let (x, y) = match (self.x, self.y) {
            (Some(x), Some(y)) => (x.to_string(), y.to_string()),
            (Some(x), None) => (x.to_string(), anchor_y(&self.position, false)),
            (None, Some(y)) => (anchor_x(&self.position, false), y.to_string()),
            (None, None) => (
                anchor_x(&self.position, true),
                anchor_y(&self.position, true),
            ),
        };
        let enable = match (self.start, self.end) {
            (Some(start), Some(end)) => format!(":enable='between(t,{start},{end})'"),
            (Some(start), None) => format!(":enable='gte(t,{start})'"),
            (None, Some(end)) => format!(":enable='lte(t,{end})'"),
            (None, None) => String::new(),
        };
        format!(
            "drawtext=text='{text}':font={font}:fontsize={size}:fontcolor={colour}:\
             x={x}:y={y}:expansion=none:box=1:boxcolor=black@0.5:boxborderw=8{enable}",
            text = escape_drawtext(&self.text),
            font = "DejaVu Sans",
            size = self.font_size,
            colour = self.colour_arg(),
        )
    }

    fn colour_arg(&self) -> String {
        parse_hex_colour(&self.color)
            .map(|(r, g, b)| format!("0x{r:02X}{g:02X}{b:02X}"))
            .unwrap_or_else(|| {
                // The captured `color` is an ffmpeg fontcolor (a name or 0xRRGGBB); keep a safe
                // charset rather than interpolating arbitrary text into the graph.
                if self
                    .color
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '#' | 'x' | 'X'))
                {
                    self.color.clone()
                } else {
                    "white".to_string()
                }
            })
    }
}

impl Transition {
    fn validate(&self, index: usize) -> Result<(), CapabilityError> {
        if !matches!(
            self.kind.as_str(),
            "fade" | "dissolve" | "wipeleft" | "slideright"
        ) {
            return Err(CapabilityError::Invalid(format!(
                "shots.{index}.transition.type: {:?} is not one of fade, dissolve, wipeleft, \
                 slideright",
                self.kind
            )));
        }
        if !(self.duration.is_finite() && self.duration > 0.0 && self.duration <= 5.0) {
            return Err(CapabilityError::Invalid(format!(
                "shots.{index}.transition.duration: must be a number in (0, 5]"
            )));
        }
        Ok(())
    }

    fn xfade_name(&self) -> &'static str {
        match self.kind.as_str() {
            "wipeleft" => "wipeleft",
            "slideright" => "slideright",
            _ => "fade",
        }
    }
}

impl AccentCue {
    fn parse(
        shot_index: usize,
        cue_index: usize,
        raw: &Value,
        work_dir: &Path,
    ) -> Result<Self, CapabilityError> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Raw {
            url: String,
            at_seconds: f64,
            #[serde(default)]
            gain_db: f64,
        }
        let parsed: Raw = serde_json::from_value(raw.clone()).map_err(|error| {
            CapabilityError::Invalid(format!("shots.{shot_index}.sfx.{cue_index}: {error}"))
        })?;
        if !(parsed.at_seconds.is_finite() && parsed.at_seconds >= 0.0) {
            return Err(CapabilityError::Invalid(format!(
                "shots.{shot_index}.sfx.{cue_index}.at_seconds: must be a non-negative number"
            )));
        }
        if !parsed.gain_db.is_finite() {
            return Err(CapabilityError::Invalid(format!(
                "shots.{shot_index}.sfx.{cue_index}.gain_db: must be a finite number"
            )));
        }
        Ok(Self {
            path: process::resolve_input(work_dir, &parsed.url)?,
            at_seconds: parsed.at_seconds,
            gain_db: parsed.gain_db,
        })
    }
}

impl SoundCue {
    fn parse(shot_index: usize, raw: &Value, work_dir: &Path) -> Result<Self, CapabilityError> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Raw {
            url: String,
            #[serde(default)]
            gain_db: f64,
        }
        let parsed: Raw = serde_json::from_value(raw.clone()).map_err(|error| {
            CapabilityError::Invalid(format!("shots.{shot_index}.transition_sfx: {error}"))
        })?;
        if !parsed.gain_db.is_finite() {
            return Err(CapabilityError::Invalid(format!(
                "shots.{shot_index}.transition_sfx.gain_db: must be a finite number"
            )));
        }
        Ok(Self {
            path: process::resolve_input(work_dir, &parsed.url)?,
            gain_db: parsed.gain_db,
        })
    }
}

impl SplitSource {
    fn parse(shot_index: usize, raw: &Value, work_dir: &Path) -> Result<Self, CapabilityError> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Raw {
            layout: String,
            second_source_url: String,
        }
        let parsed: Raw = serde_json::from_value(raw.clone()).map_err(|error| {
            CapabilityError::Invalid(format!("shots.{shot_index}.split: {error}"))
        })?;
        let layout = match parsed.layout.as_str() {
            "h" => SplitLayout::Horizontal,
            "v" => SplitLayout::Vertical,
            other => {
                return Err(CapabilityError::Invalid(format!(
                    "shots.{shot_index}.split.layout: {other:?} is not one of h, v"
                )));
            }
        };
        Ok(Self {
            layout,
            path: process::resolve_input(work_dir, &parsed.second_source_url)?,
        })
    }
}

/// Parse a list-valued shot field; absent/null is an empty list.
fn parse_list<T: serde::de::DeserializeOwned>(
    map: &Map<String, Value>,
    key: &str,
    index: usize,
) -> Result<Vec<T>, CapabilityError> {
    match map.get(key).filter(|value| !value.is_null()) {
        None => Ok(Vec::new()),
        Some(value) => serde_json::from_value(value.clone())
            .map_err(|error| CapabilityError::Invalid(format!("shots.{index}.{key}: {error}"))),
    }
}

/// Encode one shot into an intermediate whose codec parameters are identical across shots.
async fn encode_shot(shot: &Shot, plan: &Plan, output: &Path) -> Result<(), CapabilityError> {
    let mut args = strings(&["-y", "-hide_banner", "-loglevel", "error"]);
    let mut filters: Vec<String> = Vec::new();
    let mut maps: Vec<String> = Vec::new();

    // ── inputs ──────────────────────────────────────────────────────────────────────────────
    match &shot.source {
        Source::Video(path) => {
            args.push("-ss".to_string());
            args.push(seconds_text(shot.lead));
            args.push("-t".to_string());
            args.push(seconds_text(shot.window));
            args.push("-i".to_string());
            args.push(path.display().to_string());
        }
        Source::Image(path) => {
            args.push("-loop".to_string());
            args.push("1".to_string());
            args.push("-i".to_string());
            args.push(path.display().to_string());
        }
        Source::Card => {
            args.push("-f".to_string());
            args.push("lavfi".to_string());
            args.push("-i".to_string());
            args.push(format!(
                "color=c={}:s={}x{}:r={}:d={}",
                plan.letterbox(),
                plan.width,
                plan.height,
                plan.cadence,
                seconds_text(shot.duration)
            ));
        }
    }
    let source_has_audio = match &shot.source {
        Source::Video(path) => has_audio(path).await?,
        _ => false,
    };

    let split_input = match &shot.split {
        Some(split) => {
            let index = next_index(&args);
            args.push("-i".to_string());
            args.push(split.path.display().to_string());
            Some(index)
        }
        None => None,
    };
    let narration_input = match &shot.narration {
        Some(path) => {
            let index = next_index(&args);
            args.push("-i".to_string());
            args.push(path.display().to_string());
            Some(index)
        }
        None => None,
    };
    let silence_input = if narration_input.is_none() && (split_input.is_some() || !source_has_audio)
    {
        let index = next_index(&args);
        args.extend(strings(&[
            "-f",
            "lavfi",
            "-t",
            &seconds_text(shot.duration),
            "-i",
            "anullsrc=r=48000:cl=stereo",
        ]));
        Some(index)
    } else {
        None
    };
    let mut sfx_inputs = Vec::with_capacity(shot.sfx.len());
    for cue in &shot.sfx {
        let index = next_index(&args);
        args.push("-t".to_string());
        args.push(seconds_text(shot.duration));
        args.push("-i".to_string());
        args.push(cue.path.display().to_string());
        sfx_inputs.push((index, cue));
    }
    let transition_sfx_input = match &shot.transition_sfx {
        Some(cue) => {
            let index = next_index(&args);
            args.push("-t".to_string());
            args.push(seconds_text(shot.duration));
            args.push("-i".to_string());
            args.push(cue.path.display().to_string());
            Some((index, cue))
        }
        None => None,
    };

    // ── picture ─────────────────────────────────────────────────────────────────────────────
    // The overlay graphic is one more input. A VP9 WebM carries its alpha as a side stream that
    // the native decoder drops (measured on ffmpeg 4.4: the transparent half composites opaque),
    // so the libvpx decoder is forced for it.
    let mut overlay_inputs = Vec::with_capacity(shot.overlay_clips.len());
    for clip in &shot.overlay_clips {
        if clip.opacity <= 0.0 {
            continue;
        }
        let path = clip.path.as_ref().ok_or_else(|| {
            CapabilityError::Failed(format!(
                "shot {:?}: the overlay clip was not resolved",
                shot.id
            ))
        })?;
        let index = next_index(&args);
        if clip.codec.as_deref() == Some("vp9") {
            args.push("-c:v".to_string());
            args.push("libvpx-vp9".to_string());
        }
        args.push("-i".to_string());
        args.push(path.display().to_string());
        overlay_inputs.push((index, clip));
    }

    // The picture is assembled as labelled stages: the retimed base, then the per-shot elements
    // in their captured order (callouts ride the pre-zoom canvas, the focus punch-in magnifies
    // them, then the look, cursor, titles, caption and finally the alpha overlays), then the pad.
    let mut stage = 0usize;
    if let Some(split_index) = split_input {
        let layout = shot.split.as_ref().map(|split| split.layout);
        let (left, right, stack) =
            split_half_filters(layout.unwrap_or(SplitLayout::Horizontal), plan);
        filters.push(format!(
            "[0:v]{left}[left];[{split_index}:v]{right}[right];[left][right]{stack},\
             setsar=1,fps={}[v0]",
            plan.cadence
        ));
    } else {
        let mut chain = String::new();
        match &shot.source {
            Source::Video(_) | Source::Image(_) => {
                chain.push_str(&fit_filter(shot.fit, plan, &plan.letterbox()));
                chain.push_str(",setsar=1");
            }
            Source::Card => {
                chain.push_str("setsar=1");
                if let Some(description) = &shot.description {
                    chain.push(',');
                    chain.push_str(&drawtext_centered(description, plan.height / 10));
                }
            }
        }
        // Every per-shot element is timed on the shot's delivered timeline, so the source is
        // retimed before anything is drawn on it.
        chain.push_str(&format!(",setpts=PTS/{}", number_text(shot.speed)));
        chain.push(',');
        chain.push_str(&resample_chain(shot, plan));
        filters.push(format!("[0:v]{chain}[v0]"));
    }
    let mut current = "[v0]".to_string();

    let callouts = callout_filters(shot, plan);
    if !callouts.is_empty() {
        let out = next_stage(&mut stage);
        filters.push(format!("{current}{}{out}", callouts.join(",")));
        current = out;
    }
    if let Some(focus) = focus_filter(shot, plan) {
        let out = next_stage(&mut stage);
        filters.push(format!("{current}{focus}{out}"));
        current = out;
    }
    let mut drawn: Vec<String> = Vec::new();
    if let Some(adjust) = &shot.adjust
        && let Some(eq) = adjust.filter()
    {
        drawn.push(eq);
    }
    drawn.extend(cursor_filters(shot, plan));
    for overlay in &shot.overlays {
        drawn.push(overlay.drawtext());
    }
    if let Some(caption) = &shot.caption {
        drawn.push(lower_third(caption, plan));
    }
    if !drawn.is_empty() {
        let out = next_stage(&mut stage);
        filters.push(format!("{current}{}{out}", drawn.join(",")));
        current = out;
    }
    for (index, clip) in &overlay_inputs {
        let out = next_stage(&mut stage);
        filters.push(overlay_stage(plan, shot, *index, clip, &current, &out));
        current = out;
    }

    // The encoder wants yuv420p; an alpha overlay's rgba output is flattened before the pad.
    let mut tail = String::new();
    if !overlay_inputs.is_empty() {
        tail.push_str("format=yuv420p,");
    }
    tail.push_str(&format!(
        "tpad=stop_mode=clone:stop_duration={}",
        seconds_text(shot.duration)
    ));
    filters.push(format!("{current}{tail}[v]"));
    maps.push("[v]".to_string());

    // ── sound ───────────────────────────────────────────────────────────────────────────────
    let mut audio = String::new();
    let base_label = if let Some(narration) = narration_input {
        let duration = seconds_text(shot.duration);
        audio.push_str(&format!(
            "[{narration}:a]atrim=duration={duration},asetpts=PTS-STARTPTS,\
             apad=whole_dur={duration},atrim=duration={duration}{}",
            audio_effects(shot, "[base0]"),
        ));
        "[base0]"
    } else if source_has_audio {
        let mut chain = audio_chain(shot.speed);
        if let Some(audio_settings) = &shot.audio
            && !audio_settings.is_identity()
            && let Some(effects) = audio_effect_chain(shot)
        {
            chain.push(',');
            chain.push_str(&effects);
        }
        audio.push_str(&format!("[0:a]{chain}[base0]"));
        "[base0]"
    } else {
        let silence = silence_input.ok_or_else(|| {
            CapabilityError::Failed(format!("shot {:?} has no audio bus", shot.id))
        })?;
        let duration = seconds_text(shot.duration);
        let effects = audio_effect_chain(shot).unwrap_or_default();
        let suffix = if effects.is_empty() {
            String::new()
        } else {
            format!(",{effects}")
        };
        audio.push_str(&format!(
            "[{silence}:a]atrim=duration={duration},asetpts=PTS-STARTPTS{suffix}[base0]"
        ));
        "[base0]"
    };

    let mut mix_labels = vec![base_label.to_string()];
    for (index, cue) in &sfx_inputs {
        let remaining = (shot.duration - cue.at_seconds).max(0.001);
        let delay = (cue.at_seconds * 1000.0).round() as u64;
        let label = format!("[sfx{index}]");
        audio.push_str(&format!(
            ";[{index}:a]atrim=duration={remaining:.3},asetpts=PTS-STARTPTS,\
             volume={}dB,adelay={delay}|{delay}{label}",
            cue.gain_db
        ));
        mix_labels.push(label);
    }
    if let Some((index, cue)) = &transition_sfx_input {
        let label = format!("[tsfx{index}]");
        audio.push_str(&format!(
            ";[{index}:a]atrim=duration={:.3},asetpts=PTS-STARTPTS,volume={}dB{label}",
            shot.duration, cue.gain_db
        ));
        mix_labels.push(label);
    }
    if mix_labels.len() > 1 {
        audio.push_str(&format!(
            ";{}amix=inputs={}:duration=first:dropout_transition=0:normalize=0,\
             atrim=duration={},aformat=sample_fmts=fltp:channel_layouts=stereo[a]",
            mix_labels.join(""),
            mix_labels.len(),
            seconds_text(shot.duration),
        ));
    } else {
        audio.push_str(&format!(
            ";{base_label}aformat=sample_fmts=fltp:channel_layouts=stereo[a]"
        ));
    }
    filters.push(audio);
    maps.push("[a]".to_string());

    args.push("-filter_complex".to_string());
    args.push(filters.join(";"));
    for map in &maps {
        args.push("-map".to_string());
        args.push(map.clone());
    }
    args.push("-t".to_string());
    args.push(seconds_text(shot.duration));
    args.push("-r".to_string());
    args.push(plan.cadence.to_string());
    args.extend(strings(&["-c:v", "libx264", "-preset", "veryfast"]));
    args.extend(plan.rate_control_options());
    args.extend(strings(&[
        "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "128k", "-ar", "48000", "-ac", "2",
    ]));
    args.push(output.display().to_string());

    let finished = process::run("ffmpeg", &args).await?;
    if !finished.ok() {
        return Err(CapabilityError::Failed(format!(
            "ffmpeg failed on shot {:?}: {}",
            shot.id,
            finished.tail()
        )));
    }
    Ok(())
}

/// The next input index in an argument list: one per `-i`.
fn next_index(args: &[String]) -> usize {
    args.iter().filter(|arg| arg.as_str() == "-i").count()
}

/// The next labelled stage in a shot's picture graph.
fn next_stage(stage: &mut usize) -> String {
    *stage += 1;
    format!("[v{stage}]")
}

/// A filter-expression number: three decimals, which the expression parser accepts everywhere.
fn coord(value: f64) -> String {
    format!("{value:.3}")
}

/// A smoothstep-eased value path over `(time, value)` points, as a filter expression over
/// `variable` (`t` in drawtext, `in_time` in zoompan).
///
/// Before the first keyframe the first value is held; between keys the value follows
/// `u*u*(3-2*u)` (the captured smoothstep); after the last keyframe the last value is held.
fn smoothstep_path(points: &[(f64, f64)], variable: &str) -> String {
    let Some(&(first_t, first_value)) = points.first() else {
        return "0".to_string();
    };
    let last_value = points.last().map(|point| point.1).unwrap_or(first_value);
    let mut expression = coord(last_value);
    for pair in points.windows(2).rev() {
        let (from_t, from_value) = pair[0];
        let (to_t, to_value) = pair[1];
        let span = to_t - from_t;
        if span <= 1e-9 {
            expression = coord(to_value);
            continue;
        }
        let u = format!("(({variable}-{})/{})", coord(from_t), coord(span));
        let eased = format!("({u}*{u}*(3-2*{u}))");
        expression = format!(
            "if(lt({variable},{}),{}+({}-{})*{}, {})",
            coord(to_t),
            coord(from_value),
            coord(to_value),
            coord(from_value),
            eased,
            expression
        );
    }
    format!(
        "if(lt({variable},{}),{}, {})",
        coord(first_t),
        coord(first_value),
        expression
    )
}

/// The focus punch-in's zoom expression over `in_time`: ease in from the first keyframe, hold
/// until the hold point, ease back out, and settle at 1.
fn focus_zoom_expr(first: f64, hold_end: f64) -> String {
    let ease = FOCUS_EASE;
    let ease_in_end = first + ease;
    let ease_out_end = hold_end + ease;
    let ramp = |start: f64, from: f64, to: f64| {
        let u = format!("((in_time-{})/{})", coord(start), coord(ease));
        format!(
            "{}+({}-{})*({u}*{u}*(3-2*{u}))",
            coord(from),
            coord(to),
            coord(from)
        )
    };
    let zoom_in = ramp(first, 1.0, FOCUS_ZOOM);
    let zoom_out = ramp(hold_end, FOCUS_ZOOM, 1.0);
    format!(
        "if(lt(in_time,{}),1, if(lt(in_time,{}), {zoom_in}, \
         if(lt(in_time,{}), {}, if(lt(in_time,{}), {zoom_out}, 1))))",
        coord(first),
        coord(ease_in_end),
        coord(hold_end),
        number_text(FOCUS_ZOOM),
        coord(ease_out_end)
    )
}

/// The callout compositor: badge/label/spotlight/arrow drawn at the mapped bbox from their onset.
fn callout_filters(shot: &Shot, plan: &Plan) -> Vec<String> {
    let badge = (plan.height / 18).clamp(14, 60);
    let mut filters = Vec::new();
    for (index, callout) in shot.callouts.iter().enumerate() {
        let Some(&[x, y, width, height]) = shot.callout_boxes.get(index) else {
            continue;
        };
        let at = coord(callout.at);
        let enable = format!("enable='gte(t,{at})'");
        match callout.kind.as_str() {
            "badge" => {
                filters.push(format!(
                    "drawbox=x={}:y={}:w={badge}:h={badge}:color={CALLOUT_TINT}:t=fill:{enable}",
                    coord(x),
                    coord(y)
                ));
                if !callout.label.is_empty() {
                    let size = (badge * 3 / 5).max(8);
                    filters.push(format!(
                        "drawtext=text='{}':font=DejaVu Sans:fontsize={size}:fontcolor=white:\
                         x={}+({badge}-text_w)/2:y={}+({badge}-text_h)/2:expansion=none:{enable}",
                        escape_drawtext(&callout.label),
                        coord(x),
                        coord(y)
                    ));
                }
            }
            "label" => {
                if !callout.label.is_empty() {
                    let size = (plan.height / 48).max(10);
                    filters.push(format!(
                        "drawtext=text='{}':font=DejaVu Sans:fontsize={size}:fontcolor=white:\
                         x={}:y={}+{}+8:expansion=none:box=1:boxcolor={CALLOUT_TINT}@0.85:\
                         boxborderw=6:{enable}",
                        escape_drawtext(&callout.label),
                        coord(x),
                        coord(y),
                        coord(height)
                    ));
                }
            }
            "spotlight" => {
                // Four boxes dim the bbox's complement, leaving the element itself lit.
                let x0 = x.clamp(0.0, f64::from(plan.width));
                let y0 = y.clamp(0.0, f64::from(plan.height));
                let x1 = (x + width).clamp(x0, f64::from(plan.width));
                let y1 = (y + height).clamp(y0, f64::from(plan.height));
                for (bx, by, bw, bh) in [
                    (0.0, 0.0, f64::from(plan.width), y0),
                    (0.0, y1, f64::from(plan.width), f64::from(plan.height) - y1),
                    (0.0, y0, x0, y1 - y0),
                    (x1, y0, f64::from(plan.width) - x1, y1 - y0),
                ] {
                    if bw <= 0.0 || bh <= 0.0 {
                        continue;
                    }
                    filters.push(format!(
                        "drawbox=x={}:y={}:w={}:h={}:color=black@0.55:t=fill:{enable}",
                        coord(bx),
                        coord(by),
                        coord(bw),
                        coord(bh)
                    ));
                }
            }
            "arrow" => {
                let size = (plan.height / 20).clamp(16, 96);
                filters.push(format!(
                    "drawtext=text='▼':font=DejaVu Sans:fontsize={size}:\
                     fontcolor={CALLOUT_TINT}:x={}+({}-text_w)/2:y={}-{size}:{enable}",
                    coord(x),
                    coord(width),
                    coord(y)
                ));
            }
            _ => {}
        }
    }
    filters
}

/// The synthetic cursor compositor: a tinted disc eased between the keyframes, with an expanding
/// click-pulse ring at each click key.
fn cursor_filters(shot: &Shot, plan: &Plan) -> Vec<String> {
    let Some(first) = shot.cursor_track.first() else {
        return Vec::new();
    };
    let size = (plan.height / 12).clamp(16, 96);
    let xs: Vec<(f64, f64)> = shot.cursor_track.iter().map(|key| (key.t, key.x)).collect();
    let ys: Vec<(f64, f64)> = shot.cursor_track.iter().map(|key| (key.t, key.y)).collect();
    let mut filters = vec![format!(
        "drawtext=text='●':font=DejaVu Sans:fontsize={size}:fontcolor={CALLOUT_TINT}:\
         x='({})-text_w/2':y='({})-text_h/2':enable='gte(t,{})'",
        smoothstep_path(&xs, "t"),
        smoothstep_path(&ys, "t"),
        coord(first.t)
    )];
    for key in shot.cursor_track.iter().filter(|key| key.click) {
        // Three short-lived rings at increasing size: the pulse expands and fades by cut-out.
        for (step, (offset, length)) in [(0.0_f64, 0.14_f64), (0.10, 0.14), (0.20, 0.16)]
            .iter()
            .enumerate()
        {
            let ring = size * (2 + step as u32);
            let start = key.t + offset;
            let end = start + length;
            filters.push(format!(
                "drawtext=text='○':font=DejaVu Sans:fontsize={ring}:fontcolor={CALLOUT_TINT}:\
                 x='{}-text_w/2':y='{}-text_h/2':enable='between(t,{}, {})'",
                coord(key.x),
                coord(key.y),
                coord(start),
                coord(end)
            ));
        }
    }
    filters
}

/// The focus compositor: an eased `zoompan` punch-in centred on the track's bbox keys.
///
/// The picture has already been retimed and resampled onto the master cadence, so `in_time` is
/// the shot's delivered timeline and the `fps` output rate matches the input: one frame in, one
/// frame out, duration preserved.
fn focus_filter(shot: &Shot, plan: &Plan) -> Option<String> {
    let first = shot.focus_track.first()?;
    let last = shot.focus_track.last()?;
    let hold_end = last.t.max(first.t + FOCUS_EASE);
    let centres_x: Vec<(f64, f64)> = shot
        .focus_track
        .iter()
        .map(|key| (key.t, key.bbox[0] + key.bbox[2] / 2.0))
        .collect();
    let centres_y: Vec<(f64, f64)> = shot
        .focus_track
        .iter()
        .map(|key| (key.t, key.bbox[1] + key.bbox[3] / 2.0))
        .collect();
    Some(format!(
        "zoompan=z='{}':x='max(0,min({}-(iw/zoom/2),iw-iw/zoom))':\
         y='max(0,min({}-(ih/zoom/2),ih-ih/zoom))':d=1:s={}x{}:fps={}",
        focus_zoom_expr(first.t, hold_end),
        smoothstep_path(&centres_x, "in_time"),
        smoothstep_path(&centres_y, "in_time"),
        plan.width,
        plan.height,
        plan.cadence
    ))
}

/// One alpha-video overlay stage: the graphic's own alpha (scaled by `opacity`), scaled into the
/// canvas when `scale=fit`, composited at the declared expression position for its window.
fn overlay_stage(
    plan: &Plan,
    shot: &Shot,
    input: usize,
    clip: &OverlayClip,
    base: &str,
    out: &str,
) -> String {
    let mut chain = String::new();
    if clip.scale == "fit" {
        chain.push_str(&format!(
            "scale={}:{}:force_original_aspect_ratio=decrease,",
            plan.width, plan.height
        ));
    }
    chain.push_str(&format!(
        "format=rgba,colorchannelmixer=aa={}",
        number_text(clip.opacity.clamp(0.0, 1.0))
    ));
    let (start, duration) = clip.delivered_window(shot);
    let end = start + duration;
    format!(
        "[{input}:v]{chain}[ov{input}];{base}[ov{input}]overlay=x='{}':y='{}':\
         enable='between(t,{}, {})':eof_action=repeat{out}",
        clip.x,
        clip.y,
        coord(start),
        coord(end)
    )
}

/// Map a recorded-source `(x, y, w, h)` through the shot's fit transform into canvas pixels.
///
/// `contain` letterboxes, `cover` crops the overhang, and `scroll` fits the canvas width from the
/// source's top — the same transforms [`fit_filter`] hands ffmpeg.
fn map_bbox(bbox: [f64; 4], source: (u32, u32), fit: Fit, width: u32, height: u32) -> [f64; 4] {
    let source_width = f64::from(source.0).max(1.0);
    let source_height = f64::from(source.1).max(1.0);
    let canvas_width = f64::from(width);
    let canvas_height = f64::from(height);
    let (scale, offset_x, offset_y) = match fit {
        Fit::Contain => {
            let scale = (canvas_width / source_width).min(canvas_height / source_height);
            (
                scale,
                (canvas_width - source_width * scale) / 2.0,
                (canvas_height - source_height * scale) / 2.0,
            )
        }
        Fit::Cover => {
            let scale = (canvas_width / source_width).max(canvas_height / source_height);
            (
                scale,
                (canvas_width - source_width * scale) / 2.0,
                (canvas_height - source_height * scale) / 2.0,
            )
        }
        Fit::Scroll => (canvas_width / source_width, 0.0, 0.0),
    };
    let x = (bbox[0] * scale + offset_x).clamp(0.0, canvas_width);
    let y = (bbox[1] * scale + offset_y).clamp(0.0, canvas_height);
    let w = (bbox[2] * scale).clamp(0.0, canvas_width - x);
    let h = (bbox[3] * scale).clamp(0.0, canvas_height - y);
    [x, y, w, h]
}

/// The retime's frame resample: the declared `target_fps` picks a motion interpolator, otherwise
/// the clean drop/dup `fps` filter lands the frames on the master cadence.
///
/// The `setpts` half is applied separately by [`encode_shot`] so the per-shot compositors
/// (callouts, focus, cursor) are timed on the shot's delivered timeline: the picture is retimed,
/// then drawn on, then padded.
fn resample_chain(shot: &Shot, plan: &Plan) -> String {
    if let Some(fps) = shot.target_fps
        && !integer_ratio(fps, plan.cadence)
    {
        match shot.retime {
            Retime::Motion => {
                return format!(
                    "minterpolate=fps={}:mi_mode=mci:mc_mode=aobmc:me_mode=bidir:vsbmc=1",
                    plan.cadence
                );
            }
            Retime::Budget => {
                return format!(
                    "framerate=fps={}:interp_start=0:interp_end=255:scene=100",
                    plan.cadence
                );
            }
            Retime::Clean => {}
        }
    }
    format!("fps={}", plan.cadence)
}

/// Whether `fps` divides the master cadence (or the cadence divides it): an exact ratio is always
/// the clean drop/dup path.
fn integer_ratio(fps: f64, cadence: u32) -> bool {
    let ratio = f64::from(cadence) / fps;
    let inverse = fps / f64::from(cadence);
    (ratio - ratio.round()).abs() < 1e-9 || (inverse - inverse.round()).abs() < 1e-9
}

fn fit_filter(fit: Fit, plan: &Plan, letterbox: &str) -> String {
    let width = plan.width;
    let height = plan.height;
    match fit {
        Fit::Contain => format!(
            "scale={width}:{height}:force_original_aspect_ratio=decrease,\
             pad={width}:{height}:(ow-iw)/2:(oh-ih)/2:color={letterbox}"
        ),
        Fit::Cover => format!(
            "scale={width}:{height}:force_original_aspect_ratio=increase,crop={width}:{height}"
        ),
        // A tall full-page capture: fit the frame width and pan top→bottom over the shot.
        Fit::Scroll => format!(
            "scale={width}:-2,crop='{width}':'min(ih,{height})':0:\
             'min(max(0,ih-{height}),(ih-{height})*t/{duration})',\
             pad={width}:{height}:0:0:color={letterbox}",
            duration = seconds_text(plan.shots_duration_hint())
        ),
    }
}

impl Plan {
    /// A duration hint for the scroll pan: the plan's timeline length. The shot's own duration is
    /// not in scope in [`fit_filter`], and a whole-plan pan keeps one filter expression per shot.
    fn shots_duration_hint(&self) -> f64 {
        self.duration().max(0.001)
    }
}

/// The two half-canvas fits and the stack for a split-screen shot.
fn split_half_filters(layout: SplitLayout, plan: &Plan) -> (String, String, &'static str) {
    let letterbox = plan.letterbox();
    match layout {
        SplitLayout::Horizontal => {
            let half = (plan.width / 2) & !1;
            let filter = format!(
                "scale={half}:{}:force_original_aspect_ratio=decrease,\
                 pad={half}:{}:(ow-iw)/2:(oh-ih)/2:color={letterbox}",
                plan.height, plan.height
            );
            (filter.clone(), filter, "hstack")
        }
        SplitLayout::Vertical => {
            let half = (plan.height / 2) & !1;
            let filter = format!(
                "scale={}:{half}:force_original_aspect_ratio=decrease,\
                 pad={}:{half}:(ow-iw)/2:(oh-ih)/2:color={letterbox}",
                plan.width, plan.width
            );
            (filter.clone(), filter, "vstack")
        }
    }
}

/// Keep a footage clip's own audio, retimed with it. `atempo` is chained so the whole declared
/// `speed` range (0.25–4.0) stays inside the filter's 0.5–2.0 per-instance range.
fn audio_chain(speed: f64) -> String {
    let mut chain = String::new();
    if let Some(tempo) = atempo(speed) {
        chain.push_str(&tempo);
        chain.push(',');
    }
    chain.push_str("aformat=sample_fmts=fltp:channel_layouts=stereo");
    chain
}

/// The captured `ShotAudio` effects, applied to the shot's primary audio.
fn audio_effect_chain(shot: &Shot) -> Option<String> {
    let settings = shot.audio.as_ref()?;
    if settings.is_identity() {
        return None;
    }
    let mut parts = Vec::new();
    if settings.mute {
        parts.push("volume=0".to_string());
    } else if settings.gain_db != 0.0 {
        parts.push(format!("volume={}dB", settings.gain_db));
    }
    if settings.fade_in_s > 0.0 {
        parts.push(format!("afade=t=in:st=0:d={}", settings.fade_in_s));
    }
    if settings.fade_out_s > 0.0 {
        let start = (shot.duration - settings.fade_out_s).max(0.0);
        parts.push(format!("afade=t=out:st={start}:d={}", settings.fade_out_s));
    }
    Some(parts.join(","))
}

/// The narration branch's effects and its output label.
fn audio_effects(shot: &Shot, label: &str) -> String {
    match audio_effect_chain(shot) {
        Some(effects) => format!(",{effects}{label}"),
        None => label.to_string(),
    }
}

fn atempo(speed: f64) -> Option<String> {
    if (speed - 1.0).abs() < f64::EPSILON {
        return None;
    }
    let mut parts = Vec::new();
    let mut rest = speed;
    while rest > 2.0 {
        parts.push("atempo=2.0".to_string());
        rest /= 2.0;
    }
    while rest < 0.5 {
        parts.push("atempo=0.5".to_string());
        rest *= 2.0;
    }
    parts.push(format!("atempo={rest}"));
    Some(parts.join(","))
}

/// Whether a file carries an audio stream. An absent audio track is silence in the reference's
/// behaviour, so the caller substitutes one rather than dropping the stream.
async fn has_audio(path: &Path) -> Result<bool, CapabilityError> {
    let args = strings(&[
        "-v",
        "error",
        "-select_streams",
        "a",
        "-show_entries",
        "stream=index",
        "-of",
        "csv=p=0",
        &path.display().to_string(),
    ]);
    let finished = process::run("ffprobe", &args).await?;
    if !finished.ok() {
        return Err(CapabilityError::Failed(format!(
            "ffprobe failed on {:?}: {}",
            path,
            finished.tail()
        )));
    }
    Ok(!finished
        .stdout
        .iter()
        .all(|byte| byte.is_ascii_whitespace()))
}

/// The captured `duration` of a media file, read back with ffprobe.
async fn probe_duration(path: &Path) -> Result<f64, CapabilityError> {
    let args = strings(&[
        "-v",
        "error",
        "-show_entries",
        "format=duration",
        "-of",
        "default=noprint_wrappers=1:nokey=1",
        &path.display().to_string(),
    ]);
    let finished = process::run("ffprobe", &args).await?;
    if !finished.ok() {
        return Err(CapabilityError::Failed(format!(
            "ffprobe could not read the duration of {path:?}: {}",
            finished.tail()
        )));
    }
    String::from_utf8_lossy(&finished.stdout)
        .trim()
        .parse::<f64>()
        .map_err(|error| {
            CapabilityError::Failed(format!(
                "ffprobe reported no duration for {path:?}: {error}"
            ))
        })
}

/// The first video stream's dimensions, for the callouts' source-to-canvas remap.
async fn probe_dimensions(path: &Path) -> Result<(u32, u32), CapabilityError> {
    let args = strings(&[
        "-v",
        "error",
        "-select_streams",
        "v:0",
        "-show_entries",
        "stream=width,height",
        "-of",
        "csv=p=0:s=x",
        &path.display().to_string(),
    ]);
    let finished = process::run("ffprobe", &args).await?;
    if !finished.ok() {
        return Err(CapabilityError::Failed(format!(
            "ffprobe could not read the dimensions of {path:?}: {}",
            finished.tail()
        )));
    }
    let raw = String::from_utf8_lossy(&finished.stdout);
    let (width, height) = raw
        .trim()
        .split_once('x')
        .and_then(|(width, height)| Some((width.parse::<u32>().ok()?, height.parse::<u32>().ok()?)))
        .ok_or_else(|| {
            CapabilityError::Failed(format!(
                "ffprobe reported no dimensions for {path:?}: {raw:?}"
            ))
        })?;
    Ok((width, height))
}

/// The overlay asset's codec and natural length.
struct MediaInfo {
    codec: String,
    /// Absent for a still image, which has no timeline of its own.
    duration: Option<f64>,
}

/// Read an overlay asset's codec and duration in one ffprobe call.
async fn probe_media_info(path: &Path) -> Result<MediaInfo, CapabilityError> {
    let args = strings(&[
        "-v",
        "error",
        "-select_streams",
        "v:0",
        "-show_entries",
        "stream=codec_name:format=duration",
        "-of",
        "json",
        &path.display().to_string(),
    ]);
    let finished = process::run("ffprobe", &args).await?;
    if !finished.ok() {
        return Err(CapabilityError::Failed(format!(
            "ffprobe could not read {path:?}: {}",
            finished.tail()
        )));
    }
    let report: Value = serde_json::from_slice(&finished.stdout).map_err(|error| {
        CapabilityError::Failed(format!(
            "ffprobe's report for {path:?} is not JSON: {error}"
        ))
    })?;
    let codec = report["streams"]
        .as_array()
        .and_then(|streams| streams.first())
        .and_then(|stream| stream["codec_name"].as_str())
        .ok_or_else(|| {
            CapabilityError::Failed(format!("ffprobe found no video stream in {path:?}"))
        })?
        .to_string();
    let duration = report["format"]["duration"]
        .as_str()
        .and_then(|raw| raw.parse::<f64>().ok())
        .filter(|seconds| seconds.is_finite() && *seconds > 0.0);
    Ok(MediaInfo { codec, duration })
}

/// The concat join. `output` is the requested file when no post-join feature runs, or the
/// intermediate film the features read.
fn concat_args(list: &Path, output: &Path) -> Vec<String> {
    strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "concat",
        "-safe",
        "0",
        "-i",
        &list.display().to_string(),
        "-c",
        "copy",
        "-movflags",
        "+faststart",
        "-f",
        "mp4",
        &output.display().to_string(),
    ])
}

/// The video half of the xfade join: one re-encoding pass over the parts, joined by xfade at
/// each declared transition and by a hard `concat` cut where a shot declares none. The audio is
/// added by [`transition_audio_args`]; the two passes exist because ffmpeg 4.4's `acrossfade`
/// corrupts an `xfade` in the same filtergraph.
fn transition_video_args(plan: &Plan, parts: &[PathBuf], output: &Path) -> Vec<String> {
    let mut args = strings(&["-y", "-hide_banner", "-loglevel", "error"]);
    for part in parts {
        args.push("-i".to_string());
        args.push(part.display().to_string());
    }
    let mut graph: Vec<String> = Vec::new();
    let mut video = "[0:v]".to_string();
    let mut length = plan.shots[0].duration;
    for index in 1..parts.len() {
        let overlap = plan.overlaps[index];
        // Both `xfade` and `concat` require matching link timebases. A film that mixes a cut join
        // with a transition otherwise fails on a microsecond-vs-stream timebase mismatch
        // (measured on ffmpeg 4.4: a cut join before a transition). Normalize both operands.
        graph.push(format!("[{index}:v]settb=AVTB[p{index}]"));
        graph.push(format!("{video}settb=AVTB[l{index}]"));
        if overlap > 0.0 {
            let kind = plan.shots[index]
                .transition
                .as_ref()
                .map(Transition::xfade_name)
                .unwrap_or("fade");
            let offset = (length - overlap).max(0.0);
            graph.push(format!(
                "[l{index}][p{index}]xfade=transition={kind}:duration={overlap}:\
                 offset={offset}[v{index}]"
            ));
        } else {
            graph.push(format!("[l{index}][p{index}]concat=n=2:v=1:a=0[v{index}]"));
        }
        video = format!("[v{index}]");
        length += plan.shots[index].duration - overlap;
    }
    args.push("-filter_complex".to_string());
    // A trailing `;` makes ffmpeg 4.4 parse an empty filter ("No such filter: ''"), so the
    // chains are joined, never appended with a trailing separator.
    args.push(graph.join(";"));
    args.push("-map".to_string());
    args.push(video);
    args.push("-an".to_string());
    args.extend(strings(&["-c:v", "libx264", "-preset", "veryfast"]));
    args.extend(plan.rate_control_options());
    args.extend(strings(&[
        "-pix_fmt",
        "yuv420p",
        "-r",
        &plan.cadence.to_string(),
        "-movflags",
        "+faststart",
        "-f",
        "mp4",
    ]));
    args.push(output.display().to_string());
    args
}

/// The audio half of the transition join: the same parts' audio, crossfaded by `acrossfade` at
/// each declared transition and hard-joined by `concat` elsewhere, muxed onto the video-joined
/// film with the picture stream copied.
fn transition_audio_args(
    plan: &Plan,
    parts: &[PathBuf],
    video: &Path,
    output: &Path,
) -> Vec<String> {
    let mut args = strings(&["-y", "-hide_banner", "-loglevel", "error", "-i"]);
    args.push(video.display().to_string());
    for part in parts {
        args.push("-i".to_string());
        args.push(part.display().to_string());
    }
    let mut graph: Vec<String> = Vec::new();
    let mut audio = "[1:a]".to_string();
    for (index, overlap) in plan.overlaps.iter().copied().enumerate().skip(1) {
        let next = format!("[a{index}]");
        if overlap > 0.0 {
            graph.push(format!(
                "{audio}[{}:a]acrossfade=d={overlap}:c1=tri:c2=tri{next}",
                index + 1
            ));
        } else {
            graph.push(format!("{audio}[{}:a]concat=n=2:v=0:a=1{next}", index + 1));
        }
        audio = next;
    }
    args.push("-filter_complex".to_string());
    args.push(graph.join(";"));
    args.push("-map".to_string());
    args.push("0:v".to_string());
    args.push("-map".to_string());
    args.push(audio);
    args.extend(strings(&[
        "-c:v",
        "copy",
        "-c:a",
        "aac",
        "-b:a",
        "192k",
        "-ar",
        "48000",
        "-ac",
        "2",
        "-movflags",
        "+faststart",
        "-f",
        "mp4",
    ]));
    args.push(output.display().to_string());
    args
}

/// The whole-film finish re-encode (grade and/or deband): picture re-encoded, audio copied.
fn finish_args(plan: &Plan, input: &Path, output: &Path, chain: &str) -> Vec<String> {
    let mut args = strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-i",
        &input.display().to_string(),
        "-vf",
        chain,
        "-c:v",
        "libx264",
        "-preset",
        "veryfast",
    ]);
    args.extend(plan.rate_control_options());
    args.extend(strings(&[
        "-pix_fmt",
        "yuv420p",
        "-c:a",
        "copy",
        "-movflags",
        "+faststart",
        "-f",
        "mp4",
        &output.display().to_string(),
    ]));
    args
}

/// The two-pass loudness master: the second pass applies the first pass's measurements with a
/// linear gain so the delivered integrated loudness lands on the target.
fn master_args(
    input: &Path,
    output: &Path,
    target: f64,
    true_peak: f64,
    measured: &Loudness,
) -> Vec<String> {
    let filter = master_filter(target, true_peak, measured);
    strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-i",
        &input.display().to_string(),
        "-map",
        "0:v",
        "-map",
        "0:a",
        "-c:v",
        "copy",
        "-af",
        &filter,
        "-c:a",
        "aac",
        "-b:a",
        "192k",
        "-ar",
        "48000",
        "-ac",
        "2",
        "-movflags",
        "+faststart",
        "-f",
        "mp4",
        &output.display().to_string(),
    ])
}

/// The second-pass `loudnorm` filter for a measured input, shared by the compile master and the
/// narration mux leg.
pub(crate) fn master_filter(target: f64, true_peak: f64, measured: &Loudness) -> String {
    if measured.is_silent() {
        // A silent input has no measurable level to target: loudnorm would receive measured_I=-inf
        // and offset=inf. Keep the silence at unity gain instead of applying an infinite gain.
        return "volume=0dB".to_string();
    }
    format!(
        "loudnorm=I={target}:TP={true_peak}:LRA={lra}:measured_I={input_i}:\
         measured_TP={input_tp}:measured_LRA={input_lra}:measured_thresh={input_thresh}:\
         offset={offset}:linear=true:print_format=summary",
        lra = DEFAULT_LRA,
        input_i = measured.input_i,
        input_tp = measured.input_tp,
        input_lra = measured.input_lra,
        input_thresh = measured.input_thresh,
        offset = measured.target_offset,
    )
}

/// One measured loudness report (`loudnorm`'s JSON), keeping the values as the textual numbers
/// ffmpeg accepts back in the second pass.
pub(crate) struct Loudness {
    pub(crate) input_i: String,
    pub(crate) input_tp: String,
    pub(crate) input_lra: String,
    pub(crate) input_thresh: String,
    pub(crate) target_offset: String,
}

impl Loudness {
    /// Whether loudnorm measured no finite signal (digital silence or no usable audio).
    pub(crate) fn is_silent(&self) -> bool {
        let missing = |text: &str| {
            text.trim()
                .parse::<f64>()
                .map(|value| !value.is_finite())
                .unwrap_or(true)
        };
        missing(&self.input_i) || missing(&self.input_tp)
    }
}

/// Measure a file's integrated loudness with the same `loudnorm` filter the master applies.
pub(crate) async fn measure_loudness(path: &Path) -> Result<Option<Loudness>, CapabilityError> {
    let args = strings(&[
        "-hide_banner",
        "-nostats",
        "-loglevel",
        "info",
        "-i",
        &path.display().to_string(),
        "-af",
        "loudnorm=print_format=json",
        "-f",
        "null",
        "-",
    ]);
    let finished = process::run("ffmpeg", &args).await?;
    if !finished.ok() {
        return Err(CapabilityError::Failed(format!(
            "ffmpeg could not measure {path:?}: {}",
            finished.tail()
        )));
    }
    Ok(parse_loudnorm_json(&finished.stderr))
}

/// The measured integrated loudness, `None` when the file has no usable audio.
async fn measure_lufs(path: &Path) -> Result<Option<f64>, CapabilityError> {
    Ok(measure_loudness(path).await?.and_then(|measured| {
        measured
            .input_i
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
    }))
}

/// Extract the `loudnorm` JSON object from ffmpeg's stderr (it is the last `{...}` block).
fn parse_loudnorm_json(stderr: &str) -> Option<Loudness> {
    let start = stderr.rfind('{')?;
    let end = stderr[start..].find('}')? + start;
    let value: Value = serde_json::from_str(&stderr[start..=end]).ok()?;
    let field = |key: &str| value.get(key).and_then(Value::as_str).map(str::to_string);
    Some(Loudness {
        input_i: field("input_i")?,
        input_tp: field("input_tp")?,
        input_lra: field("input_lra")?,
        input_thresh: field("input_thresh")?,
        target_offset: field("target_offset")?,
    })
}

/// The captured `overlay` render: mux the SRT as a selectable `mov_text` track. The film's
/// streams stay a stream copy; only the subtitle stream is encoded, and the picture is untouched.
fn caption_mux_args(film: &Path, subtitles: &Path, output: &Path) -> Vec<String> {
    strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-i",
        &film.display().to_string(),
        "-i",
        &subtitles.display().to_string(),
        "-map",
        "0",
        "-map",
        "1",
        "-c",
        "copy",
        "-c:s",
        "mov_text",
        "-movflags",
        "+faststart",
        "-f",
        "mp4",
        &output.display().to_string(),
    ])
}

/// The captured `burned_in` render: draw the caption ASS track into the picture. The video is
/// re-encoded once; the audio is untouched. The track is written to the work dir by
/// [`write_caption_tracks`] before the stages run.
fn caption_burn_args(plan: &Plan, film: &Path, captions: &Path, output: &Path) -> Vec<String> {
    let filter = format!("ass=filename={}", escape_filter_path(captions));
    let mut args = strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-i",
        &film.display().to_string(),
        "-vf",
        &filter,
        "-c:v",
        "libx264",
        "-preset",
        "veryfast",
    ]);
    args.extend(plan.rate_control_options());
    args.extend(strings(&[
        "-pix_fmt",
        "yuv420p",
        "-c:a",
        "copy",
        "-movflags",
        "+faststart",
        "-f",
        "mp4",
        &output.display().to_string(),
    ]));
    args
}

/// Write both caption tracks the render may need (ASS for burn-in, SRT for the overlay mux).
fn write_caption_tracks(plan: &Plan, work_dir: &Path) -> Result<(), CapabilityError> {
    if !plan.has_cues() {
        return Ok(());
    }
    let srt = config_srt(plan);
    let srt_path = work_dir.join("compile-captions.srt");
    std::fs::write(&srt_path, &srt).map_err(|error| {
        CapabilityError::Failed(format!(
            "cannot write the caption track {srt_path:?}: {error}"
        ))
    })?;
    if plan.burns_captions() {
        let ass = caption_ass(plan);
        let ass_path = work_dir.join("compile-captions.ass");
        std::fs::write(&ass_path, &ass).map_err(|error| {
            CapabilityError::Failed(format!(
                "cannot write the caption track {ass_path:?}: {error}"
            ))
        })?;
    }
    Ok(())
}

/// One cue's ASS event text: the plain phrase, or — when the compile sets `captions_karaoke` for
/// a burned-in render — each word wrapped in a `{\k<centiseconds>}` highlight tag, its span mapped
/// through the same ÷`speed` rule as the cue. A cue with no words stays one phrase.
fn caption_event_text(plan: &Plan, shot: &Shot, cue: &CaptionCue) -> String {
    if !plan.karaoke {
        return ass_text(&cue.text);
    }
    let Some(words) = cue.words.as_deref().filter(|words| !words.is_empty()) else {
        return ass_text(&cue.text);
    };
    let centis = |seconds: f64| (seconds.max(0.0) * 100.0).round() as u64;
    let mut text = String::new();
    let mut at = cue.start;
    for word in words {
        // A gap before the word renders as a highlight run with no text of its own, so the
        // visible word still begins exactly at its cue timing.
        let gap = (word.start - at).max(0.0) / shot.speed;
        if gap > 0.0 {
            text.push_str(&format!("{{\\k{}}}", centis(gap)));
        }
        let span = (word.end - word.start).max(0.0) / shot.speed;
        text.push_str(&format!("{{\\k{}}}{}", centis(span), ass_text(&word.text)));
        text.push(' ');
        at = word.end;
    }
    text.trim_end().to_string()
}

/// The SRT track (the overlay mux): each cue as one phrase on the film timeline.
fn config_srt(plan: &Plan) -> String {
    let mut srt = String::new();
    let mut number = 0;
    let starts = plan.film_starts();
    for (index, shot) in plan.shots.iter().enumerate() {
        for entry in plan
            .captions
            .iter()
            .filter(|entry| entry.shot_index == index)
        {
            for cue in &entry.cues {
                number += 1;
                let (start, end) = cue_film_window(starts[index], shot, cue);
                srt.push_str(&format!(
                    "{number}\n{} --> {}\n{}\n\n",
                    srt_time(start),
                    srt_time(end),
                    cue.text
                ));
            }
        }
    }
    srt
}

/// Map a shot-local cue window onto the film: the cue's source-timeline seconds divided by the
/// shot's `speed` and clamped to the shot's on-screen window.
fn cue_film_window(film_start: f64, shot: &Shot, cue: &CaptionCue) -> (f64, f64) {
    let shot_end = film_start + shot.duration;
    let start = (film_start + cue.start / shot.speed).clamp(film_start, shot_end);
    let end = (film_start + cue.end / shot.speed).clamp(start, shot_end);
    (start, end)
}

/// The burned-in caption track as one ASS script: the captured style keys become style fields,
/// each cue lands on the film timeline, and a karaoke compile turns each cue's words into
/// `{\k}` highlight runs.
fn caption_ass(plan: &Plan) -> String {
    use std::fmt::Write;

    let style = &plan.caption_style;
    let font = style.font_family.as_deref().unwrap_or("DejaVu Sans");
    let (bold, scale) = match style.mood.as_deref() {
        Some("energetic") => (true, 1.08),
        Some("confident") => (true, 1.02),
        _ => (false, 1.0),
    };
    let font_size = ((f64::from(plan.height) / 20.0) * scale).round() as u32;
    let text = style
        .text_colour
        .as_deref()
        .and_then(parse_hex_colour)
        .map(|(r, g, b)| format!("&H00{b:02X}{g:02X}{r:02X}"))
        .unwrap_or_else(|| match style.mood.as_deref() {
            Some("energetic") => "&H0066D1FF".to_string(),
            Some("calm") => "&H00F0E8E2".to_string(),
            _ => "&H00FFFFFF".to_string(),
        });
    let (boxed, back) = match (&style.box_colour, style.box_opacity) {
        (Some(colour), opacity) => {
            let (r, g, b) = parse_hex_colour(colour).unwrap_or((0, 0, 0));
            let alpha = (255.0 * (1.0 - opacity.unwrap_or(0.5))).round() as u8;
            (true, format!("&H{alpha:02X}{b:02X}{g:02X}{r:02X}"))
        }
        (None, None) => (false, "&H80000000".to_string()),
        (None, Some(opacity)) => {
            let alpha = (255.0 * (1.0 - opacity)).round() as u8;
            (true, format!("&H{alpha:02X}000000"))
        }
    };
    let border_style = if boxed { 4 } else { 1 };
    let bold_flag = if bold { -1 } else { 0 };
    let margin_v = plan.height / 12;

    let mut ass = String::new();
    let _ = writeln!(ass, "[Script Info]\nScriptType: v4.00+\nWrapStyle: 0");
    let _ = writeln!(ass, "PlayResX: {}\nPlayResY: {}\n", plan.width, plan.height);
    let _ = writeln!(ass, "[V4+ Styles]");
    let _ = writeln!(
        ass,
        "Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, \
         BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, \
         BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding"
    );
    let _ = writeln!(
        ass,
        "Style: Cap,{font},{font_size},{text},&H000000FF,&H00000000,{back},{bold_flag},0,0,0,\
         100,100,0,0,{border_style},3,0,2,80,80,{margin_v},1"
    );
    let _ = writeln!(ass, "\n[Events]");
    let _ = writeln!(
        ass,
        "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text"
    );
    let starts = plan.film_starts();
    for (index, shot) in plan.shots.iter().enumerate() {
        for entry in plan
            .captions
            .iter()
            .filter(|entry| entry.shot_index == index)
        {
            for cue in &entry.cues {
                let (start, end) = cue_film_window(starts[index], shot, cue);
                let _ = writeln!(
                    ass,
                    "Dialogue: 0,{},{},Cap,,0,0,0,,{}",
                    ass_time(start),
                    ass_time(end),
                    caption_event_text(plan, shot, cue)
                );
            }
        }
    }
    ass
}

/// An SRT timestamp: `HH:MM:SS,mmm`, rounded to the nearest millisecond.
fn srt_time(seconds: f64) -> String {
    let millis = (seconds.max(0.0) * 1000.0).round() as u64;
    format!(
        "{:02}:{:02}:{:02},{:03}",
        millis / 3_600_000,
        (millis / 60_000) % 60,
        (millis / 1_000) % 60,
        millis % 1_000
    )
}

/// An ASS timestamp: `H:MM:SS.cc`, hundredths rounded.
fn ass_time(seconds: f64) -> String {
    let centis = (seconds.max(0.0) * 100.0).round() as u64;
    format!(
        "{}:{:02}:{:02}.{:02}",
        centis / 360_000,
        (centis / 6_000) % 60,
        (centis / 100) % 60,
        centis % 100
    )
}

/// ASS text: braces start override blocks, so they are escaped; newlines become `\N`.
fn ass_text(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('{', "\\{")
        .replace('}', "\\}")
        .replace('\n', "\\N")
}

/// A drawtext value: single-quoted, so only `\` and `'` need escaping for the filter parser.
fn escape_drawtext(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\n', " ")
}

/// A filter-graph path argument: `\`, `:`, `'` and `,` are special inside a filtergraph.
fn escape_filter_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "\\\\")
        .replace(':', "\\:")
        .replace('\'', "\\'")
        .replace(',', "\\,")
}

/// A centred drawn text (the solid card's description).
fn drawtext_centered(text: &str, font_size: u32) -> String {
    format!(
        "drawtext=text='{}':font=DejaVu Sans:fontsize={font_size}:fontcolor=white:\
         x=(w-text_w)/2:y=(h-text_h)/2:expansion=none:box=1:boxcolor=black@0.5:boxborderw=12",
        escape_drawtext(text)
    )
}

/// A burned-in lower-third caption (the captured per-shot `caption`).
fn lower_third(text: &str, plan: &Plan) -> String {
    let font_size = plan.height / 24;
    format!(
        "drawtext=text='{}':font=DejaVu Sans:fontsize={font_size}:fontcolor=white:\
         x=(w-text_w)/2:y=h-text_h-{}:expansion=none:box=1:boxcolor=black@0.6:boxborderw=10",
        escape_drawtext(text),
        plan.height / 12,
    )
}

/// The captured nine-grid anchors, as drawtext expressions.
fn anchor_x(position: &str, _safe: bool) -> String {
    if position.ends_with("left") {
        "64".to_string()
    } else if position.ends_with("right") {
        "w-text_w-64".to_string()
    } else {
        "(w-text_w)/2".to_string()
    }
}

fn anchor_y(position: &str, _safe: bool) -> String {
    if position.starts_with("top") {
        "64".to_string()
    } else if position.starts_with("middle") {
        "(h-text_h)/2".to_string()
    } else {
        "h-text_h-80".to_string()
    }
}

/// Parse an `#RRGGBB` colour into its channels.
fn parse_hex_colour(value: &str) -> Option<(u8, u8, u8)> {
    let hex = value.strip_prefix('#').unwrap_or(value);
    let expanded = match hex.len() {
        3 => hex.chars().flat_map(|c| [c, c]).collect::<String>(),
        6 => hex.to_string(),
        _ => return None,
    };
    let parse = |slice: &str| u8::from_str_radix(slice, 16).ok();
    Some((
        parse(&expanded[0..2])?,
        parse(&expanded[2..4])?,
        parse(&expanded[4..6])?,
    ))
}

/// A caption style colour is `#RRGGBB` (the captured pattern).
fn optional_colour(value: &Value, field: &str) -> Result<Option<String>, CapabilityError> {
    match value {
        Value::Null => Ok(None),
        Value::String(colour)
            if colour.len() == 7
                && colour.starts_with('#')
                && colour[1..].chars().all(|c| c.is_ascii_hexdigit()) =>
        {
            Ok(Some(colour.clone()))
        }
        _ => Err(CapabilityError::Invalid(format!(
            "{field}: must be a '#RRGGBB' string"
        ))),
    }
}

impl GradeSpec {
    /// The whole-film chain, or `None` when the grade changes nothing.
    fn filter(&self) -> Result<Option<String>, CapabilityError> {
        if !self.enabled {
            return Ok(None);
        }
        let intensity = self.grade_intensity.clamp(0.0, 1.0);
        let mut contrast = 1.0 + (self.contrast - 1.0) * intensity;
        let gamma = 1.0 + (self.gamma - 1.0) * intensity;
        let mut saturation = 1.0 + (self.saturation - 1.0) * intensity;
        match self.look.as_str() {
            "warm" | "vivid" => saturation *= 1.05,
            "cool" | "cinematic" => saturation *= 0.97,
            "bw" => saturation *= 0.0,
            _ => {}
        }
        let temperature = self.temperature * intensity;
        if temperature != 0.0 {
            contrast *= 1.0 + temperature * 0.02;
        }
        let mut parts = Vec::new();
        if (contrast - 1.0).abs() > 1e-9
            || (gamma - 1.0).abs() > 1e-9
            || (saturation - 1.0).abs() > 1e-9
            || temperature != 0.0
        {
            let mut eq = format!("eq=contrast={contrast}:gamma={gamma}:saturation={saturation}");
            if temperature != 0.0 {
                let red = 1.0 + temperature * 0.15;
                let blue = 1.0 - temperature * 0.15;
                eq.push_str(&format!(":gamma_r={red}:gamma_b={blue}"));
            }
            parts.push(eq);
        }
        if self.sharpen > 0.0 {
            parts.push(format!(
                "unsharp=5:5:{}:5:5:0",
                (self.sharpen * 1.5 * intensity).max(0.01)
            ));
        }
        if self.vignette > 0.0 {
            parts.push("vignette=angle=PI/5".to_string());
        }
        if self.grain > 0.0 {
            let strength = (self.grain * 20.0 * intensity).round() as u32;
            if strength > 0 {
                parts.push(format!("noise=alls={strength}:allf=t+u"));
            }
        }
        let mut balance = String::new();
        if let Some((r, g, b)) = parse_hex_colour(&self.shadow_tint)
            && (r, g, b) != (0, 0, 0)
        {
            balance.push_str(&format!(
                ":rs={}:gs={}:bs={}",
                tint_weight(r),
                tint_weight(g),
                tint_weight(b)
            ));
        }
        if let Some((r, g, b)) = parse_hex_colour(&self.highlight_tint)
            && (r, g, b) != (255, 255, 255)
        {
            balance.push_str(&format!(
                ":rh={}:gh={}:bh={}",
                tint_weight(r),
                tint_weight(g),
                tint_weight(b)
            ));
        }
        if !balance.is_empty() {
            parts.push(format!("colorbalance{balance}"));
        }
        if self.broadcast_safe {
            parts.push("lutyuv=y='clip(val,16,235)'".to_string());
        }
        Ok(if parts.is_empty() {
            None
        } else {
            Some(parts.join(","))
        })
    }
}

fn tint_weight(channel: u8) -> f64 {
    (f64::from(channel) / 255.0 - 0.5) * 0.4
}

/// The result document: the terminal state of the captured job, with the deterministic fields the
/// tests pin. Volatile fields are listed in the module comment and are never invented here.
fn result_document(
    plan: &Plan,
    bytes: u64,
    sha256: &str,
    mastered_lufs: Option<f64>,
    master_silent: bool,
) -> Value {
    let starts = plan.film_starts();
    let mut timeline = Vec::with_capacity(plan.shots.len());
    for (index, shot) in plan.shots.iter().enumerate() {
        timeline.push(json!({
            "line_id": shot.line_id,
            "start": round(starts[index]),
            "end": round(starts[index] + shot.duration),
        }));
    }
    let mut result = json!({
        "status": "completed",
        "output": plan.name,
        "content_type": "video/mp4",
        "bytes": bytes,
        "sha256": sha256,
        "width": plan.width,
        "height": plan.height,
        "fps": plan.cadence,
        "duration_seconds": round(plan.duration()),
        "bitrate_mode": plan.rate_control_mode(),
        "shot_timeline": if plan.emit_shot_timeline { Value::Array(timeline) } else { Value::Null },
    });
    if let Some(measured) = mastered_lufs {
        result["mastered_lufs"] = json!(round(measured));
    }
    if master_silent {
        result["master_silent"] = json!(true);
    }
    result
}

fn round(value: f64) -> f64 {
    (value * 1_000_000.0).round() / 1_000_000.0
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

/// Tags and the delivery colourspace are written by the stage that writes the requested file.
///
/// The mp4 muxer drops non-standard metadata keys unless `use_metadata_tags` is on (measured on
/// ffmpeg 4.4: `-metadata look=warm` writes no tag without it), so the final pass's `-movflags`
/// value is upgraded when the request carries tags or a platform.
fn decorate_output(mut args: Vec<String>, plan: &Plan) -> Vec<String> {
    let Some(output) = args.pop() else {
        return args;
    };
    for (key, value) in &plan.tags {
        args.push("-metadata".to_string());
        args.push(format!("{key}={value}"));
    }
    if let Some(platform) = plan.mastering.platform_tag() {
        args.push("-metadata".to_string());
        args.push(format!("platform={platform}"));
    }
    let carries_metadata = !plan.tags.is_empty() || plan.mastering.platform_tag().is_some();
    if carries_metadata
        && let Some(position) = args.iter().position(|arg| arg == "-movflags")
        && let Some(value) = args.get_mut(position + 1)
    {
        *value = "+faststart+use_metadata_tags".to_string();
    }
    for (option, value) in plan.mastering.color_options() {
        args.push(option.to_string());
        args.push(value.to_string());
    }
    args.push(output);
    args
}

fn is_empty_object(value: &Value) -> bool {
    value.as_object().is_some_and(|map| map.is_empty())
}

fn optional_file<'a>(
    map: &'a Map<String, Value>,
    key: &str,
    index: usize,
) -> Result<Option<&'a str>, CapabilityError> {
    match map.get(key).filter(|value| !value.is_null()) {
        None => Ok(None),
        Some(value) => value.as_str().map(Some).ok_or_else(|| {
            CapabilityError::Invalid(format!("shots.{index}.{key}: must be a string"))
        }),
    }
}

fn output_name(map: &Map<String, Value>) -> Result<String, CapabilityError> {
    let name = match map.get("name").filter(|value| !value.is_null()) {
        None => DEFAULT_NAME,
        Some(value) => value
            .as_str()
            .ok_or_else(|| CapabilityError::Invalid("name must be a string".to_string()))?,
    };
    if name.is_empty() || Path::new(name).file_name().and_then(|part| part.to_str()) != Some(name) {
        return Err(CapabilityError::Invalid(
            "name must be a bare file name, not a path".to_string(),
        ));
    }
    Ok(name.to_string())
}

fn dimension(map: &Map<String, Value>, key: &str, default: u32) -> Result<u32, CapabilityError> {
    let value = match map.get(key).filter(|value| !value.is_null()) {
        None => default,
        Some(value) => {
            let raw = value
                .as_u64()
                .ok_or_else(|| CapabilityError::Invalid(format!("{key} must be an integer")))?;
            u32::try_from(raw)
                .map_err(|_| CapabilityError::Invalid(format!("{key} is out of range")))?
        }
    };
    if value == 0 || value % 2 != 0 {
        return Err(CapabilityError::Invalid(format!(
            "{key} must be a positive even integer"
        )));
    }
    Ok(value)
}

/// Snap a declared frame rate onto the legal cadence set. A tie resolves to the lower cadence, so
/// the selector is deterministic.
fn snap_cadence(fps: f64) -> u32 {
    LEGAL_CADENCES
        .iter()
        .copied()
        .min_by(|left, right| {
            let left_gap = (fps - f64::from(*left)).abs();
            let right_gap = (fps - f64::from(*right)).abs();
            left_gap
                .partial_cmp(&right_gap)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(left.cmp(right))
        })
        .unwrap_or(DEFAULT_CADENCE)
}

fn seconds_text(seconds: f64) -> String {
    format!("{seconds:.3}")
}

fn number_text(value: f64) -> String {
    let rendered = format!("{value}");
    if rendered.contains('.') {
        rendered
    } else {
        format!("{value}.0")
    }
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    /// The captured happy-path body: `202 JobAccepted`, whose only deterministic field is the
    /// submit-time `status`. `job_id` and `poll_url` are the README's declared volatile fields.
    const GOLDEN_ACCEPTED: &str =
        include_str!("../../contract/video_compiler_service/golden/compile_submit.body");
    /// The captured 422 body: its message is the one this port repeats for a missing `shots`.
    const GOLDEN_VALIDATION: &str =
        include_str!("../../contract/video_compiler_service/golden/compile_submit_validation.body");

    /// A fresh work/out pair under the system temp directory, unique to one test invocation.
    fn scratch(tag: &str) -> Config {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default();
        let base = std::env::temp_dir().join(format!(
            "conveyor-media-compile-{tag}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(base.join("work")).expect("create the work directory");
        std::fs::create_dir_all(base.join("out")).expect("create the out directory");
        Config {
            service: "conveyor-media-test".to_string(),
            work_dir: base.join("work"),
            out_dir: base.join("out"),
        }
    }

    /// A one-second 320x180 colour clip, the fixture the real compile test feeds two shots.
    async fn colour_clip(directory: &Path, name: &str, colour: &str) {
        let source = format!("color=c={colour}:s=320x180:d=1:r=30");
        let output = directory.join(name);
        let args = strings(&[
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            &source,
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            &output.display().to_string(),
        ]);
        let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
        assert!(finished.ok(), "generating {name}: {}", finished.tail());
    }

    /// A one-second 320x180 colour clip that also carries a tone, so the audio path is real.
    async fn clip_with_audio(directory: &Path, name: &str) {
        let output = directory.join(name);
        let args = strings(&[
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=c=green:s=320x180:d=1:r=30",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=1",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-shortest",
            &output.display().to_string(),
        ]);
        let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
        assert!(finished.ok(), "generating {name}: {}", finished.tail());
    }

    /// The encoded file's real duration, read back with ffprobe.
    async fn measured_duration(path: &Path) -> f64 {
        let args = strings(&[
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            &path.display().to_string(),
        ]);
        let finished = process::run("ffprobe", &args).await.expect("ffprobe runs");
        assert!(finished.ok(), "probing {path:?}: {}", finished.tail());
        String::from_utf8_lossy(&finished.stdout)
            .trim()
            .parse()
            .expect("ffprobe reports a duration")
    }

    #[test]
    fn the_result_document_keeps_the_captured_compile_shape() {
        let golden: Value = serde_json::from_str(GOLDEN_ACCEPTED).expect("the capture is JSON");
        assert_eq!(
            golden["status"],
            json!("processing"),
            "the capture pins the submit-time state"
        );
        assert!(golden.get("job_id").is_some());
        assert!(golden.get("poll_url").is_some());

        let config = scratch("shape");
        let params = json!({
            "name": "film.mp4",
            "emit_shot_timeline": true,
            "shots": [{"id": "s1", "seconds": 1.5, "line_id": "line-1"}]
        });
        let plan = Plan::parse(&params, &config.work_dir).expect("the plan parses");
        let result = result_document(&plan, 4321, "abc", None, false);

        // Same field, at the terminal state the captured `JobStatus` enum names.
        assert_eq!(result["status"], json!("completed"));
        assert_eq!(result["output"], json!("film.mp4"));
        assert_eq!(result["content_type"], json!("video/mp4"));
        assert_eq!(result["bytes"], json!(4321));
        assert_eq!(result["sha256"], json!("abc"));
        assert_eq!(result["width"], json!(1920));
        assert_eq!(result["height"], json!(1080));
        assert_eq!(result["fps"], json!(30));
        assert_eq!(result["duration_seconds"], json!(1.5));
        assert_eq!(result["shot_timeline"][0]["line_id"], json!("line-1"));
        assert_eq!(result["shot_timeline"][0]["start"], json!(0.0));
        assert_eq!(result["shot_timeline"][0]["end"], json!(1.5));
        assert!(
            result.get("mastered_lufs").is_none(),
            "an unmastered film must not invent a loudness"
        );
        for tolerated in ["job_id", "poll_url", "request_id", "timestamp"] {
            assert!(
                result.get(tolerated).is_none(),
                "{tolerated} is volatile and must never be invented by the executor"
            );
        }

        // A mastered film records the measured integrated loudness.
        let mastered = result_document(&plan, 4321, "abc", Some(-14.02), false);
        assert_eq!(mastered["mastered_lufs"], json!(-14.02));
        let silent = result_document(&plan, 4321, "abc", None, true);
        assert_eq!(silent["master_silent"], json!(true));
        assert!(silent.get("mastered_lufs").is_none());
    }

    #[test]
    fn a_silent_measurement_never_uses_an_infinite_loudnorm_gain() {
        let silent = Loudness {
            input_i: "-inf".to_string(),
            input_tp: "-inf".to_string(),
            input_lra: "0.00".to_string(),
            input_thresh: "-70.00".to_string(),
            target_offset: "inf".to_string(),
        };
        assert!(silent.is_silent());
        assert_eq!(master_filter(-14.0, -1.0, &silent), "volume=0dB");
        let audible = Loudness {
            input_i: "-21.75".to_string(),
            input_tp: "-4.50".to_string(),
            input_lra: "5.00".to_string(),
            input_thresh: "-31.75".to_string(),
            target_offset: "0.10".to_string(),
        };
        assert!(!audible.is_silent());
        assert!(master_filter(-14.0, -1.0, &audible).starts_with("loudnorm=I=-14"));
    }

    #[tokio::test]
    async fn a_request_without_shots_carries_the_captured_validation_message() {
        let golden: Value = serde_json::from_str(GOLDEN_VALIDATION).expect("the capture is JSON");
        let captured = golden["error"]["message"]
            .as_str()
            .expect("the captured envelope carries a message");
        assert_eq!(captured, "shots: Field required");

        let error = compile(&json!({}), &scratch("validation"))
            .await
            .expect_err("shots is required");
        assert!(error.to_string().contains(captured), "{error}");
    }

    #[tokio::test]
    async fn two_shots_compile_into_one_encoded_video() {
        if !(process::available("ffmpeg") && process::available("ffprobe")) {
            eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
            return;
        }
        let config = scratch("two-shots");
        colour_clip(&config.work_dir, "red.mp4", "red").await;
        colour_clip(&config.work_dir, "blue.mp4", "blue").await;

        let params = json!({
            "name": "film.mp4",
            "shots": [
                {"id": "s1", "seconds": 1.0, "video_url": "red.mp4"},
                {
                    "id": "s2",
                    "seconds": 1.0,
                    "video_url": "blue.mp4",
                    "clip_lead_seconds": 0.25,
                    "clip_out_seconds": 1.0
                }
            ]
        });
        let result = compile(&params, &config)
            .await
            .expect("the two shots compile");

        let output = config.out_dir.join("film.mp4");
        assert!(output.is_file(), "the encoded file lands in out_dir");
        assert_eq!(result["status"], json!("completed"));
        assert_eq!(result["output"], json!("film.mp4"));
        assert_eq!(result["duration_seconds"], json!(1.75));
        assert!(result["bytes"].as_u64().expect("bytes is a number") > 0);

        // Shot 1 contributes 1.0s; shot 2 reads [0.25, 1.0) of its source = 0.75s.
        let measured = measured_duration(&output).await;
        assert!(
            (measured - 1.75).abs() < 0.35,
            "the mux is {measured}s, expected ~1.75s"
        );
    }

    #[tokio::test]
    async fn a_footage_clip_keeps_its_audio_and_retimes_it() {
        if !(process::available("ffmpeg") && process::available("ffprobe")) {
            eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
            return;
        }
        let config = scratch("footage-audio");
        clip_with_audio(&config.work_dir, "talk.mp4").await;
        let params = json!({
            "name": "talk-out.mp4",
            "shots": [{"id": "s1", "seconds": 0.5, "speed": 2.0, "video_url": "talk.mp4"}]
        });
        let result = compile(&params, &config).await.expect("the clip compiles");
        assert_eq!(result["duration_seconds"], json!(0.5));

        let output = config.out_dir.join("talk-out.mp4");
        let measured = measured_duration(&output).await;
        assert!(
            (measured - 0.5).abs() < 0.15,
            "the retimed mux is {measured}s, expected ~0.5s"
        );
        let args = strings(&[
            "-v",
            "error",
            "-select_streams",
            "a",
            "-show_entries",
            "stream=codec_name",
            "-of",
            "csv=p=0",
            &output.display().to_string(),
        ]);
        let probe = process::run("ffprobe", &args).await.expect("ffprobe runs");
        assert!(probe.ok(), "{}", probe.tail());
        assert!(
            !probe.stdout.iter().all(|byte| byte.is_ascii_whitespace()),
            "the footage clip's own audio must survive the compile"
        );
    }

    #[tokio::test]
    async fn a_speed_retime_shortens_a_silent_segment() {
        if !(process::available("ffmpeg") && process::available("ffprobe")) {
            eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
            return;
        }
        let config = scratch("speed");
        colour_clip(&config.work_dir, "slow.mp4", "green").await;
        let params = json!({
            "name": "fast.mp4",
            "shots": [{"id": "s1", "seconds": 0.5, "speed": 2.0, "video_url": "slow.mp4"}]
        });
        let result = compile(&params, &config).await.expect("the clip compiles");
        assert_eq!(result["duration_seconds"], json!(0.5));
        let measured = measured_duration(&config.out_dir.join("fast.mp4")).await;
        assert!(
            (measured - 0.5).abs() < 0.15,
            "the retimed mux is {measured}s, expected ~0.5s"
        );
    }

    #[tokio::test]
    async fn the_captured_submit_request_compiles_without_optional_fields() {
        if !process::available("ffmpeg") {
            eprintln!("ffmpeg not installed; skipping the end-to-end case");
            return;
        }
        // Exactly the captured request's shots, plus only the executor's own output name.
        let config = scratch("golden-request");
        let params = json!({
            "name": "golden.mp4",
            "shots": [{"id": "s1", "seconds": 1}, {"id": "s2", "seconds": 1}]
        });
        let result = compile(&params, &config)
            .await
            .expect("the captured request compiles");

        assert!(config.out_dir.join("golden.mp4").is_file());
        assert_eq!(result["duration_seconds"], json!(2.0));
        assert_eq!(result["shot_timeline"], Value::Null);
    }

    // @verify=MC.P2.3
    #[test]
    fn grading_is_rendered() {
        let config = scratch("grading");
        let params = json!({
            "shots": [{
                "id": "s1",
                "seconds": 1.0,
                "adjust": {"contrast": 1.2, "preset": "cool"}
            }],
            "finish": {"grade": {"enabled": true, "saturation": 1.1, "look": "warm"}},
            "mastering": {"deband": "auto", "loudness_target": -14.0, "crf": 20},
            "master_lufs": -16.0
        });
        let plan = Plan::parse(&params, &config.work_dir).expect("the grading request parses");
        assert!(
            plan.shots[0].adjust.is_some(),
            "the per-shot adjust is parsed, not refused"
        );
        assert!(
            plan.finish_chain
                .as_deref()
                .is_some_and(|chain| chain.contains("eq=")),
            "the whole-film grade is reduced to a filter chain: {:?}",
            plan.finish_chain
        );
        assert!(
            plan.finish_chain
                .as_deref()
                .is_some_and(|chain| chain.contains("deband")),
            "the deband policy joins the finish chain: {:?}",
            plan.finish_chain
        );
        // The explicit `master_lufs` wins over `mastering.loudness_target`.
        assert_eq!(plan.master_target(), Some(-16.0));
        assert_eq!(plan.crf(), 20);

        // The default rate control is unchanged: a plain CRF pair, recorded as `auto`.
        let auto = Plan::parse(
            &json!({
                "shots": [{"id": "s1", "seconds": 1.0}],
                "mastering": {"bitrate_mode": "auto"}
            }),
            &config.work_dir,
        )
        .expect("auto parses");
        assert_eq!(auto.rate_control_mode(), "auto");
        assert_eq!(
            auto.rate_control_options(),
            vec!["-crf".to_string(), auto.crf().to_string()]
        );

        // `cbr` holds a constant rate: min = max = the captured peak, with the HRD filler on.
        let cbr = Plan::parse(
            &json!({
                "shots": [{"id": "s1", "seconds": 1.0}],
                "mastering": {"bitrate_mode": "cbr", "maxrate": "5M"}
            }),
            &config.work_dir,
        )
        .expect("cbr parses");
        assert_eq!(cbr.rate_control_mode(), "cbr");
        let options = cbr.rate_control_options();
        assert!(
            options
                .windows(2)
                .any(|pair| pair[0] == "-b:v" && pair[1] == "5000000"),
            "{options:?}"
        );
        assert!(
            options
                .windows(2)
                .any(|pair| pair[0] == "-minrate" && pair[1] == "5000000"),
            "{options:?}"
        );
        assert!(
            options
                .windows(2)
                .any(|pair| pair[0] == "-maxrate" && pair[1] == "5000000"),
            "{options:?}"
        );
        assert!(
            options.iter().any(|arg| arg == "nal-hrd=cbr"),
            "{options:?}"
        );

        // A VBV mode with no usable peak degrades to auto rather than failing the job.
        let degraded = Plan::parse(
            &json!({
                "shots": [{"id": "s1", "seconds": 1.0}],
                "mastering": {"bitrate_mode": "vbv"}
            }),
            &config.work_dir,
        )
        .expect("a mode without maxrate degrades");
        assert_eq!(degraded.rate_control_mode(), "auto");
    }

    #[test]
    fn a_retimed_captioned_shot_keeps_its_cues_on_the_encoded_window() {
        let config = scratch("captions-retimed");
        std::fs::write(config.work_dir.join("red.mp4"), b"").expect("a placeholder input");
        let params = json!({
            "shots": [
                {"id": "s1", "seconds": 1.0, "video_url": "red.mp4",
                 "clip_lead_seconds": 0.25, "clip_out_seconds": 1.0},
                {"id": "s2", "seconds": 1.0, "video_url": "red.mp4"}
            ],
            "captions": [
                {"shot_index": 1, "cues": [{"start": 0.2, "end": 0.8, "text": "one"}]}
            ]
        });
        let plan = Plan::parse(&params, &config.work_dir).expect("the captioned plan parses");
        let srt = config_srt(&plan);
        assert!(
            srt.contains("00:00:00,950 --> 00:00:01,550"),
            "the cue starts at shot 1's encoded film start (0.75s) plus its local onset: {srt}"
        );
    }

    // @verify=MC.P1.1
    #[tokio::test]
    async fn karaoke_keeps_its_named_refusal_and_the_compositors_parse() {
        let config = scratch("compositors");
        std::fs::write(config.work_dir.join("badge.webm"), b"placeholder")
            .expect("a placeholder overlay");

        let mut plan = Plan::parse(
            &json!({
                "shots": [{
                    "id": "s1",
                    "seconds": 1.0,
                    "callouts": [
                        {"at": 0.2, "type": "badge", "bbox": [10, 10, 40, 20], "label": "1"},
                        {"at": 0.4, "type": "spotlight", "bbox": [10, 10, 40, 20]}
                    ],
                    "cursor_track": [
                        {"t": 0.8, "x": 160, "y": 90},
                        {"t": 0.0, "x": 20, "y": 20, "click": true}
                    ],
                    "focus_track": [{"t": 0.1, "bbox": [0, 0, 160, 180]}],
                    "overlay_clips": [{"url": "badge.webm", "opacity": 0.5}]
                }]
            }),
            &config.work_dir,
        )
        .expect("the compositor request parses");
        // The parse is pure; the async `prepare` maps the bboxes through the fit transform. The
        // unit case is a solid card, whose recorded frame is the canvas.
        let boxes: Vec<[f64; 4]> = plan.shots[0]
            .callouts
            .iter()
            .map(|callout| map_bbox(callout.bbox, (320, 180), plan.shots[0].fit, 320, 180))
            .collect();
        plan.shots[0].callout_boxes = boxes;
        let shot = &plan.shots[0];
        assert_eq!(shot.callouts.len(), 2, "the callouts are parsed");
        assert_eq!(
            shot.cursor_track.first().map(|key| key.t),
            Some(0.0),
            "the cursor path is sorted into time order"
        );
        assert_eq!(shot.focus_track.len(), 1, "the focus track is parsed");
        assert_eq!(shot.overlay_clips.len(), 1, "the overlay clip is resolved");

        // Callout bboxes are recorded-source pixels; the identity fit keeps them, and a contain
        // fit into a wider canvas pillar-boxes them.
        assert_eq!(
            map_bbox([16.0, 9.0, 32.0, 18.0], (320, 180), Fit::Contain, 320, 180),
            [16.0, 9.0, 32.0, 18.0]
        );
        assert_eq!(
            map_bbox([0.0, 0.0, 320.0, 180.0], (320, 240), Fit::Contain, 320, 180),
            [40.0, 0.0, 240.0, 135.0],
            "a 4:3 source is pillarboxed by 40px and scaled to 0.75"
        );

        // The filter builders emit the declared positions and styles.
        let callouts = callout_filters(shot, &plan);
        assert!(
            callouts
                .iter()
                .any(|filter| filter.contains("drawbox") && filter.contains("gte(t,0.200)")),
            "the badge is a tinted box from its onset: {callouts:?}"
        );
        assert!(
            callouts
                .iter()
                .filter(|filter| filter.contains("black@0.55"))
                .count()
                == 4,
            "the spotlight dims the bbox complement with four boxes: {callouts:?}"
        );
        let cursor = cursor_filters(shot, &plan);
        assert!(
            cursor[0].contains("●"),
            "the cursor disc is drawn: {:?}",
            cursor[0]
        );
        assert_eq!(
            cursor.len(),
            4,
            "one disc plus three expanding click-pulse rings: {cursor:?}"
        );
        let focus = focus_filter(shot, &plan).expect("the focus compositor");
        assert!(
            focus.starts_with("zoompan=") && focus.contains("in_time"),
            "the punch-in is a zoompan on the delivered timeline: {focus}"
        );

        // Karaoke renders each word's highlight instead of refusing: the ASS track carries one
        // `{\k}` run per word, timed through the cue's mapping onto the film.
        let karaoke = json!({
            "shots": [{"id": "s1", "seconds": 2.0}],
            "captions": [{
                "shot_index": 0,
                "cues": [{
                    "start": 0.0,
                    "end": 1.0,
                    "text": "hello brave world",
                    "words": [
                        {"text": "hello", "start": 0.0, "end": 0.4},
                        {"text": "brave", "start": 0.4, "end": 0.7},
                        {"text": "world", "start": 0.7, "end": 1.0}
                    ]
                }]
            }],
            "captions_karaoke": true,
            "captions_render": "burned_in"
        });
        let karaoke = Plan::parse(&karaoke, &config.work_dir).expect("the karaoke request parses");
        assert!(karaoke.karaoke, "the karaoke flag is honoured, not refused");
        let ass = caption_ass(&karaoke);
        assert!(ass.contains("{\\k40}hello"), "{ass}");
        assert!(ass.contains("{\\k30}brave"), "{ass}");
        assert!(ass.contains("{\\k30}world"), "{ass}");

        // Without the flag the same cue renders as one plain phrase.
        let plain = Plan::parse(
            &json!({
                "shots": [{"id": "s1", "seconds": 2.0}],
                "captions": [{
                    "shot_index": 0,
                    "cues": [{"start": 0.0, "end": 1.0, "text": "hello brave world"}]
                }],
                "captions_render": "burned_in"
            }),
            &config.work_dir,
        )
        .expect("the plain request parses");
        let plain_ass = caption_ass(&plain);
        assert!(plain_ass.contains("hello brave world"), "{plain_ass}");
        assert!(!plain_ass.contains("{\\k"), "{plain_ass}");
    }

    #[test]
    fn a_captionless_request_runs_the_single_concat_pass() {
        let config = scratch("captionless");
        let plan = Plan::parse(
            &json!({"shots": [{"id": "s1", "seconds": 1.0}]}),
            &config.work_dir,
        )
        .expect("a captionless plan parses");
        assert!(plan.captions.is_empty());
        assert!(config_srt(&plan).is_empty());
        let (_, stages) = plan_stages(&json!({"shots": [{"id": "s1", "seconds": 1.0}]}), &config)
            .expect("the stage fingerprint parses");
        assert_eq!(stages, vec!["join"]);
        assert_eq!(
            concat_args(Path::new("list.txt"), Path::new("film.mp4")),
            strings(&[
                "-y",
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "concat",
                "-safe",
                "0",
                "-i",
                "list.txt",
                "-c",
                "copy",
                "-movflags",
                "+faststart",
                "-f",
                "mp4",
                "film.mp4",
            ]),
            "the captionless concat keeps its argument list"
        );
    }

    #[test]
    fn render_stages_follow_the_declared_features() {
        let config = scratch("stages");
        std::fs::write(config.work_dir.join("bed.wav"), b"").expect("a placeholder bed");
        std::fs::write(config.work_dir.join("ambient.wav"), b"").expect("a placeholder bed");
        let params = json!({
            "shots": [{"id": "s1", "seconds": 1.0}],
            "finish": {"grade": {"enabled": true, "contrast": 1.1}},
            "music": {"url": "bed.wav", "music_offset_lu": 8.0},
            "ambient": [{"url": "ambient.wav"}],
            "captions_render": "burned_in",
            "captions": [{"shot_index": 0, "cues": [{"start": 0.1, "end": 0.5, "text": "x"}]}],
            "master_lufs": -14.0
        });
        let (has_music, stages) = plan_stages(&params, &config).expect("the plan parses");
        assert!(has_music);
        assert_eq!(
            stages,
            vec!["join", "finish", "music", "ambient", "burn", "master"],
            "the features run in render order, the loudness master last"
        );
    }

    #[test]
    fn retimers_choose_their_filters() {
        let config = scratch("retimers");
        std::fs::write(config.work_dir.join("clip.mp4"), b"").expect("a placeholder input");
        let plan = Plan::parse(
            &json!({
                "shots": [{"id": "s1", "seconds": 1.0, "video_url": "clip.mp4",
                           "target_fps": 29.97, "retime": "motion"}]
            }),
            &config.work_dir,
        )
        .expect("the motion plan parses");
        let chain = resample_chain(&plan.shots[0], &plan);
        assert!(chain.contains("minterpolate="), "retime=motion: {chain}");

        let plan = Plan::parse(
            &json!({
                "shots": [{"id": "s1", "seconds": 1.0, "video_url": "clip.mp4",
                           "target_fps": 29.97, "retime": "budget"}]
            }),
            &config.work_dir,
        )
        .expect("the budget plan parses");
        let chain = resample_chain(&plan.shots[0], &plan);
        assert!(chain.contains("framerate=fps="), "retime=budget: {chain}");

        let plan = Plan::parse(
            &json!({
                "shots": [{"id": "s1", "seconds": 1.0, "video_url": "clip.mp4",
                           "target_fps": 29.97}]
            }),
            &config.work_dir,
        )
        .expect("the clean plan parses");
        let chain = resample_chain(&plan.shots[0], &plan);
        assert_eq!(chain, "fps=30", "the clean path is the fps filter: {chain}");
    }

    #[test]
    fn tags_and_colourspace_reach_the_output_arguments() {
        let config = scratch("decorate");
        let plan = Plan::parse(
            &json!({
                "shots": [{"id": "s1", "seconds": 1.0}],
                "tags": {"look": "warm", "studio": "conveyor"},
                "mastering": {"colorspace": "bt709"}
            }),
            &config.work_dir,
        )
        .expect("the tagged plan parses");
        let args = decorate_output(
            strings(&[
                "-y",
                "-c",
                "copy",
                "-movflags",
                "+faststart",
                "-f",
                "mp4",
                "out.mp4",
            ]),
            &plan,
        );
        let joined = args.join(" ");
        assert!(joined.contains("-metadata look=warm"), "{joined}");
        assert!(joined.contains("-metadata studio=conveyor"), "{joined}");
        assert!(
            joined.contains("+faststart+use_metadata_tags"),
            "the mp4 muxer needs use_metadata_tags for the request's keys: {joined}"
        );
        assert!(joined.contains("-colorspace bt709"), "{joined}");
        assert!(joined.contains("-color_primaries bt709"), "{joined}");
        assert!(joined.contains("-color_trc bt709"), "{joined}");
        assert_eq!(
            args.last().map(String::as_str),
            Some("out.mp4"),
            "the output path stays last"
        );
    }

    // @verify=RES-1.1
    #[test]
    fn mastering_true_peak_must_be_above_the_loudness_target() {
        let config = scratch("true-peak");

        let refused = Plan::parse(
            &json!({
                "shots": [{"id": "s1", "seconds": 1.0}],
                "mastering": {"loudness_target": -6.0, "true_peak": -8.0}
            }),
            &config.work_dir,
        );
        match refused {
            Ok(_) => panic!("a true peak below the loudness target must be refused"),
            Err(error) => {
                let message = error.to_string();
                assert!(message.contains("true_peak"), "{message}");
            }
        }

        let refused = Plan::parse(
            &json!({
                "shots": [{"id": "s1", "seconds": 1.0}],
                "master_lufs": -5.0,
                "mastering": {"true_peak": -6.0}
            }),
            &config.work_dir,
        );
        match refused {
            Ok(_) => panic!("an explicit master_lufs at the true peak must be refused"),
            Err(error) => {
                let message = error.to_string();
                assert!(message.contains("true_peak"), "{message}");
            }
        }

        let accepted = Plan::parse(
            &json!({
                "shots": [{"id": "s1", "seconds": 1.0}],
                "mastering": {"loudness_target": -14.0, "true_peak": -2.0}
            }),
            &config.work_dir,
        );
        let plan = match accepted {
            Ok(plan) => plan,
            Err(error) => panic!("a true peak above the loudness target must be accepted: {error}"),
        };
        assert_eq!(plan.master_target(), Some(-14.0));
    }
}
