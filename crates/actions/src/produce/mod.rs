//! `produce.script` — the production family's one model-backed action.
//!
//! The content service served storyline and script operations over HTTP (see
//! `conveyor-produce`'s captured contract). ADR 0007 makes that capability an action rather than
//! a service: the action needs a model call *and* local work that no `HandlerRef::External`
//! passthrough could do. The local half — the shot ids and the duration budget — lives here and
//! in `conveyor-produce::script`, which are transport-free and tested without a model; the model
//! call itself is [`compose`], the family's one HTTP transport.
//!
//! `crates/api/tests/externals_declared.rs` and `scripts/check-egress.py` list `compose.rs` by
//! name, because those lists are compared exactly: speaking HTTP from a handler bypasses the
//! engine's timeout, breaker, idempotency claim and audit row, so the exemption is a decision
//! someone made, not a detail.
//!
//! ## What the model is and is not trusted with
//!
//! The model writes prose. It does not decide which shot is which, how many there are, or how long
//! they run — those come from the brief and the target alone. The request therefore sends the shot
//! ids and asks for one description per id; the answer is bound back by id, and a shot the model
//! did not answer for stays empty rather than inheriting its neighbour's text.

mod compose;
mod walkthrough;

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use conveyor_produce::script::{BudgetError, MIN_SHOT_MS};

use crate::{ActionError, FieldError, HandlerCtx};

use compose::ask_the_model;

/// A brief shorter than this cannot describe anything.
const MIN_BRIEF_CHARS: usize = 8;
/// The cap on the brief, matching the other text inputs in this crate.
const MAX_BRIEF_CHARS: usize = 8_000;

/// What the caller asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScriptIn {
    /// What the piece is about, in the caller's words.
    pub brief: String,
    /// The duration the result must fit, in milliseconds. A shot is one second of it.
    pub target_duration_ms: u32,
    /// The model or schema id to route to; the router applies its own policy when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// One shot in the answer.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShotOut {
    /// Stable across runs for the same brief and position.
    pub id: String,
    pub index: u32,
    pub description: String,
    pub duration_ms: u32,
}

/// The storyline and its shot list.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScriptOut {
    pub storyline: String,
    pub shots: Vec<ShotOut>,
    pub target_duration_ms: u32,
}

#[crate::action(
    name = "produce.script",
    version = 1,
    kind = "internal",
    scopes = ["model:write"],
    idempotent = false,
    timeout_ms = 120_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_script(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: ScriptIn,
) -> Result<ScriptOut, ActionError> {
    let brief = input.brief.trim();
    if brief.chars().count() < MIN_BRIEF_CHARS {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "brief".to_owned(),
            code: "too_short".to_owned(),
            detail: format!("a brief needs at least {MIN_BRIEF_CHARS} characters"),
        }]));
    }
    if brief.chars().count() > MAX_BRIEF_CHARS {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "brief".to_owned(),
            code: "too_long".to_owned(),
            detail: format!("a brief is capped at {MAX_BRIEF_CHARS} characters"),
        }]));
    }
    if input.target_duration_ms < MIN_SHOT_MS {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "target_duration_ms".to_owned(),
            code: "too_short".to_owned(),
            detail: format!("a target needs at least {MIN_SHOT_MS}ms — one shot"),
        }]));
    }

    // The identity of every shot is decided here, before the model is asked anything, and it is
    // what the request is built from: the model is given the ids, never asked to invent them.
    let skeleton = conveyor_produce::script::skeleton(brief, input.target_duration_ms);
    let ids: Vec<&str> = skeleton.iter().map(|shot| shot.id.as_str()).collect();

    let answer = ask_the_model(&input, brief, &ids, input.target_duration_ms).await?;

    let descriptions: Vec<(String, String)> = answer
        .shots
        .into_iter()
        .filter(|shot| ids.contains(&shot.id.as_str()))
        .map(|shot| (shot.id, shot.description))
        .collect();
    let script = conveyor_produce::script::assemble(
        brief,
        input.target_duration_ms,
        &answer.storyline,
        &descriptions,
    );

    // A model cannot be trusted to respect a budget, so the budget is enforced on the assembled
    // result rather than requested in the prompt. The refusal names the shots to cut.
    conveyor_produce::script::validate(&script).map_err(|error| {
        // The refusal's own words, computed before the match moves the shot ids out of it.
        let text = error.to_string();
        match error {
            BudgetError::Over { offending, .. } => ActionError::invalid_input(vec![FieldError {
                field: "shots".to_owned(),
                code: "over_budget".to_owned(),
                detail: format!("{text} — offending shots: {}", offending.join(", ")),
            }]),
            BudgetError::Under { .. } => ActionError::invalid_input(vec![FieldError {
                field: "shots".to_owned(),
                code: "under_budget".to_owned(),
                detail: text,
            }]),
            BudgetError::Empty => ActionError::invalid_input(vec![FieldError {
                field: "shots".to_owned(),
                code: "empty".to_owned(),
                detail: text,
            }]),
        }
    })?;

    Ok(ScriptOut {
        storyline: script.storyline,
        shots: script
            .shots
            .into_iter()
            .map(|shot| ShotOut {
                id: shot.id,
                index: shot.index,
                description: shot.description,
                duration_ms: shot.duration_ms,
            })
            .collect(),
        target_duration_ms: script.target_duration_ms,
    })
}
