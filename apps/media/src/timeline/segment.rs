//! One segment's filter graph: picture, narration and caption burn-in.
//!
//! A segment is the unit of the cache and of partial re-render (§6.2): its EDL names its own clips,
//! its sources are work-dir inputs, and its output is one file with identical encoder settings to
//! every other segment so the final join is a stream copy.
//!
//! v1 composition contract (stated, not implied): a segment carries at most one `video` track, its
//! clips are laid end to end from the segment's start in track order, its `overlay` tracks are
//! composited in track order with the preview's geometry and opacity, and at most one unmuted
//! narration clip and one music clip are honoured per segment. The plan builder cuts segments at
//! clip boundaries, so each segment is exactly this shape; anything more is refused by name rather
//! than silently dropped.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::captions;
use super::plan::{Clip, Fit, Segment, Settings, TrackKind, Transition, ticks_to_seconds};
use super::preview;
use crate::common::{CapabilityError, Config, process};
use crate::ffmpeg::music;

/// The render quality a request asks for (§6.4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    /// Authoritative: originals, CRF 18, project resolution, mastered audio.
    #[default]
    Final,
    /// Proxies acceptable, CRF 28, at most 960×540, unmastered audio.
    Preview,
}

/// The encoder contract per quality.
#[derive(Clone, Copy, Debug)]
pub struct Encoder {
    pub crf: u32,
    pub audio_bitrate: &'static str,
    pub width: u32,
    pub height: u32,
}

impl Encoder {
    pub fn for_quality(settings: &Settings, quality: Quality) -> Self {
        match quality {
            Quality::Final => Self {
                crf: 18,
                audio_bitrate: "192k",
                width: settings.width,
                height: settings.height,
            },
            Quality::Preview => {
                let width = settings.width.min(960);
                let height = if settings.width == 0 {
                    540
                } else {
                    (settings.height as u64 * width as u64 / settings.width as u64) as u32 / 2 * 2
                };
                Self {
                    crf: 28,
                    audio_bitrate: "96k",
                    width: width / 2 * 2,
                    height: height.max(2),
                }
            }
        }
    }
}

fn failed(message: impl Into<String>) -> CapabilityError {
    CapabilityError::Failed(message.into())
}

fn refused(code: &str, message: impl Into<String>) -> CapabilityError {
    CapabilityError::refused(code, message)
}

/// Milliseconds of the job's CPU quota per ffmpeg thread.
pub const CPU_MILLIS_PER_THREAD: u32 = 500;

/// The floor: even a job below one whole thread gets one encoder and one filter thread.
pub const MIN_THREADS: u32 = 1;

/// The ceiling: past this, x264's lookahead frame pool costs memory without buying speed.
pub const MAX_THREADS: u32 = 8;

/// The encoder and filter thread count for a job holding `cpu_millis` millicores of CPU quota.
///
/// One thread per [`CPU_MILLIS_PER_THREAD`] of quota — a 500m job gets one, a 2000m job four —
/// clamped to [`MIN_THREADS`]..=[`MAX_THREADS`]. The quota is the pod's `limits.cpu` (the
/// instruction's `cpu_millis`), never the host's core count: x264 derives its lookahead frame
/// pool from its thread count, so an uncapped 12-core node sized a 500m render far past its
/// memory limit (the memcg OOM measured in deployment, #2464).
pub fn threads_for_cpu_millis(cpu_millis: u32) -> u32 {
    (cpu_millis / CPU_MILLIS_PER_THREAD).clamp(MIN_THREADS, MAX_THREADS)
}

/// The `-threads` and `-filter_complex_threads` pair for a job's CPU quota.
pub fn thread_args(cpu_millis: u32) -> Vec<String> {
    let threads = threads_for_cpu_millis(cpu_millis).to_string();
    vec![
        "-threads".to_owned(),
        threads.clone(),
        "-filter_complex_threads".to_owned(),
        threads,
    ]
}

/// A clip's playable length: its source window, bounded by the segment duration.
fn clip_seconds(clip: &Clip, segment_seconds: f64) -> f64 {
    let window = match clip.source_out_ticks {
        Some(out) => ticks_to_seconds(out.saturating_sub(clip.source_in_ticks)),
        None => segment_seconds,
    };
    window.min(segment_seconds).max(0.0)
}

/// Assemble one segment's film (picture, overlay tracks and narration) into `film`, without the
/// music bed and without mastering.
pub async fn encode_film(
    segment: &Segment,
    settings: &Settings,
    quality: Quality,
    config: &Config,
    film: &Path,
) -> Result<(), CapabilityError> {
    let duration = segment.seconds();
    let encoder = Encoder::for_quality(settings, quality);
    let edl = &segment.edl;

    if edl
        .tracks
        .iter()
        .filter(|track| track.kind == TrackKind::Video)
        .count()
        > 1
    {
        return Err(refused(
            "multi_video_track",
            format!(
                "segment {}: more than one video track is not implemented",
                segment.index
            ),
        ));
    }
    let video_clips = edl.video_clips();
    let narration = edl.single_clip(TrackKind::Audio);
    if edl
        .tracks
        .iter()
        .filter(|track| track.kind == TrackKind::Audio && !track.muted)
        .flat_map(|track| track.clips.iter())
        .count()
        > 1
    {
        return Err(refused(
            "multi_narration_clip",
            format!(
                "segment {}: more than one narration clip is not implemented",
                segment.index
            ),
        ));
    }

    // The overlay clips this segment composes, in track order: every clip of a non-hidden overlay
    // track whose timeline window intersects the segment. A hidden track contributes nothing,
    // exactly as it does in the preview.
    let mut overlays: Vec<(&Clip, u64, u64)> = Vec::new();
    for track in &edl.tracks {
        if track.hidden || track.kind != TrackKind::Overlay {
            continue;
        }
        for clip in &track.clips {
            if let Some((visible_start, visible_end)) = preview::visible(clip, segment) {
                overlays.push((clip, visible_start, visible_end));
            }
        }
    }
    // A rotation is outside the final compositor's contract; refuse it by name, never drop it.
    for (clip, _, _) in &overlays {
        if clip
            .transform
            .is_some_and(|transform| transform.rotation_deg != 0.0)
        {
            return Err(refused(
                "overlay_final_not_supported",
                format!(
                    "segment {}: overlay clip {:?} declares a rotation; the final compositor may not silently drop it",
                    segment.index, clip.source
                ),
            ));
        }
    }

    let mut args: Vec<String> = vec![
        "-y".into(),
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
    ];

    // Inputs: the video clips in order, then the narration clip, then a silence source when the
    // segment has no narration. Track their ffmpeg input indices as we build.
    for clip in video_clips {
        let length = clip_seconds(clip, duration);
        let still = preview::is_still(&clip.source);
        if still && length <= 0.0 {
            return Err(refused(
                "still_clip_duration_required",
                format!(
                    "segment {}: still image {:?} declares no visible duration; an image clip needs a positive source window",
                    segment.index, clip.source
                ),
            ));
        }
        if still {
            // A still has one frame (or a short GIF) of its own: loop it so the trim below holds
            // it for its declared window, exactly as an image clip on a timeline is meant to.
            args.extend(preview::still_input_args(&clip.source));
        }
        let path = process::resolve_input(&config.work_dir, &clip.source)?;
        args.push("-i".into());
        args.push(path.display().to_string());
    }
    let narration_index = if let Some(clip) = narration {
        let path = process::resolve_input(&config.work_dir, &clip.source)?;
        args.push("-i".into());
        args.push(path.display().to_string());
        Some(video_clips.len())
    } else {
        args.push("-f".into());
        args.push("lavfi".into());
        args.push("-t".into());
        args.push(format!("{duration:.6}"));
        args.push("-i".into());
        args.push(format!(
            "anullsrc=channel_layout=stereo:sample_rate={}",
            settings.sample_rate
        ));
        Some(video_clips.len())
    };

    // Overlay inputs follow the picture and narration inputs, in track order. A still image is
    // looped so its trim window holds it, as on the video track.
    let mut overlay_inputs: Vec<(&Clip, u64, u64, usize)> = Vec::with_capacity(overlays.len());
    for (clip, visible_start, visible_end) in overlays {
        let path = process::resolve_input(&config.work_dir, &clip.source)?;
        if preview::is_still(&clip.source) {
            args.extend(preview::still_input_args(&clip.source));
        }
        let index = args.iter().filter(|arg| *arg == "-i").count();
        args.push("-i".into());
        args.push(path.display().to_string());
        overlay_inputs.push((clip, visible_start, visible_end, index));
    }

    let mut graph: Vec<String> = Vec::new();

    // Picture: trim/fit each clip, then join (xfade where a transition was declared).
    let width = encoder.width.to_string();
    let height = encoder.height.to_string();
    let fps = settings.fps.to_string();
    for (index, clip) in video_clips.iter().enumerate() {
        let length = clip_seconds(clip, duration);
        let start = ticks_to_seconds(clip.source_in_ticks);
        // A source shorter than the declared window is held on its last frame for the rest of
        // the window: trim bounds the window to `length`, tpad clones the final frame after the
        // source ends, and the second trim caps the clone so concat/xfade see the exact length.
        graph.push(format!(
            "[{index}:v]trim=start={start:.6}:duration={length:.6},\
             setpts=PTS-STARTPTS,fps={fps},\
             scale={width}:{height}:force_original_aspect_ratio=increase,\
             crop={width}:{height},setsar=1,\
             tpad=stop_mode=clone:stop_duration={length:.6},\
             trim=duration={length:.6},setpts=PTS-STARTPTS[v{index}]"
        ));
    }
    let mut picture = if video_clips.is_empty() {
        // A segment with no picture is a black card at the project cadence.
        args.push("-f".into());
        args.push("lavfi".into());
        args.push("-t".into());
        args.push(format!("{duration:.6}"));
        args.push("-i".into());
        args.push(format!("color=c=black:s={width}x{height}:r={fps}"));
        let index = args.iter().filter(|arg| *arg == "-i").count() - 1;
        graph.push(format!("[{index}:v]setsar=1[vout0]"));
        "vout0".to_string()
    } else if video_clips.len() == 1 {
        "v0".to_string()
    } else {
        // Join clips; a clip with transition_in crossfades from the assembled picture so far.
        let mut joined = "v0".to_string();
        let mut elapsed: f64 = clip_seconds(&video_clips[0], duration);
        for (index, clip) in video_clips.iter().enumerate().skip(1) {
            let length = clip_seconds(clip, duration);
            match &clip.transition_in {
                Some(transition) if transition.duration_ticks > 0 => {
                    let overlap = ticks_to_seconds(transition.duration_ticks)
                        .min(length)
                        .min(elapsed);
                    let offset = (elapsed - overlap).max(0.0);
                    let label = format!("x{index}");
                    graph.push(format!(
                        "[{joined}][v{index}]xfade=transition={}:duration={overlap:.6}:offset={offset:.6}[{label}]",
                        transition.xfade_name()
                    ));
                    joined = label;
                    elapsed += length - overlap;
                }
                _ => {
                    let label = format!("c{index}");
                    graph.push(format!("[{joined}][v{index}]concat=n=2:v=1:a=0[{label}]"));
                    joined = label;
                    elapsed += length;
                }
            }
        }
        joined
    };

    // #3587: the assembled picture always fills the declared segment duration. A clip window
    // shorter than the narration-driven segment (or a sequence of short joins) would otherwise
    // end early and leave a video gap at the segment boundary; hold the last frame and trim back.
    graph.push(format!(
        "[{picture}]tpad=stop_mode=clone:stop_duration={duration:.6},\
         trim=duration={duration:.6},setpts=PTS-STARTPTS[vfull]"
    ));
    picture = "vfull".to_string();

    // Overlays: every live overlay clip is trimmed to this segment's window, placed on the
    // segment clock, fitted into its transform box, given its opacity and chained over the
    // assembled picture — the geometry, opacity and enable window the preview composes.
    for (position, &(clip, visible_start, visible_end, index)) in overlay_inputs.iter().enumerate()
    {
        let (box_width, box_height, x, y) =
            preview::overlay_geometry(clip.transform, encoder.width, encoder.height);
        let source_start = preview::source_seconds_at(clip, visible_start);
        let source_duration = ticks_to_seconds(visible_end - visible_start);
        let rel_start = ticks_to_seconds(visible_start - segment.start_ticks);
        let rel_end = ticks_to_seconds(visible_end - segment.start_ticks);
        let opacity = clip.opacity.unwrap_or(1.0).clamp(0.0, 1.0);
        let fit = preview::fit_chain(clip.fit.unwrap_or(Fit::Cover), box_width, box_height);
        let overlay_label = format!("ov{position}");
        graph.push(format!(
            "[{index}:v]trim=start={source_start:.6}:duration={source_duration:.6},\
             setpts=PTS-STARTPTS,\
             tpad=stop_mode=clone:stop_duration={source_duration:.6},\
             trim=duration={source_duration:.6},\
             setpts=PTS-STARTPTS+{rel_start:.6}/TB,{fit},setsar=1,format=rgba,\
             colorchannelmixer=aa={opacity:.4}[{overlay_label}]"
        ));
        let next = format!("over{position}");
        graph.push(format!(
            "[{picture}][{overlay_label}]overlay=x={x}:y={y}:format=auto:\
             enable='gte(t,{rel_start:.6})*lt(t,{rel_end:.6})'[{next}]"
        ));
        picture = next;
    }

    // Caption burn-in over the assembled picture. The plan's mode decides the cue shape, and a
    // karaoke request is refused here, before any burn sheet is written.
    let burned = captions::burn_in_srt(
        &edl.captions,
        segment.start_ticks,
        segment.end_ticks,
        settings.caption_mode,
    )?;
    let picture = if burned.is_empty() {
        picture
    } else {
        let path = captions::burn_path(&config.work_dir, segment.index);
        captions::write(&path, &burned)?;
        graph.push(format!(
            "[{picture}]subtitles=filename={}[vout]",
            captions::filter_path(&path)
        ));
        "vout".to_string()
    };

    // Narration bus: the clip's gain and fades, or the anchored silence.
    let narration_index = narration_index.expect("a narration or silence input is always present");
    let audio_label = match narration {
        Some(clip) => {
            let length = clip_seconds(clip, duration);
            let start = ticks_to_seconds(clip.source_in_ticks);
            let gain = linear_to_db(clip.volume);
            let fade_in = ticks_to_seconds(clip.fade_in_ticks).min(length);
            let fade_out = ticks_to_seconds(clip.fade_out_ticks).min(length);
            // A narration shorter than the segment is padded with silence to the exact segment
            // length, and one longer is cut, so video and audio conform to the plan's duration.
            let mut chain = format!(
                "[{narration_index}:a]atrim=start={start:.6}:duration={length:.6},\
                 asetpts=PTS-STARTPTS,aresample={},\
                 apad=whole_dur={length:.6},atrim=duration={length:.6},asetpts=PTS-STARTPTS,\
                 volume={gain:.2}dB",
                settings.sample_rate
            );
            if fade_in > 0.0 {
                chain.push_str(&format!(",afade=t=in:st=0:d={fade_in:.6}"));
            }
            if fade_out > 0.0 {
                chain.push_str(&format!(
                    ",afade=t=out:st={:.6}:d={fade_out:.6}",
                    (length - fade_out).max(0.0)
                ));
            }
            chain.push_str(",aformat=sample_fmts=fltp:channel_layouts=stereo[narr]");
            graph.push(chain);
            "narr".to_string()
        }
        None => {
            graph.push(format!(
                "[{narration_index}:a]aformat=sample_fmts=fltp:channel_layouts=stereo[narr]"
            ));
            "narr".to_string()
        }
    };

    // The thread pools follow the job's CPU quota, not the host's core count, so the frame pool a
    // modestly capped job allocates stays inside its memory limit (#2464).
    args.extend(thread_args(process::cpu_millis()));
    args.push("-filter_complex".into());
    args.push(graph.join(";"));
    args.push("-map".into());
    args.push(format!("[{picture}]"));
    args.push("-map".into());
    args.push(format!("[{audio_label}]"));
    args.push("-c:v".into());
    args.push("libx264".into());
    args.push("-preset".into());
    args.push("veryfast".into());
    args.push("-crf".into());
    args.push(encoder.crf.to_string());
    args.push("-pix_fmt".into());
    args.push("yuv420p".into());
    args.push("-r".into());
    args.push(fps);
    args.push("-c:a".into());
    args.push("aac".into());
    args.push("-b:a".into());
    args.push(encoder.audio_bitrate.into());
    args.push("-ar".into());
    args.push(settings.sample_rate.to_string());
    args.push("-ac".into());
    args.push("2".into());
    args.push("-t".into());
    args.push(format!("{duration:.6}"));
    args.push("-movflags".into());
    args.push("+faststart".into());
    args.push("-f".into());
    args.push("mp4".into());
    args.push(film.display().to_string());

    let finished = process::run("ffmpeg", &args).await?;
    if !finished.ok() {
        return Err(failed(format!(
            "ffmpeg could not compose segment {}: {}",
            segment.index,
            finished.tail()
        )));
    }
    Ok(())
}

/// Render one segment to `output`: the film encode, then the music bed with its sidechain duck.
pub async fn render_one(
    segment: &Segment,
    settings: &Settings,
    quality: Quality,
    config: &Config,
    output: &Path,
) -> Result<(), CapabilityError> {
    let film = config
        .work_dir
        .join(format!("segment-{}-film.mp4", segment.index));
    encode_film(segment, settings, quality, config, &film).await?;

    let music_clip = segment.edl.single_clip(TrackKind::Music);
    if let Some(clip) = music_clip {
        let bed_json = json!({
            "url": clip.source,
            "gain_db": linear_to_db(clip.volume),
            "duck_db": clip.duck_db.unwrap_or(-12.0),
            "fade_in_s": ticks_to_seconds(clip.fade_in_ticks),
            "fade_out_s": ticks_to_seconds(clip.fade_out_ticks),
        });
        let bed = music::MusicBed::parse(&bed_json, &config.work_dir)?;
        // No voice-over level: this bed is built from the clip's absolute knobs only
        // (`gain_db` from `volume`, `duck_db`, the fades). The timeline contract parses no
        // `music_offset_lu` or `duck_open_lu_below_vo`, so `mix_args` takes its documented
        // absolute fallback instead of deriving gain/threshold from a measured narration level.
        // Loudness is measured once, on the joined film, by the final master pass in
        // `timeline::audio` — never per segment.
        let args = music::mix_args(&film, &bed, segment.seconds(), None, output);
        let finished = process::run("ffmpeg", &args).await?;
        if !finished.ok() {
            return Err(failed(format!(
                "ffmpeg could not mix the music bed for segment {}: {}",
                segment.index,
                finished.tail()
            )));
        }
    } else {
        std::fs::copy(&film, output).map_err(|error| {
            failed(format!(
                "cannot move segment {} into place at {output:?}: {error}",
                segment.index
            ))
        })?;
    }
    let bytes = std::fs::metadata(output)
        .map_err(|error| failed(format!("segment {} wrote no file: {error}", segment.index)))?;
    if bytes.len() == 0 {
        return Err(failed(format!(
            "segment {} wrote an empty file",
            segment.index
        )));
    }
    Ok(())
}

/// Linear gain as dB; 0.0 linear is silence.
fn linear_to_db(volume: f64) -> f64 {
    if volume <= 0.0 {
        -120.0
    } else {
        20.0 * volume.log10()
    }
}

/// A transition's declared duration as seconds, for tests and callers.
pub fn transition_seconds(transition: &Transition) -> f64 {
    ticks_to_seconds(transition.duration_ticks)
}

/// The segment artefact name the executor writes.
pub fn segment_name(index: u32) -> String {
    format!("segment-{index}.mp4")
}

/// The work-dir path of a segment intermediate.
pub fn work_segment(work_dir: &Path, index: u32) -> PathBuf {
    work_dir.join(segment_name(index))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Settings {
        Settings::default()
    }

    /// The preview encoder caps the picture at 960 wide and keeps the aspect.
    #[test]
    fn preview_caps_the_picture() {
        let encoder = Encoder::for_quality(&settings(), Quality::Preview);
        assert_eq!(encoder.width, 960);
        assert_eq!(encoder.height, 540);
        assert_eq!(encoder.crf, 28);
    }
}
