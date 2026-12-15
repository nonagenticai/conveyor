#![forbid(unsafe_code)]
//! `produce.blueprints` — the sixteen production blueprints, served from the compiled manifest
//! (conveyor#2064, M5T §Outcome).
//!
//! The manifest is already the recorded vocabulary: `crates/produce/blueprints/` holds one
//! document per deliverable (plan 04 §2), `conveyor_produce::manifest::load_all` validates every
//! phase against the live registry, and a phase whose action this build does not serve is refused
//! by name rather than dropped. Until this action, that loader had no caller outside its own tests,
//! so no client could see which sequences the product carries.
//!
//! **What this action is not.** It does not execute a blueprint: running a production phase list
//! is M5A–M5C's blueprint-driven procedure, which the M5T brief keeps out of this project and
//! behind M2 and the owner's implementation decision. This action is the read the console and the
//! game client need before that design exists.
//!
//! The committed phase `params` are returned verbatim. They are `{}` today — the parameters are
//! the flows' design, not this unit's — and serving them unchanged is what keeps this action
//! honest about what the blueprint does and does not yet say.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use conveyor_produce::manifest;

use crate::invoke::{ActionError, HandlerCtx};

/// The action name, exactly as the registry declares it.
pub const ACTION: &str = "produce.blueprints";

/// The request carries nothing: the set is committed data, identical for every tenant.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlueprintsIn {}

/// One phase of a blueprint, as committed.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PhaseOut {
    /// Stable identifier, unique within the blueprint; an unresolved declaration names it.
    pub id: String,
    /// The registry action this phase dispatches to.
    pub action: String,
    /// The action's input, verbatim (`{}` until the flows author it).
    pub params: Value,
    /// The optional compile-time `when` guard that selects this phase from the run's phase inputs,
    /// as committed. Absent when the phase always runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<Value>,
}

/// One deliverable blueprint.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlueprintOut {
    /// The project-type vocabulary key (`course`, `lesson`, …).
    pub key: String,
    /// The human title.
    pub title: String,
    /// `analysis` (evidence for a gate) or `production` (a published artefact).
    pub family: String,
    /// The phase sequence in blueprint order.
    pub phases: Vec<PhaseOut>,
}

/// A phase whose action this build does not serve, declared by the blueprint rather than dropped.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UnresolvedOut {
    /// The blueprint key.
    pub blueprint: String,
    /// The phase id.
    pub phase: String,
    /// The action the phase names.
    pub action: String,
}

/// The committed set.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlueprintsOut {
    /// The blueprints, sorted by key.
    pub blueprints: Vec<BlueprintOut>,
    /// Every unresolved phase, in blueprint-key then phase order (empty at this build).
    pub unresolved: Vec<UnresolvedOut>,
}

/// Every committed blueprint, validated against the registry this build actually serves.
#[crate::action(
    name = "produce.blueprints",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_blueprints(
    _tx: &mut sqlx::PgConnection,
    _ctx: HandlerCtx,
    _input: BlueprintsIn,
) -> Result<BlueprintsOut, ActionError> {
    let names = crate::registry::registry().names();
    let loaded = manifest::load_all(&names).map_err(|error| {
        // A manifest that does not load is a build defect: a committed blueprint names an action
        // this binary does not register and did not declare unresolved. The refusal keeps the
        // blueprint, phase and action in the log instead of answering with a partial set.
        tracing::error!(%error, action = ACTION, "load the committed blueprints");
        ActionError::internal()
    })?;

    Ok(BlueprintsOut {
        blueprints: loaded
            .blueprints
            .into_iter()
            .map(|blueprint| -> Result<BlueprintOut, ActionError> {
                let phases = blueprint
                    .phases
                    .into_iter()
                    .map(phase_out)
                    .collect::<Result<Vec<_>, ActionError>>()?;
                Ok(BlueprintOut {
                    key: blueprint.key,
                    title: blueprint.title,
                    family: match blueprint.family {
                        manifest::Family::Analysis => "analysis".to_owned(),
                        manifest::Family::Production => "production".to_owned(),
                    },
                    phases,
                })
            })
            .collect::<Result<Vec<_>, ActionError>>()?,
        unresolved: loaded
            .unresolved
            .into_iter()
            .map(|row| UnresolvedOut {
                blueprint: row.blueprint,
                phase: row.phase,
                action: row.action,
            })
            .collect(),
    })
}

/// One committed phase as served; a `when` guard is carried as its committed JSON document.
fn phase_out(phase: manifest::Phase) -> Result<PhaseOut, ActionError> {
    let when = phase
        .when
        .as_ref()
        .map(serde_json::to_value)
        .transpose()
        .map_err(|error| {
            tracing::error!(%error, action = ACTION, "serialise a phase `when` guard");
            ActionError::internal()
        })?;
    Ok(PhaseOut {
        id: phase.id,
        action: phase.action,
        params: phase.params,
        when,
    })
}
