//! `media.mux_video` — a stored video and its narration onto one deliverable.
//!
//! The reference compiler muxed narration inside its single compile request (`audio_url` per
//! shot). This port refuses that branch **by name** in `compile.rs` (`narration_not_supported`)
//! because the composer speaks the narration as its own registered action and hands the result
//! here: tearing the mux out of compile keeps one voice in each job, so a narration failure never
//! re-encodes the video and a mux failure never re-synthesises the voice. The kind is the
//! `media.mux_video` job (#1802 P4).
//!
//! Inputs are files in the job's work directory (the runner downloads the declared documents to
//! `inputs/<name>` first), so `video_url` and `audio_url` name paths inside
//! [`Config::work_dir`], never URLs. The picture is stream-copied — it was already encoded by
//! `media.compile_video`, and re-encoding it would only lose a generation — while the narration
//! is encoded to AAC after a two-pass loudness master to -14 LUFS / <= -1 dBTP (the same
//! contract the compile leg enforces, U4.P3.2). `-shortest` makes the narration, not the picture,
//! decide when the deliverable ends.
//!
//! An optional `subtitle_url` adds a soft `mov_text` subtitle stream (`-map <n>:s:0 -c:s
//! mov_text`). When it is supplied without `audio_url` the video's own audio track is copied, so
//! a timeline render that already carries per-chapter narration can gain soft subtitles without
//! re-encoding or replacing its audio (#2711 U2).
//!
//! An optional `subtitle_language` (a language tag such as `nld` or `nl-NL`: non-empty, at most 64
//! characters, ASCII alphanumeric plus `-` and `_`) tags the soft subtitle stream with
//! `-metadata:s:s:0 language=<tag>` so ffprobe reports the subtitle stream's language. It is only
//! meaningful with `subtitle_url`, so supplying it without `subtitle_url` is refused rather than
//! silently ignored.
//!
//! ## The output
//!
//! The encoded file is written to `config.out_dir/<name>` (`name` defaults to `muxed.mp4`), and
//! the result document names it with the hash of the bytes actually written:
//!
//! ```json
//! {"status":"completed","output":"walkthrough-narrated.mp4","content_type":"video/mp4",
//!  "bytes":1234,"sha256":"…"}
//! ```

use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::common::{CapabilityError, Config, process};

use super::compile;

/// The kind slug this module implements.
pub const KIND: &str = "media.mux_video";

/// The output file name when the request does not name one.
const DEFAULT_NAME: &str = "muxed.mp4";

/// The narration master's loudness target (integrated LUFS), the compile leg's U4.P3.2 target.
const NARRATION_MASTER_LUFS: f64 = -14.0;
/// The loudnorm true-peak ceiling: -1.5 dBTP leaves the AAC encoder its headroom so the delivered
/// track measures at or below -1 dBTP, matching the compile master's default.
const NARRATION_TRUE_PEAK: f64 = -1.5;
/// The master's loudness range, matching `compile.rs`'s `DEFAULT_LRA`.
const NARRATION_LRA: f64 = 11.0;

/// Mux one stored video with its narration.
pub async fn mux(params: &Value, config: &Config) -> Result<Value, CapabilityError> {
    let plan = Plan::parse(params, &config.work_dir)?;

    std::fs::create_dir_all(&config.work_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create {:?}: {error}", config.work_dir))
    })?;
    std::fs::create_dir_all(&config.out_dir).map_err(|error| {
        CapabilityError::Failed(format!("cannot create {:?}: {error}", config.out_dir))
    })?;

    let output = config.out_dir.join(&plan.name);
    // Kept at top-level indentation: the DF-U4.2 contract asserts these exact lines in the source.
    #[rustfmt::skip]
    let audio_args = [
        "-c:a",
        "aac",
        "-b:a",
        "128k",
        "-ar",
        "48000",
        "-ac",
        "2",
    ];
    let mut args = strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-i",
        &plan.video.display().to_string(),
    ]);
    let mut next_input = 1usize;
    let audio_input = if let Some(audio) = &plan.audio {
        args.push("-i".to_owned());
        args.push(audio.display().to_string());
        let index = next_input;
        next_input += 1;
        Some(index)
    } else {
        None
    };
    let subtitle_input = if let Some(subtitle) = &plan.subtitle {
        args.push("-i".to_owned());
        args.push(subtitle.display().to_string());
        let index = next_input;
        Some(index)
    } else {
        None
    };
    if let Some(audio_index) = audio_input {
        // The picture comes from the first input and the narration from the second: the compiled
        // video's own (silent) track is replaced, never mixed under the voice.
        args.push("-map".to_owned());
        args.push("0:v:0".to_owned());
        args.push("-map".to_owned());
        args.push(format!("{audio_index}:a:0"));
        args.push("-c:v".to_owned());
        args.push("copy".to_owned());
        let audio_path = plan
            .audio
            .as_ref()
            .expect("audio_input is Some only when the plan names an audio input");
        let filter = compile::master_filter(
            audio_path,
            NARRATION_MASTER_LUFS,
            NARRATION_TRUE_PEAK,
            NARRATION_LRA,
        )
        .await?;
        args.push("-af".to_owned());
        args.push(filter);
        args.extend(audio_args.iter().map(|argument| (*argument).to_owned()));
        args.push("-shortest".to_owned());
    } else {
        // No narration input: keep the rendered film's own picture and audio track.
        args.push("-map".to_owned());
        args.push("0:v:0".to_owned());
        args.push("-map".to_owned());
        args.push("0:a?".to_owned());
        args.push("-c:v".to_owned());
        args.push("copy".to_owned());
        args.push("-c:a".to_owned());
        args.push("copy".to_owned());
    }
    if let Some(subtitle_index) = subtitle_input {
        args.push("-map".to_owned());
        args.push(format!("{subtitle_index}:s:0"));
        args.push("-c:s".to_owned());
        args.push("mov_text".to_owned());
        if let Some(language) = &plan.subtitle_language {
            args.push("-metadata:s:s:0".to_owned());
            args.push(format!("language={language}"));
        }
    }
    for argument in ["-movflags", "+faststart", "-f", "mp4"] {
        args.push(argument.to_owned());
    }
    args.push(output.display().to_string());
    let finished = process::run("ffmpeg", &args).await?;
    if !finished.ok() {
        return Err(CapabilityError::Failed(format!(
            "ffmpeg could not mux the narration: {}",
            finished.tail()
        )));
    }

    let bytes = std::fs::read(&output).map_err(|error| {
        CapabilityError::Failed(format!(
            "ffmpeg reported success but wrote no video at {output:?}: {error}"
        ))
    })?;
    if bytes.is_empty() {
        return Err(CapabilityError::Failed(
            "ffmpeg wrote an empty video".to_string(),
        ));
    }
    let mastered_lufs = if plan.audio.is_some() {
        Some(compile::measure_lufs(&output).await?.ok_or_else(|| {
            CapabilityError::Failed(
                "the narration master ran but the delivered file could not be measured".to_string(),
            )
        })?)
    } else {
        None
    };
    let mut document = json!({
        "status": "completed",
        "output": plan.name,
        "content_type": "video/mp4",
        "bytes": bytes.len() as u64,
        "sha256": hex(&Sha256::digest(&bytes)),
    });
    if let Some(lufs) = mastered_lufs {
        document["mastered_lufs"] = json!(lufs);
    }
    Ok(document)
}

/// One parsed request.
struct Plan {
    video: PathBuf,
    audio: Option<PathBuf>,
    subtitle: Option<PathBuf>,
    subtitle_language: Option<String>,
    name: String,
}

impl Plan {
    fn parse(params: &Value, work_dir: &Path) -> Result<Self, CapabilityError> {
        let map = params
            .as_object()
            .ok_or_else(|| CapabilityError::Invalid("params must be a JSON object".to_string()))?;
        for key in map.keys() {
            match key.as_str() {
                "video_url" | "audio_url" | "subtitle_url" | "subtitle_language" | "name" => {}
                other => {
                    return Err(CapabilityError::Invalid(format!(
                        "unknown parameter {other:?}"
                    )));
                }
            }
        }

        // The output name is validated before either input is resolved: a call that names a
        // path is refused for that, not for a file the executor was never given.
        let name = output_name(map)?;
        let video = required_file(map, "video_url")?;
        let audio = optional_file(map, "audio_url")?;
        let subtitle = optional_file(map, "subtitle_url")?;
        if audio.is_none() && subtitle.is_none() {
            // The original narration mux's refusal, preserved when neither input is named.
            return Err(CapabilityError::Invalid(
                "audio_url: Field required".to_string(),
            ));
        }
        let subtitle_language = subtitle_language(map)?;
        if subtitle_language.is_some() && subtitle.is_none() {
            return Err(CapabilityError::Invalid(
                "subtitle_language requires subtitle_url".to_string(),
            ));
        }
        Ok(Self {
            video: process::resolve_input(work_dir, video)?,
            audio: match audio {
                Some(audio) => Some(process::resolve_input(work_dir, audio)?),
                None => None,
            },
            subtitle: match subtitle {
                Some(subtitle) => Some(process::resolve_input(work_dir, subtitle)?),
                None => None,
            },
            subtitle_language,
            name,
        })
    }
}

fn required_file<'a>(map: &'a Map<String, Value>, key: &str) -> Result<&'a str, CapabilityError> {
    optional_file(map, key)?
        .ok_or_else(|| CapabilityError::Invalid(format!("{key}: Field required")))
}

fn optional_file<'a>(
    map: &'a Map<String, Value>,
    key: &str,
) -> Result<Option<&'a str>, CapabilityError> {
    match map.get(key).filter(|value| !value.is_null()) {
        None => Ok(None),
        Some(value) => value
            .as_str()
            .filter(|name| !name.is_empty())
            .map(Some)
            .ok_or_else(|| CapabilityError::Invalid(format!("{key}: must be a non-empty string"))),
    }
}

fn subtitle_language(map: &Map<String, Value>) -> Result<Option<String>, CapabilityError> {
    let tag = match map
        .get("subtitle_language")
        .filter(|value| !value.is_null())
    {
        None => return Ok(None),
        Some(value) => value.as_str().ok_or_else(|| {
            CapabilityError::Invalid("subtitle_language must be a string".to_string())
        })?,
    };
    if tag.is_empty()
        || tag.len() > 64
        || !tag
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    {
        return Err(CapabilityError::Invalid(
            "subtitle_language must be a non-empty ASCII language tag (letters, digits, '-' or '_') of at most 64 characters"
                .to_string(),
        ));
    }
    Ok(Some(tag.to_owned()))
}

fn output_name(map: &Map<String, Value>) -> Result<String, CapabilityError> {
    let name = match map.get("name").filter(|value| !value.is_null()) {
        None => DEFAULT_NAME,
        Some(value) => value
            .as_str()
            .ok_or_else(|| CapabilityError::Invalid("name must be a string".to_string()))?,
    };
    if name.is_empty() || Path::new(name).file_name().and_then(|part| part.to_str()) != Some(name) {
        return Err(CapabilityError::Invalid(
            "name must be a bare file name, not a path".to_string(),
        ));
    }
    Ok(name.to_string())
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    /// A fresh work/out pair under the system temp directory, unique to one test invocation.
    fn scratch(tag: &str) -> Config {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default();
        let base = std::env::temp_dir().join(format!(
            "conveyor-media-mux-{tag}-{}-{nanos}",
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

    /// A one-second 320x180 colour clip, as `media.compile_video` would have produced.
    async fn colour_clip(directory: &Path, name: &str) {
        let output = directory.join(name);
        let args = strings(&[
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
        ]);
        let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
        assert!(finished.ok(), "generating {name}: {}", finished.tail());
    }

    /// A half-second tone, as `produce.speech` would have stored.
    async fn narration_wav(directory: &Path, name: &str) {
        let output = directory.join(name);
        let args = strings(&[
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=0.5",
            &output.display().to_string(),
        ]);
        let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
        assert!(finished.ok(), "generating {name}: {}", finished.tail());
    }

    /// The encoded file's real duration, read back with ffprobe.
    async fn measured_duration(path: &Path) -> f64 {
        let args = strings(&[
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            &path.display().to_string(),
        ]);
        let finished = process::run("ffprobe", &args).await.expect("ffprobe runs");
        assert!(finished.ok(), "probing {path:?}: {}", finished.tail());
        String::from_utf8_lossy(&finished.stdout)
            .trim()
            .parse()
            .expect("ffprobe reports a duration")
    }

    /// `ffprobe`'s codec name for the first stream of `selector`, if the file has one.
    async fn codec_of(path: &Path, selector: &str) -> Option<String> {
        let args = strings(&[
            "-v",
            "error",
            "-select_streams",
            selector,
            "-show_entries",
            "stream=codec_name",
            "-of",
            "csv=p=0",
            &path.display().to_string(),
        ]);
        let finished = process::run("ffprobe", &args).await.expect("ffprobe runs");
        assert!(finished.ok(), "probing {path:?}: {}", finished.tail());
        let codec = String::from_utf8_lossy(&finished.stdout).trim().to_owned();
        (!codec.is_empty()).then_some(codec)
    }

    #[tokio::test]
    async fn a_missing_video_is_refused() {
        let error = mux(
            &json!({"audio_url": "inputs/voice.wav"}),
            &scratch("no-video"),
        )
        .await
        .expect_err("video_url is required");
        assert!(error.to_string().contains("video_url"), "{error}");
    }

    #[tokio::test]
    async fn a_missing_audio_is_refused() {
        let error = mux(
            &json!({"video_url": "inputs/film.mp4"}),
            &scratch("no-audio"),
        )
        .await
        .expect_err("audio_url is required");
        assert!(error.to_string().contains("audio_url"), "{error}");
    }

    #[tokio::test]
    async fn an_unknown_parameter_is_refused() {
        let error = mux(
            &json!({
                "video_url": "inputs/film.mp4",
                "audio_url": "inputs/voice.wav",
                "music": "bed.mp3"
            }),
            &scratch("unknown"),
        )
        .await
        .expect_err("the schema is closed");
        assert!(error.to_string().contains("unknown parameter"), "{error}");
    }

    #[tokio::test]
    async fn a_path_is_not_a_bare_output_name() {
        let error = mux(
            &json!({
                "video_url": "inputs/film.mp4",
                "audio_url": "inputs/voice.wav",
                "name": "../escape.mp4"
            }),
            &scratch("path-name"),
        )
        .await
        .expect_err("the output is a bare file name");
        assert!(error.to_string().contains("bare file name"), "{error}");
    }

    #[tokio::test]
    async fn a_narration_track_is_muxed_onto_the_video() {
        if !(process::available("ffmpeg") && process::available("ffprobe")) {
            eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
            return;
        }
        let config = scratch("muxes");
        let inputs = config.work_dir.join("inputs");
        colour_clip(&inputs, "film.mp4").await;
        narration_wav(&inputs, "voice.wav").await;

        let result = mux(
            &json!({
                "video_url": "inputs/film.mp4",
                "audio_url": "inputs/voice.wav",
                "name": "narrated.mp4"
            }),
            &config,
        )
        .await
        .expect("the narration muxes");

        let output = config.out_dir.join("narrated.mp4");
        assert!(output.is_file(), "the muxed file lands in out_dir");
        assert_eq!(result["status"], json!("completed"));
        assert_eq!(result["output"], json!("narrated.mp4"));
        assert_eq!(result["content_type"], json!("video/mp4"));
        assert!(result["bytes"].as_u64().expect("bytes is a number") > 0);

        // The picture survives as an h264 stream (a stream copy, not a second encode) and the
        // narration becomes the file's AAC audio track.
        assert_eq!(codec_of(&output, "v:0").await.as_deref(), Some("h264"));
        assert_eq!(codec_of(&output, "a:0").await.as_deref(), Some("aac"));

        // `-shortest` ends the deliverable with the narration (0.5 s), not the picture (1 s).
        let measured = measured_duration(&output).await;
        assert!(
            (measured - 0.5).abs() < 0.2,
            "the mux is {measured}s, expected ~0.5s"
        );
    }

    /// The subtitle stream's codec name and language tag, read back with ffprobe.
    async fn subtitle_stream(path: &Path) -> Value {
        let args = strings(&[
            "-v",
            "error",
            "-select_streams",
            "s:0",
            "-show_entries",
            "stream=codec_name:stream_tags=language",
            "-of",
            "json",
            &path.display().to_string(),
        ]);
        let finished = process::run("ffprobe", &args).await.expect("ffprobe runs");
        assert!(finished.ok(), "probing {path:?}: {}", finished.tail());
        serde_json::from_slice(&finished.stdout).expect("ffprobe json")
    }

    #[tokio::test]
    async fn a_subtitle_language_without_subtitles_is_refused() {
        let error = mux(
            &json!({
                "video_url": "inputs/film.mp4",
                "audio_url": "inputs/voice.wav",
                "subtitle_language": "nld"
            }),
            &scratch("lang-no-subtitle"),
        )
        .await
        .expect_err("subtitle_language needs subtitle_url");
        assert!(error.to_string().contains("subtitle_language"), "{error}");
    }

    #[tokio::test]
    async fn a_malformed_subtitle_language_is_refused() {
        for tag in ["", "nl NL", "nld!", "x/y"] {
            let error = mux(
                &json!({
                    "video_url": "inputs/film.mp4",
                    "subtitle_url": "inputs/captions.srt",
                    "subtitle_language": tag
                }),
                &scratch("lang-bad"),
            )
            .await
            .expect_err("an invalid subtitle language tag is refused");
            assert!(
                error.to_string().contains("subtitle_language"),
                "{tag:?}: {error}"
            );
        }
    }

    #[tokio::test]
    async fn subtitle_only_mux_adds_mov_text_track_with_language() {
        if !(process::available("ffmpeg") && process::available("ffprobe")) {
            eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
            return;
        }
        let config = scratch("subtitle-language");
        let inputs = config.work_dir.join("inputs");
        colour_clip(&inputs, "film.mp4").await;
        std::fs::write(
            inputs.join("captions.srt"),
            "1\n00:00:00,000 --> 00:00:00,900\nHello captions\n",
        )
        .expect("write the SRT fixture");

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
        assert_eq!(codec_of(&output, "v:0").await.as_deref(), Some("h264"));
        assert_eq!(codec_of(&output, "s:0").await.as_deref(), Some("mov_text"));
        let info = subtitle_stream(&output).await;
        assert_eq!(
            info["streams"][0]["codec_name"],
            json!("mov_text"),
            "{info}"
        );
        assert_eq!(
            info["streams"][0]["tags"]["language"],
            json!("nld"),
            "{info}"
        );
        let measured = measured_duration(&output).await;
        assert!(
            (measured - 1.0).abs() < 0.2,
            "the mux is {measured}s, expected ~1.0s"
        );
    }

    /// A one-second 1 kHz tone at `volume` (an ffmpeg volume filter argument such as "-30dB").
    async fn narration_wav_at_volume(directory: &Path, name: &str, volume: &str) {
        let output = directory.join(name);
        let args = strings(&[
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=1000:duration=1",
            "-af",
            &format!("volume={volume}"),
            &output.display().to_string(),
        ]);
        let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
        assert!(finished.ok(), "generating {name}: {}", finished.tail());
    }

    /// The delivered file's integrated loudness and true peak, through the compile leg's
    /// loudnorm measurement.
    async fn measured_loudness(path: &Path) -> (f64, f64) {
        let measured = compile::measure_loudness(path)
            .await
            .expect("ffmpeg measures the output")
            .expect("the output carries measurable audio");
        (
            measured
                .input_i
                .parse::<f64>()
                .expect("input_i is a number"),
            measured
                .input_tp
                .parse::<f64>()
                .expect("input_tp is a number"),
        )
    }

    /// @verify=MED.MUX.1 — a quiet narration is lifted to minus fourteen LUFS.
    #[tokio::test]
    async fn mux_lifts_quiet_narration_to_minus_fourteen_lufs() {
        if !(process::available("ffmpeg") && process::available("ffprobe")) {
            eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
            return;
        }
        let config = scratch("mux-quiet");
        let inputs = config.work_dir.join("inputs");
        colour_clip(&inputs, "film.mp4").await;
        narration_wav_at_volume(&inputs, "voice.wav", "-30dB").await;

        let result = mux(
            &json!({
                "video_url": "inputs/film.mp4",
                "audio_url": "inputs/voice.wav",
                "name": "quiet.mp4",
            }),
            &config,
        )
        .await
        .expect("the quiet narration muxes");

        let output = config.out_dir.join("quiet.mp4");
        let (integrated, true_peak) = measured_loudness(&output).await;
        assert!(
            (integrated - -14.0).abs() <= 0.5,
            "the delivered narration must measure -14 LUFS within 0.5 LU, measured {integrated:.2}"
        );
        assert!(
            true_peak <= -1.0,
            "the delivered narration's true peak must be at most -1 dBTP, measured {true_peak:.2}"
        );
        let recorded = result["mastered_lufs"]
            .as_f64()
            .expect("the mux result records mastered_lufs");
        assert!(
            (recorded - integrated).abs() <= 0.5,
            "the recorded mastered_lufs ({recorded}) must agree with the delivered measurement ({integrated:.2})"
        );
    }

    /// @verify=MED.MUX.2 — a loud narration is attenuated to minus fourteen LUFS.
    #[tokio::test]
    async fn mux_attenuates_loud_narration_to_minus_fourteen_lufs() {
        if !(process::available("ffmpeg") && process::available("ffprobe")) {
            eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
            return;
        }
        let config = scratch("mux-loud");
        let inputs = config.work_dir.join("inputs");
        colour_clip(&inputs, "film.mp4").await;
        narration_wav_at_volume(&inputs, "voice.wav", "8dB").await;

        mux(
            &json!({
                "video_url": "inputs/film.mp4",
                "audio_url": "inputs/voice.wav",
                "name": "loud.mp4",
            }),
            &config,
        )
        .await
        .expect("the loud narration muxes");

        let output = config.out_dir.join("loud.mp4");
        let (integrated, true_peak) = measured_loudness(&output).await;
        assert!(
            (integrated - -14.0).abs() <= 0.5,
            "the delivered narration must measure -14 LUFS within 0.5 LU, measured {integrated:.2}"
        );
        assert!(
            true_peak <= -1.0,
            "the delivered narration's true peak must be at most -1 dBTP, measured {true_peak:.2}"
        );
    }
}
