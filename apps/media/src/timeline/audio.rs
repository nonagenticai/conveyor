//! The master audio pass: two-pass `loudnorm` to the delivery contract.
//!
//! The timeline contract (video-editor-design §6.4/§6.5) is −14 LUFS integrated ±0.5 LU and true
//! peak at or below −1 dBTP. Pass one measures the assembled film; pass two applies the measured
//! values so the normaliser is not flying blind; the result is measured again and the job FAILS
//! when the delivered file is outside the contract — it never reports a mastered film it did not
//! master.

use std::path::Path;

use super::plan::{MASTER_LUFS, MASTER_TRUE_PEAK_DB};
use crate::common::{CapabilityError, Config, process};

/// The limiter target the loudnorm pass uses. It sits below the contract ceiling so the AAC
/// encode's inter-sample overshoot still lands at or under −1 dBTP.
const LIMITER_TRUE_PEAK_DB: f64 = -1.5;

/// What one measurement says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loudness {
    pub integrated_lufs: f64,
    pub true_peak_db: f64,
    /// Loudness range, fed back into the second pass.
    pub lra: f64,
    /// Gating threshold, fed back into the second pass.
    pub threshold: f64,
}

impl Loudness {
    /// Whether the measurement satisfies the delivery contract.
    pub fn meets_contract(&self) -> bool {
        (self.integrated_lufs - MASTER_LUFS).abs() <= 0.5
            && self.true_peak_db <= MASTER_TRUE_PEAK_DB
    }
}

fn failed(message: impl Into<String>) -> CapabilityError {
    CapabilityError::Failed(message.into())
}

/// Measure one file with loudnorm's own meter (`print_format=json`).
pub async fn measure(path: &Path) -> Result<Loudness, CapabilityError> {
    let finished = process::run(
        "ffmpeg",
        &[
            "-hide_banner".to_string(),
            "-nostats".to_string(),
            "-i".to_string(),
            path.display().to_string(),
            "-map".to_string(),
            "0:a:0".to_string(),
            "-af".to_string(),
            format!("loudnorm=I={MASTER_LUFS}:TP={LIMITER_TRUE_PEAK_DB}:LRA=11:print_format=json"),
            "-f".to_string(),
            "null".to_string(),
            "-".to_string(),
        ],
    )
    .await?;
    if !finished.ok() {
        return Err(failed(format!(
            "ffmpeg could not measure {:?}: {}",
            path,
            finished.tail()
        )));
    }
    parse_measurement(&finished.stderr)
        .ok_or_else(|| failed(format!("loudnorm printed no measurement for {path:?}")))
}

/// Parse the JSON block loudnorm prints to stderr.
fn parse_measurement(stderr: &str) -> Option<Loudness> {
    let start = stderr.rfind('{')?;
    let end = stderr.rfind('}')?;
    if end <= start {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(&stderr[start..=end]).ok()?;
    let number = |key: &str| -> Option<f64> {
        value.get(key).and_then(|value| {
            value
                .as_f64()
                .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
        })
    };
    Some(Loudness {
        integrated_lufs: number("input_i")?,
        true_peak_db: number("input_tp")?,
        lra: number("input_lra")?,
        threshold: number("input_thresh")?,
    })
}

/// Two-pass master: measure, apply loudnorm with the measured values, measure the delivery and
/// refuse an outside-contract result.
///
/// The video stream is copied; only the audio is re-encoded (AAC 192 kbps, 48 kHz stereo).
pub async fn master(
    input: &Path,
    output: &Path,
    _config: &Config,
) -> Result<Loudness, CapabilityError> {
    let measurement = measure(input).await?;

    let finished = process::run(
        "ffmpeg",
        &[
            "-y".to_string(),
            "-hide_banner".to_string(),
            "-loglevel".to_string(),
            "error".to_string(),
            "-i".to_string(),
            input.display().to_string(),
            "-map".to_string(),
            "0:v:0".to_string(),
            "-map".to_string(),
            "0:a:0".to_string(),
            "-c:v".to_string(),
            "copy".to_string(),
            "-af".to_string(),
            // No `offset`: loudnorm's offset is the first pass's small `target_offset`, not a
            // gain correction. Passing the measured-vs-target difference here made the dynamic
            // normaliser reproduce the input (measured: a −35.85 LUFS film came back −35.85).
            format!(
                "loudnorm=I={MASTER_LUFS}:TP={LIMITER_TRUE_PEAK_DB}:LRA=11:\
                 measured_I={}:measured_LRA={}:measured_TP={}:measured_thresh={}",
                measurement.integrated_lufs,
                measurement.lra,
                measurement.true_peak_db,
                measurement.threshold,
            ),
            "-c:a".to_string(),
            "aac".to_string(),
            "-b:a".to_string(),
            "192k".to_string(),
            "-ar".to_string(),
            "48000".to_string(),
            "-ac".to_string(),
            "2".to_string(),
            "-movflags".to_string(),
            "+faststart".to_string(),
            "-f".to_string(),
            "mp4".to_string(),
            output.display().to_string(),
        ],
    )
    .await?;
    if !finished.ok() {
        return Err(failed(format!(
            "ffmpeg could not master {:?}: {}",
            input,
            finished.tail()
        )));
    }

    let delivered = measure(output).await?;
    if !delivered.meets_contract() {
        return Err(failed(format!(
            "the master is outside the audio contract: integrated {:.1} LUFS (target {MASTER_LUFS} ±0.5), \
             true peak {:.1} dBTP (ceiling {MASTER_TRUE_PEAK_DB})",
            delivered.integrated_lufs, delivered.true_peak_db
        )));
    }
    Ok(delivered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_measurement_json_is_parsed_from_stderr() {
        let stderr = "noise\n{\n\t\"input_i\" : \"-14.02\",\n\t\"input_tp\" : \"-1.51\",\n\
                      \t\"input_lra\" : \"7.20\",\n\t\"input_thresh\" : \"-24.30\"\n}\n";
        let loudness = parse_measurement(stderr).expect("the block parses");
        assert_eq!(loudness.integrated_lufs, -14.02);
        assert_eq!(loudness.true_peak_db, -1.51);
        assert_eq!(loudness.lra, 7.20);
        assert!(loudness.meets_contract());
    }

    #[test]
    fn an_outside_contract_measurement_is_refused() {
        let loudness = Loudness {
            integrated_lufs: -16.0,
            true_peak_db: -3.0,
            lra: 5.0,
            threshold: -26.0,
        };
        assert!(!loudness.meets_contract());
        let hot = Loudness {
            integrated_lufs: -14.0,
            true_peak_db: -0.4,
            lra: 5.0,
            threshold: -24.0,
        };
        assert!(!hot.meets_contract());
    }
}
