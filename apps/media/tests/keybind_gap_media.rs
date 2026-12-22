//! Gap-unit key binding tests for the media area (#3411): `media.mux_video` narration loudness
//! mastering and subtitle-only muxing (#2959), exercised through the crate's public
//! `ffmpeg::mux::mux` surface with a real ffmpeg.
//!
//! Every scenario carries a literal `@verify=<KEY>` tag on its own dedicated test; no existing
//! successor test was edited (strict owner ruling 2026-12-22).

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::common::{Config, process};
use conveyor_media::ffmpeg::mux::mux;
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
        "conveyor-media-keybind-{tag}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(base.join("work/inputs")).expect("create the work inputs directory");
    std::fs::create_dir_all(base.join("out")).expect("create the out directory");
    Config {
        service: "conveyor-media-test".to_string(),
        work_dir: base.join("work"),
        out_dir: base.join("out"),
    }
}

/// Hard-fail when a required media tool is missing: a silent skip would let the scenario look
/// green without exercising ffmpeg (owner decision 2026-12-17, D8).
fn require_media_tools() {
    let missing: Vec<&str> = ["ffmpeg", "ffprobe"]
        .into_iter()
        .filter(|tool| !process::available(tool))
        .collect();
    assert!(
        missing.is_empty(),
        "precondition failed: missing required tool(s): {}",
        missing.join(", ")
    );
}

async fn run_ffmpeg(args: Vec<String>) {
    let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
    assert!(finished.ok(), "ffmpeg: {}", finished.tail());
}

/// A one-second 320x180 colour clip, as `media.compile_video` would have produced.
async fn colour_clip(directory: &Path, name: &str) {
    let output = directory.join(name);
    run_ffmpeg(strings(&[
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
        &output.display().to_string(),
    ]))
    .await;
}

/// A one-second colour clip that already carries its own AAC audio track (a timeline render
/// with per-chapter narration).
async fn colour_clip_with_audio(directory: &Path, name: &str) {
    let output = directory.join(name);
    run_ffmpeg(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=c=blue:s=320x180:d=1:r=30",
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
        &output.display().to_string(),
    ]))
    .await;
}

/// A 1 kHz WAV at the default lavfi sine level: measured around -21 LUFS, well below -14 LUFS.
async fn quiet_narration(directory: &Path, name: &str) {
    let output = directory.join(name);
    run_ffmpeg(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=1000:duration=1:sample_rate=48000",
        &output.display().to_string(),
    ]))
    .await;
}

/// A 1 kHz WAV boosted +15 dB: measured around -6 LUFS, well above -14 LUFS.
async fn loud_narration(directory: &Path, name: &str) {
    let output = directory.join(name);
    run_ffmpeg(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=1000:duration=1:sample_rate=48000",
        "-af",
        "volume=15dB",
        &output.display().to_string(),
    ]))
    .await;
}

/// The file's integrated loudness and true peak, measured with the same `loudnorm` first pass
/// the mux master itself applies.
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
        .unwrap_or_else(|| panic!("loudnorm printed no JSON for {path:?}: {}", finished.tail()));
    let end = finished.stderr[start..]
        .find('}')
        .map(|offset| offset + start)
        .unwrap_or_else(|| panic!("loudnorm printed unterminated JSON for {path:?}"));
    let value: Value =
        serde_json::from_str(&finished.stderr[start..=end]).expect("loudnorm's JSON parses");
    let number = |key: &str| -> f64 {
        value[key]
            .as_str()
            .unwrap_or_else(|| panic!("loudnorm reports {key} for {path:?}: {value}"))
            .parse()
            .unwrap_or_else(|_| panic!("{key} is a number for {path:?}: {value}"))
    };
    (number("input_i"), number("input_tp"))
}

async fn probe_streams(path: &Path, selector: &str) -> Value {
    let finished = process::run(
        "ffprobe",
        &strings(&[
            "-v",
            "error",
            "-select_streams",
            selector,
            "-show_entries",
            "stream=codec_name,sample_rate,channels,bit_rate:stream_tags=language",
            "-of",
            "json",
            &path.display().to_string(),
        ]),
    )
    .await
    .expect("ffprobe runs");
    assert!(finished.ok(), "probing {path:?}: {}", finished.tail());
    serde_json::from_slice(&finished.stdout).expect("ffprobe json")
}

/// The MD5 digest of one stream's packets, copied bit-for-bit into the md5 muxer: two files with
/// the same digest carry the identical encoded stream, proving a stream copy and no re-encode.
async fn stream_packet_digest(path: &Path, selector: &str) -> String {
    let finished = process::run(
        "ffmpeg",
        &strings(&[
            "-v",
            "error",
            "-i",
            &path.display().to_string(),
            "-map",
            selector,
            "-c",
            "copy",
            "-f",
            "md5",
            "-",
        ]),
    )
    .await
    .expect("ffmpeg runs");
    assert!(
        finished.ok(),
        "hashing {selector} of {path:?}: {}",
        finished.tail()
    );
    let digest = String::from_utf8_lossy(&finished.stdout).trim().to_owned();
    assert!(
        digest.starts_with("MD5="),
        "ffmpeg printed no stream digest for {path:?}: {digest}"
    );
    digest
}

/// @verify=MED.MUX.1 — a quiet 1 kHz narration (measured well below -14 LUFS) muxed onto a
/// colour clip is lifted to -14 LUFS within 0.5 LU with a true peak at most -1 dBTP.
#[tokio::test]
async fn mux_lifts_quiet_narration_to_minus_fourteen_lufs() {
    require_media_tools();
    let config = scratch("mux-quiet");
    let inputs = config.work_dir.join("inputs");
    colour_clip(&inputs, "film.mp4").await;
    quiet_narration(&inputs, "quiet.wav").await;
    let source = inputs.join("quiet.wav");
    let (source_i, _) = measured_loudness(&source).await;
    assert!(
        source_i < -18.0,
        "the quiet fixture measures well below -14 LUFS: {source_i} LUFS"
    );

    let result = mux(
        &json!({
            "video_url": "inputs/film.mp4",
            "audio_url": "inputs/quiet.wav",
            "name": "quiet-mastered.mp4"
        }),
        &config,
    )
    .await
    .expect("the quiet narration muxes");
    assert_eq!(result["status"], json!("completed"));
    assert_eq!(result["output"], json!("quiet-mastered.mp4"));

    let output = config.out_dir.join("quiet-mastered.mp4");
    assert!(output.is_file(), "the muxed file lands in out_dir");
    let (integrated, peak) = measured_loudness(&output).await;
    assert!(
        (integrated - (-14.0)).abs() <= 0.5,
        "integrated loudness {integrated} LUFS is not -14 ± 0.5"
    );
    assert!(peak <= -1.0, "true peak {peak} dBTP exceeds -1 dBTP");
    assert!(
        integrated > source_i,
        "the quiet narration was lifted: {source_i} -> {integrated}"
    );
}

/// @verify=MED.MUX.2 — a loud 1 kHz narration (measured well above -14 LUFS) muxed onto a
/// colour clip is attenuated to -14 LUFS within 0.5 LU with a true peak at most -1 dBTP.
#[tokio::test]
async fn mux_attenuates_loud_narration_to_minus_fourteen_lufs() {
    require_media_tools();
    let config = scratch("mux-loud");
    let inputs = config.work_dir.join("inputs");
    colour_clip(&inputs, "film.mp4").await;
    loud_narration(&inputs, "loud.wav").await;
    let source = inputs.join("loud.wav");
    let (source_i, _) = measured_loudness(&source).await;
    assert!(
        source_i > -10.0,
        "the loud fixture measures well above -14 LUFS: {source_i} LUFS"
    );

    let result = mux(
        &json!({
            "video_url": "inputs/film.mp4",
            "audio_url": "inputs/loud.wav",
            "name": "loud-mastered.mp4"
        }),
        &config,
    )
    .await
    .expect("the loud narration muxes");
    assert_eq!(result["status"], json!("completed"));
    assert_eq!(result["output"], json!("loud-mastered.mp4"));

    let output = config.out_dir.join("loud-mastered.mp4");
    assert!(output.is_file(), "the muxed file lands in out_dir");
    let (integrated, peak) = measured_loudness(&output).await;
    assert!(
        (integrated - (-14.0)).abs() <= 0.5,
        "integrated loudness {integrated} LUFS is not -14 ± 0.5"
    );
    assert!(peak <= -1.0, "true peak {peak} dBTP exceeds -1 dBTP");
    assert!(
        integrated < source_i,
        "the loud narration was attenuated: {source_i} -> {integrated}"
    );
}

/// @verify=MED.MUX.3 — a subtitle-only mux over a colour clip that carries its own audio copies
/// that audio stream packet-for-packet and adds the mov_text subtitle track with its language.
#[tokio::test]
async fn subtitle_only_mux_copies_video_audio_and_adds_mov_text_track() {
    require_media_tools();
    let config = scratch("mux-subtitle");
    let inputs = config.work_dir.join("inputs");
    colour_clip_with_audio(&inputs, "film.mp4").await;
    std::fs::write(
        inputs.join("captions.srt"),
        "1\n00:00:00,000 --> 00:00:00,900\nHello captions\n",
    )
    .expect("write the SRT fixture");
    let source = inputs.join("film.mp4");
    let source_audio = probe_streams(&source, "a:0").await;
    let source_codec = source_audio["streams"][0]["codec_name"]
        .as_str()
        .expect("the source clip carries its own audio track")
        .to_owned();
    assert_eq!(source_codec, "aac", "{source_audio}");
    let source_digest = stream_packet_digest(&source, "0:a:0").await;

    let result = mux(
        &json!({
            "video_url": "inputs/film.mp4",
            "subtitle_url": "inputs/captions.srt",
            "subtitle_language": "nld",
            "name": "subbed.mp4"
        }),
        &config,
    )
    .await
    .expect("the subtitle-only mux succeeds");
    assert_eq!(result["status"], json!("completed"));
    assert_eq!(result["output"], json!("subbed.mp4"));

    let output = config.out_dir.join("subbed.mp4");
    assert!(output.is_file(), "the muxed file lands in out_dir");
    let audio = probe_streams(&output, "a:0").await;
    assert_eq!(
        audio["streams"][0]["codec_name"].as_str(),
        Some(source_codec.as_str()),
        "the video's own audio codec is kept: {audio}"
    );
    for field in ["sample_rate", "channels", "bit_rate"] {
        assert_eq!(
            audio["streams"][0][field], source_audio["streams"][0][field],
            "audio {field} matches the copied source stream: {audio}"
        );
    }
    assert_eq!(
        stream_packet_digest(&output, "0:a:0").await,
        source_digest,
        "the audio stream is copied, not re-encoded or mastered"
    );

    let subtitles = probe_streams(&output, "s:0").await;
    assert_eq!(
        subtitles["streams"][0]["codec_name"],
        json!("mov_text"),
        "{subtitles}"
    );
    assert_eq!(
        subtitles["streams"][0]["tags"]["language"],
        json!("nld"),
        "{subtitles}"
    );
}
