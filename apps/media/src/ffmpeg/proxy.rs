//! `media.proxy` — the per-source editing proxy §7.6/§6.3 declares.
//!
//! `studio.media_import` enqueues this kind for a video asset (M5V W3); the preview path then
//! prefers the proxy and falls back to the original when none exists (§7.6). The proxy is H.264,
//! at most 720 lines, with the source's audio kept at 96 kbps so scrubbing has sound; it is an
//! editing aid, never a deliverable.
//!
//! Parameters are closed: `{source, height:360|540|720, codec:"h264", bitrate, gop_ticks}`.
//! `source` is a work-directory file the runner fetched before dispatch; this image has no
//! network egress. `gop_ticks` is a keyframe interval in the timeline's 90 kHz ticks, applied as
//! a time expression so the interval does not depend on a probed frame rate.

use serde_json::{Value, json};

use crate::common::{CapabilityError, Config, process};

/// The kind slug this module implements.
pub const KIND: &str = "media.proxy";

/// The heights §6.3 permits.
pub const HEIGHTS: [u32; 3] = [360, 540, 720];
/// The default height (§7.6 names 540p).
pub const DEFAULT_HEIGHT: u32 = 540;
/// The default bitrate, 2 Mbit/s: a 540p H.264 proxy is comfortably below it.
pub const DEFAULT_BITRATE: u64 = 2_000_000;
/// The largest bitrate this build accepts; a proxy is an editing aid, never a deliverable.
pub const MAX_BITRATE: u64 = 50_000_000;
/// The largest keyframe interval, one minute.
pub const MAX_GOP_TICKS: u64 = 60 * 90_000;
/// The default keyframe interval, one second of 90 kHz ticks.
pub const DEFAULT_GOP_TICKS: u64 = 90_000;
/// The timeline's tick base, mirrored here because an executor input is plain JSON.
const TICKS_PER_SECOND: u64 = 90_000;
/// The audio bitrate a preview accepts (§6.4 preview audio).
const AUDIO_BITRATE: &str = "96k";
/// The one cached output name.
pub const OUTPUT: &str = "proxy.mp4";

fn invalid(message: impl Into<String>) -> CapabilityError {
    CapabilityError::Invalid(message.into())
}

fn failed(message: impl Into<String>) -> CapabilityError {
    CapabilityError::Failed(message.into())
}

/// One optional positive integer parameter.
fn positive(
    params: &Value,
    field: &str,
    default: Option<u64>,
) -> Result<Option<u64>, CapabilityError> {
    match params.get(field) {
        None | Some(Value::Null) => Ok(default),
        Some(value) => value
            .as_u64()
            .filter(|number| *number > 0)
            .map(Some)
            .ok_or_else(|| invalid(format!("{field} must be a positive integer"))),
    }
}

/// Generate the proxy.
pub async fn proxy(params: &Value, config: &Config) -> Result<Value, CapabilityError> {
    let source = params
        .get("source")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("source is required"))?;
    let path = process::resolve_input(&config.work_dir, source)?;
    let height = positive(params, "height", Some(u64::from(DEFAULT_HEIGHT)))?
        .and_then(|value| u32::try_from(value).ok())
        .filter(|value| HEIGHTS.contains(value))
        .ok_or_else(|| invalid("height must be one of 360, 540 or 720"))?;
    if let Some(codec) = params.get("codec").and_then(Value::as_str)
        && codec != "h264"
    {
        return Err(invalid("codec must be \"h264\""));
    }
    let bitrate = positive(params, "bitrate", Some(DEFAULT_BITRATE))?
        .expect("the default supplies a bitrate");
    if bitrate > MAX_BITRATE {
        return Err(invalid(format!(
            "bitrate {bitrate} exceeds the {MAX_BITRATE} proxy ceiling"
        )));
    }
    let gop_ticks = positive(params, "gop_ticks", Some(DEFAULT_GOP_TICKS))?
        .expect("the default supplies a keyframe interval");
    if gop_ticks > MAX_GOP_TICKS {
        return Err(invalid(format!(
            "gop_ticks {gop_ticks} exceeds the {MAX_GOP_TICKS} ceiling"
        )));
    }
    let gop_seconds = gop_ticks as f64 / TICKS_PER_SECOND as f64;

    std::fs::create_dir_all(&config.out_dir)
        .map_err(|error| failed(format!("cannot create {:?}: {error}", config.out_dir)))?;
    let output = config.out_dir.join(OUTPUT);
    let args = args(&path, &output, height, bitrate, gop_seconds);
    let finished = process::run("ffmpeg", &args).await?;
    if !finished.ok() {
        return Err(failed(format!(
            "ffmpeg could not generate the proxy for {source:?}: {}",
            finished.tail()
        )));
    }
    let bytes = std::fs::read(&output)
        .map_err(|error| failed(format!("the proxy wrote no file at {output:?}: {error}")))?;
    if bytes.is_empty() {
        return Err(failed(format!(
            "the proxy wrote an empty file at {output:?}"
        )));
    }
    Ok(json!({
        "status": "completed",
        "output": OUTPUT,
        "content_type": "video/mp4",
        "bytes": bytes.len() as u64,
        "sha256": sha256(&bytes),
        "height": height,
        "source": source,
    }))
}

/// The ffmpeg argument list, also pinned by the unit test.
pub fn args(
    source: &std::path::Path,
    output: &std::path::Path,
    height: u32,
    bitrate: u64,
    gop_seconds: f64,
) -> Vec<String> {
    vec![
        "-y".to_string(),
        "-hide_banner".to_string(),
        "-loglevel".to_string(),
        "error".to_string(),
        "-i".to_string(),
        source.display().to_string(),
        "-map".to_string(),
        "0:v:0".to_string(),
        "-map".to_string(),
        "0:a:0?".to_string(),
        "-vf".to_string(),
        format!("scale=-2:{height},setsar=1"),
        "-c:v".to_string(),
        "libx264".to_string(),
        "-preset".to_string(),
        "veryfast".to_string(),
        "-b:v".to_string(),
        bitrate.to_string(),
        "-maxrate".to_string(),
        bitrate.to_string(),
        "-bufsize".to_string(),
        (bitrate * 2).to_string(),
        "-force_key_frames".to_string(),
        format!("expr:gte(t,n_forced*{gop_seconds:.3})"),
        "-pix_fmt".to_string(),
        "yuv420p".to_string(),
        "-c:a".to_string(),
        "aac".to_string(),
        "-b:a".to_string(),
        AUDIO_BITRATE.to_string(),
        "-movflags".to_string(),
        "+faststart".to_string(),
        "-f".to_string(),
        "mp4".to_string(),
        output.display().to_string(),
    ]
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
    fn the_proxy_is_capped_at_the_declared_height_and_keeps_its_audio() {
        let args = args(
            std::path::Path::new("input.mp4"),
            std::path::Path::new("proxy.mp4"),
            540,
            2_000_000,
            1.0,
        );
        let joined = args.join(" ");
        assert!(joined.contains("scale=-2:540"), "{joined}");
        assert!(
            joined.contains("-map 0:a:0?"),
            "the proxy keeps audio: {joined}"
        );
        assert!(joined.contains("-c:v libx264"), "{joined}");
        assert!(joined.contains("n_forced*1.000"), "{joined}");
        assert_eq!(args.last().map(String::as_str), Some("proxy.mp4"));
    }

    #[test]
    fn only_the_declared_heights_are_accepted() {
        for height in HEIGHTS {
            assert!((360..=720).contains(&height));
        }
        assert!(!HEIGHTS.contains(&480));
        assert!(!HEIGHTS.contains(&1080));
    }
}
