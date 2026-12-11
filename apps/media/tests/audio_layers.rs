//! Audio layering and the film bound, proven through the crate's public API with a real ffmpeg.
//!
//! @verify=MED.P3.1 — an ambient bed, a narration clip, the per-shot audio settings, accent SFX
//!   and a second shot's own (muted) audio mix in shot order: each layer is measured in its own
//!   band, the muted layer is absent, and the result reports the mixed duration.
//! @verify=MED.P3.2 — `max_seconds` cuts a film whose shots would exceed the bound; the result
//!   reports the cut duration rather than a refusal.
//!
//! Each layer carries a distinct sine frequency, so a narrow band pass isolates it from the mix.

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
        "conveyor-media-audio-{tag}-{}-{nanos}",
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

/// A one-second 320x180 colour clip with no audio stream.
async fn silent_clip(directory: &Path, name: &str, colour: &str) {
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

/// A one-second colour clip carrying its own 3 kHz tone at narration level (far from the
/// ambient 220 Hz and narration 440 Hz bands, so a narrow pass isolates it cleanly).
async fn own_tone_clip(directory: &Path, name: &str) {
    run(strings(&[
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
        "sine=frequency=3000:duration=1:sample_rate=48000",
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

/// A WAV tone fixture: `frequency` Hz for `seconds`, at `volume_db`.
async fn tone_wav(directory: &Path, name: &str, frequency: u32, seconds: f64, volume_db: f64) {
    run(strings(&[
        "-y",
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        &format!("sine=frequency={frequency}:duration={seconds}:sample_rate=48000"),
        "-af",
        &format!("volume={volume_db}dB"),
        "-ar",
        "48000",
        "-ac",
        "2",
        &directory.join(name).display().to_string(),
    ]))
    .await;
}

/// The mean level (dB) of a narrow band around `frequency` in `[start, end)`.
async fn band_mean_volume(path: &Path, start: f64, end: f64, frequency: u32) -> f64 {
    let filter = format!(
        "atrim=start={start}:end={end},\
         bandpass=f={frequency}:width_type=h:width=60,\
         bandpass=f={frequency}:width_type=h:width=60,volumedetect"
    );
    let finished = process::run(
        "ffmpeg",
        &strings(&[
            "-hide_banner",
            "-i",
            &path.display().to_string(),
            "-af",
            &filter,
            "-f",
            "null",
            "-",
        ]),
    )
    .await
    .expect("ffmpeg runs");
    assert!(finished.ok(), "measuring {path:?}: {}", finished.tail());
    let line = finished
        .stderr
        .lines()
        .find(|line| line.contains("mean_volume:"))
        .unwrap_or_else(|| panic!("volumedetect reports no mean_volume: {}", finished.tail()));
    line.split("mean_volume:")
        .nth(1)
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|value| value.parse::<f64>().ok())
        .unwrap_or_else(|| panic!("cannot parse mean_volume from {line:?}"))
}

/// The delivered file's duration as ffprobe reports it.
async fn measured_duration(path: &Path) -> f64 {
    let finished = process::run(
        "ffprobe",
        &strings(&[
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            &path.display().to_string(),
        ]),
    )
    .await
    .expect("ffprobe runs");
    assert!(finished.ok(), "probing {path:?}: {}", finished.tail());
    String::from_utf8_lossy(&finished.stdout)
        .trim()
        .parse()
        .expect("ffprobe reports a duration")
}

// @verify=MED.P3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ambient_narration_shot_audio_and_sfx_mix() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("layers");
    silent_clip(&config.work_dir, "quiet.mp4", "red").await;
    own_tone_clip(&config.work_dir, "own.mp4").await;
    tone_wav(&config.work_dir, "voice.wav", 440, 1.0, 0.0).await;
    tone_wav(&config.work_dir, "ambient.wav", 220, 2.0, 12.0).await;
    tone_wav(&config.work_dir, "sfx.wav", 1000, 0.3, 0.0).await;

    let request = |gain_db: f64| {
        json!({
            "name": "layers.mp4",
            "shots": [
                {
                    "id": "s1",
                    "seconds": 1.0,
                    "video_url": "quiet.mp4",
                    "audio_url": "voice.wav",
                    "audio": {"gain_db": gain_db, "fade_in_s": 0.0, "fade_out_s": 0.0},
                    "sfx": [{"url": "sfx.wav", "at_seconds": 0.5, "gain_db": 0.0}]
                },
                {
                    "id": "s2",
                    "seconds": 1.0,
                    "video_url": "own.mp4",
                    "audio": {"mute": true}
                }
            ],
            "ambient": [{"url": "ambient.wav", "gain_db": -20, "start_seconds": 0.0}]
        })
    };

    let result = compile(&request(0.0), &config)
        .await
        .expect("the layered request compiles");
    assert_eq!(result["status"], json!("completed"));
    assert_eq!(result["duration_seconds"], json!(2.0));
    let output = config.out_dir.join("layers.mp4");
    assert!(output.is_file(), "the mixed film lands in out_dir");
    assert!(
        (measured_duration(&output).await - 2.0).abs() < 0.2,
        "the mixed film is 2.0s"
    );

    // The ambient bus is present under both shots (the first shot's narration ducks it, so the
    // quiet-post-narration shot is where its resting level is measured cleanly).
    let ambient_resting = band_mean_volume(&output, 1.2, 1.8, 220).await;
    eprintln!("ambient (220 Hz) under shot 2: {ambient_resting:.1} dB");
    assert!(
        ambient_resting > -45.0,
        "the ambient bed must be audible at its declared level under shot 2: \
         {ambient_resting:.1} dB"
    );

    // The narration exists only over shot 1.
    let narration = band_mean_volume(&output, 0.1, 0.4, 440).await;
    let after_narration = band_mean_volume(&output, 1.2, 1.5, 440).await;
    eprintln!("narration (440 Hz): shot 1 {narration:.1} dB, shot 2 {after_narration:.1} dB");
    assert!(
        narration > -35.0,
        "the narration must be audible over its shot: {narration:.1} dB"
    );
    assert!(
        narration - after_narration > 12.0,
        "no narration may leak into the shot it does not cover: shot 1 {narration:.1} dB, \
         shot 2 {after_narration:.1} dB"
    );

    // The SFX lands at its declared offset, not at the shot's head.
    let sfx_window = band_mean_volume(&output, 0.55, 0.9, 1000).await;
    let before_sfx = band_mean_volume(&output, 0.05, 0.45, 1000).await;
    eprintln!("sfx (1000 Hz): before {before_sfx:.1} dB, window {sfx_window:.1} dB");
    assert!(
        sfx_window - before_sfx > 10.0,
        "the accent SFX must start at its declared offset: before {before_sfx:.1} dB, \
         window {sfx_window:.1} dB"
    );

    // The second shot's own tone is muted by its per-shot audio settings.
    let muted = band_mean_volume(&output, 1.2, 1.8, 3000).await;
    eprintln!("shot 2's muted own tone (3000 Hz): {muted:.1} dB");
    assert!(
        muted < -45.0,
        "the per-shot `audio.mute` must drop the shot's own tone: {muted:.1} dB"
    );

    // The declared per-shot gain applies: the same request at -6 dB is measurably quieter.
    let quiet = compile(&request(-6.0), &config)
        .await
        .expect("the -6 dB request compiles");
    assert_eq!(quiet["status"], json!("completed"));
    let quiet_output = config.out_dir.join("layers.mp4");
    let quiet_narration = band_mean_volume(&quiet_output, 0.1, 0.4, 440).await;
    let delta = narration - quiet_narration;
    eprintln!("narration gain: 0 dB {narration:.1} dB, -6 dB {quiet_narration:.1} dB");
    assert!(
        (4.5..=7.5).contains(&delta),
        "the per-shot -6 dB gain must attenuate the narration by ~6 dB, measured {delta:.1} dB"
    );
}

// @verify=MED.P3.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn max_seconds_bounds_the_film() {
    if !(process::available("ffmpeg") && process::available("ffprobe")) {
        eprintln!("ffmpeg/ffprobe not installed; skipping the end-to-end case");
        return;
    }
    let config = scratch("max-seconds");
    tone_wav(&config.work_dir, "voice2.wav", 440, 2.0, 0.0).await;

    // The control: the same shot without a bound delivers the narration's two seconds.
    let unbounded = json!({
        "name": "unbounded.mp4",
        "shots": [{"id": "s1", "seconds": 2.0, "audio_url": "voice2.wav"}]
    });
    let result = compile(&unbounded, &config)
        .await
        .expect("the unbounded request compiles");
    assert_eq!(result["duration_seconds"], json!(2.0));
    let delivered = measured_duration(&config.out_dir.join("unbounded.mp4")).await;
    assert!(
        (delivered - 2.0).abs() < 0.2,
        "the control film is the narration's 2.0s, measured {delivered:.2}"
    );

    // The bound: `max_seconds` cuts the film at the declared ceiling, not a refusal.
    let bounded = json!({
        "name": "bounded.mp4",
        "shots": [{"id": "s1", "seconds": 2.0, "audio_url": "voice2.wav", "max_seconds": 1.0}]
    });
    let result = compile(&bounded, &config)
        .await
        .expect("a max_seconds request renders instead of refusing");
    assert_eq!(result["status"], json!("completed"));
    assert_eq!(result["duration_seconds"], json!(1.0));
    let delivered = measured_duration(&config.out_dir.join("bounded.mp4")).await;
    eprintln!("bounded film: {delivered:.2}s (bound 1.0)");
    assert!(
        (delivered - 1.0).abs() < 0.2,
        "the film must be cut at the declared bound, measured {delivered:.2}s"
    );
}
