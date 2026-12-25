//! The master audio pass: measure, apply a measured gain with a limiter, and measure the delivery.
//!
//! The timeline contract (video-editor-design §6.4/§6.5) is −14 LUFS integrated ±0.5 LU and true
//! peak at or below −1 dBTP. Pass one measures the assembled film; the delivery pass applies the
//! measured gain to the target and a limiter beneath the true-peak ceiling; the delivery is
//! measured again and a residual miss is corrected once. The job FAILS when the delivered file is
//! still outside the contract — it never reports a mastered film it did not master.

use std::path::Path;

use super::plan::{MASTER_LUFS, MASTER_TRUE_PEAK_DB};
use crate::common::{CapabilityError, Config, process};

/// The true-peak target the measurement pass meters against. It sits below the contract ceiling so
/// the AAC encode's inter-sample overshoot still lands at or under −1 dBTP.
const LIMITER_TRUE_PEAK_DB: f64 = -1.5;

/// The limiter's sample-peak ceiling: −1.5 dBFS as a linear amplitude (10^(−1.5/20) ≈ 0.8414).
const LIMITER_CEILING: f64 = 0.8414;

/// What one measurement says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loudness {
    pub integrated_lufs: f64,
    pub true_peak_db: f64,
    /// Loudness range of the measurement.
    pub lra: f64,
    /// Gating threshold of the measurement.
    pub threshold: f64,
}

impl Loudness {
    /// The measurement of a film with no measurable audio: loudnorm reports `-inf` for both
    /// integrated loudness and true peak (or no audio stream exists at all).
    pub fn silent() -> Self {
        Self {
            integrated_lufs: f64::NEG_INFINITY,
            true_peak_db: f64::NEG_INFINITY,
            lra: 0.0,
            threshold: -70.0,
        }
    }

    /// Whether the measurement carries no finite loudness: a silent film or a film with no audio
    /// stream. A silent input cannot be moved onto a loudness target, so its master emits a
    /// canonical silent track instead of applying an infinite gain.
    pub fn is_silent(&self) -> bool {
        !self.integrated_lufs.is_finite() || !self.true_peak_db.is_finite()
    }

    /// Whether the measurement satisfies the delivery contract.
    pub fn meets_contract(&self) -> bool {
        self.meets_target(MASTER_LUFS, MASTER_TRUE_PEAK_DB)
    }

    /// Whether the measurement lands within 0.5 LU of `master_lufs` and at or below the
    /// true-peak ceiling `true_peak_db`. Silence is the one measurement that satisfies the
    /// contract without meeting the loudness band: there is no signal to master.
    pub fn meets_target(&self, master_lufs: f64, true_peak_db: f64) -> bool {
        if self.is_silent() {
            return true;
        }
        (self.integrated_lufs - master_lufs).abs() <= 0.5 && self.true_peak_db <= true_peak_db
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
            // Optional audio mapping: a film with no audio stream still measures as silence
            // instead of failing before the master can write a silent track.
            "-map".to_string(),
            "0:a:0?".to_string(),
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
    Ok(parse_measurement(&finished.stderr).unwrap_or_else(Loudness::silent))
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

/// The gain, in dB, that moves a measured integrated loudness onto the master target.
///
/// The delivery pass is a static gain rather than loudnorm's second pass: dynamic `loudnorm`
/// cannot settle on short, high-crest narration (measured on ffmpeg 5.1: a 2.187 s film measured
/// −30.2 LUFS and mastered anywhere between −30.2 and −13.6), while the gain is exact for a film
/// that is already mixed (measured: a −13.3 LUFS render gains −0.7 dB back onto −14).
fn gain_to_target_lufs(measured_lufs: f64, master_lufs: f64) -> f64 {
    if !measured_lufs.is_finite() || !master_lufs.is_finite() {
        // A silent (non-finite) measurement has no gain to target; the silent master path
        // emits silence instead of asking ffmpeg for an infinite dB gain.
        return 0.0;
    }
    master_lufs - measured_lufs
}

/// The limiter's sample-peak ceiling for a given true-peak ceiling: half a dB below it so the
/// AAC encode's inter-sample overshoot still lands at or under the contract ceiling.
fn limiter_ceiling(true_peak_db: f64) -> f64 {
    // ffmpeg's alimiter accepts limit in [0.0625, 1]; a validated true-peak ceiling of at
    // least -9 dBTP keeps the sample ceiling well above the filter's floor.
    let ceiling_db = (true_peak_db - 0.5).max(-24.0);
    ((10f64.powf(ceiling_db / 20.0)) * 10_000.0).round() / 10_000.0
}

/// The delivery pass's audio filter: the measured gain to the target, then the limiter that keeps
/// the peak under the contract. The limiter's `latency` option is not set: it only delays or
/// compensates the signal, which is immaterial to a mastering pass, and ffmpeg 4.4 rejects it.
fn delivery_filter(gain_db: f64, true_peak_db: f64) -> String {
    let ceiling = if (true_peak_db - MASTER_TRUE_PEAK_DB).abs() < 1e-9 {
        LIMITER_CEILING
    } else {
        limiter_ceiling(true_peak_db)
    };
    format!("volume={gain_db:.1}dB,alimiter=limit={ceiling:.4}:level=false")
}

fn delivery_arguments_for(
    input: &Path,
    output: &Path,
    gain_db: f64,
    true_peak_db: f64,
    duration_seconds: f64,
) -> Vec<String> {
    vec![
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
        delivery_filter(gain_db, true_peak_db),
        "-c:a".to_string(),
        "aac".to_string(),
        "-b:a".to_string(),
        "192k".to_string(),
        "-ar".to_string(),
        "48000".to_string(),
        "-ac".to_string(),
        "2".to_string(),
        // #3587: the mastered container ends exactly at the plan duration; without this the
        // per-chapter AAC priming/padding leaves the film a few frames past the plan.
        "-t".to_string(),
        format!("{duration_seconds:.6}"),
        "-movflags".to_string(),
        "+faststart".to_string(),
        "-f".to_string(),
        "mp4".to_string(),
        output.display().to_string(),
    ]
}

/// One delivery encode: the film's picture copied, its audio gained and limited.
async fn encode_delivery(
    input: &Path,
    output: &Path,
    gain_db: f64,
    true_peak_db: f64,
    duration_seconds: f64,
) -> Result<(), CapabilityError> {
    let arguments = delivery_arguments_for(input, output, gain_db, true_peak_db, duration_seconds);
    let finished = process::run("ffmpeg", &arguments).await?;
    if !finished.ok() {
        return Err(failed(format!(
            "ffmpeg could not master {:?}: {}",
            input,
            finished.tail()
        )));
    }
    Ok(())
}

/// The silent master's arguments: the film's picture copied and a canonical 48 kHz stereo AAC
/// silence track generated for the picture's duration. No loudnorm gain is computed, so a silent
/// film can never ask ffmpeg for an infinite gain.
fn silent_delivery_arguments_for(
    input: &Path,
    output: &Path,
    duration_seconds: f64,
) -> Vec<String> {
    vec![
        "-y".to_string(),
        "-hide_banner".to_string(),
        "-loglevel".to_string(),
        "error".to_string(),
        "-i".to_string(),
        input.display().to_string(),
        "-f".to_string(),
        "lavfi".to_string(),
        "-i".to_string(),
        "anullsrc=channel_layout=stereo:sample_rate=48000".to_string(),
        "-map".to_string(),
        "0:v:0".to_string(),
        "-map".to_string(),
        "1:a:0".to_string(),
        "-c:v".to_string(),
        "copy".to_string(),
        "-c:a".to_string(),
        "aac".to_string(),
        "-b:a".to_string(),
        "192k".to_string(),
        "-ar".to_string(),
        "48000".to_string(),
        "-ac".to_string(),
        "2".to_string(),
        "-t".to_string(),
        format!("{duration_seconds:.6}"),
        "-movflags".to_string(),
        "+faststart".to_string(),
        "-f".to_string(),
        "mp4".to_string(),
        output.display().to_string(),
    ]
}

/// Encode the canonical silent delivery for a film with no measurable audio.
async fn encode_silence(
    input: &Path,
    output: &Path,
    duration_seconds: f64,
) -> Result<(), CapabilityError> {
    let arguments = silent_delivery_arguments_for(input, output, duration_seconds);
    let finished = process::run("ffmpeg", &arguments).await?;
    if !finished.ok() {
        return Err(failed(format!(
            "ffmpeg could not write the silent master for {:?}: {}",
            input,
            finished.tail()
        )));
    }
    Ok(())
}

/// Master at the default loudness contract (-14 LUFS ±0.5, true peak ≤ -1 dBTP).
pub async fn master(
    input: &Path,
    output: &Path,
    config: &Config,
    duration_seconds: f64,
) -> Result<Loudness, CapabilityError> {
    master_with_contract(
        input,
        output,
        config,
        MASTER_LUFS,
        MASTER_TRUE_PEAK_DB,
        duration_seconds,
    )
    .await
}

/// Master: measure, apply the measured gain with the limiter, measure the delivery and correct a
/// residual miss once; refuse an outside-contract result. The integrated target `master_lufs` and
/// true-peak ceiling `true_peak_db` come from the plan's audio contract.
///
/// The video stream is copied; only the audio is re-encoded (AAC 192 kbps, 48 kHz stereo). At most
/// two delivery encodes occur: the measured gain, and — only when the delivery misses the band —
/// one residual correction from the same input.
pub async fn master_with_contract(
    input: &Path,
    output: &Path,
    _config: &Config,
    master_lufs: f64,
    true_peak_db: f64,
    duration_seconds: f64,
) -> Result<Loudness, CapabilityError> {
    let measurement = measure(input).await?;
    if measurement.is_silent() {
        encode_silence(input, output, duration_seconds).await?;
        let delivered = measure(output).await?;
        if !delivered.is_silent() {
            return Err(failed(format!(
                "the silent master of {input:?} unexpectedly produced measurable audio: {:?}",
                delivered
            )));
        }
        return Ok(delivered);
    }

    let gain = gain_to_target_lufs(measurement.integrated_lufs, master_lufs);
    encode_delivery(input, output, gain, true_peak_db, duration_seconds).await?;
    let delivered = measure(output).await?;
    if delivered.is_silent() {
        return Err(failed(format!(
            "the master delivered a silent track for audible input {input:?}"
        )));
    }
    if delivered.meets_target(master_lufs, true_peak_db) {
        return Ok(delivered);
    }

    // The limiter's peak clamp can hold the integrated level short of the gain's prediction, so
    // one residual correction is applied from the delivery's own measurement. It re-encodes from
    // the input with the cumulative gain: two delivery encodes at most, never a third.
    let residual = gain_to_target_lufs(delivered.integrated_lufs, master_lufs);
    if !gain.is_finite() || !residual.is_finite() {
        return Err(failed(format!(
            "the master residual for {input:?} was not finite (gain {gain} dB, residual {residual} dB)"
        )));
    }
    encode_delivery(
        input,
        output,
        gain + residual,
        true_peak_db,
        duration_seconds,
    )
    .await?;
    let corrected = measure(output).await?;
    if corrected.is_silent() || !corrected.meets_target(master_lufs, true_peak_db) {
        return Err(failed(format!(
            "the master is outside the audio contract: integrated {:.1} LUFS (target {master_lufs} ±0.5), \
             true peak {:.1} dBTP (ceiling {true_peak_db})",
            corrected.integrated_lufs, corrected.true_peak_db
        )));
    }
    Ok(corrected)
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
    fn a_silent_measurement_is_recognised_and_never_gains_infinitely() {
        let stderr = "noise\n{\n\t\"input_i\" : \"-inf\",\n\t\"input_tp\" : \"-inf\",\n\
                      \t\"input_lra\" : \"0.00\",\n\t\"input_thresh\" : \"-70.00\",\n\
                      \t\"target_offset\" : \"inf\"\n}\n";
        let loudness = parse_measurement(stderr).expect("the silent block parses");
        assert!(loudness.is_silent());
        assert!(loudness.meets_contract(), "silence satisfies the master");
        assert_eq!(
            gain_to_target_lufs(loudness.integrated_lufs, MASTER_LUFS),
            0.0
        );
        assert_eq!(
            gain_to_target_lufs(loudness.integrated_lufs, -18.0),
            0.0,
            "a silent input never computes an infinite gain for any target"
        );
        assert!(Loudness::silent().is_silent());
        // The normal strict band is unchanged for audible measurements.
        let quiet = Loudness {
            integrated_lufs: -16.0,
            true_peak_db: -3.0,
            lra: 5.0,
            threshold: -26.0,
        };
        assert!(!quiet.is_silent());
        assert!(!quiet.meets_contract());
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

    #[test]
    fn the_delivery_pass_applies_the_measured_gain() {
        // @verify=AUD.P1.1
        // A measured −13.3 LUFS film must gain −0.7 dB onto the −14 LUFS target, and the pass must
        // carry the limiter at the 0.8414 (−1.5 dBFS) ceiling.
        let gain = gain_to_target_lufs(-13.3, MASTER_LUFS);
        let arguments = delivery_arguments_for(
            Path::new("film.mp4"),
            Path::new("master.mp4"),
            gain,
            MASTER_TRUE_PEAK_DB,
            4.0,
        );
        let filter = arguments
            .windows(2)
            .find(|window| window[0] == "-af")
            .map(|window| window[1].clone())
            .expect("the delivery pass carries an audio filter");
        assert_eq!(filter, "volume=-0.7dB,alimiter=limit=0.8414:level=false");
    }

    #[test]
    fn the_limiter_ceiling_stays_inside_ffmpegs_alimiter_range() {
        // ffmpeg's alimiter refuses limit < 0.0625; the validated ceiling is at least -9 dBTP
        // and the internal floor is -24 dBFS (10^(-24/20) ≈ 0.0631).
        for true_peak_db in [-9.0, -6.0, MASTER_TRUE_PEAK_DB, -0.5, 0.0] {
            let ceiling = limiter_ceiling(true_peak_db);
            assert!(
                (0.0625..=1.0).contains(&ceiling),
                "ceiling {ceiling} for {true_peak_db} dBTP is outside alimiter's range"
            );
        }
        assert!(limiter_ceiling(-60.0) >= 0.0625);
    }
}
