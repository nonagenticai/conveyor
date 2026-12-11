//! The request-level ambient beds for `media.compile_video` — `AmbientCue` in the captured
//! `CompileRequest`.
//!
//! Ambient cues sit on the GLOBAL timeline (`start_seconds`/`end_seconds`) and are summed into one
//! ambient bus that is sidechain-ducked under the film's narration, exactly like [`super::music`]'s
//! bed. The captured schema carries the same duck knobs as `MusicBed` so the renderer reads music
//! and ambient uniformly; the summed bus is ducked with the FIRST cue's knobs, which is what the
//! reference's single full-span cue emits.
//!
//! `ambient_offset_lu`/`duck_open_lu_below_vo` are measured variants: when a narration level was
//! measured, the cue's gain is `narration_lufs - offset_lu` and the duck's open threshold is
//! derived from the same level; when the measurement failed the captured `gain_db` /
//! `duck_threshold` are the documented fallback.

use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

use crate::common::{CapabilityError, process};

/// One captured `AmbientCue`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AmbientCue {
    url: String,
    #[serde(default)]
    start_seconds: f64,
    #[serde(default)]
    end_seconds: Option<f64>,
    #[serde(default = "default_gain_db")]
    gain_db: f64,
    #[serde(default)]
    ambient_offset_lu: Option<f64>,
    #[serde(default = "default_duck_attack_ms")]
    duck_attack_ms: f64,
    #[serde(default = "default_duck_release_ms")]
    duck_release_ms: f64,
    #[serde(default = "default_duck_threshold")]
    duck_threshold: f64,
    #[serde(default = "default_sidechain_hpf_hz")]
    sidechain_hpf_hz: f64,
    #[serde(default)]
    duck_open_lu_below_vo: Option<f64>,
    #[serde(skip)]
    pub(crate) path: PathBuf,
}

fn default_gain_db() -> f64 {
    -24.0
}

fn default_duck_attack_ms() -> f64 {
    30.0
}

fn default_duck_release_ms() -> f64 {
    700.0
}

fn default_duck_threshold() -> f64 {
    0.03
}

fn default_sidechain_hpf_hz() -> f64 {
    150.0
}

impl AmbientCue {
    /// Parse one `ambient` entry and resolve its bed inside `work_dir`.
    pub(crate) fn parse(value: &Value, work_dir: &Path) -> Result<Self, CapabilityError> {
        let mut cue: Self = serde_json::from_value(value.clone())
            .map_err(|error| CapabilityError::Invalid(format!("ambient: {error}")))?;
        cue.validate()?;
        cue.path = process::resolve_input(work_dir, &cue.url)?;
        Ok(cue)
    }

    fn validate(&self) -> Result<(), CapabilityError> {
        if self.url.is_empty() {
            return Err(CapabilityError::Invalid(
                "ambient.url: must be a non-empty work-dir input name".to_string(),
            ));
        }
        let scheme = self.url.to_ascii_lowercase();
        if scheme.starts_with("http://") || scheme.starts_with("https://") {
            return Err(CapabilityError::Invalid(
                "ambient.url: an http(s) url is not a work-dir input; the runner fetches named \
                 inputs before dispatch"
                    .to_string(),
            ));
        }
        check_range("start_seconds", self.start_seconds, 0.0, 3600.0)?;
        if let Some(end) = self.end_seconds
            && end <= self.start_seconds
        {
            return Err(CapabilityError::Invalid(
                "ambient.end_seconds: must be greater than start_seconds".to_string(),
            ));
        }
        if let Some(offset) = self.ambient_offset_lu {
            check_range("ambient_offset_lu", offset, 0.0, 40.0)?;
        }
        if let Some(open) = self.duck_open_lu_below_vo {
            check_range("duck_open_lu_below_vo", open, 0.0, 40.0)?;
        }
        check_range("duck_attack_ms", self.duck_attack_ms, 1.0, 1000.0)?;
        check_range("duck_release_ms", self.duck_release_ms, 10.0, 5000.0)?;
        check_range("duck_threshold", self.duck_threshold, 0.001, 1.0)?;
        check_range("sidechain_hpf_hz", self.sidechain_hpf_hz, 20.0, 2000.0)?;
        Ok(())
    }

    /// Whether either measured-loudness knob needs the narration's measured level.
    pub(crate) fn needs_measurement(&self) -> bool {
        self.ambient_offset_lu.is_some() || self.duck_open_lu_below_vo.is_some()
    }

    /// The gain the cue is mixed at: the measured narration level minus the requested offset when
    /// both are available, else the absolute `gain_db` (the captured fallback).
    fn effective_gain(&self, voice_lufs: Option<f64>) -> f64 {
        match (self.ambient_offset_lu, voice_lufs) {
            (Some(offset), Some(voice)) if voice.is_finite() => voice - offset,
            _ => self.gain_db,
        }
    }

    /// The sidechain open threshold: derived from the measured narration when requested, else the
    /// absolute linear key level.
    fn effective_threshold(&self, voice_lufs: Option<f64>) -> f64 {
        match (self.duck_open_lu_below_vo, voice_lufs) {
            (Some(open), Some(voice)) if voice.is_finite() => {
                10f64.powf((voice - open) / 20.0).clamp(0.001, 1.0)
            }
            _ => self.duck_threshold,
        }
    }
}

fn check_range(field: &str, value: f64, min: f64, max: f64) -> Result<(), CapabilityError> {
    if value.is_finite() && value >= min && value <= max {
        Ok(())
    } else {
        Err(CapabilityError::Invalid(format!(
            "ambient.{field}: must be a number in [{min}, {max}]"
        )))
    }
}

/// The one pass that lays the summed ambient bus under the film and ducks it under the narration.
/// The film is input 0; each cue is a looped input after it.
pub(crate) fn mix_args(
    film: &Path,
    cues: &[AmbientCue],
    duration_seconds: f64,
    voice_lufs: Option<f64>,
    output: &Path,
) -> Vec<String> {
    let mut args = vec![
        "-y".to_string(),
        "-hide_banner".to_string(),
        "-loglevel".to_string(),
        "error".to_string(),
        "-i".to_string(),
        film.display().to_string(),
    ];
    for cue in cues {
        args.push("-stream_loop".to_string());
        args.push("-1".to_string());
        args.push("-i".to_string());
        args.push(cue.path.display().to_string());
    }
    args.extend([
        "-filter_complex".to_string(),
        mix_graph(cues, duration_seconds, voice_lufs),
        "-map".to_string(),
        "0:v".to_string(),
        "-map".to_string(),
        "[aout]".to_string(),
        "-c:v".to_string(),
        "copy".to_string(),
        "-c:a".to_string(),
        "aac".to_string(),
        "-b:a".to_string(),
        "128k".to_string(),
        "-ar".to_string(),
        "48000".to_string(),
        "-ac".to_string(),
        "2".to_string(),
        "-movflags".to_string(),
        "+faststart".to_string(),
        "-f".to_string(),
        "mp4".to_string(),
        output.display().to_string(),
    ]);
    args
}

/// The mix graph. Each cue is trimmed to its timeline span, delayed to its start and summed; the
/// summed bus is ducked by the narration with the first cue's knock settings (the captured
/// single-cue shape). `normalize=0` keeps the declared gains instead of dividing by the input
/// count.
fn mix_graph(cues: &[AmbientCue], duration_seconds: f64, voice_lufs: Option<f64>) -> String {
    let duration = duration_seconds.max(0.0);
    let mut graph = String::new();
    let mut labels = Vec::with_capacity(cues.len());
    for (index, cue) in cues.iter().enumerate() {
        let span = cue
            .end_seconds
            .map(|end| end - cue.start_seconds)
            .unwrap_or(duration - cue.start_seconds)
            .clamp(0.0, duration);
        let delay_ms = (cue.start_seconds.max(0.0) * 1000.0).round() as u64;
        let gain = cue.effective_gain(voice_lufs);
        let label = format!("[amb{index}]");
        graph.push_str(&format!(
            "[{input}:a]atrim=duration={span:.3},asetpts=PTS-STARTPTS,volume={gain}dB,\
             adelay={delay_ms}|{delay_ms},aformat=sample_fmts=fltp:sample_rates=48000:\
             channel_layouts=stereo{label};",
            input = index + 1,
        ));
        labels.push(label);
    }
    let first = &cues[0];
    let threshold = first.effective_threshold(voice_lufs);
    graph.push_str(&format!(
        "{}amix=inputs={}:duration=longest:dropout_transition=0:normalize=0,\
         atrim=duration={duration:.3}[amb];",
        labels.join(""),
        labels.len(),
    ));
    graph.push_str(&format!(
        "[0:a]asplit=2[vo][key];[key]highpass=f={hpf}[keyf];\
         [amb][keyf]sidechaincompress=threshold={threshold}:ratio=3.9811:attack={attack}:\
         release={release}[ducked];\
         [ducked][vo]amix=inputs=2:duration=first:dropout_transition=0:normalize=0[aout]",
        hpf = first.sidechain_hpf_hz,
        attack = first.duck_attack_ms,
        release = first.duck_release_ms,
    ));
    graph
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!(
            "conveyor-media-ambient-{tag}-{}",
            uuid::Uuid::now_v7()
        ));
        std::fs::create_dir_all(&base).expect("create the work directory");
        base
    }

    #[test]
    fn defaults_are_the_captured_defaults() {
        let work = scratch("defaults");
        std::fs::write(work.join("bed.wav"), b"").expect("a placeholder bed");
        let cue = AmbientCue::parse(&serde_json::json!({"url": "bed.wav"}), &work)
            .expect("the minimal cue parses");
        assert_eq!(cue.start_seconds, 0.0);
        assert_eq!(cue.end_seconds, None);
        assert_eq!(cue.gain_db, -24.0);
        assert_eq!(cue.ambient_offset_lu, None);
        assert_eq!(cue.duck_attack_ms, 30.0);
        assert_eq!(cue.duck_release_ms, 700.0);
        assert_eq!(cue.duck_threshold, 0.03);
        assert_eq!(cue.sidechain_hpf_hz, 150.0);
        assert_eq!(cue.duck_open_lu_below_vo, None);
        assert!(cue.path.ends_with("bed.wav"));
    }

    #[test]
    fn measured_offsets_derive_the_gain_and_threshold() {
        let work = scratch("measured");
        std::fs::write(work.join("bed.wav"), b"").expect("a placeholder bed");
        let cue = AmbientCue::parse(
            &serde_json::json!({
                "url": "bed.wav",
                "ambient_offset_lu": 10.0,
                "duck_open_lu_below_vo": 6.0
            }),
            &work,
        )
        .expect("a measured cue parses");
        assert!((cue.effective_gain(Some(-18.0)) - -28.0).abs() < 1e-9);
        assert!((cue.effective_threshold(Some(-18.0)) - 10f64.powf(-24.0 / 20.0)).abs() < 1e-9);
        // Without a measurement the captured absolute knobs are the documented fallback.
        assert_eq!(cue.effective_gain(None), -24.0);
        assert_eq!(cue.effective_threshold(None), 0.03);
    }

    #[test]
    fn an_out_of_range_cue_is_invalid() {
        let work = scratch("range");
        std::fs::write(work.join("bed.wav"), b"").expect("a placeholder bed");
        for params in [
            serde_json::json!({"url": "bed.wav", "start_seconds": -1.0}),
            serde_json::json!({"url": "bed.wav", "start_seconds": 2.0, "end_seconds": 1.0}),
            serde_json::json!({"url": "bed.wav", "ambient_offset_lu": 41.0}),
            serde_json::json!({"url": "bed.wav", "duck_attack_ms": 0.5}),
        ] {
            let error = AmbientCue::parse(&params, &work).expect_err("must be invalid");
            assert!(
                error.to_string().contains("ambient."),
                "the error names the field: {error}"
            );
        }
    }
}
