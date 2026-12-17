//! `produce.film_storyboard` — scene-level film storyboards from a caller-decided scene spine.
//!
//! The caller already decided every scene: its id, order, duration, kind (`clip`, `slide` or
//! `still`), the slide/source it draws on, and the text it must carry. The model writes only the
//! per-scene visual direction (and a narration line when the caller supplied none). This module
//! owns the parts that must not depend on the completion:
//!
//! * **identity** — a scene keeps its id, index, seconds, kind and caller-fixed text; the model
//!   never renumbers, adds, drops or re-kinds anything;
//! * **completeness** — a scene the model did not answer for is refused by id, never filled from
//!   a neighbour;
//! * **the budget** — the scene durations must sit inside the script budget tolerance
//!   ([`crate::script::TOLERANCE`]), checked before a model call is bought.
//!
//! Transport-free: the action above this module owns the model call, the document store and the
//! field-scoped wire refusals.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::script::{self, BudgetError, TOLERANCE};

/// The document schema written to the stored storyboard document.
pub const SCHEMA: &str = "film.storyboard/1";

/// A scene id is an opaque token; this bounds a hostile one.
pub const MAX_ID_CHARS: usize = 64;
/// More scenes than this is a series, not a film brief.
pub const MAX_SCENES: usize = 200;

/// What a scene is: a recorded clip, an animated slide or a held still.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SceneKind {
    Clip,
    Slide,
    Still,
}

/// One scene of the caller's ordered spine.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneInput {
    pub id: String,
    pub seconds: f64,
    pub kind: SceneKind,
    pub slide: Option<String>,
    pub source: Option<String>,
    pub on_screen_text: Option<String>,
    pub narration: Option<String>,
}

/// What the model answered for one scene.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub visual: String,
    #[serde(default)]
    pub narration: String,
}

/// One scene of the stored storyboard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub id: String,
    pub index: u32,
    pub seconds: f64,
    pub duration_ms: u32,
    pub kind: SceneKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slide: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub visual: String,
    pub on_screen_text: String,
    pub narration: String,
}

/// The stored storyboard document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Storyboard {
    pub schema: String,
    pub brief: String,
    pub target_duration_ms: u32,
    pub total_duration_ms: u32,
    pub scenes: Vec<Scene>,
}

/// Why a scene spine or a model answer is not usable as a film storyboard.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum StoryboardError {
    #[error("a film storyboard needs at least one scene")]
    Empty,
    #[error("a film storyboard carries at most {max} scenes")]
    TooManyScenes { max: usize },
    #[error("scene {index} has no id")]
    EmptyId { index: usize },
    #[error("scene {index} has an id longer than {max} characters")]
    IdTooLong { index: usize, max: usize },
    #[error("scene {index} repeats the id {id:?}")]
    DuplicateId { index: usize, id: String },
    #[error("scene {id:?} at position {index} has no duration")]
    ZeroDuration { index: usize, id: String },
    #[error("scene {id:?} at position {index} has an invalid duration ({seconds}s)")]
    InvalidDuration {
        index: usize,
        id: String,
        seconds: f64,
    },
    #[error(
        "the scene spine runs {actual_ms}ms against a {target_ms}ms budget (±{tolerance_pct}%); \
         scenes to cut: {offending:?}"
    )]
    Over {
        target_ms: u32,
        actual_ms: u32,
        tolerance_pct: u32,
        offending: Vec<String>,
    },
    #[error(
        "the scene spine runs {actual_ms}ms against a {target_ms}ms budget; it is \
         {short_by_ms}ms short; scenes: {scenes:?}"
    )]
    Under {
        target_ms: u32,
        actual_ms: u32,
        short_by_ms: u32,
        scenes: Vec<String>,
    },
    #[error("the model answer has no visual for scenes: {offending:?}")]
    MissingScene { offending: Vec<String> },
}

impl StoryboardError {
    /// The stable field-scoped code the action puts on its refusal.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::TooManyScenes { .. } => "too_many",
            Self::EmptyId { .. } => "empty_id",
            Self::IdTooLong { .. } => "id_too_long",
            Self::DuplicateId { .. } => "duplicate_id",
            Self::ZeroDuration { .. } => "zero_duration",
            Self::InvalidDuration { .. } => "invalid_duration",
            Self::Over { .. } => "over_budget",
            Self::Under { .. } => "under_budget",
            Self::MissingScene { .. } => "missing_scene",
        }
    }

    /// The input field the refusal names.
    pub fn field(&self) -> String {
        match self {
            Self::Empty | Self::TooManyScenes { .. } => "scenes".to_owned(),
            Self::EmptyId { index }
            | Self::IdTooLong { index, .. }
            | Self::DuplicateId { index, .. } => format!("scenes[{index}].id"),
            Self::ZeroDuration { index, .. } | Self::InvalidDuration { index, .. } => {
                format!("scenes[{index}].seconds")
            }
            Self::Over { .. } | Self::Under { .. } | Self::MissingScene { .. } => {
                "scenes".to_owned()
            }
        }
    }
}

/// Validate the caller's scene spine and its duration budget.
///
/// Returns the total duration in milliseconds. Ids are unique and non-empty, every duration is a
/// positive finite number of seconds, and the duration sum sits inside the script budget
/// tolerance (`±TOLERANCE`). The check runs before the action buys a model call.
pub fn validate(scenes: &[SceneInput], target_duration_ms: u32) -> Result<u32, StoryboardError> {
    if scenes.is_empty() {
        return Err(StoryboardError::Empty);
    }
    if scenes.len() > MAX_SCENES {
        return Err(StoryboardError::TooManyScenes { max: MAX_SCENES });
    }

    let mut seen = BTreeSet::new();
    let mut shots = Vec::with_capacity(scenes.len());
    let mut ids = Vec::with_capacity(scenes.len());
    let mut total_ms: u64 = 0;

    for (index, scene) in scenes.iter().enumerate() {
        let id = scene.id.trim();
        if id.is_empty() {
            return Err(StoryboardError::EmptyId { index });
        }
        if id.chars().count() > MAX_ID_CHARS {
            return Err(StoryboardError::IdTooLong {
                index,
                max: MAX_ID_CHARS,
            });
        }
        if !seen.insert(id.to_owned()) {
            return Err(StoryboardError::DuplicateId {
                index,
                id: id.to_owned(),
            });
        }
        if !scene.seconds.is_finite() || scene.seconds < 0.0 {
            return Err(StoryboardError::InvalidDuration {
                index,
                id: id.to_owned(),
                seconds: scene.seconds,
            });
        }
        if scene.seconds == 0.0 {
            return Err(StoryboardError::ZeroDuration {
                index,
                id: id.to_owned(),
            });
        }
        let rounded = (scene.seconds * 1000.0).round();
        if rounded <= 0.0 || rounded > f64::from(u32::MAX) {
            return Err(StoryboardError::InvalidDuration {
                index,
                id: id.to_owned(),
                seconds: scene.seconds,
            });
        }
        let duration_ms = rounded as u32;
        total_ms += u64::from(duration_ms);
        if total_ms > u64::from(u32::MAX) {
            return Err(StoryboardError::InvalidDuration {
                index,
                id: id.to_owned(),
                seconds: scene.seconds,
            });
        }
        let shot_index = u32::try_from(index).unwrap_or(u32::MAX);
        shots.push(script::Shot {
            id: id.to_owned(),
            index: shot_index,
            description: String::new(),
            duration_ms,
        });
        ids.push(id.to_owned());
    }

    let script = script::Script {
        storyline: String::new(),
        shots,
        target_duration_ms,
    };
    match script::validate(&script) {
        Ok(()) => Ok(total_ms as u32),
        Err(BudgetError::Over {
            target_ms,
            actual_ms,
            tolerance_pct,
            offending,
        }) => Err(StoryboardError::Over {
            target_ms,
            actual_ms,
            tolerance_pct,
            offending,
        }),
        Err(BudgetError::Under {
            target_ms,
            actual_ms,
            short_by_ms,
        }) => Err(StoryboardError::Under {
            target_ms,
            actual_ms,
            short_by_ms,
            scenes: ids,
        }),
        Err(BudgetError::Empty) => Err(StoryboardError::Empty),
    }
}

/// Bind the model's answers to the caller's scene spine.
///
/// A scene is matched to an answer by id — never by position. Unknown answer ids are ignored and
/// the first answer for an id wins. Every scene must receive a non-empty visual or the whole
/// answer is refused, naming the gaps in scene order. Caller-authored narration and on-screen
/// text are preserved verbatim; the model's narration is used only when the caller supplied none.
pub fn assemble(
    brief: &str,
    target_duration_ms: u32,
    scenes: &[SceneInput],
    answers: &[Answer],
) -> Result<Storyboard, StoryboardError> {
    let total_duration_ms = validate(scenes, target_duration_ms)?;

    let mut by_id: std::collections::BTreeMap<&str, &Answer> = std::collections::BTreeMap::new();
    for answer in answers {
        by_id.entry(answer.id.as_str()).or_insert(answer);
    }

    let mut out = Vec::with_capacity(scenes.len());
    let mut offending = Vec::new();
    for (index, scene) in scenes.iter().enumerate() {
        let id = scene.id.trim().to_owned();
        let answer = by_id.get(id.as_str());
        let visual = answer
            .map(|answer| answer.visual.trim())
            .unwrap_or_default();
        if visual.is_empty() {
            offending.push(id.clone());
        }
        let narration = match scene.narration.as_deref() {
            Some(text) if !text.trim().is_empty() => text.to_owned(),
            _ => answer
                .map(|answer| answer.narration.trim())
                .unwrap_or_default()
                .to_owned(),
        };
        let duration_ms = (scene.seconds * 1000.0).round() as u32;
        out.push(Scene {
            id,
            index: u32::try_from(index).unwrap_or(u32::MAX),
            seconds: scene.seconds,
            duration_ms,
            kind: scene.kind,
            slide: scene.slide.clone(),
            source: scene.source.clone(),
            visual: visual.to_owned(),
            on_screen_text: scene.on_screen_text.clone().unwrap_or_default(),
            narration,
        });
    }

    if !offending.is_empty() {
        return Err(StoryboardError::MissingScene { offending });
    }

    Ok(Storyboard {
        schema: SCHEMA.to_owned(),
        brief: brief.to_owned(),
        target_duration_ms,
        total_duration_ms,
        scenes: out,
    })
}

/// The tolerance percentage, exposed so callers do not repeat the arithmetic.
pub fn tolerance_percent() -> u32 {
    (TOLERANCE * 100.0) as u32
}
