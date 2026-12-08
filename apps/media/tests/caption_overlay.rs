//! The overlay caption render, proven through the crate's public API.
//!
//! @verify=captions-5 — a compile carrying per-shot cues and `captions_render: overlay` muxes a
//!   selectable `mov_text` subtitle track, and the overlay variant is no longer refused.
//! @verify=captions-6 — an uncaptioned compile is the baseline film, and the unimplemented
//!   caption variants (`burned_in`, karaoke, the style keys, the per-shot lower-third) keep
//!   their typed refusal.
//!
//! The pure serialisation and mapping assertions live beside the code in
//! `src/ffmpeg/compile.rs::tests`; this file is the executed end-to-end binding: it builds real
//! colour clips, compiles the film with the executor's own `compile`, reads the output's
//! subtitle stream back with ffprobe, and extracts the cue text.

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
        "conveyor-media-caption-{tag}-{}-{nanos}",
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

/// A one-second 320x180 colour clip, the fixture the compile test feeds two shots.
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

// @verify=captions-5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn overlay_muxes_a_subtitle_track() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("overlay");
    colour_clip(&config.work_dir, "red.mp4", "red").await;
    colour_clip(&config.work_dir, "blue.mp4", "blue").await;

    // Shot 0 is retimed by clip_out (0.25..1.0 = 0.75s); shot 1 is captioned. The cue must land
    // at shot 1's film start (cumulative `duration`), not at the declared-seconds sum.
    let params = json!({
        "name": "captioned.mp4",
        "shots": [
            {"id": "s1", "seconds": 1.0, "video_url": "red.mp4",
             "clip_lead_seconds": 0.25, "clip_out_seconds": 1.0},
            {"id": "s2", "seconds": 1.0, "video_url": "blue.mp4"}
        ],
        "captions": [
            {"shot_index": 1, "cues": [{"start": 0.2, "end": 0.8, "text": "one"}]}
        ]
    });
    let result = compile(&params, &config)
        .await
        .expect("the captioned compile");
    assert_eq!(result["status"], json!("completed"));
    let output = config.out_dir.join("captioned.mp4");
    assert!(output.is_file(), "the captioned film lands in out_dir");

    let probe = process::run(
        "ffprobe",
        &strings(&[
            "-v",
            "error",
            "-select_streams",
            "s",
            "-show_entries",
            "stream=codec_name",
            "-of",
            "default=nw=1:nk=1",
            &output.display().to_string(),
        ]),
    )
    .await
    .expect("ffprobe runs");
    assert!(probe.ok(), "probing the subtitle stream: {}", probe.tail());
    assert_eq!(
        String::from_utf8_lossy(&probe.stdout).trim(),
        "mov_text",
        "the output carries a selectable subtitle stream"
    );

    let extracted = config.work_dir.join("extracted.srt");
    let finished = process::run(
        "ffmpeg",
        &strings(&[
            "-y",
            "-v",
            "error",
            "-i",
            &output.display().to_string(),
            "-map",
            "0:s:0",
            "-f",
            "srt",
            &extracted.display().to_string(),
        ]),
    )
    .await
    .expect("ffmpeg runs");
    assert!(
        finished.ok(),
        "extracting the subtitle track: {}",
        finished.tail()
    );
    let track = std::fs::read_to_string(&extracted).expect("the extracted subtitle text");
    assert!(
        track.contains("one"),
        "the muxed track carries the cue text: {track}"
    );
    assert!(
        track.contains("00:00:00,950 --> 00:00:01,550"),
        "the cue keeps its film time (shot 1 starts at 0.75s; the cue is 0.2-0.8s into it): {track}"
    );
}

// @verify=captions-6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn absent_captions_and_unimplemented_variants_refused() {
    let config = scratch("absent");

    // The unimplemented variants refuse at parse, before any media is touched.
    let cue = json!([{"shot_index": 0, "cues": [{"start": 0.1, "end": 0.5, "text": "x"}]}]);
    let burned_in = json!({
        "shots": [{"id": "s1", "seconds": 1.0}],
        "captions": cue,
        "captions_render": "burned_in"
    });
    let error = compile(&burned_in, &config)
        .await
        .expect_err("burned_in must be refused");
    assert!(
        error.to_string().contains("captions_not_supported"),
        "{error}"
    );

    let karaoke = json!({
        "shots": [{"id": "s1", "seconds": 1.0}],
        "captions": cue,
        "captions_karaoke": true
    });
    let error = compile(&karaoke, &config)
        .await
        .expect_err("karaoke must be refused");
    assert!(
        error.to_string().contains("captions_not_supported"),
        "{error}"
    );

    let styled = json!({
        "shots": [{"id": "s1", "seconds": 1.0}],
        "captions": cue,
        "caption_mood": "energetic"
    });
    let error = compile(&styled, &config)
        .await
        .expect_err("a caption style key must be refused");
    assert!(
        error.to_string().contains("captions_not_supported"),
        "{error}"
    );

    let lower_third = json!({
        "shots": [{"id": "s1", "seconds": 1.0, "caption": "hello"}]
    });
    let error = compile(&lower_third, &config)
        .await
        .expect_err("the per-shot lower-third must be refused");
    assert!(
        error.to_string().contains("captions_not_supported"),
        "{error}"
    );

    // An uncaptioned compile is the baseline film. Card shots need no input file; ffmpeg is
    // still required to encode, so the case skips where the tool is absent.
    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the captionless compile");
        return;
    }
    let plain = json!({"name": "plain.mp4", "shots": [{"id": "s1", "seconds": 1.0}]});
    let result = compile(&plain, &config)
        .await
        .expect("a captionless compile");
    assert_eq!(result["status"], json!("completed"));
    assert!(config.out_dir.join("plain.mp4").is_file());
}
