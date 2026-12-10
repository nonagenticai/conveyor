//! `media.waveform` — peak data for audio scrubbing §7.6/§6.3 declares.
//!
//! `studio.media_import` enqueues this kind for a video or audio asset (M5V W3). The executor
//! decodes the source's audio to PCM, then reduces it to one peak per `1 / samples_per_second`
//! window. The peak is the maximum absolute sample across the decoded channels, normalised to
//! `0.0..=1.0`; the document is `studio.waveform/1`. Decoding at 8 kHz and bucketing down keeps a
//! transient visible where resampling the audio straight to the peak rate would smooth it away.
//!
//! Parameters are closed: `{source, samples_per_second, channels}`. `source` is a work-directory
//! file the runner fetched before dispatch; this image has no network egress.

use serde_json::{Value, json};

use crate::common::{CapabilityError, Config, process};

/// The kind slug this module implements.
pub const KIND: &str = "media.waveform";

/// The peak resolution when the request does not name one.
pub const DEFAULT_SAMPLES_PER_SECOND: u32 = 100;
/// The scrubbing resolutions this build accepts.
pub const MAX_SAMPLES_PER_SECOND: u32 = 500;
/// The channel counts this build accepts (mono peaks or a stereo pair reduced to one envelope).
pub const MAX_CHANNELS: u32 = 2;
/// The decode rate the bucket reduction samples from.
const DECODE_RATE: u32 = 8_000;
/// The one cached output name.
pub const OUTPUT: &str = "waveform.json";
/// The document schema discriminator.
pub const SCHEMA: &str = "studio.waveform/1";

fn invalid(message: impl Into<String>) -> CapabilityError {
    CapabilityError::Invalid(message.into())
}

fn failed(message: impl Into<String>) -> CapabilityError {
    CapabilityError::Failed(message.into())
}

fn integer(params: &Value, field: &str, default: u32) -> Result<u32, CapabilityError> {
    match params.get(field) {
        None | Some(Value::Null) => Ok(default),
        Some(value) => value
            .as_u64()
            .and_then(|number| u32::try_from(number).ok())
            .filter(|number| *number > 0)
            .ok_or_else(|| invalid(format!("{field} must be a positive integer"))),
    }
}

/// The PCM decode arguments. The output is raw little-endian 16-bit samples on stdout, so no
/// temporary file is needed and no container parsing can disagree with the peak arithmetic.
pub fn decode_args(source: &std::path::Path, channels: u32) -> Vec<String> {
    vec![
        "-hide_banner".to_string(),
        "-loglevel".to_string(),
        "error".to_string(),
        "-i".to_string(),
        source.display().to_string(),
        "-vn".to_string(),
        "-ac".to_string(),
        channels.to_string(),
        "-ar".to_string(),
        DECODE_RATE.to_string(),
        "-f".to_string(),
        "s16le".to_string(),
        "-".to_string(),
    ]
}

/// Reduce interleaved 16-bit samples to one normalised peak per `samples_per_second` window.
pub fn peaks(samples: &[u8], channels: u32, samples_per_second: u32) -> Vec<f64> {
    let channels = channels.max(1) as usize;
    let frames = samples.len() / 2 / channels;
    if frames == 0 {
        return Vec::new();
    }
    let slots = (frames as u64 * u64::from(samples_per_second)).div_ceil(u64::from(DECODE_RATE));
    let mut peaks = vec![0.0_f64; slots as usize];
    for frame in 0..frames {
        let mut peak = 0_i32;
        for channel in 0..channels {
            let offset = (frame * channels + channel) * 2;
            let sample = i16::from_le_bytes([samples[offset], samples[offset + 1]]);
            peak = peak.max(i32::from(sample).abs());
        }
        let slot = (frame as u64 * u64::from(samples_per_second) / u64::from(DECODE_RATE)) as usize;
        let value = f64::from(peak) / 32_768.0;
        if value > peaks[slot] {
            peaks[slot] = value;
        }
    }
    peaks
}

/// Generate the waveform document.
pub async fn waveform(params: &Value, config: &Config) -> Result<Value, CapabilityError> {
    let source = params
        .get("source")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("source is required"))?;
    let path = process::resolve_input(&config.work_dir, source)?;
    let samples_per_second = integer(params, "samples_per_second", DEFAULT_SAMPLES_PER_SECOND)?;
    if samples_per_second > MAX_SAMPLES_PER_SECOND {
        return Err(invalid(format!(
            "samples_per_second {samples_per_second} exceeds {MAX_SAMPLES_PER_SECOND}"
        )));
    }
    let channels = integer(params, "channels", 1)?;
    if channels > MAX_CHANNELS {
        return Err(invalid(format!(
            "channels {channels} exceeds {MAX_CHANNELS}"
        )));
    }

    let finished = process::run("ffmpeg", &decode_args(&path, channels)).await?;
    if !finished.ok() {
        return Err(failed(format!(
            "ffmpeg could not decode audio from {source:?}: {}",
            finished.tail()
        )));
    }
    let peaks = peaks(&finished.stdout, channels, samples_per_second);
    if peaks.is_empty() {
        return Err(invalid(format!(
            "source {source:?} carries no decodable audio"
        )));
    }
    let duration_seconds = peaks.len() as f64 / f64::from(samples_per_second);
    let document = json!({
        "schema": SCHEMA,
        "samples_per_second": samples_per_second,
        "channels": channels,
        "duration_seconds": (duration_seconds * 1000.0).round() / 1000.0,
        "peaks": peaks
            .iter()
            .map(|peak| (peak * 10_000.0).round() / 10_000.0)
            .collect::<Vec<f64>>(),
    });
    let bytes = serde_json::to_vec(&document)
        .map_err(|error| failed(format!("the waveform does not serialise: {error}")))?;

    std::fs::create_dir_all(&config.out_dir)
        .map_err(|error| failed(format!("cannot create {:?}: {error}", config.out_dir)))?;
    let output = config.out_dir.join(OUTPUT);
    std::fs::write(&output, &bytes)
        .map_err(|error| failed(format!("cannot write {output:?}: {error}")))?;
    Ok(json!({
        "status": "completed",
        "output": OUTPUT,
        "content_type": "application/json",
        "bytes": bytes.len() as u64,
        "sha256": sha256(&bytes),
        "samples_per_second": samples_per_second,
        "channels": channels,
        "peaks": peaks.len(),
        "duration_seconds": document["duration_seconds"],
        "source": source,
    }))
}

fn sha256(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        hex.push_str(&format!("{byte:02x}"));
    }
    hex
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_scale_sample_is_one_and_silence_is_zero() {
        // 8 000 frames at 100 peaks/s: 100 windows, one second.
        let mut samples = vec![0_u8; 8_000 * 2];
        // One full-scale frame in the first window.
        samples[0] = 0x00;
        samples[1] = 0x80; // -32768, absolute 32768
        let peaks = peaks(&samples, 1, 100);
        assert_eq!(peaks.len(), 100);
        assert_eq!(peaks[0], 1.0);
        assert_eq!(peaks[1], 0.0);
    }

    #[test]
    fn stereo_is_reduced_to_the_loudest_channel() {
        // Two frames, two channels: left 0, right ±16384, both inside one 4 kHz window.
        let samples = vec![0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00, 0xC0];
        let peaks = peaks(&samples, 2, 4_000);
        assert_eq!(peaks, vec![0.5]);
    }

    #[test]
    fn the_decode_is_raw_pcm_at_the_supported_rate() {
        let args = decode_args(std::path::Path::new("voice.wav"), 2);
        let joined = args.join(" ");
        assert!(joined.contains("-ac 2"), "{joined}");
        assert!(joined.contains("-f s16le"), "{joined}");
        assert!(joined.ends_with(" -"), "{joined}");
    }
}
