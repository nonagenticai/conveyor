//! The cross-segment transition join: when a segment declares `transition_in`, the stream-copy
//! concat cannot express the overlap, so the segments are re-encoded in two passes — picture by
//! `xfade` (a hard `concat` where a segment declares no transition), then audio by `acrossfade`
//! (a hard `concat` elsewhere) muxed onto it. The two-pass shape matches `ffmpeg::compile`: on
//! ffmpeg 4.4 an `acrossfade` in the same filtergraph as an `xfade` corrupts the transition.

use std::path::{Path, PathBuf};

use super::plan::{Plan, Settings, ticks_to_seconds};
use super::segment::{Encoder, Quality};
use crate::common::{CapabilityError, process};

fn failed(message: impl Into<String>) -> CapabilityError {
    CapabilityError::Failed(message.into())
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

/// The video half of the transition join: one re-encoding pass over the parts, joined by `xfade`
/// at each declared `transition_in` and by a hard `concat` cut where a segment declares none.
fn video_args(
    plan: &Plan,
    parts: &[PathBuf],
    settings: &Settings,
    quality: Quality,
    output: &Path,
) -> Vec<String> {
    let encoder = Encoder::for_quality(settings, quality);
    let mut args = strings(&["-y", "-hide_banner", "-loglevel", "error"]);
    for part in parts {
        args.push("-i".to_string());
        args.push(part.display().to_string());
    }
    let mut graph: Vec<String> = Vec::new();
    let mut video = "[0:v]".to_string();
    let mut length = plan.segments[0].seconds();
    for (index, segment) in plan
        .segments
        .iter()
        .enumerate()
        .skip(1)
        .take(parts.len().saturating_sub(1))
    {
        let overlap = segment
            .transition_in
            .as_ref()
            .map(|transition| ticks_to_seconds(transition.duration_ticks))
            .unwrap_or(0.0);
        // Both `xfade` and `concat` require matching link timebases; normalize both operands so a
        // cut join beside a transition does not fail on a microsecond-vs-stream mismatch.
        graph.push(format!("[{index}:v]settb=AVTB[p{index}]"));
        graph.push(format!("{video}settb=AVTB[l{index}]"));
        if let Some(transition) = &segment.transition_in {
            let offset = (length - overlap).max(0.0);
            graph.push(format!(
                "[l{index}][p{index}]xfade=transition={}:duration={overlap:.6}:offset={offset:.6}[v{index}]",
                transition.xfade_name()
            ));
        } else {
            graph.push(format!("[l{index}][p{index}]concat=n=2:v=1:a=0[v{index}]"));
        }
        video = format!("[v{index}]");
        length += segment.seconds() - overlap;
    }
    args.push("-filter_complex".to_string());
    args.push(graph.join(";"));
    args.push("-map".to_string());
    args.push(video);
    args.push("-an".to_string());
    args.extend(strings(&["-c:v", "libx264", "-preset", "veryfast", "-crf"]));
    args.push(encoder.crf.to_string());
    args.extend(strings(&["-pix_fmt", "yuv420p", "-r"]));
    args.push(settings.fps.to_string());
    args.extend(strings(&["-movflags", "+faststart", "-f", "mp4"]));
    args.push(output.display().to_string());
    args
}

/// The audio half of the transition join: the parts' audio crossfaded by `acrossfade` at each
/// declared transition and hard-joined by `concat` elsewhere, muxed onto the video-joined film
/// with the picture stream copied.
fn audio_args(
    plan: &Plan,
    parts: &[PathBuf],
    settings: &Settings,
    quality: Quality,
    video: &Path,
    output: &Path,
) -> Vec<String> {
    let encoder = Encoder::for_quality(settings, quality);
    let mut args = strings(&["-y", "-hide_banner", "-loglevel", "error", "-i"]);
    args.push(video.display().to_string());
    for part in parts {
        args.push("-i".to_string());
        args.push(part.display().to_string());
    }
    let mut graph: Vec<String> = Vec::new();
    let mut audio = "[1:a]".to_string();
    for (index, segment) in plan
        .segments
        .iter()
        .enumerate()
        .skip(1)
        .take(parts.len().saturating_sub(1))
    {
        let next = format!("[a{index}]");
        match &segment.transition_in {
            Some(transition) => {
                let overlap = ticks_to_seconds(transition.duration_ticks);
                graph.push(format!(
                    "{audio}[{}:a]acrossfade=d={overlap:.6}:c1=tri:c2=tri{next}",
                    index + 1
                ));
            }
            None => {
                graph.push(format!("{audio}[{}:a]concat=n=2:v=0:a=1{next}", index + 1));
            }
        }
        audio = next;
    }
    args.push("-filter_complex".to_string());
    args.push(graph.join(";"));
    args.push("-map".to_string());
    args.push("0:v".to_string());
    args.push("-map".to_string());
    args.push(audio);
    args.extend(strings(&["-c:v", "copy", "-c:a", "aac", "-b:a"]));
    args.push(encoder.audio_bitrate.to_string());
    args.extend(strings(&["-ar"]));
    args.push(settings.sample_rate.to_string());
    args.extend(strings(&[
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

/// Join `parts` in order into `output`, overlapping consecutive segments by each segment's
/// declared `transition_in` duration. The caller has already validated the plan and rendered
/// every part with identical encoder settings.
pub async fn join(
    plan: &Plan,
    parts: &[PathBuf],
    settings: &Settings,
    quality: Quality,
    work_dir: &Path,
    output: &Path,
) -> Result<(), CapabilityError> {
    if parts.is_empty() {
        return Err(failed("the transition join has no segments to join"));
    }
    if parts.len() != plan.segments.len() {
        return Err(failed(format!(
            "the transition join received {} parts for {} plan segments",
            parts.len(),
            plan.segments.len()
        )));
    }
    let video = work_dir.join("timeline-join-video.mp4");
    let finished = process::run(
        "ffmpeg",
        &video_args(plan, parts, settings, quality, &video),
    )
    .await?;
    if !finished.ok() {
        return Err(failed(format!(
            "ffmpeg could not join the segments with transitions: {}",
            finished.tail()
        )));
    }
    let finished = process::run(
        "ffmpeg",
        &audio_args(plan, parts, settings, quality, &video, output),
    )
    .await?;
    let _ = std::fs::remove_file(&video);
    if !finished.ok() {
        return Err(failed(format!(
            "ffmpeg could not crossfade the joined audio: {}",
            finished.tail()
        )));
    }
    let bytes = std::fs::metadata(output)
        .map_err(|error| failed(format!("the join wrote no file at {output:?}: {error}")))?;
    if bytes.len() == 0 {
        return Err(failed("the join wrote an empty film"));
    }
    Ok(())
}
