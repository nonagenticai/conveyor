//! `produce.film_plan` — the served ordered persona-film production plan (#2738 F1, P3).
//!
//! The plan's eight steps are fixed data in [`conveyor_produce::film_plan`]. This action checks
//! every step's action against the live compiled registry: a step whose action this build does
//! not serve is reported `blocked` by name, and every registered step stays `ready`. It never
//! claims a step runnable that the registry cannot dispatch.

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;

use conveyor_produce::film_plan::{self as pure, StepState};

use crate::{ActionError, FieldError, HandlerCtx};

/// A persona name is a vocabulary key; this bounds a hostile one.
const MAX_PERSONA_CHARS: usize = 64;

/// What the caller asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilmPlanIn {
    /// The persona whose film is planned (e.g. `burger`, `employee`, `planner`).
    pub persona: String,
}

/// Whether a plan step can run in this build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum StepStateOut {
    Ready,
    Blocked,
}

/// One step of the persona-film production plan.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlanStepOut {
    /// The step name.
    pub step: String,
    /// The registry action the step dispatches to.
    pub action: String,
    /// The required input slots the step consumes.
    pub inputs: Vec<String>,
    /// The planned output document name.
    pub output: String,
    /// `ready` when the action is registered, `blocked` otherwise.
    pub state: StepStateOut,
    /// The absent action name when the step is blocked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked_by: Option<String>,
    /// What blocks the step, when blocked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// The served plan for one persona.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FilmPlanOut {
    pub persona: String,
    pub steps: Vec<PlanStepOut>,
}

#[crate::action(
    name = "produce.film_plan",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30_000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_film_plan(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: FilmPlanIn,
) -> Result<FilmPlanOut, ActionError> {
    let persona = input.persona.trim();
    if persona.is_empty() {
        return Err(invalid(
            "persona",
            "empty",
            "a persona-film plan needs a persona",
        ));
    }
    if persona.chars().count() > MAX_PERSONA_CHARS {
        return Err(invalid(
            "persona",
            "too_long",
            format!("a persona is capped at {MAX_PERSONA_CHARS} characters"),
        ));
    }
    if !persona
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(invalid(
            "persona",
            "invalid_value",
            "a persona is letters, digits, '-' or '_'",
        ));
    }

    let registered = crate::registry::registry().names();
    let plan = pure::plan(persona, &registered);
    Ok(FilmPlanOut {
        persona: plan.persona,
        steps: plan
            .steps
            .into_iter()
            .map(|step| PlanStepOut {
                step: step.step,
                action: step.action,
                inputs: step.inputs,
                output: step.output,
                state: match step.state {
                    StepState::Ready => StepStateOut::Ready,
                    StepState::Blocked => StepStateOut::Blocked,
                },
                blocked_by: step.blocked_by,
                detail: step.detail,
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
