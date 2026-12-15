//! A refused analysis measurement names its field and its stable code (conveyor#2107 ANA.P5.2).
//!
//! The capture's quality block and beat grid are OpenCV/librosa arithmetic this build does not
//! compute; the executor refuses them by name rather than approximating from ffprobe output.

use conveyor_media::common::{CapabilityError, Config};
use conveyor_media::ffmpeg::analyze::{analyze_audio, analyze_video};
use serde_json::json;

fn config() -> Config {
    let dir = std::env::temp_dir().join(format!("media-refusal-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("the refusal fixture dir");
    Config {
        service: "test".to_string(),
        work_dir: dir.clone(),
        out_dir: dir,
    }
}

// @verify=ANA.P5.2
#[tokio::test]
async fn a_refused_measurement_names_its_field_and_code() {
    let audio = analyze_audio(
        &json!({ "input": "missing.wav", "beat_grid": true }),
        &config(),
    )
    .await
    .expect_err("a librosa grid must be refused");
    match audio {
        CapabilityError::Refused { code, message } => {
            assert_eq!(code, "requires_librosa");
            for field in [
                "bpm",
                "bpm_confidence",
                "beats",
                "onsets",
                "downbeats",
                "grid_source",
            ] {
                assert!(
                    message.contains(field),
                    "refusal did not name {field}: {message}"
                );
            }
        }
        other => panic!("expected a typed refusal, got {other}"),
    }

    let video = analyze_video(
        &json!({ "input": "missing.mp4", "compute_quality_metrics": true }),
        &config(),
    )
    .await
    .expect_err("OpenCV arithmetic must be refused");
    match video {
        CapabilityError::Refused { code, message } => {
            assert_eq!(code, "requires_opencv");
            for field in [
                "mean_sharpness",
                "motion_score",
                "dominant_colors",
                "overall_score",
                "motion_timeline",
                "visual_timeline",
            ] {
                assert!(
                    message.contains(field),
                    "refusal did not name {field}: {message}"
                );
            }
        }
        other => panic!("expected a typed refusal, got {other}"),
    }
}
