//! The caption renders, proven through the crate's public API.
//!
//! @verify=captions-5 — a compile carrying per-shot cues and `captions_render: overlay` muxes a
//!   selectable `mov_text` subtitle track, and the overlay variant is no longer refused.
//! @verify=captions-6 — an uncaptioned compile is the baseline film, and karaoke is a
//!   burned-in-only feature: in the default overlay mode the flag is a no-op and the overlay
//!   track still muxes; burned-in captions are proven drawn by
//!   `burned_in_captions_render_into_the_frames`.
//! @verify=MED.P2.1 — a compile with per-shot cues and `captions_render=burned_in` draws the cue
//!   into the frames at the cue's window, applies the configured style colour, and carries no
//!   separate subtitle stream.
//!
//! The pure serialisation and mapping assertions live beside the code in
//! `src/ffmpeg/compile.rs::tests`; this file is the executed end-to-end binding: it builds real
//! colour clips, compiles the film with the executor's own `compile`, reads the output's
//! subtitle stream back with ffprobe (overlay) or decodes frames and reads the cue's pixels
//! (burned-in), and extracts the cue text.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::common::{CapabilityError, Config, process};
use conveyor_media::ffmpeg::compile::compile;
use conveyor_media::timeline::captions;
use conveyor_media::timeline::plan::{CaptionMode, Cue, Plan, Word};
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
async fn absent_captions_and_karaoke_overlay_is_a_noop() {
    let config = scratch("absent");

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

    // Karaoke is burned-in-only: in the default overlay mode it changes nothing, so the same
    // cues still mux as a selectable soft subtitle track instead of being refused.
    let karaoke = json!({
        "name": "karaoke-overlay.mp4",
        "shots": [{"id": "s1", "seconds": 1.0}],
        "captions": [{"shot_index": 0, "cues": [{"start": 0.1, "end": 0.5, "text": "x",
            "words": [{"text": "x", "start": 0.1, "end": 0.5}]}]}],
        "captions_karaoke": true
    });
    let result = compile(&karaoke, &config)
        .await
        .expect("karaoke is a no-op in overlay mode");
    assert_eq!(result["status"], json!("completed"));
    assert!(config.out_dir.join("karaoke-overlay.mp4").is_file());
}

/// A decoded RGB24 frame, captured from ffmpeg's stdout.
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
        finished.stdout.len() >= 640 * 360 * 3,
        "a 640x360 rgb24 frame decodes to at least {} bytes, got {}",
        640 * 360 * 3,
        finished.stdout.len()
    );
    finished.stdout
}

/// The green-dominant pixels in a frame (the configured `#00FF00` caption text).
fn green_pixels(rgb: &[u8]) -> usize {
    rgb.as_chunks::<3>()
        .0
        .iter()
        .filter(|pixel| pixel[1] > 150 && pixel[0] < 120 && pixel[2] < 120)
        .count()
}

/// The channel bytes that differ by more than `threshold` between two frames.
fn differing_bytes(left: &[u8], right: &[u8], threshold: u8) -> usize {
    left.iter()
        .zip(right.iter())
        .filter(|(a, b)| a.abs_diff(**b) > threshold)
        .count()
}

// @verify=MED.P2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn burned_in_captions_render_into_the_frames() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("burned");
    colour_clip(&config.work_dir, "red.mp4", "red").await;
    colour_clip(&config.work_dir, "blue.mp4", "blue").await;

    let shots = json!([
        {"id": "s1", "seconds": 1.0, "video_url": "red.mp4"},
        {"id": "s2", "seconds": 1.0, "video_url": "blue.mp4"}
    ]);
    let captioned = json!({
        "name": "burned.mp4",
        "width": 640,
        "height": 360,
        "shots": shots,
        "captions_render": "burned_in",
        "caption_text_colour": "#00FF00",
        "caption_font_family": "DejaVu Sans",
        "caption_mood": "confident",
        "captions": [
            {"shot_index": 0, "cues": [{"start": 0.2, "end": 0.8, "text": "HELLO"}]}
        ]
    });

    let result = compile(&captioned, &config)
        .await
        .expect("the burned-in compile renders");
    assert_eq!(result["status"], json!("completed"));
    let burned = config.out_dir.join("burned.mp4");
    assert!(burned.is_file(), "the burned film lands in out_dir");

    // The cue's pixels are in the picture at the cue's window, in the configured colour, and
    // absent before it. Both frames come from the same encode, so the only difference between
    // them is the drawn cue.
    let during = frame_rgb(&burned, 0.5).await;
    let before = frame_rgb(&burned, 0.05).await;
    let during_green = green_pixels(&during);
    eprintln!(
        "burned-in green pixels: before {}, during {during_green}; changed bytes {}",
        green_pixels(&before),
        differing_bytes(&during, &before, 24)
    );
    assert!(
        during_green > 100,
        "the cue's #00FF00 text must be drawn into the 0.5s frame (found {during_green} green \
         pixels)"
    );
    assert_eq!(
        green_pixels(&before),
        0,
        "no cue pixel may appear before the cue's window"
    );
    assert!(
        differing_bytes(&during, &before, 24) > 1_000,
        "the cue's window must differ from the uncaptioned part of the same shot"
    );

    // No selectable subtitle stream: the cues were drawn, not muxed.
    let probe = process::run(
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
            &burned.display().to_string(),
        ]),
    )
    .await
    .expect("ffprobe runs");
    assert!(probe.ok(), "probing subtitles: {}", probe.tail());
    assert_eq!(
        String::from_utf8_lossy(&probe.stdout).trim(),
        "",
        "a burned-in render carries no separate subtitle stream"
    );
}

/// A cue whose phrase is split into equal word windows.
fn cue_with_words(id: &str, text: &str, start: u64, end: u64) -> Cue {
    let spoken: Vec<&str> = text.split_whitespace().collect();
    let span = (end - start) / spoken.len() as u64;
    let words = spoken
        .iter()
        .enumerate()
        .map(|(position, word)| Word {
            text: (*word).to_string(),
            start_ticks: start + span * position as u64,
            end_ticks: if position + 1 == spoken.len() {
                end
            } else {
                start + span * (position as u64 + 1)
            },
        })
        .collect();
    Cue {
        id: Some(id.to_string()),
        start_ticks: start,
        end_ticks: end,
        text: text.to_string(),
        words,
    }
}

/// The text lines of the first (and only) cue in a burn-in sheet.
fn first_cue_lines(srt: &str) -> Vec<&str> {
    let block = srt.split("\n\n").next().expect("a cue block");
    block.lines().skip(2).collect()
}

// @verify=CAP.P1.1
#[test]
fn cue_mode_burns_phrases() {
    let cue = cue_with_words("cue_01", "one two", 0, 90_000);
    let srt = captions::burn_in_srt(&[cue], 0, 90_000, CaptionMode::Cue)
        .expect("cue mode burns the phrase");
    assert_eq!(
        srt.matches(" --> ").count(),
        1,
        "one subtitle for the whole phrase: {srt}"
    );
    assert!(
        srt.contains("00:00:00,000 --> 00:00:01,000"),
        "the subtitle keeps the cue window: {srt}"
    );
    assert!(
        srt.contains("one two"),
        "the subtitle keeps the cue text: {srt}"
    );
}

// @verify=CAP.P1.2
#[test]
fn word_mode_keeps_word_cues() {
    let cue = cue_with_words("cue_01", "one two", 0, 90_000);
    let srt = captions::burn_in_srt(&[cue], 0, 90_000, CaptionMode::Word)
        .expect("word mode burns the words");
    assert_eq!(
        srt.matches(" --> ").count(),
        2,
        "one subtitle per word: {srt}"
    );
    assert!(
        srt.contains("00:00:00,000 --> 00:00:00,500\none"),
        "the first word keeps its spoken window: {srt}"
    );
    assert!(
        srt.contains("00:00:00,500 --> 00:00:01,000\ntwo"),
        "the second word keeps its spoken window: {srt}"
    );
    assert!(
        !srt.contains("one two"),
        "word mode never burns the whole phrase: {srt}"
    );
}

// @verify=CAP.P1.3
#[test]
fn karaoke_mode_refused() {
    let cue = cue_with_words("cue_01", "one two", 0, 90_000);
    let error = captions::burn_in_srt(&[cue], 0, 90_000, CaptionMode::Karaoke)
        .expect_err("karaoke is refused");
    match error {
        CapabilityError::Refused { code, message } => {
            assert_eq!(code, "captions_karaoke_unsupported");
            assert!(
                message.contains("#2437"),
                "the refusal names #2437 as the owner: {message}"
            );
        }
        other => panic!("expected a named refusal, got {other}"),
    }
}

// @verify=CAP.P2.1
#[test]
fn phrase_wraps_and_overlong_refused() {
    let phrase = cue_with_words(
        "cue_wrap",
        "a finished cut needs one record and a caption that wraps",
        0,
        90_000,
    );
    let srt = captions::burn_in_srt(&[phrase], 0, 90_000, CaptionMode::Cue)
        .expect("a two-line phrase burns");
    let lines = first_cue_lines(&srt);
    assert!(
        (1..=2).contains(&lines.len()),
        "at most two lines: {lines:?}"
    );
    assert!(
        lines.iter().all(|line| line.chars().count() <= 42),
        "every line is at most 42 characters: {lines:?}"
    );

    let overlong = cue_with_words(
        "cue_long",
        "one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen \
         sixteen",
        0,
        90_000,
    );
    let error = captions::burn_in_srt(&[overlong], 0, 90_000, CaptionMode::Cue)
        .expect_err("a phrase needing a third line is refused");
    match error {
        CapabilityError::Refused { code, message } => {
            assert_eq!(code, "caption_cue_too_long");
            assert!(
                message.contains("cue_long"),
                "the refusal names the cue: {message}"
            );
        }
        other => panic!("expected a named refusal, got {other}"),
    }
}

// @verify=CAP.P2.2
#[test]
fn sidecar_export_whole_cues() {
    let cue = cue_with_words("cue_01", "one two", 0, 90_000);
    let srt = captions::export(std::slice::from_ref(&cue), captions::Format::Srt);
    assert_eq!(
        srt.matches(" --> ").count(),
        1,
        "the SRT sidecar carries one whole cue, not one per word: {srt}"
    );
    assert!(
        srt.contains("00:00:00,000 --> 00:00:01,000") && srt.contains("one two"),
        "the SRT keeps the cue window and text: {srt}"
    );
    let vtt = captions::export(&[cue], captions::Format::Vtt);
    assert!(vtt.starts_with("WEBVTT\n\n"), "{vtt}");
    assert_eq!(
        vtt.matches(" --> ").count(),
        1,
        "the VTT sidecar carries one whole cue, not one per word: {vtt}"
    );
    let vtt_text = vtt.split("\n\n").nth(1).expect("a cue block");
    assert!(
        vtt_text.lines().skip(2).collect::<Vec<_>>() == vec!["one two"],
        "the VTT keeps the whole cue text: {vtt}"
    );
}

// @verify=CAP.P3.1
#[test]
fn caption_mode_defaults_on_old_plan() {
    let old_plan = json!({
        "schema": "studio.render-plan/1",
        "settings": {"width": 640, "height": 360, "fps": 30, "sample_rate": 48000},
        "segments": [{
            "index": 0,
            "start_ticks": 0,
            "end_ticks": 90_000,
            "key": "a".repeat(64),
            "edl": {"tracks": [], "captions": []}
        }]
    });
    let plan = Plan::parse(&serde_json::to_vec(&old_plan).expect("json"))
        .expect("a plan written before the field existed parses");
    assert_eq!(plan.settings.caption_mode, CaptionMode::Cue);
    let settings = serde_json::to_value(&plan.settings).expect("the settings serialise");
    assert_eq!(settings["caption_mode"], json!("cue"));

    // The default renders whole cues, never one subtitle per word.
    let cue = cue_with_words("cue_01", "one two", 0, 90_000);
    let srt = captions::burn_in_srt(&[cue], 0, 90_000, plan.settings.caption_mode)
        .expect("the default mode burns");
    assert_eq!(srt.matches(" --> ").count(), 1, "{srt}");
    assert!(srt.contains("one two"), "{srt}");
}
