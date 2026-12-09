//! `produce.brief` — the production brief a piece of content is made against.
//!
//! The model writes the words; the shape and the required fields belong to the conveyor. The
//! action asks for one JSON object, binds it into [`Answer`], and [`assemble`] either returns a
//! complete [`Brief`] or names the field that makes it unusable. Nothing here touches the
//! network, so the refusal rules are testable without a model.
//!
//! ## Why the audience falls back to the request
//!
//! The caller already told us who the piece is for. A model that leaves `audience` empty must not
//! erase that context, so the draft's audience is the fallback — the model fills gaps, it does not
//! remove what the request stated.

use serde::{Deserialize, Serialize};

/// What the caller asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft<'a> {
    /// What the piece is about, in the caller's words.
    pub topic: &'a str,
    /// Who it is for, when the caller said.
    pub audience: Option<&'a str>,
    /// How long the finished piece should run, when the caller said.
    pub target_duration_ms: Option<u32>,
    /// Constraints the brief must respect (tone limits, claims to avoid, brand rules).
    pub constraints: &'a [String],
}

/// What the model answered.
///
/// Every field defaults, because a model that omits a key must reach [`assemble`] as an empty
/// value — a deserialisation error would hide which field is missing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub objective: String,
    #[serde(default)]
    pub audience: String,
    #[serde(default)]
    pub key_messages: Vec<String>,
    #[serde(default)]
    pub tone: String,
    #[serde(default)]
    pub success_criteria: Vec<String>,
}

/// A brief a production phase can execute against.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brief {
    /// The working title.
    pub title: String,
    /// What the piece must achieve, in one sentence.
    pub objective: String,
    /// Who it is for.
    pub audience: String,
    /// The points the piece must land, in order.
    pub key_messages: Vec<String>,
    /// The voice the piece is written in.
    pub tone: String,
    /// How the caller can tell the piece did its job.
    pub success_criteria: Vec<String>,
}

/// Why a model answer is not usable as a brief.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BriefError {
    /// The model returned no title.
    #[error("the brief has no title")]
    EmptyTitle,
    /// The model returned no objective.
    #[error("the brief has no objective")]
    EmptyObjective,
    /// The model returned no key message, so the piece has nothing to land.
    #[error("the brief has no key messages")]
    NoKeyMessages,
}

/// Bind a model answer to the request, or name the field that makes it unusable.
///
/// Whitespace is trimmed everywhere and empty list items are dropped: a blank key message is not a
/// message. The audience falls back to the request when the model left it empty; the objective,
/// title and at least one key message are the brief's floor.
pub fn assemble(draft: &Draft<'_>, answer: Answer) -> Result<Brief, BriefError> {
    let title = answer.title.trim().to_string();
    if title.is_empty() {
        return Err(BriefError::EmptyTitle);
    }
    let objective = answer.objective.trim().to_string();
    if objective.is_empty() {
        return Err(BriefError::EmptyObjective);
    }

    let key_messages = trimmed(&answer.key_messages);
    if key_messages.is_empty() {
        return Err(BriefError::NoKeyMessages);
    }

    let audience = {
        let answered = answer.audience.trim();
        if answered.is_empty() {
            draft.audience.unwrap_or_default().trim().to_string()
        } else {
            answered.to_string()
        }
    };

    Ok(Brief {
        title,
        objective,
        audience,
        key_messages,
        tone: answer.tone.trim().to_string(),
        success_criteria: trimmed(&answer.success_criteria),
    })
}

/// The non-empty, trimmed items of a model-supplied list.
fn trimmed(items: &[String]) -> Vec<String> {
    items
        .iter()
        .map(|item| item.trim())
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect()
}
