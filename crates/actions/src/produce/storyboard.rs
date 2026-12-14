//! `produce.storyboard` — per-shot visual direction bound to the script's ids (#1725 P7).
//!
//! The caller already decided the shots: their ids, their order and their durations. The model is
//! asked for one visual per id and nothing else; the binding, the completeness check and the order
//! live in `conveyor-produce::storyboard`. A shot the model did not answer for is refused by id
//! (422, so a workflow tick does not re-buy the same incomplete completion), never filled from a
//! neighbour and never silently dropped.

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use conveyor_produce::storyboard as pure;

use crate::produce::compose;
use crate::{ActionError, FieldError, HandlerCtx};

/// A storyboard is a long completion; the engine's default would cut it off.
const TIMEOUT_MS: u32 = 120_000;
/// A brief shorter than this cannot describe anything.
const MIN_BRIEF_CHARS: usize = 8;
/// The cap on the brief, matching `produce.script`'s.
const MAX_BRIEF_CHARS: usize = 8_000;
/// The shot cap: more than this is a series, not a piece.
const MAX_SHOTS: usize = 40;
/// The cap on a shot description sent to the model.
const MAX_DESCRIPTION_CHARS: usize = 2_000;
/// A shot id is an opaque token from the script; this bounds a hostile one.
const MAX_ID_CHARS: usize = 64;

/// One shot the caller already decided.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShotIn {
    /// The caller's stable id; carried through unchanged.
    pub id: String,
    /// What the shot shows, from the script.
    pub description: String,
    /// The shot's duration; carried through unchanged.
    pub duration_ms: u32,
}

/// What the caller asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoryboardIn {
    /// What the piece is about, in the caller's words.
    pub brief: String,
    /// The script's shots, in order.
    pub shots: Vec<ShotIn>,
    /// The model or schema id to route to; the router applies its own policy when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// One frame of the storyboard.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FrameOut {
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
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StoryboardOut {
    pub frames: Vec<FrameOut>,
}

/// What the model is asked to return.
#[derive(Debug, Deserialize)]
struct ModelAnswer {
    #[serde(default)]
    frames: Vec<pure::Answer>,
}

#[crate::action(
    name = "produce.storyboard",
    version = 1,
    kind = "internal",
    scopes = ["model:write"],
    idempotent = false,
    timeout_ms = 120_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_storyboard(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StoryboardIn,
) -> Result<StoryboardOut, ActionError> {
    let brief = input.brief.trim();
    let brief_chars = brief.chars().count();
    if brief_chars < MIN_BRIEF_CHARS {
        return Err(invalid(
            "brief",
            "too_short",
            format!("a brief needs at least {MIN_BRIEF_CHARS} characters"),
        ));
    }
    if brief_chars > MAX_BRIEF_CHARS {
        return Err(invalid(
            "brief",
            "too_long",
            format!("a brief is capped at {MAX_BRIEF_CHARS} characters"),
        ));
    }
    if input.shots.is_empty() {
        return Err(invalid(
            "shots",
            "empty",
            "a storyboard needs at least one shot",
        ));
    }
    if input.shots.len() > MAX_SHOTS {
        return Err(invalid(
            "shots",
            "too_many",
            format!("a storyboard carries at most {MAX_SHOTS} shots"),
        ));
    }

    let mut seen = std::collections::BTreeSet::new();
    let mut shots = Vec::with_capacity(input.shots.len());
    for (index, shot) in input.shots.iter().enumerate() {
        let id = shot.id.trim();
        if id.is_empty() {
            return Err(invalid(
                "shots",
                "empty_id",
                format!("shot {index} has no id"),
            ));
        }
        if id.chars().count() > MAX_ID_CHARS {
            return Err(invalid(
                "shots",
                "id_too_long",
                format!("shot {index} has an id longer than {MAX_ID_CHARS} characters"),
            ));
        }
        if !seen.insert(id.to_owned()) {
            return Err(invalid(
                "shots",
                "duplicate_id",
                format!("shot {index} repeats the id {id:?}"),
            ));
        }
        if shot.duration_ms == 0 {
            return Err(invalid(
                "shots",
                "zero_duration",
                format!("shot {index} ({id}) has no duration"),
            ));
        }
        let description = shot.description.trim();
        if description.chars().count() > MAX_DESCRIPTION_CHARS {
            return Err(invalid(
                "shots",
                "description_too_long",
                format!(
                    "shot {index} ({id}) has a description longer than {MAX_DESCRIPTION_CHARS} characters"
                ),
            ));
        }
        shots.push(pure::Shot {
            id: id.to_owned(),
            description: description.to_owned(),
            duration_ms: shot.duration_ms,
        });
    }

    let id_list = shots
        .iter()
        .map(|shot| shot.id.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let system = format!(
        "You write storyboards for short videos. Answer with a single JSON object and nothing \
         else: {{\"frames\": [{{\"id\": \"<id>\", \"visual\": \"<what the frame shows>\", \
         \"on_screen_text\": \"<text overlaying the frame, or empty>\"}}]}}. The frames array must \
         contain exactly these ids, in this order: {id_list}. Each visual is one or two sentences. \
         Do not add, drop or renumber a frame."
    );
    let user = serde_json::json!({
        "brief": brief,
        "shots": shots
            .iter()
            .map(|shot| serde_json::json!({
                "id": shot.id,
                "description": shot.description,
                "duration_ms": shot.duration_ms,
            }))
            .collect::<Vec<_>>(),
    })
    .to_string();

    let content = compose::ask(
        tx,
        &ctx,
        compose::Ask {
            action: "produce.storyboard",
            system: &system,
            user: &user,
            model: input.model.as_deref(),
            max_tokens: None,
            timeout_ms: TIMEOUT_MS,
        },
    )
    .await?;
    let answer: ModelAnswer = compose::parse("produce.storyboard", &content)?;

    let board = pure::assemble(&shots, &answer.frames).map_err(|error| {
        // 422, not 5xx: a retry of the same request would buy the same incomplete completion.
        ActionError::invalid_input(vec![FieldError {
            field: "shots".to_owned(),
            code: "incomplete".to_owned(),
            detail: error.to_string(),
        }])
    })?;

    Ok(StoryboardOut {
        frames: board
            .frames
            .into_iter()
            .map(|frame| FrameOut {
                id: frame.id,
                index: frame.index,
                visual: frame.visual,
                on_screen_text: frame.on_screen_text,
                duration_ms: frame.duration_ms,
            })
            .collect(),
    })
}

/// A 422 with one field error, matching the family's other surfaces.
fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}
