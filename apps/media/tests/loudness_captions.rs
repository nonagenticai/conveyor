//! The loudness master and the burned-in caption render, proven through the crate's public API
//! with a real ffmpeg.
//!
//! @verify=MED.P1.1 — a compile carrying `master_lufs: -14` masters the film to -14 LUFS within
//!   0.5 LU, and the result records the measured value under `mastered_lufs`.
//! @verify=MED.P5.1 — one real film masters to -14 LUFS with burned-in captions: a frame at a
//!   cue's window carries the cue's pixels, no subtitle stream exists, and the delivered file
//!   measures -14 LUFS within 0.5 LU.
//! @verify=U4.P3.2 — a rendered narration mix meets the loudness contract: integrated loudness
//!   -14 ±0.5 LUFS and true peak at most -1 dBTP.
//!
//! The integration loudness is measured with the same `loudnorm` filter the master applies, so
//! the assertion is the delivered file's own measurement, not the result document echoing itself.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::common::{Config, process};
use conveyor_media::ffmpeg::compile::compile;
use serde_json::{Value, json};

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-media-loudness-{tag}-{}-{nanos}",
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

/// A one-second colour clip carrying a 1 kHz tone at ordinary narration level, so the film has
/// a real integrated loudness for the master to land.
async fn narrated_clip(directory: &Path, name: &str, colour: &str) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        &format!("color=c={colour}:s=320x180:d=1:r=30"),
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=1000:duration=1:sample_rate=48000",
        "-af",
        "volume=6dB",
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        "-c:a",
        "aac",
        "-b:a",
        "128k",
        "-ar",
        "48000",
        "-ac",
        "2",
        "-shortest",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// The delivered file's integrated loudness and true peak, measured with the same `loudnorm`
/// first pass the master itself uses.
async fn measured_loudness(path: &Path) -> (f64, f64) {
    let finished = process::run(
        "ffmpeg",
        &strings(&[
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
        ]),
    )
    .await
    .expect("ffmpeg runs");
    assert!(finished.ok(), "measuring {path:?}: {}", finished.tail());
    let start = finished
        .stderr
        .rfind('{')
        .unwrap_or_else(|| panic!("loudnorm printed no JSON: {}", finished.tail()));
    let end = finished.stderr[start..]
        .find('}')
        .map(|offset| offset + start)
        .unwrap_or_else(|| panic!("loudnorm printed an unterminated JSON object"));
    let value: Value =
        serde_json::from_str(&finished.stderr[start..=end]).expect("loudnorm's JSON parses");
    let number = |key: &str| -> f64 {
        value[key]
            .as_str()
            .unwrap_or_else(|| panic!("loudnorm reports {key}"))
            .parse()
            .unwrap_or_else(|_| panic!("{key} is a number"))
    };
    (number("input_i"), number("input_tp"))
}

/// A two-second 220 Hz music bed at -6 dBFS peak, mixed under the narration.
async fn music_bed(directory: &Path, name: &str) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=220:duration=2:sample_rate=48000",
        "-af",
        "volume=12dB",
        "-ar",
        "48000",
        "-ac",
        "2",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// One decoded frame as packed RGB24, captured from ffmpeg's stdout.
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

/// Count the green-dominant pixels in a frame (the caption's configured `#00FF00` text).
fn green_pixels(rgb: &[u8]) -> usize {
    rgb.as_chunks::<3>()
        .0
        .iter()
        .filter(|pixel| pixel[1] > 150 && pixel[0] < 120 && pixel[2] < 120)
        .count()
}

/// A frame's subtitle streams as ffprobe reports them; empty when the picture has none.
async fn subtitle_streams(path: &Path) -> String {
    let finished = process::run(
        "ffprobe",
        &strings(&[
            "-v",
            "error",
            "-select_streams",
            "s",
            "-show_entries",
            "stream=index",
            "-of",
            "csv=p=0",
            &path.display().to_string(),
        ]),
    )
    .await
    .expect("ffprobe runs");
    assert!(finished.ok(), "probing subtitles: {}", finished.tail());
    String::from_utf8_lossy(&finished.stdout).trim().to_string()
}

// @verify=MED.P1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_film_masters_to_minus_fourteen_lufs() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("master");
    narrated_clip(&config.work_dir, "one.mp4", "red").await;
    narrated_clip(&config.work_dir, "two.mp4", "blue").await;

    let params = json!({
        "name": "mastered.mp4",
        "master_lufs": -14,
        "shots": [
            {"id": "s1", "seconds": 1.0, "video_url": "one.mp4"},
            {"id": "s2", "seconds": 1.0, "video_url": "two.mp4"}
        ]
    });
    let result = compile(&params, &config)
        .await
        .expect("a master_lufs request masters the film");
    assert_eq!(result["status"], json!("completed"));

    let output = config.out_dir.join("mastered.mp4");
    assert!(output.is_file(), "the mastered film lands in out_dir");

    let (measured, true_peak) = measured_loudness(&output).await;
    eprintln!(
        "mastered film measures {measured:.2} LUFS, true peak {true_peak:.2} dBTP (target -14)"
    );
    assert!(
        (measured - -14.0).abs() <= 0.5,
        "the delivered film must measure -14 LUFS within 0.5 LU, measured {measured:.2}"
    );
    assert!(
        true_peak <= -1.0,
        "the delivered film's true peak must be at most -1 dBTP, measured {true_peak:.2}"
    );

    let recorded = result["mastered_lufs"]
        .as_f64()
        .expect("the result records the measured loudness");
    assert!(
        (recorded - measured).abs() <= 0.5,
        "the recorded mastered_lufs ({recorded}) must agree with the delivered measurement \
         ({measured})"
    );
}

// @verify=MED.P5.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_film_masters_to_minus_fourteen_lufs_with_burned_in_captions() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("master-captions");
    narrated_clip(&config.work_dir, "red.mp4", "red").await;
    narrated_clip(&config.work_dir, "blue.mp4", "blue").await;

    let params = json!({
        "name": "captioned-master.mp4",
        "master_lufs": -14,
        "captions_render": "burned_in",
        "caption_text_colour": "#00FF00",
        "shots": [
            {"id": "s1", "seconds": 1.0, "video_url": "red.mp4"},
            {"id": "s2", "seconds": 1.0, "video_url": "blue.mp4"}
        ],
        "captions": [
            {"shot_index": 0, "cues": [{"start": 0.2, "end": 0.8, "text": "HELLO"}]}
        ]
    });
    let result = compile(&params, &config)
        .await
        .expect("one real film masters with burned-in captions");
    assert_eq!(result["status"], json!("completed"));

    let output = config.out_dir.join("captioned-master.mp4");
    assert!(output.is_file(), "the film lands in out_dir");

    // The loudness half: the delivered file, measured where it is written.
    let (measured, true_peak) = measured_loudness(&output).await;
    eprintln!(
        "captioned film measures {measured:.2} LUFS, true peak {true_peak:.2} dBTP (target -14)"
    );
    assert!(
        (measured - -14.0).abs() <= 0.5,
        "the captioned film must still measure -14 LUFS within 0.5 LU, measured {measured:.2}"
    );
    assert!(
        true_peak <= -1.0,
        "the captioned film's true peak must be at most -1 dBTP, measured {true_peak:.2}"
    );

    // The caption half: the cue's pixels are in the picture, at the cue's window only.
    let before = frame_rgb(&output, 0.05).await;
    let during = frame_rgb(&output, 0.5).await;
    let during_green = green_pixels(&during);
    eprintln!(
        "caption green pixels: before {0}, during {during_green}",
        green_pixels(&before)
    );
    assert!(
        during_green > 20,
        "the burned-in cue's #00FF00 text must be in the frame at 0.5s (found {during_green} \
         green pixels)"
    );
    assert_eq!(
        green_pixels(&before),
        0,
        "no cue pixel may appear before the cue's window"
    );

    // No selectable subtitle stream: the cues were drawn, not muxed.
    assert_eq!(
        subtitle_streams(&output).await,
        "",
        "a burned-in render must carry no separate subtitle stream"
    );
}

// @verify=U4.P3.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rendered_narration_mix_meets_the_loudness_contract() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("narration-mix");
    narrated_clip(&config.work_dir, "one.mp4", "red").await;
    narrated_clip(&config.work_dir, "two.mp4", "blue").await;
    music_bed(&config.work_dir, "bed.wav").await;

    let params = json!({
        "name": "narration-mix.mp4",
        "master_lufs": -14,
        "music": {"url": "bed.wav", "gain_db": -20.0},
        "shots": [
            {"id": "s1", "seconds": 1.0, "video_url": "one.mp4"},
            {"id": "s2", "seconds": 1.0, "video_url": "two.mp4"}
        ]
    });
    let result = compile(&params, &config)
        .await
        .expect("a rendered narration mix compiles and masters");
    assert_eq!(result["status"], json!("completed"));

    let output = config.out_dir.join("narration-mix.mp4");
    assert!(output.is_file(), "the mastered mix lands in out_dir");

    let (integrated, true_peak) = measured_loudness(&output).await;
    eprintln!(
        "narration mix measures {integrated:.2} LUFS, true peak {true_peak:.2} dBTP \
         (contract -14 ±0.5 LUFS, true peak at most -1 dBTP)"
    );
    assert!(
        (integrated - -14.0).abs() <= 0.5,
        "the rendered mix must measure -14 LUFS within 0.5 LU, measured {integrated:.2}"
    );
    assert!(
        true_peak <= -1.0,
        "the rendered mix's true peak must be at most -1 dBTP, measured {true_peak:.2}"
    );
}
