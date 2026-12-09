//! `produce.storyboard` — the per-shot visual direction a script is produced against.
//!
//! The shot list already exists when this runs: `produce.script` (or a caller) decided the ids,
//! the order and the durations. The model is asked for one visual per id and nothing else. This
//! module owns the parts that must not depend on the completion:
//!
//! * **identity** — a frame keeps the shot's id, index and duration; the model never renumbers,
//!   adds or reorders anything;
//! * **completeness** — a shot the model did not answer for is refused by id, because a storyboard
//!   with a hole is not a storyboard. The answer is never filled from a neighbour.
//!
//! Transport-free: the action above this module owns the model call.

use serde::{Deserialize, Serialize};

/// One shot the caller already decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shot {
    /// The caller's stable id; carried through unchanged.
    pub id: String,
    /// What the shot shows, from the script.
    pub description: String,
    pub duration_ms: u32,
}

/// What the model answered for one shot.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    /// The shot this answers for.
    #[serde(default)]
    pub id: String,
    /// What the frame shows — the model's prose.
    #[serde(default)]
    pub visual: String,
    /// Text that overlays the frame, when the frame carries any.
    #[serde(default)]
    pub on_screen_text: String,
}

/// One frame of the storyboard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    /// The shot's id, preserved.
    pub id: String,
    /// Position in the shot list, zero-based.
    pub index: u32,
    /// What the frame shows.
    pub visual: String,
    /// Text overlaying the frame; empty when the frame carries none.
    pub on_screen_text: String,
    /// The shot's duration, preserved.
    pub duration_ms: u32,
}

/// The frames, in shot order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Storyboard {
    pub frames: Vec<Frame>,
}

/// Why a model answer is not usable as a storyboard.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StoryboardError {
    /// One or more shots have no visual. `offending` names them in shot order; the list is what a
    /// retry must answer for.
    #[error("the storyboard has no visual for shots: {offending:?}")]
    MissingVisual { offending: Vec<String> },
}

/// Bind the model's answers to the caller's shots.
///
/// A frame is matched to a shot by id — never by position. Unknown answer ids are ignored (a model
/// that invents a shot does not add one), and the first answer for an id wins. Every input shot
/// must receive a non-empty visual or the whole answer is refused, naming the gaps in shot order.
pub fn assemble(shots: &[Shot], answers: &[Answer]) -> Result<Storyboard, StoryboardError> {
    let mut by_id: std::collections::BTreeMap<&str, &Answer> = std::collections::BTreeMap::new();
    for answer in answers {
        // First answer wins: a later duplicate cannot overwrite what was already bound.
        by_id.entry(answer.id.as_str()).or_insert(answer);
    }

    let mut frames = Vec::with_capacity(shots.len());
    let mut offending = Vec::new();
    for (index, shot) in shots.iter().enumerate() {
        let visual = by_id
            .get(shot.id.as_str())
            .map(|answer| answer.visual.trim())
            .unwrap_or_default();
        if visual.is_empty() {
            offending.push(shot.id.clone());
        }
        let on_screen_text = by_id
            .get(shot.id.as_str())
            .map(|answer| answer.on_screen_text.trim())
            .unwrap_or_default()
            .to_string();
        frames.push(Frame {
            id: shot.id.clone(),
            index: u32::try_from(index).unwrap_or(u32::MAX),
            visual: visual.to_string(),
            on_screen_text,
            duration_ms: shot.duration_ms,
        });
    }

    if !offending.is_empty() {
        return Err(StoryboardError::MissingVisual { offending });
    }
    Ok(Storyboard { frames })
}
