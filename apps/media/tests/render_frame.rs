//! The composed preview frame, proven end to end with real ffmpeg (M5V W6).
//!
//! @verify=M5V.3 — a preview request at a given time returns a composed frame of two video clips
//!   and an overlay, within ±1 frame and the declared colour tolerance. The timeline is two
//!   1-second clips (red, then green) with a centred blue overlay from 0.5 s to 1.5 s; the request
//!   is at the cut (1.0 s). The composed window is the request ±1 frame, so frame 0 shows the red
//!   clip and frame 2 the green clip, both with the blue overlay. Each sample is measured against
//!   its source colour with the declared CIEDE2000 tolerance (`≤ 3.0`).
//!
//! ffmpeg is the executor's own tool; where the runner has no ffmpeg the case says so and skips,
//! exactly as the timeline render suite does.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::common::{Config, process};
use conveyor_media::timeline::plan::{
    CaptionMode, Clip, Edl, Plan, Segment, Settings, Speed, Track, TrackKind, Transform,
};
use conveyor_media::timeline::preview;

fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-frame-{tag}-{}-{nanos}",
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

/// A one-colour clip of `seconds`, no audio, at the project shape.
///
/// Colour names are ffmpeg's X11 table: `lime` is the pure primary (0,255,0) the cases assert,
/// while ffmpeg's `green` is X11's half-intensity (0,128,0). Name the pure primary explicitly:
/// the fixture must contain the colour the assertions declare, or the ΔE00 check measures the
/// fixture's own choice instead of the preview's fidelity.
async fn colour_clip(
    directory: &Path,
    name: &str,
    colour: &str,
    width: u32,
    height: u32,
    fps: u32,
    seconds: f64,
) {
    run(vec![
        "-y".to_owned(),
        "-hide_banner".to_owned(),
        "-loglevel".to_owned(),
        "error".to_owned(),
        "-f".to_owned(),
        "lavfi".to_owned(),
        "-i".to_owned(),
        format!("color=c={colour}:s={width}x{height}:d={seconds}:r={fps}"),
        "-c:v".to_owned(),
        "libx264".to_owned(),
        "-pix_fmt".to_owned(),
        "yuv420p".to_owned(),
        directory.join(name).display().to_string(),
    ])
    .await;
}

/// One frame of an MP4 as raw RGB24, at `width × height`.
async fn frame_rgb(path: &Path, at_seconds: f64, width: u32, height: u32) -> Vec<u8> {
    let finished = process::run(
        "ffmpeg",
        &[
            "-hide_banner",
            "-loglevel",
            "error",
            "-ss",
            &format!("{at_seconds:.6}"),
            "-i",
            &path.display().to_string(),
            "-frames:v",
            "1",
            "-pix_fmt",
            "rgb24",
            "-f",
            "rawvideo",
            "-",
        ]
        .iter()
        .map(|value| (*value).to_owned())
        .collect::<Vec<String>>(),
    )
    .await
    .expect("ffmpeg runs");
    assert!(finished.ok(), "extracting a frame: {}", finished.tail());
    assert_eq!(
        finished.stdout.len(),
        (width * height * 3) as usize,
        "a frame is exactly {width}×{height} RGB pixels"
    );
    finished.stdout
}

/// The mean sRGB of a square block, so one encoder artefact cannot fail the colour check.
fn mean_rgb(frame: &[u8], width: u32, x: u32, y: u32, size: u32) -> [u8; 3] {
    let mut sum = [0_u64; 3];
    let mut count = 0_u64;
    for dy in 0..size {
        for dx in 0..size {
            let offset = (((y + dy) * width + (x + dx)) * 3) as usize;
            for channel in 0..3 {
                sum[channel] += u64::from(frame[offset + channel]);
            }
            count += 1;
        }
    }
    [
        (sum[0] / count) as u8,
        (sum[1] / count) as u8,
        (sum[2] / count) as u8,
    ]
}

fn clip(source: &str, start_ticks: u64, source_ticks: u64) -> Clip {
    Clip {
        source: source.to_owned(),
        source_in_ticks: 0,
        source_out_ticks: Some(source_ticks),
        start_ticks,
        speed: Some(Speed { num: 1, den: 1 }),
        fit: None,
        transform: None,
        opacity: None,
        volume: 1.0,
        fade_in_ticks: 0,
        fade_out_ticks: 0,
        transition_in: None,
        duck_under: None,
        duck_db: None,
    }
}

/// The `@verify=M5V.3` case: two clips and an overlay compose within ±1 frame and ΔE00 ≤ 3.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_clips_and_an_overlay_compose_within_the_declared_tolerance() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("compose");
    colour_clip(&config.work_dir, "red.mp4", "red", 640, 360, 30, 1.0).await;
    colour_clip(&config.work_dir, "green.mp4", "lime", 640, 360, 30, 1.0).await;
    colour_clip(&config.work_dir, "blue.mp4", "blue", 640, 360, 30, 1.0).await;

    let settings = Settings {
        width: 640,
        height: 360,
        fps: 30,
        sample_rate: 48_000,
        name: None,
        caption_mode: CaptionMode::Cue,
        ..Settings::default()
    };
    // The request is the cut at 1.0 s; the window is the request ±1 frame (3 frames: 0.9667,
    // 1.0 and 1.0333 s).
    let (start, end) = preview::preview_window(90_000, None, 180_000, &settings).expect("window");
    assert_eq!((start, end), (87_000, 96_000));
    assert!(preview::within_one_frame(&settings, 90_000, start));
    assert!(preview::within_one_frame(&settings, 90_000, end - 3_000));

    let mut overlay = clip("blue.mp4", 45_000, 90_000);
    overlay.transform = Some(Transform {
        x: 0.0,
        y: 0.0,
        scale: 0.5,
        rotation_deg: 0.0,
    });
    let edl = Edl {
        tracks: vec![
            Track {
                kind: TrackKind::Video,
                muted: false,
                hidden: false,
                clips: vec![
                    clip("red.mp4", 0, 90_000),
                    clip("green.mp4", 90_000, 90_000),
                ],
            },
            Track {
                kind: TrackKind::Overlay,
                muted: false,
                hidden: false,
                clips: vec![overlay],
            },
        ],
        captions: vec![],
    };
    let segment = Segment {
        index: 0,
        start_ticks: start,
        end_ticks: end,
        key: Plan::segment_key(&settings, &edl).expect("key"),
        cached_input: None,
        transition_in: None,
        edl,
    };
    let output = config.out_dir.join("preview.mp4");
    let composed = preview::compose(&segment, &settings, &config, &output)
        .await
        .expect("the preview composes");
    assert_eq!(composed.picture_clips, 2, "two video clips contribute");
    assert_eq!(composed.overlay_clips, 1, "one overlay contributes");
    assert!(output.is_file(), "the preview lands in out_dir");

    // Frame 0 is the red clip with the blue overlay; frame 2 is the green clip with it. The
    // base sample is outside the overlay's centred 320×180 box; the overlay sample is its centre.
    let first = frame_rgb(&output, 0.0, 640, 360).await;
    let last = frame_rgb(&output, 2.0 / 30.0, 640, 360).await;
    let base_first = mean_rgb(&first, 640, 60, 160, 20);
    let base_last = mean_rgb(&last, 640, 60, 160, 20);
    let overlay_first = mean_rgb(&first, 640, 310, 170, 20);
    let overlay_last = mean_rgb(&last, 640, 310, 170, 20);

    eprintln!(
        "preview frame: first base {base_first:?}, last base {base_last:?}, overlay {overlay_first:?}/{overlay_last:?}"
    );
    assert!(
        preview::within_colour_tolerance([255, 0, 0], base_first),
        "the first frame's base is the red clip: {base_first:?} (ΔE00 {:.2})",
        preview::delta_e00(
            preview::rgb_to_lab([255, 0, 0]),
            preview::rgb_to_lab(base_first)
        )
    );
    assert!(
        preview::within_colour_tolerance([0, 255, 0], base_last),
        "the last frame's base is the green clip: {base_last:?} (ΔE00 {:.2})",
        preview::delta_e00(
            preview::rgb_to_lab([0, 255, 0]),
            preview::rgb_to_lab(base_last)
        )
    );
    for (label, sample) in [("first", overlay_first), ("last", overlay_last)] {
        assert!(
            preview::within_colour_tolerance([0, 0, 255], sample),
            "the {label} frame's overlay is blue: {sample:?} (ΔE00 {:.2})",
            preview::delta_e00(
                preview::rgb_to_lab([0, 0, 255]),
                preview::rgb_to_lab(sample)
            )
        );
    }
}

/// The same two clips without the overlay prove the cut itself (and that the base is not the
/// overlay written over a stale frame).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_cut_moves_the_base_picture_at_the_frame_boundary() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("cut");
    colour_clip(&config.work_dir, "red.mp4", "red", 320, 180, 30, 1.0).await;
    colour_clip(&config.work_dir, "green.mp4", "lime", 320, 180, 30, 1.0).await;
    let settings = Settings {
        width: 320,
        height: 180,
        fps: 30,
        sample_rate: 48_000,
        name: None,
        caption_mode: CaptionMode::Cue,
        ..Settings::default()
    };
    let edl = Edl {
        tracks: vec![Track {
            kind: TrackKind::Video,
            muted: false,
            hidden: false,
            clips: vec![
                clip("red.mp4", 0, 90_000),
                clip("green.mp4", 90_000, 90_000),
            ],
        }],
        captions: vec![],
    };
    let segment = Segment {
        index: 0,
        start_ticks: 87_000,
        end_ticks: 96_000,
        key: Plan::segment_key(&settings, &edl).expect("key"),
        cached_input: None,
        transition_in: None,
        edl,
    };
    let output = config.out_dir.join("cut.mp4");
    preview::compose(&segment, &settings, &config, &output)
        .await
        .expect("the preview composes");
    let first = frame_rgb(&output, 0.0, 320, 180).await;
    let last = frame_rgb(&output, 2.0 / 30.0, 320, 180).await;
    assert!(
        preview::within_colour_tolerance([255, 0, 0], mean_rgb(&first, 320, 20, 80, 20)),
        "the frame before the cut is red"
    );
    assert!(
        preview::within_colour_tolerance([0, 255, 0], mean_rgb(&last, 320, 20, 80, 20)),
        "the frame after the cut is green"
    );
}
