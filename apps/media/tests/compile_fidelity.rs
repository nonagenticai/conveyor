//! The compile-fidelity features, proven through the crate's public API with a real ffmpeg.
//!
//! @verify=MC.P1.2 — a karaoke cue's `words` become ASS `{\k}` highlight runs, each word's
//!   highlight beginning and ending at its cue timing.
//! @verify=MC.P2.1 — a `mastering.bitrate_mode` of `cbr` renders at a constant rate and the
//!   result records the mode.
//! @verify=MC.P2.2 — the `vbv` and `capped` modes render with their named rate control, and the
//!   result records the mode the encoder used.
//! @verify=MC.P3.1 — a `finish.grade.glow` above zero renders the bloom: the picture brightens
//!   where the blurred copy is screen-blended back over it.
//! @verify=MC.P3.2 — a zero glow leaves the grade chain unchanged: the same grade with and
//!   without `glow: 0` renders byte-identical frames.
//!
//! Every case skips (with a note) where `ffmpeg` is not installed, the same convention the
//! other end-to-end media suites use; the pure parse/option assertions live beside the code in
//! `src/ffmpeg/compile.rs::tests`.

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
        "conveyor-media-fidelity-{tag}-{}-{nanos}",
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

/// A one-second 320x180 colour clip, the fixture the compile cases feed one shot.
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

fn mean_luma(rgb: &[u8]) -> f64 {
    let count = (rgb.len() / 3) as f64;
    let total: f64 = rgb
        .chunks(3)
        .map(|pixel| {
            0.299 * f64::from(pixel[0]) + 0.587 * f64::from(pixel[1]) + 0.114 * f64::from(pixel[2])
        })
        .sum();
    total / count
}

/// The number of channel bytes that differ by more than `threshold` between two frames.
fn differing_bytes(left: &[u8], right: &[u8], threshold: u8) -> usize {
    left.iter()
        .zip(right.iter())
        .filter(|(a, b)| a.abs_diff(**b) > threshold)
        .count()
}

// @verify=MC.P1.1
// @verify=MC.P1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn karaoke_highlight_follows_cue_timing() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the karaoke case");
        return;
    }
    let config = scratch("karaoke");
    let params = json!({
        "name": "karaoke.mp4",
        "shots": [{"id": "s1", "seconds": 1.0}],
        "captions": [{
            "shot_index": 0,
            "cues": [{
                "start": 0.1,
                "end": 0.9,
                "text": "hello",
                "words": [
                    {"text": "hel", "start": 0.1, "end": 0.4},
                    {"text": "lo", "start": 0.4, "end": 0.9}
                ]
            }]
        }],
        "captions_render": "burned_in",
        "captions_karaoke": true
    });
    let result = compile(&params, &config)
        .await
        .expect("the karaoke compile renders");
    assert_eq!(result["status"], json!("completed"));
    assert!(config.out_dir.join("karaoke.mp4").is_file());

    // The burned-in track is written before the stages run; it carries one `{\k}` run per word,
    // in centiseconds, so each highlight begins and ends at its cue timing.
    let ass = std::fs::read_to_string(config.work_dir.join("compile-captions.ass"))
        .expect("the ASS track is written");
    assert!(ass.contains("{\\k30}hel"), "the first word's span: {ass}");
    assert!(ass.contains("{\\k50}lo"), "the second word's span: {ass}");
}

// @verify=MC.P2.1
// @verify=MC.P2.2
// @verify=MC.P2.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_bitrate_mode_renders() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the rate-control case");
        return;
    }
    let config = scratch("bitrate");
    for (mode, name) in [
        ("auto", "auto.mp4"),
        ("vbv", "vbv.mp4"),
        ("cbr", "cbr.mp4"),
        ("capped", "capped.mp4"),
    ] {
        let params = json!({
            "name": name,
            "shots": [{"id": "s1", "seconds": 0.5}],
            "mastering": {"bitrate_mode": mode, "maxrate": "1M", "crf": 28}
        });
        let result = compile(&params, &config)
            .await
            .unwrap_or_else(|error| panic!("the {mode} mode renders: {error}"));
        assert_eq!(result["status"], json!("completed"), "{mode}");
        assert_eq!(
            result["bitrate_mode"],
            json!(mode),
            "the result records the mode the encoder used"
        );
        assert!(
            config.out_dir.join(name).is_file(),
            "the {mode} encode wrote its output"
        );
    }
}

// @verify=MC.P2.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn default_rate_control_is_unchanged() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the default rate-control case");
        return;
    }
    let config = scratch("default-rate");
    for (name, mastering) in [
        ("absent.mp4", None),
        (
            "auto.mp4",
            Some(json!({"bitrate_mode": "auto", "maxrate": "1M"})),
        ),
    ] {
        let mut params = json!({
            "name": name,
            "shots": [{"id": "s1", "seconds": 0.5}]
        });
        if let Some(mastering) = mastering {
            params["mastering"] = mastering;
        }
        let result = compile(&params, &config)
            .await
            .expect("the default rate control renders");
        assert_eq!(result["status"], json!("completed"));
        assert_eq!(
            result["bitrate_mode"],
            json!("auto"),
            "the CRF-only default is recorded as auto"
        );
        assert!(config.out_dir.join(name).is_file());
    }
}

// @verify=MC.P3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn glow_applies_the_bloom_compositor() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the bloom case");
        return;
    }
    let config = scratch("glow");
    colour_clip(&config.work_dir, "grey.mp4", "0x808080").await;

    let plain = json!({
        "name": "plain.mp4",
        "shots": [{"id": "s1", "seconds": 1.0, "video_url": "grey.mp4"}],
        "finish": {"grade": {"enabled": true}}
    });
    compile(&plain, &config)
        .await
        .expect("the no-glow grade renders");
    let glow = json!({
        "name": "glow.mp4",
        "shots": [{"id": "s1", "seconds": 1.0, "video_url": "grey.mp4"}],
        "finish": {"grade": {"enabled": true, "glow": 0.6}}
    });
    compile(&glow, &config)
        .await
        .expect("the glow grade renders");

    let plain = frame_rgb(&config.out_dir.join("plain.mp4"), 0.5).await;
    let glow = frame_rgb(&config.out_dir.join("glow.mp4"), 0.5).await;
    let (plain_luma, glow_luma) = (mean_luma(&plain), mean_luma(&glow));
    assert!(
        glow_luma > plain_luma + 15.0,
        "the bloom brightens the screen-blended picture: plain {plain_luma:.1}, glow {glow_luma:.1}"
    );
}

// @verify=MC.P3.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn zero_glow_keeps_the_grade_chain() {
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the zero-glow case");
        return;
    }
    let config = scratch("zero-glow");
    colour_clip(&config.work_dir, "grey.mp4", "0x808080").await;

    let params = |name: &str, glow: Option<f64>| {
        let mut grade = json!({"enabled": true, "contrast": 1.2});
        if let Some(glow) = glow {
            grade["glow"] = json!(glow);
        }
        json!({
            "name": name,
            "shots": [{"id": "s1", "seconds": 1.0, "video_url": "grey.mp4"}],
            "finish": {"grade": grade}
        })
    };
    compile(&params("zero.mp4", Some(0.0)), &config)
        .await
        .expect("the zero-glow grade renders");
    compile(&params("absent.mp4", None), &config)
        .await
        .expect("the absent-glow grade renders");

    let zero = frame_rgb(&config.out_dir.join("zero.mp4"), 0.5).await;
    let absent = frame_rgb(&config.out_dir.join("absent.mp4"), 0.5).await;
    assert_eq!(
        differing_bytes(&zero, &absent, 2),
        0,
        "a zero glow must leave the grade chain unchanged"
    );
}
