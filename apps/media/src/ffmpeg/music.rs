//! The request-level music bed for `media.compile_video` — `MusicBed` in the captured
//! `CompileRequest`.
//!
//! A bed is request-level because it spans the whole timeline: the captured schema itself says a
//! per-shot music input would restart at every cut. One pass loops it under the concatenated
//! film, fades it in and out, and sidechain-ducks it under the narration already on the film's
//! audio bus, so the bed dips when someone speaks and breathes back in the gaps.
//!
//! `duck_db` sets the duck's DEPTH (mapped to the compressor's ratio); its timing and
//! sensitivity knobs are fed straight to ffmpeg. The two measured-loudness knobs
//! (`music_offset_lu`, `duck_open_lu_below_vo`) derive the bed's gain and the duck's open
//! threshold from the measured narration level; the captured absolute knobs are the documented
//! fallback when no level could be measured.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::common::{CapabilityError, process};

/// One `music` object: the bed's named input plus the knobs the captured schema defaults.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MusicBed {
    /// The bed's named input, fetched into the work directory before dispatch.
    url: String,
    /// Resting (un-ducked) music level, dB.
    #[serde(default = "default_gain_db")]
    gain_db: f64,
    /// Advisory extra attenuation under narration; maps to the sidechain ratio.
    #[serde(default = "default_duck_db")]
    duck_db: f64,
    #[serde(default = "default_duck_attack_ms")]
    duck_attack_ms: f64,
    #[serde(default = "default_duck_release_ms")]
    duck_release_ms: f64,
    /// The sidechain's absolute open threshold (linear key level).
    #[serde(default = "default_duck_threshold")]
    duck_threshold: f64,
    /// High-pass on the sidechain KEY, so rumble and plosives do not trigger the duck.
    #[serde(default = "default_sidechain_hpf_hz")]
    sidechain_hpf_hz: f64,
    #[serde(default = "default_fade_in_s")]
    fade_in_s: f64,
    #[serde(default = "default_fade_out_s")]
    fade_out_s: f64,
    /// The captured measured-loudness variants. A non-null value is refused in [`Self::parse`].
    #[serde(default)]
    duck_open_lu_below_vo: Option<f64>,
    #[serde(default)]
    music_offset_lu: Option<f64>,
    /// The resolved work-dir path of `url`; filled by [`Self::parse`], never deserialized.
    #[serde(skip)]
    pub(crate) path: PathBuf,
}

fn default_gain_db() -> f64 {
    -18.0
}

fn default_duck_db() -> f64 {
    -12.0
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

fn default_fade_in_s() -> f64 {
    1.5
}

fn default_fade_out_s() -> f64 {
    2.5
}

impl MusicBed {
    /// Parse one `music` object and resolve its bed inside `work_dir`.
    pub(crate) fn parse(value: &Value, work_dir: &Path) -> Result<Self, CapabilityError> {
        let mut bed: Self = serde_json::from_value(value.clone())
            .map_err(|error| CapabilityError::Invalid(format!("music: {error}")))?;
        bed.validate()?;
        bed.path = process::resolve_input(work_dir, &bed.url)?;
        Ok(bed)
    }

    fn validate(&self) -> Result<(), CapabilityError> {
        if self.url.is_empty() {
            return Err(CapabilityError::Invalid(
                "music.url: must be a non-empty work-dir input name".to_string(),
            ));
        }
        // The reference fetches the URL before rendering; this executor's runner already did, so
        // an http(s) value here names no file the job was given. Say that, rather than failing
        // canonicalisation on a path that was never meant to be joined.
        let scheme = self.url.to_ascii_lowercase();
        if scheme.starts_with("http://") || scheme.starts_with("https://") {
            return Err(CapabilityError::Invalid(
                "music.url: an http(s) url is not a work-dir input; the runner fetches named \
                 inputs before dispatch"
                    .to_string(),
            ));
        }
        check_range("duck_attack_ms", self.duck_attack_ms, 1.0, 1000.0)?;
        check_range("duck_release_ms", self.duck_release_ms, 10.0, 5000.0)?;
        check_range("duck_threshold", self.duck_threshold, 0.001, 1.0)?;
        check_range("sidechain_hpf_hz", self.sidechain_hpf_hz, 20.0, 2000.0)?;
        check_min("fade_in_s", self.fade_in_s, 0.0)?;
        check_min("fade_out_s", self.fade_out_s, 0.0)?;
        if let Some(offset) = self.music_offset_lu {
            check_range("music_offset_lu", offset, 0.0, 40.0)?;
        }
        if let Some(open) = self.duck_open_lu_below_vo {
            check_range("duck_open_lu_below_vo", open, 0.0, 40.0)?;
        }
        Ok(())
    }

    /// Whether either measured-loudness knob needs the narration's measured level.
    pub(crate) fn needs_measurement(&self) -> bool {
        self.music_offset_lu.is_some() || self.duck_open_lu_below_vo.is_some()
    }

    /// The bed's gain: the measured narration level minus the requested offset when both are
    /// available, else the captured absolute `gain_db` (the documented fallback).
    fn effective_gain(&self, voice_lufs: Option<f64>) -> f64 {
        match (self.music_offset_lu, voice_lufs) {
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

/// The captured schema's bounds. A number outside them is invalid input, not a refused
/// capability: the request cannot mean what it says.
fn check_range(field: &str, value: f64, min: f64, max: f64) -> Result<(), CapabilityError> {
    if value.is_finite() && value >= min && value <= max {
        Ok(())
    } else {
        Err(CapabilityError::Invalid(format!(
            "music.{field}: must be a number in [{min}, {max}]"
        )))
    }
}

fn check_min(field: &str, value: f64, min: f64) -> Result<(), CapabilityError> {
    if value.is_finite() && value >= min {
        Ok(())
    } else {
        Err(CapabilityError::Invalid(format!(
            "music.{field}: must be a number >= {min}"
        )))
    }
}

/// The one pass that lays the looped bed under the film: the film is input 0, the bed is input 1.
/// The picture stays a stream copy; only the mixed audio is re-encoded, because a mix cannot be
/// copied.
pub(crate) fn mix_args(
    film: &Path,
    bed: &MusicBed,
    duration_seconds: f64,
    voice_lufs: Option<f64>,
    output: &Path,
) -> Vec<String> {
    vec![
        "-y".to_string(),
        "-hide_banner".to_string(),
        "-loglevel".to_string(),
        "error".to_string(),
        "-i".to_string(),
        film.display().to_string(),
        // The bed is shorter than the film in general; looping it is the captured behaviour, and
        // the graph's trim fixes the looped stream to the film's exact duration.
        "-stream_loop".to_string(),
        "-1".to_string(),
        "-i".to_string(),
        bed.path.display().to_string(),
        "-filter_complex".to_string(),
        mix_graph(bed, duration_seconds, voice_lufs),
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
    ]
}

/// The mix graph: bed trim/gain/fades on one side, a split of the film's narration into the
/// audible bus and the sidechain key on the other.
///
/// `volume` needs its `dB` suffix — a bare number is a linear multiplier in ffmpeg, which would
/// invert the gain and make the bed far louder than asked. `aformat` pins the bed to the film
/// bus's format because `sidechaincompress` cannot negotiate between the decoded AAC (fltp,
/// 48 kHz stereo) and, say, a 16-bit mono WAV. Fades are clamped to the film so a short film
/// still gets a full-length fade rather than an ffmpeg warning about a fade past the stream.
fn mix_graph(bed: &MusicBed, duration_seconds: f64, voice_lufs: Option<f64>) -> String {
    let duration = duration_seconds.max(0.0);
    let fade_in = bed.fade_in_s.min(duration);
    let fade_out = bed.fade_out_s.min(duration);
    let fade_out_start = (duration - fade_out).max(0.0);
    let gain = bed.effective_gain(voice_lufs);
    let threshold = bed.effective_threshold(voice_lufs);
    // The duck depth is expressed in dB of gain reduction, which is the compressor's ratio: a
    // -12 dB duck is a 10^(12/20) ~= 4:1 ratio. Clamp so extreme hooks cannot ask a ratio ffmpeg
    // will not take.
    let ratio = 10f64.powf(-bed.duck_db / 20.0).clamp(1.0, 20.0);
    format!(
        "[1:a]atrim=duration={duration:.3},asetpts=PTS-STARTPTS,volume={gain}dB,\
         afade=t=in:st=0:d={fade_in},afade=t=out:st={fade_out_start}:d={fade_out},\
         aformat=sample_fmts=fltp:sample_rates=48000:channel_layouts=stereo[bed];\
         [0:a]asplit=2[vo][key];[key]highpass=f={hpf}[keyf];\
         [bed][keyf]sidechaincompress=threshold={threshold}:ratio={ratio:.4}:attack={attack}:\
         release={release}[ducked];\
         [ducked][vo]amix=inputs=2:duration=first:dropout_transition=0[aout]",
        duration = duration,
        gain = gain,
        fade_in = fade_in,
        fade_out_start = fade_out_start,
        fade_out = fade_out,
        hpf = bed.sidechain_hpf_hz,
        threshold = threshold,
        attack = bed.duck_attack_ms,
        release = bed.duck_release_ms,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::Config;
    use crate::ffmpeg::compile;

    fn scratch(tag: &str) -> Config {
        let base = std::env::temp_dir().join(format!(
            "conveyor-media-music-{tag}-{}",
            uuid::Uuid::now_v7()
        ));
        std::fs::create_dir_all(base.join("work")).expect("create the work directory");
        std::fs::create_dir_all(base.join("out")).expect("create the out directory");
        Config {
            service: "conveyor-media-test".to_string(),
            work_dir: base.join("work"),
            out_dir: base.join("out"),
        }
    }

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_string()).collect()
    }

    /// A one-second 320x180 colour clip with no audio track; the compile path substitutes
    /// silence, which is the quiet half the bed must stay at full level over.
    async fn silent_clip(directory: &Path, name: &str) {
        let output = directory.join(name);
        let args = strings(&[
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=c=red:s=320x180:d=1:r=30",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            &output.display().to_string(),
        ]);
        let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
        assert!(finished.ok(), "generating {name}: {}", finished.tail());
    }

    /// A one-second colour clip carrying a 1 kHz tone peaking at -12 dBFS: ordinary narration,
    /// well over the captured 0.03 key threshold, so the duck must open on it.
    async fn narrated_clip(directory: &Path, name: &str) {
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
            &output.display().to_string(),
        ]);
        let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
        assert!(finished.ok(), "generating {name}: {}", finished.tail());
    }

    /// A two-second 220 Hz bed at -6 dBFS peak: far enough above the film's silence to measure a
    /// duck of many dB, and far from the 1 kHz key so a narrow band pass isolates it.
    async fn music_bed(directory: &Path, name: &str) {
        let output = directory.join(name);
        let args = strings(&[
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=220:duration=2:sample_rate=48000",
            "-af",
            "volume=12dB",
            "-ar",
            "48000",
            "-ac",
            "2",
            &output.display().to_string(),
        ]);
        let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
        assert!(finished.ok(), "generating {name}: {}", finished.tail());
    }

    /// The mean level of the 220 Hz band in `[start, end)`. Two cascaded 60 Hz-wide band passes
    /// keep the 1 kHz narration out of the measurement; one pass leaks enough of it to swamp the
    /// ducked bed. The trim must be `atrim` INSIDE the graph: `-ss`/`-t` after `-i` trim at the
    /// muxer, so `volumedetect` still sees the whole decoded stream and the earlier full-level
    /// music dilutes the ducked window.
    async fn band_mean_volume(path: &Path, start: f64, end: f64) -> f64 {
        let filter = format!(
            "atrim=start={start}:end={end},\
             bandpass=f=220:width_type=h:width=60,bandpass=f=220:width_type=h:width=60,\
             volumedetect"
        );
        let args = strings(&[
            "-hide_banner",
            "-i",
            &path.display().to_string(),
            "-af",
            &filter,
            "-f",
            "null",
            "-",
        ]);
        let finished = process::run("ffmpeg", &args).await.expect("ffmpeg runs");
        assert!(finished.ok(), "measuring {path:?}: {}", finished.tail());
        let line = finished
            .stderr
            .lines()
            .find(|line| line.contains("mean_volume:"))
            .unwrap_or_else(|| panic!("volumedetect reports no mean_volume: {}", finished.stderr));
        line.split("mean_volume:")
            .nth(1)
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|value| value.parse::<f64>().ok())
            .unwrap_or_else(|| panic!("cannot parse mean_volume from {line:?}"))
    }

    #[tokio::test]
    async fn bed_ducks_under_narration() {
        if !process::available("ffmpeg") {
            eprintln!("ffmpeg not installed; skipping the end-to-end case");
            return;
        }
        let config = scratch("duck");
        silent_clip(&config.work_dir, "a.mp4").await;
        narrated_clip(&config.work_dir, "b.mp4").await;
        music_bed(&config.work_dir, "bed.wav").await;

        let params = serde_json::json!({
            "name": "music.mp4",
            "shots": [
                {"id": "s1", "seconds": 1, "video_url": "a.mp4"},
                {"id": "s2", "seconds": 1, "video_url": "b.mp4"}
            ],
            "music": {"url": "bed.wav"}
        });
        let result = compile::compile(&params, &config)
            .await
            .expect("a request with a music bed compiles");
        assert_eq!(result["status"], serde_json::json!("completed"));
        assert_eq!(result["duration_seconds"], serde_json::json!(2.0));

        let output = config.out_dir.join("music.mp4");
        assert!(output.is_file(), "the mixed film lands in out_dir");

        // Shot 1 is silent narration, so the bed sits at its resting level there; shot 2 carries
        // the 1 kHz tone, which must have pulled the bed down by the default -12 dB duck.
        let resting = band_mean_volume(&output, 0.2, 0.8).await;
        let ducked = band_mean_volume(&output, 1.2, 1.8).await;
        eprintln!("music bed: resting {resting:.1} dB, ducked {ducked:.1} dB");
        assert!(
            resting - ducked >= 4.0,
            "the bed must duck at least 4 dB under narration: resting {resting:.1} dB, \
             ducked {ducked:.1} dB"
        );
    }

    #[test]
    fn absent_bed_leaves_request_unchanged() {
        let config = scratch("absent");
        std::fs::write(config.work_dir.join("bed.wav"), b"").expect("a placeholder bed");

        let without = serde_json::json!({"shots": [{"id": "s1", "seconds": 1.0}]});
        let null = serde_json::json!({"shots": [{"id": "s1", "seconds": 1.0}], "music": null});
        let empty = serde_json::json!({"shots": [{"id": "s1", "seconds": 1.0}], "music": {}});

        let (has_music, stages) =
            compile::plan_stages(&without, &config).expect("a bedless request parses");
        assert!(!has_music, "an absent `music` key carries no bed");
        let (null_music, null_stages) =
            compile::plan_stages(&null, &config).expect("music: null parses");
        assert!(!null_music, "music: null carries no bed");
        let (empty_music, empty_stages) =
            compile::plan_stages(&empty, &config).expect("music: {} parses");
        assert!(!empty_music, "music: {{}} carries no bed");

        assert_eq!(
            stages, null_stages,
            "null must not change the executor's stages"
        );
        assert_eq!(
            stages, empty_stages,
            "{{}} must not change the executor's stages"
        );
        assert_eq!(
            stages,
            vec!["join"],
            "a captionless bedless request is the single concat pass"
        );

        // The control: a real bed does add the mix stage, so the fingerprint above is not blind
        // to the feature it claims to detect.
        let with_bed = serde_json::json!({
            "shots": [{"id": "s1", "seconds": 1.0}],
            "music": {"url": "bed.wav"}
        });
        let (has_bed, bed_stages) =
            compile::plan_stages(&with_bed, &config).expect("a bedded request parses");
        assert!(has_bed);
        assert_eq!(
            bed_stages,
            vec!["join", "music"],
            "the bed adds exactly one mix stage"
        );
    }

    #[test]
    fn defaults_are_applied() {
        let config = scratch("defaults");
        std::fs::write(config.work_dir.join("bed.wav"), b"").expect("a placeholder bed");
        let bed = MusicBed::parse(&serde_json::json!({"url": "bed.wav"}), &config.work_dir)
            .expect("the minimal bed parses");
        assert_eq!(bed.gain_db, -18.0);
        assert_eq!(bed.duck_db, -12.0);
        assert_eq!(bed.duck_attack_ms, 30.0);
        assert_eq!(bed.duck_release_ms, 700.0);
        assert_eq!(bed.duck_threshold, 0.03);
        assert_eq!(bed.sidechain_hpf_hz, 150.0);
        assert_eq!(bed.fade_in_s, 1.5);
        assert_eq!(bed.fade_out_s, 2.5);
        assert_eq!(bed.duck_open_lu_below_vo, None);
        assert_eq!(bed.music_offset_lu, None);
        assert!(bed.path.ends_with("bed.wav"));
    }

    #[test]
    fn measured_knobs_track_the_narration() {
        let config = scratch("measured");
        std::fs::write(config.work_dir.join("bed.wav"), b"").expect("a placeholder bed");
        let bed = MusicBed::parse(
            &serde_json::json!({
                "url": "bed.wav",
                "music_offset_lu": 10.0,
                "duck_open_lu_below_vo": 6.0
            }),
            &config.work_dir,
        )
        .expect("the measured knobs parse and resolve");
        assert!(bed.needs_measurement());

        // The gain and threshold follow the measured narration, not the absolute knobs.
        assert!((bed.effective_gain(Some(-18.0)) - -28.0).abs() < 1e-9);
        assert!((bed.effective_threshold(Some(-18.0)) - 10f64.powf(-24.0 / 20.0)).abs() < 1e-9);
        let graph = mix_graph(&bed, 2.0, Some(-18.0));
        assert!(
            graph.contains("volume=-28dB"),
            "the measured gain is in the graph: {graph}"
        );
        assert!(
            graph.contains(&format!("threshold={}", 10f64.powf(-24.0 / 20.0))),
            "the measured threshold is in the graph: {graph}"
        );

        // Without a measurement the captured absolute knobs are the documented fallback.
        assert_eq!(bed.effective_gain(None), -18.0);
        assert_eq!(bed.effective_threshold(None), 0.03);
    }

    #[test]
    fn an_http_bed_url_refuses() {
        let config = scratch("http");
        let error = MusicBed::parse(
            &serde_json::json!({"url": "https://example.com/bed.mp3"}),
            &config.work_dir,
        )
        .expect_err("an http url is not a work-dir input");
        let rendered = error.to_string();
        assert!(
            rendered.contains("music.url") && rendered.contains("http"),
            "the refusal explains the work-dir rule: {rendered}"
        );
    }

    #[test]
    fn an_out_of_range_knob_is_invalid() {
        let config = scratch("range");
        std::fs::write(config.work_dir.join("bed.wav"), b"").expect("a placeholder bed");
        for (field, value) in [
            ("duck_attack_ms", 0.0),
            ("duck_attack_ms", 1001.0),
            ("duck_release_ms", 9.0),
            ("duck_threshold", 2.0),
            ("sidechain_hpf_hz", 10.0),
            ("fade_in_s", -1.0),
        ] {
            let params = serde_json::json!({"url": "bed.wav", (field): value});
            let error = MusicBed::parse(&params, &config.work_dir)
                .expect_err("an out-of-range knob must be invalid");
            let rendered = error.to_string();
            assert!(
                rendered.contains(field),
                "{field}={value} must be named in the error: {rendered}"
            );
        }
    }

    #[test]
    fn an_unknown_field_is_refused() {
        let config = scratch("unknown");
        let error = MusicBed::parse(
            &serde_json::json!({"url": "bed.wav", "duck_open": true}),
            &config.work_dir,
        )
        .expect_err("the captured schema has no such field");
        assert!(
            error.to_string().contains("duck_open"),
            "the unknown field is named: {error}"
        );
    }
}
