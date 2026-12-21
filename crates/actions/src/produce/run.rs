#![forbid(unsafe_code)]
//! `produce.run` — compile a committed blueprint into a published workflow and start a run from
//! it (conveyor#2064, P5; owner decision 2026-12-10).
//!
//! The sixteen blueprints are data: an ordered phase list whose phases name registered actions or
//! bind a published procedure (plan 04 §2). `produce.blueprints` serves them; this action makes
//! them **runnable** through the one workflow engine the repository already has (`S13`), never a
//! second scheduler or a DAG interpreter:
//!
//! 1. the committed blueprint is loaded and validated against the live registry;
//! 2. `conveyor_produce::define::build` turns its phases into serial nodes — a phase bound to a
//!    published procedure becomes a `procedure` node carrying its key, and every other phase is
//!    an `action` node — one stable definition per blueprint, with each empty-param phase reading
//!    its input from `{{ run.inputs.phases.<id> }}` so a repeat call reuses the published
//!    workflow;
//! 3. `conveyor_workflow::validate_publish` is applied against live facts (the registry's actions
//!    and idempotency, the tenant's published procedure keys and gate codes) — this action is the
//!    first caller outside the workflow crate, so a document the engine cannot execute is refused
//!    here, before a run row exists;
//! 4. the workflow keyed `produce.<blueprint>` is found-or-created under a per-key advisory lock
//!    and published;
//! 5. `start_published_tx` starts the run through the same path `workflow_runs.start` uses, with
//!    the caller's phase inputs as run inputs.
//!
//! **What this action is not.** It does not author a blueprint's parameter defaults and does not
//! implement the M5A–M5C flows those flows need; the committed `params` stay `{}` and the caller
//! supplies each phase's input. A phase whose input is wrong is refused by that phase's own action
//! or bound procedure with its own typed error on the step — never a fabricated success.
//!
//! **Run scoping.** `project_id` is required; `card_id` is optional. A card-less run is
//! project-scoped, so the partial unique index `uq_run_project_live` (migration 0023) permits one
//! live run per project and a second concurrent start is a 409. That is the store's rule, surfaced
//! here rather than hidden.
//!
//! A blueprint with a procedure-bound phase starts its child procedure under the parent run,
//! which the workflow executor requires to be card-scoped (`start_procedure`). A card-less
//! `produce.run` for such a blueprint is therefore refused up front with
//! `produce.procedure_requires_card` naming the phase — before any workflow or run row is written,
//! not left to fail on the first tick. An unbound blueprint stays card-less capable.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_domain::process::ActionFacts;
use conveyor_produce::{define, manifest};
use conveyor_store as store;
use conveyor_store::workflow::WorkflowStoreError;
use conveyor_workflow::definition::{
    Definition, NodeKindTag, PublishError, PublishFacts, validate_publish,
};

use crate::control::RunOut;
use crate::invoke::{ActionError, HandlerCtx};
use crate::workflow::{
    WORKFLOW_CREATED, WORKFLOW_PUBLISHED, emit_workflow_event, invalid, workflow_error,
};

/// The action name, exactly as the registry declares it.
pub const ACTION: &str = "produce.run";

/// The cap on the gate scan a publish check performs; the same bound the process publisher uses
/// (`crates/actions/src/process/processes.rs`).
const GATE_SCAN_LIMIT: i64 = 500;

/// The spend ceiling a `produce.run` caller may declare for the run it starts. Forwarded
/// top-level as `run.inputs.limits`, the shape `enforce_run_budget` and `run_budget_tx` read.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunLimitsIn {
    /// The run's spend ceiling in USD. `None` declares no ceiling; a model call still refuses
    /// until one is declared by the run, its binding or its release, so an absent limit never
    /// becomes unlimited spend.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_budget_usd: Option<f64>,
}

/// What the caller asks for.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunIn {
    /// The blueprint key (`course`, `lesson`, …), as `produce.blueprints` reports it.
    pub blueprint: String,
    /// The project the run belongs to.
    pub project_id: Uuid,
    /// The card the run executes, when it is card-scoped. Absent means project-scoped; a
    /// blueprint with a procedure-bound phase requires `card_id`
    /// (`produce.procedure_requires_card`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
    /// The input for each phase keyed by phase id. Every phase whose committed params are empty
    /// needs one; a key naming no phase is refused.
    #[serde(default)]
    pub phases: BTreeMap<String, Value>,
    /// The run's spend ceiling, forwarded top-level as `run.inputs.limits.cost_budget_usd` so a
    /// workflow node calling a usage-capturing action (speech, image generation) can pass the
    /// run budget gate. Absent leaves the binding/release budget as the only authority.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<RunLimitsIn>,
}

/// The typed refusal for a stage that names an action this build does not register.
///
/// Both the manifest-load path (a blueprint phase naming an unknown action) and the publish
/// path (`PublishError::UnknownAction`) build this one refusal, so the stage and the action are
/// named identically whichever check catches it — and before any run exists to dispatch.
pub fn stage_action_unknown(node: &str, action: &str) -> ActionError {
    invalid(
        "definition",
        "produce.stage_action_unknown",
        format!("stage {node:?} names action {action:?}, which this build does not register"),
    )
}

/// The typed refusal for a blueprint whose committed phase names an action this build does not
/// register — the same mapping `produce.run` applies to the loaded manifest's unresolved rows.
pub fn unresolved_refusal(
    unresolved: &[manifest::UnresolvedPhase],
    blueprint: &str,
) -> Option<ActionError> {
    unresolved
        .iter()
        .find(|row| row.blueprint == blueprint)
        .map(|row| stage_action_unknown(&row.phase, &row.action))
}

/// Load the committed blueprints against `names` and return the named one, refusing with the
/// typed stage refusal when its committed phases name an action `names` does not serve.
///
/// This is the whole of `produce.run`'s load-and-refuse path, extracted so the refusal is proved
/// through the handler's own code: call it with a registry that omits a phase's action and the
/// refusal names that stage and that action.
pub fn load_blueprint(names: &[&str], key: &str) -> Result<manifest::Blueprint, ActionError> {
    let loaded = manifest::load_all(names).map_err(|error| match error {
        // A committed phase naming an action this build does not register is the stage
        // refusal, not an internal fault: name the stage and the action.
        manifest::ManifestError::UnknownAction {
            blueprint: _,
            phase,
            action,
        } => stage_action_unknown(&phase, &action),
        other => {
            // A manifest that does not load is a build defect; keep the refusal honest and loud.
            tracing::error!(%other, action = ACTION, "load the committed blueprints");
            ActionError::internal()
        }
    })?;

    let blueprint = loaded
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == key)
        .cloned()
        .ok_or_else(|| {
            invalid(
                "blueprint",
                "produce.blueprint_unknown",
                format!("no committed blueprint has key {key:?}"),
            )
        })?;

    if let Some(error) = unresolved_refusal(&loaded.unresolved, &blueprint.key) {
        return Err(error);
    }
    Ok(blueprint)
}

/// Refuse a card-less `produce.run` whose compiled definition has a procedure node.
///
/// A procedure node starts a child procedure under this run and step, and the workflow executor
/// requires a card for that edge. This is the whole of `produce.run`'s card refusal, called
/// directly by the handler before any workflow or run write: call it with a procedure-bound
/// blueprint, its compiled definition and no `card_id`, and the refusal names the blueprint and
/// the procedure-bound phase (`produce.procedure_requires_card`).
pub fn procedure_requires_card(
    blueprint: &manifest::Blueprint,
    definition: &Definition,
    card_id: Option<Uuid>,
) -> Result<(), ActionError> {
    if card_id.is_none()
        && let Some(node) = definition
            .nodes
            .iter()
            .find(|node| node.kind == NodeKindTag::Procedure)
    {
        return Err(invalid(
            "card_id",
            "produce.procedure_requires_card",
            format!(
                "blueprint {:?} phase {:?} is a procedure step and needs a card-scoped run; name card_id",
                blueprint.key, node.id
            ),
        ));
    }
    Ok(())
}

/// Compile one blueprint into a published workflow and start a run from it.
#[crate::action(
    name = "produce.run",
    version = 1,
    kind = "internal",
    scopes = ["workflows:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn produce_run(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunIn,
) -> Result<crate::spec::HandlerOutput<RunOut>, ActionError> {
    let names = crate::registry::registry().names();
    let blueprint = load_blueprint(&names, &input.blueprint)?;
    if let Some(limits) = &input.limits {
        validate_limits(limits)?;
    }
    for value in input.phases.values() {
        if let Some(variant) = value.get("inspection_variant").and_then(Value::as_str) {
            crate::analysis::ensure_supported_variant(Some(variant))?;
        }
    }

    let definition = define::build(&blueprint, &input.phases).map_err(define_error)?;
    let all_definition = define::build_all(&blueprint).map_err(define_error)?;
    let document = serde_json::to_value(&definition).map_err(|error| {
        tracing::error!(%error, action = ACTION, "serialise the workflow definition");
        ActionError::internal()
    })?;

    // The facts `validate_publish` needs from the live tenant: the registry actions, the
    // tenant's published procedure keys for any bound `procedure` phase, and the gate codes.
    let actions: Vec<ActionFacts> = crate::registry::registry()
        .iter()
        .map(|spec| ActionFacts {
            name: spec.name.to_string(),
            idempotent: spec.idempotent,
        })
        .collect();
    let gates: Vec<String> = store::catalogue::list_entries_tx(
        &mut *tx,
        ctx.tenant,
        Some("gate"),
        false,
        GATE_SCAN_LIMIT,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, action = ACTION, "read the tenant's gate codes");
        ActionError::internal()
    })?
    .into_iter()
    .map(|entry| entry.code.to_string())
    .collect();
    // Every published SOP key, not a 200-row page: a full tenant catalogue carries far more SOPs
    // than one page (the content-procedure seed adds 149), and a first page ordered by
    // `(created_at, id)` can omit the very procedure key a blueprint binds. The publish check
    // needs the whole set, not a sample of it.
    let procedures: Vec<String> = sqlx::query_scalar(
        "SELECT key FROM procedure WHERE tenant_id = $1 AND status = 'published'",
    )
    .bind(ctx.tenant.as_uuid())
    .fetch_all(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, action = ACTION, "read the tenant's published procedure keys");
        ActionError::internal()
    })?;

    let facts = PublishFacts {
        actions: &actions,
        procedures: &procedures,
        gates: &gates,
    };
    validate_publish(&definition, &facts).map_err(publish_error)?;
    // A phase the caller's inputs deselect is still a committed declaration: validate the
    // all-phases definition too so its action, retry policy and templates are checked.
    validate_publish(&all_definition, &facts).map_err(publish_error)?;

    // A procedure node starts a child procedure under this run and step, and the workflow
    // executor requires a card for that edge. Refuse a card-less start before writing a workflow
    // or a run row rather than failing on the first tick.
    procedure_requires_card(&blueprint, &definition, input.card_id)?;

    let key = format!("produce.{}", blueprint.key);
    // Two callers racing to publish the same blueprint would both compute the same next version;
    // a transaction cannot retry after the constraint error, so serialise the find-or-create.
    store::workflow::workflow::lock_key_tx(&mut *tx, ctx.tenant, &key)
        .await
        .map_err(|error| workflow_error(error, ACTION))?;

    let workflow = match store::workflow::workflow::get_published_by_key_tx(
        &mut *tx, ctx.tenant, &key,
    )
    .await
    {
        Ok(published) if published.definition == document => published,
        Ok(_) => publish_new(&mut *tx, &ctx, &blueprint, &key, &document).await?,
        Err(WorkflowStoreError::NotFound) => {
            publish_new(&mut *tx, &ctx, &blueprint, &key, &document).await?
        }
        Err(error) => return Err(workflow_error(error, ACTION)),
    };

    let mut inputs = define::run_inputs(&input.phases);
    if let Some(limits) = &input.limits {
        let value = serde_json::to_value(limits).map_err(|error| {
            tracing::error!(%error, action = ACTION, "serialise the run limits");
            ActionError::internal()
        })?;
        if let Some(object) = inputs.as_object_mut() {
            object.insert("limits".to_owned(), value);
        }
    }
    let (run, _etag) = crate::workflow::runs::start_published_tx(
        &mut *tx,
        &ctx,
        &workflow,
        input.project_id,
        input.card_id,
        inputs,
        None,
        None,
    )
    .await?;

    Ok(crate::spec::HandlerOutput::created(run))
}

/// Create and publish the blueprint's workflow: a draft at the next version, then a publish that
/// freezes its revision. Both events land in the same transaction as the row.
async fn publish_new(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    blueprint: &manifest::Blueprint,
    key: &str,
    document: &Value,
) -> Result<store::workflow::workflow::WorkflowRecord, ActionError> {
    let draft = store::workflow::workflow::create_draft_tx(
        &mut *tx,
        ctx.tenant,
        store::workflow::workflow::NewWorkflow {
            key: key.to_owned(),
            title: blueprint.title.clone(),
            definition: Some(document.clone()),
        },
    )
    .await
    .map_err(|error| workflow_error(error, ACTION))?;

    emit_workflow_event(
        &mut *tx,
        ctx,
        WORKFLOW_CREATED,
        draft.id,
        serde_json::json!({"id": draft.id, "key": draft.key, "version": draft.version}),
    )
    .await?;

    let outcome = store::workflow::workflow::publish_tx(
        &mut *tx,
        ctx.tenant,
        draft.id,
        None,
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| workflow_error(error, ACTION))?;

    emit_workflow_event(
        &mut *tx,
        ctx,
        WORKFLOW_PUBLISHED,
        outcome.workflow.id,
        serde_json::json!({
            "id": outcome.workflow.id,
            "key": outcome.workflow.key,
            "version": outcome.workflow.version,
            "revision_id": outcome.revision_id,
            "content_hash": outcome.content_hash,
        }),
    )
    .await?;

    Ok(outcome.workflow)
}

/// A publish refusal as a 422 on the field the caller can fix.
fn publish_error(error: PublishError) -> ActionError {
    match error {
        PublishError::UnknownAction { node, action } => stage_action_unknown(&node, &action),
        other => invalid(
            "definition",
            "produce.definition_invalid",
            format!("the compiled blueprint is not a publishable workflow: {other}"),
        ),
    }
}

/// Validate a caller-supplied run ceiling: a declared `cost_budget_usd` must be a finite
/// non-negative number, the same rule `run_budget_tx` applies when it reads the stored inputs.
fn validate_limits(limits: &RunLimitsIn) -> Result<(), ActionError> {
    if let Some(budget) = limits.cost_budget_usd
        && (!budget.is_finite() || budget < 0.0)
    {
        return Err(invalid(
            "limits.cost_budget_usd",
            "invalid_value",
            "limits.cost_budget_usd must be a finite non-negative number",
        ));
    }
    Ok(())
}

/// A compile refusal as a 422 on the field the caller can fix.
fn define_error(error: define::DefineError) -> ActionError {
    use define::DefineError as E;
    match error {
        E::NoPhases { .. } => invalid("blueprint", "produce.blueprint_empty", error.to_string()),
        E::UnsafePhaseId { .. } => {
            invalid("blueprint", "produce.phase_id_unsafe", error.to_string())
        }
        E::PhaseInputMissing { .. } => {
            invalid("phases", "produce.phase_input_missing", error.to_string())
        }
        E::PhaseInputUnknown { .. } => {
            invalid("phases", "produce.phase_input_unknown", error.to_string())
        }
        E::PhaseInputNotAccepted { .. } => invalid(
            "phases",
            "produce.phase_input_not_accepted",
            error.to_string(),
        ),
        E::WhenInvalid { .. } => {
            invalid("blueprint", "produce.phase_when_invalid", error.to_string())
        }
        E::WhenUnevaluable { .. } => invalid(
            "phases",
            "produce.phase_when_unevaluable",
            error.to_string(),
        ),
        E::NoSelectedPhases { .. } => {
            invalid("phases", "produce.no_phases_selected", error.to_string())
        }
    }
}
