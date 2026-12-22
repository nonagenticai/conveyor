//! Dedicated gap-unit tests for closed issue #2959 (conveyor#3411): `media.mux_video` masters a
//! supplied narration to -14 LUFS / -1 dBTP, and the subtitle-only mux copies the video's own
//! audio while adding a `mov_text` stream with its language tag.
//!
//! New tests in a new file: the existing successor unit tests in `src/ffmpeg/mux.rs` carry no
//! legacy tags. The loud-narration case (MED.MUX.2) had no test or fixture at all before this.
//!
// @verify=MED.MUX.1
// @verify=MED.MUX.2
// @verify=MED.MUX.3

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::common::{Config, process};
use conveyor_media::ffmpeg::mux::mux;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-media-keybind-mux-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(base.join("work/inputs")).expect("create the work directory");
    std::fs::create_dir_all(base.join("out")).expect("create the out directory");
    Config {
        service: "conveyor-media-test".to_string(),
        work_dir: base.join("work"),
        out_dir: base.join("out"),
    }
}

/// Hard-fail when ffmpeg/ffprobe is missing: a silent skip proves nothing.
fn require_media_tools() {
    assert!(
        process::available("ffmpeg") && process::available("ffprobe"),
        "precondition failed: ffmpeg/ffprobe not installed"
    );
}

async fn run_ffmpeg(args: &[String]) {
    let finished = process::run("ffmpeg", args).await.expect("ffmpeg runs");
    assert!(finished.ok(), "ffmpeg {args:?}: {}", finished.tail());
}

/// A one-second 320x180 colour clip, as `media.compile_video` would have produced.
async fn colour_clip(directory: &Path, name: &str) {
    run_ffmpeg(&strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=c=green:s=320x180:d=1:r=30",
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// A one-second 1 kHz tone with the given gain filter (e.g. `-12dB` quiet, `15dB` loud).
async fn tone_wav(directory: &Path, name: &str, volume: &str) {
    let filter = format!("volume={volume}");
    run_ffmpeg(&strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=1000:duration=1:sample_rate=48000",
        "-af",
        &filter,
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// Measure a file's integrated loudness and true peak with ffmpeg's own `loudnorm` analyser.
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
            .unwrap_or_else(|_| panic!("loudnorm's {key} is a number"))
    };
    (number("input_i"), number("input_tp"))
}

/// The compressed audio packets of a file as an ADTS byte stream, hashed.
async fn audio_adts_sha256(path: &Path) -> String {
    let finished = process::run(
        "ffmpeg",
        &strings(&[
            "-hide_banner",
            "-loglevel",
            "error",
            "-i",
            &path.display().to_string(),
            "-map",
            "0:a:0",
            "-c",
            "copy",
            "-f",
            "adts",
            "-",
        ]),
    )
    .await
    .expect("ffmpeg runs");
    assert!(
        finished.ok(),
        "extracting audio from {path:?}: {}",
        finished.tail()
    );
    let digest = Sha256::digest(&finished.stdout);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The stream list of a media file, as ffprobe's JSON.
async fn streams(path: &Path) -> Vec<Value> {
    let finished = process::run(
        "ffprobe",
        &strings(&[
            "-v",
            "error",
            "-show_entries",
            "stream=codec_name,codec_type:stream_tags=language",
            "-of",
            "json",
            &path.display().to_string(),
        ]),
    )
    .await
    .expect("ffprobe runs");
    assert!(finished.ok(), "probing {path:?}: {}", finished.tail());
    let value: Value = serde_json::from_slice(&finished.stdout).expect("ffprobe JSON parses");
    value["streams"].as_array().cloned().unwrap_or_default()
}

/// @verify=MED.MUX.1 — a quiet 1 kHz narration is lifted to -14 LUFS (+/- 0.5 LU) with true
/// peak at most -1 dBTP.
#[tokio::test]
async fn mux_lifts_quiet_narration_to_minus_fourteen_lufs() {
    require_media_tools();
    let config = scratch("quiet");
    let inputs = config.work_dir.join("inputs");
    colour_clip(&inputs, "film.mp4").await;
    tone_wav(&inputs, "voice.wav", "-12dB").await;
    let (before_i, _) = measured_loudness(&inputs.join("voice.wav")).await;
    assert!(
        before_i < -20.0,
        "the quiet fixture must measure well below -14 LUFS: {before_i}"
    );

    mux(
        &json!({
            "video_url": "inputs/film.mp4",
            "audio_url": "inputs/voice.wav",
            "name": "quiet-mastered.mp4"
        }),
        &config,
    )
    .await
    .expect("the quiet narration muxes");
    let output = config.out_dir.join("quiet-mastered.mp4");
    let (integrated, peak) = measured_loudness(&output).await;
    assert!(
        (integrated - (-14.0)).abs() <= 0.5,
        "integrated loudness {integrated} LUFS is not -14 ± 0.5"
    );
    assert!(
        peak <= -1.0,
        "true peak {peak} dBTP exceeds the -1 dBTP target"
    );
}

/// @verify=MED.MUX.2 — a loud 1 kHz narration is attenuated to -14 LUFS (+/- 0.5 LU) with true
/// peak at most -1 dBTP.
#[tokio::test]
async fn mux_attenuates_loud_narration_to_minus_fourteen_lufs() {
    require_media_tools();
    let config = scratch("loud");
    let inputs = config.work_dir.join("inputs");
    colour_clip(&inputs, "film.mp4").await;
    tone_wav(&inputs, "voice.wav", "15dB").await;
    let (before_i, _) = measured_loudness(&inputs.join("voice.wav")).await;
    assert!(
        before_i > -10.0,
        "the loud fixture must measure well above -14 LUFS: {before_i}"
    );

    mux(
        &json!({
            "video_url": "inputs/film.mp4",
            "audio_url": "inputs/voice.wav",
            "name": "loud-mastered.mp4"
        }),
        &config,
    )
    .await
    .expect("the loud narration muxes");
    let output = config.out_dir.join("loud-mastered.mp4");
    let (integrated, peak) = measured_loudness(&output).await;
    assert!(
        (integrated - (-14.0)).abs() <= 0.5,
        "integrated loudness {integrated} LUFS is not -14 ± 0.5"
    );
    assert!(
        peak <= -1.0,
        "true peak {peak} dBTP exceeds the -1 dBTP target"
    );
}

/// @verify=MED.MUX.3 — a subtitle-only mux keeps the video's audio stream untouched (its
/// compressed ADTS payload is byte-identical) and adds a `mov_text` stream tagged `nld`.
#[tokio::test]
async fn subtitle_only_mux_keeps_audio_untouched_and_adds_mov_text() {
    require_media_tools();
    let config = scratch("subtitle");
    let inputs = config.work_dir.join("inputs");
    let source = inputs.join("film-audio.mp4");
    run_ffmpeg(&strings(&[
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
        "sine=frequency=440:duration=1:sample_rate=48000",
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
        &source.display().to_string(),
    ]))
    .await;
    std::fs::write(
        inputs.join("captions.srt"),
        "1\n00:00:00,000 --> 00:00:00,900\nHello captions\n",
    )
    .expect("write the SRT fixture");

    mux(
        &json!({
            "video_url": "inputs/film-audio.mp4",
            "subtitle_url": "inputs/captions.srt",
            "subtitle_language": "nld",
            "name": "subbed.mp4"
        }),
        &config,
    )
    .await
    .expect("the subtitle-only mux succeeds");
    let output = config.out_dir.join("subbed.mp4");
    assert!(output.is_file(), "the muxed file lands in out_dir");

    let before = audio_adts_sha256(&source).await;
    let after = audio_adts_sha256(&output).await;
    assert_eq!(
        before, after,
        "the video's audio packets are copied untouched"
    );

    let streams = streams(&output).await;
    let has = |codec_type: &str, codec_name: &str| {
        streams.iter().any(|stream| {
            stream["codec_type"] == json!(codec_type) && stream["codec_name"] == json!(codec_name)
        })
    };
    assert!(has("video", "h264"), "the picture stays h264: {streams:?}");
    assert!(has("audio", "aac"), "the audio stays aac: {streams:?}");
    let subtitle = streams
        .iter()
        .find(|stream| stream["codec_type"] == json!("subtitle"))
        .unwrap_or_else(|| panic!("a subtitle stream is present: {streams:?}"));
    assert_eq!(subtitle["codec_name"], json!("mov_text"), "{subtitle}");
    assert_eq!(
        subtitle["tags"]["language"],
        json!("nld"),
        "the subtitle stream carries its language tag: {subtitle}"
    );
}
