//! The composed preview frame or short window (M5V W6, video-editor-design §6.4/§7.6).
//!
//! A preview is not a second render architecture: it composes the *same* segment EDL the final
//! render uses, at `quality:"preview"` (proxies acceptable, at most 960×540, CRF 28, no audio
//! master). This module owns the picture half the segment graph did not compose in W5 — overlay
//! tracks — so a preview frame shows the base picture with its overlays, and it measures the
//! declared tolerance:
//!
//! - **frame**: the requested time is ±1 frame; [`within_one_frame`] is the check.
//! - **colour**: a preview frame is ΔE00 ≤ 3 against the final frame ([`COLOUR_TOLERANCE_DE`]);
//!   [`within_colour_tolerance`] is the check.
//!
//! Scrubbing is debounced (100 ms) and the last request wins; an in-flight preview is superseded
//! when the playhead moves. [`PreviewSchedule`] is that contract as a small, testable state
//! machine; the editor panel mirrors it in the browser (§7.6), and the action layer keeps the
//! version check before a job exists (§6.3).
//!
//! A preview frame is never authoritative. The final render is; this module writes only the
//! requested window, and its output is a job artefact, never an `export` document.

use std::path::Path;

use super::plan::{Clip, Fit, Segment, Settings, TrackKind, ticks_to_seconds};
use super::segment::{self, Quality};
use crate::common::{CapabilityError, Config, process};

/// The debounce §7.6 declares, in milliseconds.
pub const PREVIEW_DEBOUNCE_MS: u64 = 100;

/// The frame tolerance §6.4 declares: the composed frame lands within one frame of the request.
pub const FRAME_TOLERANCE: u64 = 1;

/// The colour tolerance §6.4 declares, in CIEDE2000 units.
pub const COLOUR_TOLERANCE_DE: f64 = 3.0;

/// The longest window one preview request may compose; a longer range is a preview timeline
/// render, not a scrubbing request (§7.6).
pub const MAX_WINDOW_TICKS: u64 = 5 * super::plan::TICKS_PER_SECOND;

fn invalid(message: impl Into<String>) -> CapabilityError {
    CapabilityError::Invalid(message.into())
}

fn failed(message: impl Into<String>) -> CapabilityError {
    CapabilityError::Failed(message.into())
}

/// The ticks in one frame at the project's cadence.
pub fn frame_ticks(settings: &Settings) -> u64 {
    (super::plan::TICKS_PER_SECOND / u64::from(settings.fps.max(1))).max(1)
}

/// The window a preview request composes: `window_ticks` centred on `at_ticks`, aligned to frame
/// boundaries and widened by the declared ±1 frame tolerance, so the composed window always
/// contains a frame at the requested time. The end is clamped to `duration_ticks` plus the
/// tolerance frame. The action layer refuses a request at or past the end with `422
/// preview_empty` (`crates/actions/src/studio/render.rs::preview_window`); this window agrees: a
/// timeline with no duration has no picture, and neither does an instant at or past its end.
pub fn preview_window(
    at_ticks: u64,
    window_ticks: Option<u64>,
    duration_ticks: u64,
    settings: &Settings,
) -> Result<(u64, u64), CapabilityError> {
    let frame = frame_ticks(settings);
    let requested = window_ticks.unwrap_or(frame);
    if requested == 0 {
        return Err(invalid("window_ticks must be positive"));
    }
    if requested > MAX_WINDOW_TICKS {
        return Err(invalid(format!(
            "window_ticks {requested} exceeds the scrubbing cap {MAX_WINDOW_TICKS}; a longer range is a preview timeline render"
        )));
    }
    // The action layer's refusal, mirrored here: an empty timeline has no picture, and neither
    // does an instant at or past its end. The request instant decides — a window that merely
    // starts one tolerance frame before the end is still a picture at the requested time.
    if duration_ticks == 0 {
        return Err(invalid("the timeline has no picture at this time"));
    }
    if at_ticks >= duration_ticks {
        return Err(invalid(format!(
            "at_ticks {at_ticks} is at or past the timeline's end ({duration_ticks})"
        )));
    }
    // Align the requested instant down to its frame, centre the window on that frame, then add
    // one tolerance frame on each side (no lower bound below zero).
    let centre = at_ticks - at_ticks % frame;
    let half = requested / 2;
    let aligned = centre.saturating_sub(half - half % frame);
    let start = aligned.saturating_sub(frame * FRAME_TOLERANCE);
    let end = (aligned + requested + frame * FRAME_TOLERANCE)
        .min(duration_ticks.saturating_add(frame * FRAME_TOLERANCE));
    if end <= start {
        return Err(invalid("the preview window is empty"));
    }
    Ok((start, end))
}

/// Whether `actual_ticks` is within the declared one-frame tolerance of `requested_ticks`.
pub fn within_one_frame(settings: &Settings, requested_ticks: u64, actual_ticks: u64) -> bool {
    let frame = frame_ticks(settings);
    let requested = requested_ticks / frame;
    let actual = actual_ticks / frame;
    requested.abs_diff(actual) <= FRAME_TOLERANCE
}

// ── debounce and last-request-wins (§7.6) ──────────────────────────────────────────────────

/// What a [`PreviewSchedule::begin`] call decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewEvent {
    /// This generation is current; start the request.
    Start,
    /// A newer request arrived first; this one must not start.
    Superseded,
}

/// The scrubbing contract: every playhead move supersedes the in-flight request, and a stale
/// answer is never applied.
///
/// The panel owns the timer (100 ms); this state machine owns the ordering. It is deliberately
/// free of browser types so the contract can be tested without a window.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PreviewSchedule {
    generation: u64,
    in_flight: Option<u64>,
}

impl PreviewSchedule {
    /// Record a new request. Returns its generation; the previous in-flight generation, if any,
    /// is superseded.
    pub fn request(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.generation
    }

    /// Start `generation` unless a newer request has arrived.
    pub fn begin(&mut self, generation: u64) -> PreviewEvent {
        if generation != self.generation {
            return PreviewEvent::Superseded;
        }
        self.in_flight = Some(generation);
        PreviewEvent::Start
    }

    /// Settle `generation` with its answer: `true` means the answer is current and may be shown;
    /// `false` means a newer request superseded it and the answer must be discarded.
    pub fn settle(&mut self, generation: u64) -> bool {
        if self.in_flight == Some(generation) {
            self.in_flight = None;
        }
        generation == self.generation
    }

    /// The current generation.
    pub fn current(&self) -> u64 {
        self.generation
    }

    /// The request a new one would supersede.
    pub fn in_flight(&self) -> Option<u64> {
        self.in_flight
    }

    /// Whether `generation` is stale.
    pub fn superseded(&self, generation: u64) -> bool {
        generation != self.generation
    }
}

// ── the composed picture ───────────────────────────────────────────────────────────────────

/// What one composed preview reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Composed {
    /// The segment window actually encoded.
    pub start_ticks: u64,
    /// The segment window's exclusive end.
    pub end_ticks: u64,
    /// How many picture clips contributed a frame in the window.
    pub picture_clips: usize,
    /// How many overlay clips contributed a frame in the window.
    pub overlay_clips: usize,
}

/// A clip's timeline span; `source_out_ticks` defaults to the segment's own length.
fn clip_span(clip: &Clip, segment: &Segment) -> (u64, u64) {
    let speed = clip.speed.unwrap_or_default();
    let source = clip
        .source_out_ticks
        .map(|out| out.saturating_sub(clip.source_in_ticks))
        .unwrap_or_else(|| segment.end_ticks.saturating_sub(segment.start_ticks));
    let timeline = speed.source_per_timeline(source).unwrap_or(source).max(1);
    (clip.start_ticks, clip.start_ticks.saturating_add(timeline))
}

/// The part of `[clip_start, clip_end)` inside the segment, in timeline ticks.
pub(super) fn visible(clip: &Clip, segment: &Segment) -> Option<(u64, u64)> {
    let (clip_start, clip_end) = clip_span(clip, segment);
    let start = clip_start.max(segment.start_ticks);
    let end = clip_end.min(segment.end_ticks);
    (end > start).then_some((start, end))
}

/// The source position, in seconds, at timeline tick `at` inside `clip`.
pub(super) fn source_seconds_at(clip: &Clip, at: u64) -> f64 {
    let speed = clip.speed.unwrap_or_default();
    let advance = speed
        .source_per_timeline(at.saturating_sub(clip.start_ticks))
        .unwrap_or(0);
    ticks_to_seconds(clip.source_in_ticks.saturating_add(advance))
}

/// The filter chain that maps a clip's source into a `width × height` picture box.
pub(super) fn fit_chain(fit: Fit, width: u32, height: u32) -> String {
    match fit {
        // Fill the box and crop the overflow: the base picture's contract.
        Fit::Cover => format!(
            "scale={width}:{height}:force_original_aspect_ratio=increase,crop={width}:{height}"
        ),
        Fit::Contain => format!(
            "scale={width}:{height}:force_original_aspect_ratio=decrease,pad={width}:{height}:(ow-iw)/2:(oh-ih)/2"
        ),
        Fit::Stretch => format!("scale={width}:{height}"),
        Fit::None => format!("scale={width}:{height}:force_original_aspect_ratio=decrease"),
    }
}

/// Whether a source path is a still image the compositor must loop into a window.
///
/// GIF is accepted beside the image formats: an animated or single-frame GIF is held as a still
/// chapter, so it loops for the declared window instead of ending after its own short frames.
pub(super) fn is_still(source: &str) -> bool {
    let lower = source.to_ascii_lowercase();
    [".png", ".jpg", ".jpeg", ".gif"]
        .iter()
        .any(|suffix| lower.ends_with(suffix))
}

/// The input arguments that loop a still source indefinitely before the graph trims it to the
/// clip's declared window. `-loop 1` is the image2 demuxer's option (PNG/JPEG); the GIF demuxer
/// rejects it (`Option loop not found`) and loops through `-stream_loop -1`.
pub(super) fn still_input_args(source: &str) -> Vec<String> {
    let lower = source.to_ascii_lowercase();
    if lower.ends_with(".gif") {
        vec!["-stream_loop".to_owned(), "-1".to_owned()]
    } else {
        vec!["-loop".to_owned(), "1".to_owned()]
    }
}

/// The overlay's box and position from the clip's normalised transform.
pub(super) fn overlay_geometry(
    transform: Option<super::plan::Transform>,
    width: u32,
    height: u32,
) -> (u32, u32, i64, i64) {
    let transform = transform.unwrap_or_default();
    let box_width = ((width as f64 * transform.scale).round() as u32).max(2) / 2 * 2;
    let box_height = ((height as f64 * transform.scale).round() as u32).max(2) / 2 * 2;
    let x = ((width.saturating_sub(box_width)) as f64 / 2.0 + transform.x * width as f64).round()
        as i64;
    let y = ((height.saturating_sub(box_height)) as f64 / 2.0 + transform.y * height as f64).round()
        as i64;
    (box_width, box_height, x, y)
}

/// Compose `segment`'s window into `output` at preview quality and return what was composed.
///
/// The picture is built from a black base at the preview encoder's size; every picture clip is
/// trimmed to the window and overlaid while it is live, and every overlay clip is composited in
/// track order with its opacity and transform. Clips on the `video` track do not overlap
/// (§4.2), so the `enable` windows are exclusive and the result is the cut's own picture.
/// Caption burn-in and the audio master are the final render's job (§6.4: preview captions are
/// optional and its audio is unmastered); a preview *window* is the picture a scrub needs.
pub async fn compose(
    segment: &Segment,
    settings: &Settings,
    config: &Config,
    output: &Path,
) -> Result<Composed, CapabilityError> {
    if segment.end_ticks <= segment.start_ticks {
        return Err(invalid(format!(
            "preview segment {}: end_ticks must exceed start_ticks",
            segment.index
        )));
    }
    segment.validate(&[])?;
    let encoder = segment::Encoder::for_quality(settings, Quality::Preview);
    let width = encoder.width;
    let height = encoder.height;
    let fps = settings.fps;
    let duration = segment.seconds();

    let mut args: Vec<String> = vec![
        "-y".into(),
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
        "-f".into(),
        "lavfi".into(),
        "-t".into(),
        format!("{duration:.6}"),
        "-i".into(),
        format!("color=c=black:s={width}x{height}:r={fps}"),
    ];
    let mut graph: Vec<String> = vec!["[0:v]setsar=1[base0]".to_string()];
    let mut picture = "base0".to_string();
    let mut picture_clips = 0usize;
    let mut overlay_clips = 0usize;

    // Picture and overlay clips, in track order (the EDL's tracks are ordered by the action
    // layer). A hidden track contributes nothing, exactly as a locked/muted one does.
    for track in &segment.edl.tracks {
        if track.hidden {
            continue;
        }
        let is_overlay = match track.kind {
            TrackKind::Video => false,
            TrackKind::Overlay => true,
            _ => continue,
        };
        for clip in &track.clips {
            let Some((visible_start, visible_end)) = visible(clip, segment) else {
                continue;
            };
            if clip
                .transform
                .is_some_and(|transform| transform.rotation_deg != 0.0)
            {
                return Err(CapabilityError::refused(
                    "preview_rotation_unsupported",
                    format!(
                        "segment {}: clip {:?} declares a rotation; a preview may not silently drop it",
                        segment.index, clip.source
                    ),
                ));
            }
            let input = args.iter().filter(|arg| *arg == "-i").count() - 1;
            let source = process::resolve_input(&config.work_dir, &clip.source)?;
            let source_seconds = source_seconds_at(clip, visible_start);
            let source_duration = ticks_to_seconds(visible_end - visible_start);
            let rel_start = ticks_to_seconds(visible_start - segment.start_ticks);
            let rel_end = ticks_to_seconds(visible_end - segment.start_ticks);
            if is_still(&clip.source) {
                args.extend(still_input_args(&clip.source));
            }
            args.push("-i".into());
            args.push(source.display().to_string());

            let index = input + 1;
            let label = format!("c{index}");
            let bbox = if is_overlay {
                let transform = clip.transform;
                let (box_width, box_height, _, _) = overlay_geometry(transform, width, height);
                fit_chain(clip.fit.unwrap_or(Fit::Cover), box_width, box_height)
            } else {
                fit_chain(clip.fit.unwrap_or(Fit::Cover), width, height)
            };
            graph.push(format!(
                "[{index}:v]trim=start={source_seconds:.6}:duration={source_duration:.6},\
                 setpts=PTS-STARTPTS+{rel_start:.6}/TB,{bbox},setsar=1,format=rgba[{label}]"
            ));
            if is_overlay {
                let opacity = clip.opacity.unwrap_or(1.0).clamp(0.0, 1.0);
                graph.push(format!(
                    "[{label}]colorchannelmixer=aa={opacity:.4}[o{index}]"
                ));
                let (_, _, x, y) = overlay_geometry(clip.transform, width, height);
                let next = format!("base{}", graph.len());
                graph.push(format!(
                    "[{picture}][o{index}]overlay=x={x}:y={y}:format=auto:\
                     enable='gte(t,{rel_start:.6})*lt(t,{rel_end:.6})'[{next}]"
                ));
                picture = next;
                overlay_clips += 1;
            } else {
                let next = format!("base{}", graph.len());
                graph.push(format!(
                    "[{picture}][{label}]overlay=x=0:y=0:format=auto:\
                     enable='gte(t,{rel_start:.6})*lt(t,{rel_end:.6})'[{next}]"
                ));
                picture = next;
                picture_clips += 1;
            }
        }
    }

    // The EDL's audio is the final render's contract; a scrubbing window is picture-only.
    graph.push(format!("[{picture}]format=yuv420p[vout]"));

    args.push("-filter_complex".into());
    args.push(graph.join(";"));
    args.push("-map".into());
    args.push("[vout]".into());
    args.push("-an".into());
    args.push("-c:v".into());
    args.push("libx264".into());
    args.push("-preset".into());
    args.push("veryfast".into());
    args.push("-crf".into());
    args.push(encoder.crf.to_string());
    args.push("-pix_fmt".into());
    args.push("yuv420p".into());
    args.push("-r".into());
    args.push(fps.to_string());
    args.push("-t".into());
    args.push(format!("{duration:.6}"));
    args.push("-movflags".into());
    args.push("+faststart".into());
    args.push("-f".into());
    args.push("mp4".into());
    args.push(output.display().to_string());

    let finished = process::run("ffmpeg", &args).await?;
    if !finished.ok() {
        return Err(failed(format!(
            "ffmpeg could not compose the preview window: {}",
            finished.tail()
        )));
    }
    let bytes = std::fs::metadata(output)
        .map_err(|error| failed(format!("the preview wrote no file at {output:?}: {error}")))?;
    if bytes.len() == 0 {
        return Err(failed(format!(
            "the preview wrote an empty file at {output:?}"
        )));
    }
    Ok(Composed {
        start_ticks: segment.start_ticks,
        end_ticks: segment.end_ticks,
        picture_clips,
        overlay_clips,
    })
}

// ── colour tolerance (§6.4) ───────────────────────────────────────────────────────────────

/// sRGB (0..=255 per channel) to CIE L*a*b* under D65.
pub fn rgb_to_lab(rgb: [u8; 3]) -> [f64; 3] {
    fn linear(channel: u8) -> f64 {
        let value = f64::from(channel) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    }
    let r = linear(rgb[0]);
    let g = linear(rgb[1]);
    let b = linear(rgb[2]);
    // sRGB D65 to XYZ.
    let x = 0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b;
    let y = 0.212_672_9 * r + 0.715_152_2 * g + 0.072_175_0 * b;
    let z = 0.019_333_9 * r + 0.119_192_0 * g + 0.950_304_1 * b;
    // D65 white.
    let (xn, yn, zn) = (0.950_47, 1.0, 1.088_83);
    fn f(value: f64) -> f64 {
        const DELTA: f64 = 6.0 / 29.0;
        if value > DELTA * DELTA * DELTA {
            value.cbrt()
        } else {
            value / (3.0 * DELTA * DELTA) + 4.0 / 29.0
        }
    }
    let fx = f(x / xn);
    let fy = f(y / yn);
    let fz = f(z / zn);
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// The CIEDE2000 colour difference between two Lab colours.
pub fn delta_e00(first: [f64; 3], second: [f64; 3]) -> f64 {
    let [l1, a1, b1] = first;
    let [l2, a2, b2] = second;
    let c1 = (a1 * a1 + b1 * b1).sqrt();
    let c2 = (a2 * a2 + b2 * b2).sqrt();
    let c_bar = (c1 + c2) / 2.0;
    let c_bar7 = c_bar.powi(7);
    let g = 0.5 * (1.0 - (c_bar7 / (c_bar7 + 25f64.powi(7))).sqrt());
    let a1p = (1.0 + g) * a1;
    let a2p = (1.0 + g) * a2;
    let c1p = (a1p * a1p + b1 * b1).sqrt();
    let c2p = (a2p * a2p + b2 * b2).sqrt();
    let h1p = if a1p == 0.0 && b1 == 0.0 {
        0.0
    } else {
        b1.atan2(a1p).to_degrees().rem_euclid(360.0)
    };
    let h2p = if a2p == 0.0 && b2 == 0.0 {
        0.0
    } else {
        b2.atan2(a2p).to_degrees().rem_euclid(360.0)
    };
    let delta_l = l2 - l1;
    let delta_c = c2p - c1p;
    let delta_h = if c1p * c2p == 0.0 {
        0.0
    } else {
        let raw = h2p - h1p;
        if raw.abs() <= 180.0 {
            raw
        } else if raw > 180.0 {
            raw - 360.0
        } else {
            raw + 360.0
        }
    };
    let delta_big_h = 2.0 * (c1p * c2p).sqrt() * (delta_h.to_radians() / 2.0).sin();
    let l_bar = (l1 + l2) / 2.0;
    let c_bar_p = (c1p + c2p) / 2.0;
    let h_bar = if c1p * c2p == 0.0 {
        h1p + h2p
    } else if (h1p - h2p).abs() <= 180.0 {
        (h1p + h2p) / 2.0
    } else if h1p + h2p < 360.0 {
        (h1p + h2p + 360.0) / 2.0
    } else {
        (h1p + h2p - 360.0) / 2.0
    };
    let t = 1.0 - 0.17 * (h_bar - 30.0).to_radians().cos()
        + 0.24 * (2.0 * h_bar).to_radians().cos()
        + 0.32 * (3.0 * h_bar + 6.0).to_radians().cos()
        - 0.20 * (4.0 * h_bar - 63.0).to_radians().cos();
    let delta_theta = 30.0 * (-(((h_bar - 275.0) / 25.0).powi(2))).exp();
    let c_bar_p7 = c_bar_p.powi(7);
    let r_c = 2.0 * (c_bar_p7 / (c_bar_p7 + 25f64.powi(7))).sqrt();
    let s_l = 1.0 + (0.015 * (l_bar - 50.0).powi(2)) / (20.0 + (l_bar - 50.0).powi(2)).sqrt();
    let s_c = 1.0 + 0.045 * c_bar_p;
    let s_h = 1.0 + 0.015 * c_bar_p * t;
    let r_t = -(2.0 * delta_theta).to_radians().sin() * r_c;
    ((delta_l / s_l).powi(2)
        + (delta_c / s_c).powi(2)
        + (delta_big_h / s_h).powi(2)
        + r_t * (delta_c / s_c) * (delta_big_h / s_h))
        .sqrt()
}

/// Whether two sRGB colours are within the declared preview colour tolerance.
pub fn within_colour_tolerance(expected: [u8; 3], actual: [u8; 3]) -> bool {
    delta_e00(rgb_to_lab(expected), rgb_to_lab(actual)) <= COLOUR_TOLERANCE_DE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Settings {
        Settings {
            width: 640,
            height: 360,
            fps: 30,
            sample_rate: 48_000,
            name: None,
            caption_mode: crate::timeline::plan::CaptionMode::Cue,
            ..Settings::default()
        }
    }

    #[test]
    fn the_window_is_aligned_and_carries_the_tolerance_frame() {
        let settings = settings();
        let frame = frame_ticks(&settings);
        assert_eq!(frame, 3_000);
        let (start, end) = preview_window(90_000, None, 180_000, &settings).expect("window");
        // The request is on a frame; the window is one frame plus one tolerance frame each side.
        assert!(start <= 90_000, "the window contains the request");
        assert!(end >= 90_000 + frame);
        assert_eq!(start, 90_000 - frame);
        assert_eq!(end, 90_000 + 2 * frame);
    }

    #[test]
    fn a_window_past_the_end_is_refused() {
        let settings = settings();
        let error = preview_window(180_000, None, 180_000, &settings).expect_err("past the end");
        assert!(error.to_string().contains("at or past"), "{error}");
    }

    #[test]
    fn a_window_larger_than_the_scrubbing_cap_is_refused() {
        let settings = settings();
        let error =
            preview_window(0, Some(MAX_WINDOW_TICKS + 1), 0, &settings).expect_err("over the cap");
        assert!(error.to_string().contains("cap"), "{error}");
    }

    #[test]
    fn the_frame_tolerance_is_one_frame() {
        let settings = settings();
        let frame = frame_ticks(&settings);
        assert!(within_one_frame(&settings, 90_000, 90_000));
        assert!(within_one_frame(&settings, 90_000, 90_000 + frame));
        assert!(within_one_frame(&settings, 90_000, 90_000 - frame));
        assert!(!within_one_frame(&settings, 90_000, 90_000 + 2 * frame));
    }

    #[test]
    fn a_new_request_supersedes_an_in_flight_one_and_a_stale_answer_is_dropped() {
        let mut schedule = PreviewSchedule::default();
        let first = schedule.request();
        assert_eq!(schedule.begin(first), PreviewEvent::Start);
        assert_eq!(schedule.in_flight(), Some(first));

        let second = schedule.request();
        assert!(schedule.superseded(first), "the newer request wins");
        assert_eq!(schedule.begin(second), PreviewEvent::Start);
        assert!(!schedule.settle(first), "a stale answer is never applied");
        assert_eq!(schedule.in_flight(), Some(second));
        assert!(schedule.settle(second), "the newest answer is applied");
        assert_eq!(schedule.in_flight(), None);
    }

    #[test]
    fn a_request_begin_never_starts_after_a_newer_one() {
        let mut schedule = PreviewSchedule::default();
        let first = schedule.request();
        let second = schedule.request();
        assert_eq!(schedule.begin(first), PreviewEvent::Superseded);
        assert_eq!(schedule.in_flight(), None);
        assert_eq!(schedule.begin(second), PreviewEvent::Start);
    }

    #[test]
    fn an_identical_colour_is_zero_and_a_different_colour_is_beyond_the_tolerance() {
        assert_eq!(
            delta_e00(rgb_to_lab([255, 0, 0]), rgb_to_lab([255, 0, 0])),
            0.0
        );
        assert!(within_colour_tolerance([255, 0, 0], [255, 0, 0]));
        assert!(!within_colour_tolerance([255, 0, 0], [0, 255, 0]));
        // A tiny encoder drift is inside the tolerance.
        assert!(within_colour_tolerance([200, 40, 40], [202, 41, 39]));
    }

    #[test]
    fn gif_is_a_looped_still_with_its_own_demuxer_option() {
        assert!(is_still("inputs/still.gif"));
        assert!(is_still("inputs/STILL.PNG"));
        assert!(!is_still("inputs/clip.mp4"));
        assert_eq!(
            still_input_args("inputs/still.gif"),
            vec!["-stream_loop".to_owned(), "-1".to_owned()]
        );
        assert_eq!(
            still_input_args("inputs/still.png"),
            vec!["-loop".to_owned(), "1".to_owned()]
        );
    }

    #[test]
    fn the_edl_span_honours_speed_and_the_segment_bounds() {
        let segment = Segment {
            index: 0,
            start_ticks: 90_000,
            end_ticks: 180_000,
            key: "a".repeat(64),
            cached_input: None,
            transition_in: None,
            edl: super::super::plan::Edl::default(),
        };
        let clip = Clip {
            source: "a.mp4".to_string(),
            source_in_ticks: 30_000,
            source_out_ticks: Some(120_000),
            start_ticks: 45_000,
            speed: Some(super::super::plan::Speed { num: 2, den: 1 }),
            fit: None,
            transform: None,
            opacity: None,
            volume: 1.0,
            fade_in_ticks: 0,
            fade_out_ticks: 0,
            transition_in: None,
            duck_under: None,
            duck_db: None,
        };
        // 90 000 source ticks at 2× occupy 45 000 timeline ticks.
        assert_eq!(clip_span(&clip, &segment), (45_000, 90_000));
        // Only the tail of the clip is visible in the segment.
        assert_eq!(
            visible(&clip, &segment),
            None,
            "the clip ends at the segment start"
        );
        let mut shifted = clip.clone();
        shifted.start_ticks = 60_000;
        assert_eq!(visible(&shifted, &segment), Some((90_000, 105_000)));
    }
}
