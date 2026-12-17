//! `produce.vo_pack` pure half — scene validation, timing math and storyboard alignment
//! (#2739).
//!
//! The action in `conveyor-actions` gathers the measured WAV durations and stored document ids
//! and owns the synthesis calls; this module decides everything deterministic: whether the scene
//! table is well formed, whether a narration scene key set and its scene seconds agree with a
//! storyboard, the word count and words-per-second of each scene, the duration and rate budgets,
//! and the stored timing manifest. Nothing here performs IO: the same scenes, measurements and
//! limits always produce the same manifest or the same refusal.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// The default overrun allowed between a scene's declared `seconds` and its measured WAV
/// duration when the request names no `tolerance_seconds`.
pub const DEFAULT_TOLERANCE_SECONDS: f64 = 1.0;

/// The schema identifier a stored timing manifest carries.
pub const TIMING_SCHEMA: &str = "conveyor.vo_timing/1";

/// The narration cap `produce.speech`'s route enforces; refusing here keeps the failure
/// field-scoped.
pub const MAX_SCENE_TEXT_CHARS: usize = 10_000;

/// One input refusal: the field that failed, a stable slug and a human detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub field: String,
    pub code: &'static str,
    pub detail: String,
}

impl Refusal {
    /// Build one field-scoped refusal.
    pub fn new(field: impl Into<String>, code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            code,
            detail: detail.into(),
        }
    }
}

/// One narration scene as the pure half sees it; `has_supplied_audio` records whether the scene
/// carries an `audio_document` so a blank text is allowed only for supplied audio.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneInput {
    pub key: String,
    pub text: String,
    pub seconds: f64,
    pub has_supplied_audio: bool,
}

/// One storyboard or timeline scene: its key and the seconds the storyboard budgets for it.
#[derive(Debug, Clone, PartialEq)]
pub struct StoryboardScene {
    pub key: String,
    pub seconds: f64,
}

/// The measured WAV for one scene: its duration and the stored document id.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneMeasurement {
    pub duration_seconds: f64,
    pub wav_document_id: String,
}

/// One scene's measured timing as the manifest records it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MeasuredScene {
    pub key: String,
    pub seconds: f64,
    pub duration_seconds: f64,
    pub text: String,
    pub words: usize,
    pub words_per_second: f64,
    pub wav_document_id: String,
}

/// The film's totals across its scenes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Totals {
    pub scene_count: usize,
    pub seconds: f64,
    pub duration_seconds: f64,
    pub words: usize,
    pub words_per_second: f64,
    pub max_scene_words_per_second: f64,
}

/// The timing manifest stored as a tenant JSON document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimingManifest {
    pub schema: String,
    pub film: String,
    pub scenes: Vec<MeasuredScene>,
    pub totals: Totals,
}

/// Validate the scene table: at least one scene, unique non-empty keys, positive finite seconds,
/// and text present unless the scene carries supplied audio.
pub fn validate_scenes(scenes: &[SceneInput]) -> Result<(), Refusal> {
    if scenes.is_empty() {
        return Err(Refusal::new(
            "scenes",
            "too_short",
            "a voice-over pack needs at least one scene",
        ));
    }
    let mut seen = BTreeSet::new();
    for (index, scene) in scenes.iter().enumerate() {
        let key = scene.key.trim();
        if key.is_empty() {
            return Err(Refusal::new(
                format!("scenes.{index}.key"),
                "too_short",
                "a scene key needs at least 1 character",
            ));
        }
        if !seen.insert(key.to_owned()) {
            return Err(Refusal::new(
                format!("scenes.{index}.key"),
                "duplicate",
                format!("duplicate scene key {key:?}"),
            ));
        }
        if !scene.seconds.is_finite() || scene.seconds <= 0.0 {
            return Err(Refusal::new(
                format!("scenes.{index}.seconds"),
                "invalid_value",
                format!("scene {key}: seconds must be a positive number"),
            ));
        }
        let text = scene.text.trim();
        if text.is_empty() && !scene.has_supplied_audio {
            return Err(Refusal::new(
                format!("scenes.{index}.text"),
                "too_short",
                format!("scene {key}: blank text needs a supplied audio_document"),
            ));
        }
        if !scene.has_supplied_audio && text.chars().count() > MAX_SCENE_TEXT_CHARS {
            return Err(Refusal::new(
                format!("scenes.{index}.text"),
                "too_long",
                format!("scene {key}: narration is capped at {MAX_SCENE_TEXT_CHARS} characters"),
            ));
        }
    }
    Ok(())
}

/// Align narration scenes against a storyboard: the key sets must be equal (naming every missing
/// and extra key) and each scene's declared `seconds` must agree with the storyboard's; on
/// alignment the scenes are returned in storyboard order.
pub fn align_to_storyboard(
    scenes: &[SceneInput],
    storyboard: &[StoryboardScene],
) -> Result<Vec<SceneInput>, Refusal> {
    let narration: BTreeMap<&str, (usize, &SceneInput)> = scenes
        .iter()
        .enumerate()
        .map(|(index, scene)| (scene.key.as_str(), (index, scene)))
        .collect();
    let board_keys: BTreeSet<&str> = storyboard.iter().map(|scene| scene.key.as_str()).collect();
    let missing: Vec<&str> = storyboard
        .iter()
        .map(|scene| scene.key.as_str())
        .filter(|key| !narration.contains_key(key))
        .collect();
    let extra: Vec<&str> = scenes
        .iter()
        .map(|scene| scene.key.as_str())
        .filter(|key| !board_keys.contains(key))
        .collect();
    if !missing.is_empty() || !extra.is_empty() {
        let mut parts = Vec::new();
        if !missing.is_empty() {
            parts.push(format!("missing {}", missing.join(", ")));
        }
        if !extra.is_empty() {
            parts.push(format!("extra {}", extra.join(", ")));
        }
        return Err(Refusal::new(
            "storyboard",
            "key_mismatch",
            format!(
                "narration keys differ from the storyboard: {}",
                parts.join("; ")
            ),
        ));
    }
    let mut ordered = Vec::with_capacity(storyboard.len());
    for board in storyboard {
        let (index, scene) = narration
            .get(board.key.as_str())
            .expect("key sets were compared equal above");
        if (scene.seconds - board.seconds).abs() > 1e-9 {
            return Err(Refusal::new(
                format!("scenes.{index}.seconds"),
                "storyboard_mismatch",
                format!(
                    "scene {}: narration {} seconds disagrees with storyboard {} seconds",
                    board.key, scene.seconds, board.seconds
                ),
            ));
        }
        ordered.push((*scene).clone());
    }
    Ok(ordered)
}

/// Count the words in a scene's text.
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Words per second, rounded to two decimals; a silent/zero-length WAV reads as `0.0`.
pub fn words_per_second(words: usize, duration_seconds: f64) -> f64 {
    if duration_seconds > 0.0 {
        round2(words as f64 / duration_seconds)
    } else {
        0.0
    }
}

/// Build the timing manifest: measure each scene's duration against `seconds + tolerance`,
/// check the optional words-per-second ceiling, and total the film. The first scene over either
/// budget refuses the manifest by key, naming the measured and allowed values.
pub fn build_timing_manifest(
    film: &str,
    scenes: &[SceneInput],
    measured: &[SceneMeasurement],
    tolerance_seconds: f64,
    max_words_per_second: Option<f64>,
) -> Result<TimingManifest, Refusal> {
    if scenes.len() != measured.len() {
        return Err(Refusal::new(
            "scenes",
            "invalid_value",
            "each scene needs one measured WAV",
        ));
    }
    let mut out_scenes = Vec::with_capacity(scenes.len());
    let mut total_seconds = 0.0f64;
    let mut total_duration = 0.0f64;
    let mut total_words = 0usize;
    let mut max_rate = 0.0f64;
    for (scene, measurement) in scenes.iter().zip(measured) {
        let words = word_count(&scene.text);
        let duration = measurement.duration_seconds;
        let raw_rate = if duration > 0.0 {
            words as f64 / duration
        } else {
            0.0
        };
        let rate = round2(raw_rate);
        let allowed = scene.seconds + tolerance_seconds;
        if duration > allowed {
            return Err(Refusal::new(
                format!("scenes.{}.duration_seconds", scene.key),
                "over_budget",
                format!(
                    "scene {}: measured duration {} seconds exceeds the allowed {} seconds \
                     ({} seconds + {} seconds tolerance)",
                    scene.key, duration, allowed, scene.seconds, tolerance_seconds
                ),
            ));
        }
        if let Some(max) = max_words_per_second
            && raw_rate > max
        {
            return Err(Refusal::new(
                format!("scenes.{}.words_per_second", scene.key),
                "over_budget",
                format!(
                    "scene {}: measured {} words per second exceeds max_words_per_second {}",
                    scene.key, rate, max
                ),
            ));
        }
        if rate > max_rate {
            max_rate = rate;
        }
        total_seconds += scene.seconds;
        total_duration += duration;
        total_words += words;
        out_scenes.push(MeasuredScene {
            key: scene.key.clone(),
            seconds: scene.seconds,
            duration_seconds: duration,
            text: scene.text.clone(),
            words,
            words_per_second: rate,
            wav_document_id: measurement.wav_document_id.clone(),
        });
    }
    let total_rate = words_per_second(total_words, total_duration);
    Ok(TimingManifest {
        schema: TIMING_SCHEMA.to_owned(),
        film: film.to_owned(),
        scenes: out_scenes,
        totals: Totals {
            scene_count: scenes.len(),
            seconds: round2(total_seconds),
            duration_seconds: round2(total_duration),
            words: total_words,
            words_per_second: total_rate,
            max_scene_words_per_second: max_rate,
        },
    })
}
