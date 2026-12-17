//! Residual validation at the media executor's public boundary.
//!
//! @verify=RES-1.1 — a mastering pair whose true-peak ceiling is at or below the effective
//!   loudness target is refused with a `mastering.true_peak` error; a valid pair is accepted.
//! @verify=RES-1.3 — the browser candidate list includes `/opt/google/chrome/google-chrome`,
//!   ordered between `google-chrome-stable` and the macOS developer fallback, and keeps a
//!   configured `CHROME_BIN` first.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use conveyor_media::browser::record::chrome_candidates;
use conveyor_media::common::{CapabilityError, Config, process};
use conveyor_media::ffmpeg::compile::compile;
use serde_json::json;

fn scratch(tag: &str) -> Config {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-media-residuals-{tag}-{}-{nanos}",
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

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

async fn run(args: Vec<String>) {
    let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
    assert!(finished.ok(), "ffmpeg: {}", finished.tail());
}

/// A one-second colour clip carrying a 1 kHz tone, so the master has a real integrated
/// loudness to land on.
async fn narrated_clip(directory: &Path, name: &str) {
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

// @verify=RES-1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mastering_true_peak_must_be_above_the_loudness_target() {
    let config = scratch("true-peak");

    let refused = compile(
        &json!({
            "shots": [{"id": "s1", "seconds": 1.0}],
            "mastering": {"loudness_target": -6.0, "true_peak": -8.0}
        }),
        &config,
    )
    .await;
    match refused {
        Err(CapabilityError::Invalid(message)) => {
            assert!(message.contains("true_peak"), "{message}");
        }
        Err(other) => panic!("expected an invalid mastering refusal, got {other}"),
        Ok(_) => panic!("a true peak below the loudness target must be refused"),
    }

    let refused = compile(
        &json!({
            "shots": [{"id": "s1", "seconds": 1.0}],
            "master_lufs": -5.0,
            "mastering": {"true_peak": -6.0}
        }),
        &config,
    )
    .await;
    match refused {
        Err(CapabilityError::Invalid(message)) => {
            assert!(message.contains("true_peak"), "{message}");
        }
        Err(other) => panic!("expected an invalid mastering refusal, got {other}"),
        Ok(_) => panic!("an explicit master_lufs at the true peak must be refused"),
    }

    if !process::available("ffmpeg") {
        eprintln!("ffmpeg not installed; skipping the accepted compile case");
        return;
    }
    narrated_clip(&config.work_dir, "one.mp4").await;
    let accepted = compile(
        &json!({
            "name": "mastered.mp4",
            "shots": [{"id": "s1", "seconds": 1.0, "video_url": "one.mp4"}],
            "mastering": {"loudness_target": -14.0, "true_peak": -2.0}
        }),
        &config,
    )
    .await
    .unwrap_or_else(|error| {
        panic!("a true peak above the loudness target must be accepted: {error}")
    });
    assert_eq!(accepted["status"], json!("completed"));
    assert!(accepted["mastered_lufs"].is_number());
}

// @verify=RES-1.3
#[test]
fn chrome_candidates_include_the_opt_google_install() {
    let candidates = chrome_candidates(None);
    let opt_google = PathBuf::from("/opt/google/chrome/google-chrome");
    let developer = PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome");
    let stable = PathBuf::from("/usr/bin/google-chrome-stable");
    assert!(candidates.contains(&PathBuf::from("/usr/bin/chromium")));
    assert!(candidates.contains(&opt_google));
    assert!(candidates.contains(&developer));
    let opt_index = candidates
        .iter()
        .position(|candidate| candidate == &opt_google)
        .expect("the opt Google Chrome candidate is listed");
    let stable_index = candidates
        .iter()
        .position(|candidate| candidate == &stable)
        .expect("the google-chrome-stable candidate is listed");
    let developer_index = candidates
        .iter()
        .position(|candidate| candidate == &developer)
        .expect("the developer fallback candidate is listed");
    assert!(stable_index < opt_index && opt_index < developer_index);

    let configured = chrome_candidates(Some(OsStr::new("/nonexistent/chrome-bin")));
    assert_eq!(
        configured.first().map(PathBuf::as_path),
        Some(Path::new("/nonexistent/chrome-bin"))
    );
    assert!(configured.contains(&opt_google));
    assert!(configured.contains(&PathBuf::from("/usr/bin/chromium")));
    assert!(configured.contains(&developer));
}
