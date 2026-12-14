//! Composition and source mapping, proven through the crate's public API with a real ffmpeg.
//!
//! @verify=MED.P4.1 — cursor and focus tracks render, an alpha overlay clip composites per its
//!   transform and opacity, split screen renders, and a transition is present at the join.
//! @verify=MED.P4.2 — `fit=scroll` pans a tall source, `clip_anchor=end` shows the settled tail,
//!   both retimers render their shot, and the request's tags and delivery colourspace are written
//!   into the container.
//! @verify=MED.P6.1 — `fit=contain` letterboxes a 4:3 source inside a 16:9 frame and `fit=cover`
//!   fills it by cropping, neither distorted nor left at the source's dimensions.
//!
//! Frame probes decode one RGB24 frame out of the delivered film and read the pixel the branch
//! must have produced; container tags and cadence are read back with ffprobe.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::common::{Config, process};
use conveyor_media::ffmpeg::compile::compile;
use serde_json::json;

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-media-composition-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(base.join("work")).expect("create the work directory");
    std::fs::create_dir_all(base.join("out")).expect("create the out directory");
    Config {
        service: "conveyor-media-test".to_owned(),
        work_dir: base.join("work"),
        out_dir: base.join("out"),
    }
}

async fn run(args: Vec<String>) {
    let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
    assert!(finished.ok(), "ffmpeg: {}", finished.tail());
}

async fn colour_clip(directory: &Path, name: &str, colour: &str) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        &format!("color=c={colour}:s=320x180:d=1:r=30"),
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// A two-second clip whose first second is red and whose last second is blue: the settled-tail
/// fixture for `clip_anchor=end`.
async fn red_then_blue(directory: &Path, name: &str) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=c=red:s=320x180:d=1:r=30",
        "-f",
        "lavfi",
        "-i",
        "color=c=blue:s=320x180:d=1:r=30",
        "-filter_complex",
        "[0:v][1:v]concat=n=2:v=1:a=0",
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// A one-second 320x180 clip: red on the left half, blue on the right. The vertical boundary is
/// the feature a focus punch-in must move.
async fn red_and_blue_halves(directory: &Path, name: &str) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=c=red:s=160x180:d=1:r=30",
        "-f",
        "lavfi",
        "-i",
        "color=c=blue:s=160x180:d=1:r=30",
        "-filter_complex",
        "[0:v][1:v]hstack",
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// A 160x90 VP9 WebM with a real alpha channel: opaque green on the left half, transparent on
/// the right. The container reports `pix_fmt=yuv420p` and `alpha_mode=1` with the alpha plane in
/// side data, exactly the producer's shape.
async fn green_alpha_overlay(directory: &Path, name: &str) {
    let png = directory.join("overlay-source.png");
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=c=black:s=160x90,format=rgba",
        "-vf",
        "geq=r=0:g=255:b=0:a='if(lt(X,80),255,0)'",
        "-frames:v",
        "1",
        &png.display().to_string(),
    ]))
    .await;
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-i",
        &png.display().to_string(),
        "-c:v",
        "libvpx-vp9",
        "-pix_fmt",
        "yuva420p",
        "-auto-alt-ref",
        "0",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// A 320x640 still: red for the first 100 rows, green for 100..200, blue below — the vertical
/// bands a scroll pan must reveal in order.
async fn tall_bands(directory: &Path, name: &str) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=c=red:s=320x640",
        "-vf",
        "drawbox=x=0:y=100:w=320:h=100:color=green:t=fill,\
         drawbox=x=0:y=200:w=320:h=440:color=blue:t=fill",
        "-frames:v",
        "1",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// A 320x240 (4:3) green still.
async fn green_four_by_three(directory: &Path, name: &str) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=c=green:s=320x240",
        "-frames:v",
        "1",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

async fn frame_rgb(path: &Path, at_seconds: f64) -> Vec<u8> {
    let finished = process::run(
        "ffmpeg",
        &strings(&[
            "-hide_banner",
            "-loglevel",
            "error",
            "-ss",
            &format!("{at_seconds:.3}"),
            "-i",
            &path.display().to_string(),
            "-frames:v",
            "1",
            "-an",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "-",
        ]),
    )
    .await
    .expect("ffmpeg runs");
    assert!(finished.ok(), "decoding a frame: {}", finished.tail());
    assert!(
        finished.stdout.len() >= 320 * 180 * 3,
        "a 320x180 rgb24 frame decodes to at least {} bytes, got {}",
        320 * 180 * 3,
        finished.stdout.len()
    );
    finished.stdout
}

/// One pixel of a 320-wide RGB24 frame.
fn pixel(rgb: &[u8], x: usize, y: usize) -> (u8, u8, u8) {
    let offset = (y * 320 + x) * 3;
    (rgb[offset], rgb[offset + 1], rgb[offset + 2])
}

fn is_red(pixel: (u8, u8, u8)) -> bool {
    pixel.0 > 140 && pixel.1 < 90 && pixel.2 < 90
}

fn is_green(pixel: (u8, u8, u8)) -> bool {
    pixel.1 > 100 && pixel.0 < 90 && pixel.2 < 90
}

fn is_blue(pixel: (u8, u8, u8)) -> bool {
    pixel.2 > 140 && pixel.0 < 90 && pixel.1 < 90
}

/// The brand amber the cursor and callout compositors draw (`#F5A623`).
fn is_amber(pixel: (u8, u8, u8)) -> bool {
    pixel.0 > 150 && (90..=210).contains(&pixel.1) && pixel.2 < 100
}

/// A green/blue blend: the 0.5-opacity green overlay composited over the blue shot.
fn is_teal(pixel: (u8, u8, u8)) -> bool {
    pixel.1 > 60 && pixel.2 > 60 && pixel.0 < 90
}

fn count_in(
    rgb: &[u8],
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    test: fn((u8, u8, u8)) -> bool,
) -> usize {
    let mut count = 0;
    for y in y0..y1.min(180) {
        for x in x0..x1.min(320) {
            if test(pixel(rgb, x, y)) {
                count += 1;
            }
        }
    }
    count
}

/// The number of channel bytes that differ by more than `threshold` between two frames.
fn differing_bytes(left: &[u8], right: &[u8], threshold: u8) -> usize {
    left.iter()
        .zip(right.iter())
        .filter(|(a, b)| a.abs_diff(**b) > threshold)
        .count()
}

async fn ffprobe_line(path: &Path, args: &[&str]) -> String {
    let mut all = strings(args);
    all.push(path.display().to_string());
    let finished = process::run("ffprobe", &all).await.expect("ffprobe runs");
    assert!(finished.ok(), "probing {path:?}: {}", finished.tail());
    String::from_utf8_lossy(&finished.stdout).trim().to_string()
}

// @verify=MED.P4.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tracks_overlays_split_and_transitions_render() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("tracks-overlays");
    red_and_blue_halves(&config.work_dir, "halves.mp4").await;
    colour_clip(&config.work_dir, "red.mp4", "red").await;
    colour_clip(&config.work_dir, "blue.mp4", "blue").await;
    green_alpha_overlay(&config.work_dir, "green.webm").await;

    let params = json!({
        "name": "tracks-overlays.mp4",
        "width": 320,
        "height": 180,
        "cadence": 30,
        "shots": [
            {
                "id": "tracks",
                "seconds": 1.0,
                "video_url": "halves.mp4",
                "cursor_track": [
                    {"t": 0.0, "x": 80, "y": 90},
                    {"t": 0.8, "x": 240, "y": 90, "click": true}
                ],
                "focus_track": [{"t": 0.15, "bbox": [0, 0, 160, 180]}]
            },
            {
                "id": "overlay",
                "seconds": 1.0,
                "video_url": "blue.mp4",
                "overlay_clips": [{
                    "url": "green.webm",
                    "start_seconds": 0.2,
                    "duration_seconds": 0.6,
                    "opacity": 0.5,
                    "scale": "fit",
                    "x": "0",
                    "y": "0"
                }]
            },
            {
                "id": "split",
                "seconds": 0.5,
                "video_url": "red.mp4",
                "split": {"layout": "h", "second_source_url": "blue.mp4"}
            },
            {
                "id": "joined",
                "seconds": 1.0,
                "video_url": "blue.mp4",
                "transition": {"type": "fade", "duration": 0.5}
            }
        ]
    });
    let result = compile(&params, &config)
        .await
        .expect("tracks, overlays, split and transition render");
    assert_eq!(result["status"], json!("completed"));
    assert_eq!(
        result["duration_seconds"],
        json!(3.0),
        "1 + 1 + 0.5 + 1 seconds minus the 0.5s xfade overlap"
    );

    let output = config.out_dir.join("tracks-overlays.mp4");

    // ── cursor track: the disc eases from the first keyframe toward the second ────────────────
    let early = frame_rgb(&output, 0.1).await;
    let late = frame_rgb(&output, 0.7).await;
    let early_cursor = count_in(&early, 70, 78, 105, 104, is_amber);
    let late_cursor = count_in(&late, 215, 78, 252, 104, is_amber);
    eprintln!("cursor amber pixels: t=0.1 {early_cursor}, t=0.7 {late_cursor}");
    assert!(
        early_cursor > 10,
        "the cursor disc draws at the first keyframe (found {early_cursor})"
    );
    assert!(
        late_cursor > 5,
        "the cursor has eased toward the second keyframe (found {late_cursor})"
    );

    // ── focus track: the punch-in magnifies the left half, then eases back out ────────────────
    let zoomed = frame_rgb(&output, 0.5).await;
    let settled = frame_rgb(&output, 0.9).await;
    let boundary_before = pixel(&early, 200, 40);
    let boundary_zoomed = pixel(&zoomed, 200, 40);
    let boundary_after = pixel(&settled, 200, 40);
    eprintln!(
        "focus boundary at x=200: before {boundary_before:?}, zoomed {boundary_zoomed:?}, after \
         {boundary_after:?}"
    );
    assert!(
        is_blue(boundary_before),
        "before the punch-in the source boundary sits at the canvas centre: {boundary_before:?}"
    );
    assert!(
        is_red(boundary_zoomed),
        "the punch-in magnifies the focused left half past x=200: {boundary_zoomed:?}"
    );
    assert!(
        is_blue(boundary_after),
        "the punch-in eases back out by the shot's end: {boundary_after:?}"
    );

    // ── overlay clip: two regions, the graphic's alpha and the 0.5 opacity ────────────────────
    let overlaid = frame_rgb(&output, 1.5).await;
    let before_overlay = frame_rgb(&output, 1.1).await;
    let after_overlay = frame_rgb(&output, 1.9).await;
    let inside = pixel(&overlaid, 80, 90);
    let transparent = pixel(&overlaid, 240, 90);
    eprintln!("overlay: inside {inside:?}, transparent {transparent:?}");
    assert!(
        is_teal(inside),
        "the 0.5-opacity green graphic composites over the blue shot: {inside:?}"
    );
    assert!(
        is_blue(transparent),
        "the graphic's transparent half leaves the shot untouched: {transparent:?}"
    );
    assert!(
        is_blue(pixel(&before_overlay, 80, 90)),
        "the overlay is absent before its start"
    );
    assert!(
        is_blue(pixel(&after_overlay, 80, 90)),
        "the overlay is gone after its declared duration"
    );

    // ── split screen: the primary fills the left half, the second source the right ────────────
    let split_frame = frame_rgb(&output, 2.1).await;
    let left = pixel(&split_frame, 80, 90);
    let right = pixel(&split_frame, 240, 90);
    eprintln!("split frame: left {left:?}, right {right:?}");
    assert!(
        is_red(left),
        "the primary source fills the left half: {left:?}"
    );
    assert!(
        is_blue(right),
        "the second source fills the right half: {right:?}"
    );

    // ── transition: the join blends both shots, and later only the second remains ─────────────
    let joined = frame_rgb(&output, 2.25).await;
    let blended = pixel(&joined, 80, 90);
    eprintln!("transition frame at 2.25s: {blended:?}");
    assert!(
        blended.0 > 30 && blended.2 > 30,
        "a fade join must blend the split shot's red and the incoming blue: {blended:?}"
    );
    assert!(
        differing_bytes(&split_frame, &joined, 24) > 20_000,
        "the transition frame must differ from the pre-join frame"
    );
    assert!(
        is_blue(pixel(&frame_rgb(&output, 2.7).await, 80, 90)),
        "after the transition only the second (blue) shot remains"
    );
}

// @verify=MED.P4.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scroll_anchor_retime_and_tags_apply() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("scroll-anchor");
    tall_bands(&config.work_dir, "tall.png").await;
    red_then_blue(&config.work_dir, "settled.mp4").await;
    colour_clip(&config.work_dir, "green.mp4", "green").await;

    let params = json!({
        "name": "composition.mp4",
        "width": 320,
        "height": 180,
        "cadence": 30,
        "tags": {"look": "warm", "studio": "conveyor"},
        "mastering": {"colorspace": "bt709"},
        "shots": [
            {"id": "s0", "seconds": 0.5, "image_url": "tall.png", "fit": "scroll"},
            {"id": "s1", "seconds": 0.5, "video_url": "settled.mp4", "clip_anchor": "end"},
            {"id": "s2", "seconds": 0.5, "video_url": "green.mp4",
             "target_fps": 29.97, "retime": "motion"},
            {"id": "s3", "seconds": 0.5, "video_url": "green.mp4",
             "target_fps": 29.97, "retime": "budget"}
        ]
    });
    let result = compile(&params, &config)
        .await
        .expect("scroll, anchor, retimers and tags render");
    assert_eq!(result["status"], json!("completed"));
    assert_eq!(result["duration_seconds"], json!(2.0));
    assert_eq!(result["fps"], json!(30), "the declared 29.97 snaps to 30");

    let output = config.out_dir.join("composition.mp4");
    assert!(output.is_file(), "the composed film lands in out_dir");

    // fit=scroll pans down the tall source: the top band is red early and green later.
    let early = frame_rgb(&output, 0.05).await;
    let late = frame_rgb(&output, 0.45).await;
    let early_top = pixel(&early, 160, 5);
    let late_top = pixel(&late, 160, 5);
    eprintln!("scroll: t=0.05 {early_top:?}, t=0.45 {late_top:?}");
    assert!(
        is_red(early_top),
        "the scroll starts at the source's top band: {early_top:?}"
    );
    assert!(
        is_green(late_top),
        "the scroll has panned into the next band by the shot's end: {late_top:?}"
    );

    // clip_anchor=end shows the settled tail (blue), not the source's head (red).
    let tail = frame_rgb(&output, 0.75).await;
    let tail_pixel = pixel(&tail, 160, 90);
    eprintln!("anchor=end frame: {tail_pixel:?}");
    assert!(
        is_blue(tail_pixel),
        "clip_anchor=end must show the source's last half-second: {tail_pixel:?}"
    );

    // Both retimers deliver their shot at its slot.
    assert!(
        is_green(pixel(&frame_rgb(&output, 1.25).await, 160, 90)),
        "the retime=motion shot renders at its slot"
    );
    assert!(
        is_green(pixel(&frame_rgb(&output, 1.75).await, 160, 90)),
        "the retime=budget shot renders at its slot"
    );

    // The container carries the request's tags and the delivery colourspace.
    let tags = ffprobe_line(
        &output,
        &[
            "-v",
            "error",
            "-show_entries",
            "format_tags=look,studio",
            "-of",
            "default=noprint_wrappers=1",
        ],
    )
    .await;
    eprintln!("container tags: {tags:?}");
    assert!(
        tags.contains("look=warm"),
        "the `look` tag is written: {tags:?}"
    );
    assert!(
        tags.contains("studio=conveyor"),
        "the `studio` tag is written: {tags:?}"
    );
    let colour = ffprobe_line(
        &output,
        &[
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=color_space",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
        ],
    )
    .await;
    assert_eq!(colour, "bt709", "the delivery colourspace is written");

    // The retimed timeline keeps the master cadence: 2.0s at 30 fps.
    let frames: usize = ffprobe_line(
        &output,
        &[
            "-v",
            "error",
            "-count_frames",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=nb_read_frames",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
        ],
    )
    .await
    .parse()
    .expect("ffprobe reports a frame count");
    eprintln!("composition frame count: {frames}");
    assert!(
        (58..=62).contains(&frames),
        "the 2.0s film at 30 fps carries ~60 frames, got {frames}"
    );
}

// @verify=MED.P6.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn contain_and_cover_map_the_source_into_the_frame() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("contain-cover");
    green_four_by_three(&config.work_dir, "source.png").await;

    let params = json!({
        "name": "fit.mp4",
        "width": 320,
        "height": 180,
        "shots": [
            {"id": "s0", "seconds": 0.5, "image_url": "source.png", "fit": "contain"},
            {"id": "s1", "seconds": 0.5, "image_url": "source.png", "fit": "cover"}
        ]
    });
    let result = compile(&params, &config).await.expect("both fits render");
    assert_eq!(result["status"], json!("completed"));
    assert_eq!(result["width"], json!(320));
    assert_eq!(result["height"], json!(180));
    let output = config.out_dir.join("fit.mp4");

    // contain: the 4:3 source is fitted by height and pillarboxed inside the 16:9 frame.
    let contain = frame_rgb(&output, 0.2).await;
    let pad = pixel(&contain, 10, 90);
    let picture = pixel(&contain, 160, 90);
    eprintln!("contain: pad {pad:?}, picture {picture:?}");
    assert!(
        pad.0 < 40 && pad.1 < 70 && pad.2 > 40,
        "the contain shot's pillarbox is the brand navy, not the source: {pad:?}"
    );
    assert!(
        is_green(picture),
        "the contain shot's picture is the undistorted source: {picture:?}"
    );

    // cover: the source is scaled and cropped to fill the whole frame; no pad survives.
    let cover = frame_rgb(&output, 0.7).await;
    for (x, y) in [(10, 10), (160, 90), (310, 170)] {
        let sample = pixel(&cover, x, y);
        assert!(
            is_green(sample),
            "the cover shot fills the frame at ({x},{y}): {sample:?}"
        );
    }

    let dimensions = ffprobe_line(
        &output,
        &[
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height",
            "-of",
            "csv=p=0",
        ],
    )
    .await;
    assert_eq!(
        dimensions, "320,180",
        "the delivered frame is the plan's 16:9 canvas, not the source's 4:3"
    );
}
