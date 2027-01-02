//! `workflow_runs.*` — start, read and cancel one run of a published workflow (S13 step 6).
//!
//! Starting mirrors S11's `procedure_runs.start`: the run row, its first trace row and the job
//! that drives it commit together (CONTRACT §7), so a crash leaves either a run nobody drives or
//! a job naming a run that never existed — never one without the other. Cancelling reuses the
//! generic run machine ([`store::run::cancel_run_tx`]) so `uq_run_live` is released exactly as an
//! ordinary run's cancellation releases it.

use conveyor_auth::Role;
use conveyor_domain::{RunStatus, TenantId};
use conveyor_store as store;
use conveyor_store::workflow::run::{enqueue_workflow_node_tx, set_workflow_id_tx};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::RunOut;
use crate::control::runs::{emit_run_event, read_record, run_out};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::workflow::{invalid, workflow_error};

/// `workflow_runs.start` input. `card_id` scopes the run to a card (`uq_run_live` then allows one
/// live run per card); without it the run is project-scoped and `uq_run_project_live` applies.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WorkflowRunStartIn {
    /// The published workflow to run.
    pub workflow_id: Uuid,
    /// The project the run belongs to.
    pub project_id: Uuid,
    /// The card the run executes, when it is card-scoped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
    /// The run's inputs (`{{run.inputs.*}}`); `{}` when omitted.
    #[serde(default)]
    pub inputs: Value,
    /// The `capability_agent` a model-driven node resolves its step input from (S13 step 8,
    /// CONTRACT §17). Omitted means the run declares no executor, and an `agent.run` node must
    /// carry its whole config in the node input. The FK (migration `0027`) refuses an unknown id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_agent_id: Option<Uuid>,
}

/// `workflow_runs.get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WorkflowRunIn {
    /// The run.
    pub run_id: Uuid,
}

/// `workflow_runs.cancel` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WorkflowRunCancelIn {
    /// The run.
    pub run_id: Uuid,
    /// Why it was cancelled; recorded on the run's `error_class`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

// ── workflow_runs.start ──────────────────────────────────────────────────────────────────

/// Start a published workflow as a run and enqueue its first tick.
#[crate::action(
    name = "workflow_runs.start",
    version = 1,
    kind = "internal",
    scopes = ["workflows:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn workflow_runs_start(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: WorkflowRunStartIn,
) -> Result<HandlerOutput<RunOut>, ActionError> {
    let workflow = store::workflow::workflow::get_by_id_tx(&mut *tx, ctx.tenant, input.workflow_id)
        .await
        .map_err(|error| workflow_error(error, "workflow_runs.start"))?;
    let (out, etag) = start_published_tx(
        &mut *tx,
        &ctx,
        &workflow,
        input.project_id,
        input.card_id,
        input.inputs,
        input.capability_agent_id,
        None,
    )
    .await?;
    Ok(HandlerOutput::created(out).with_etag(etag))
}

/// The service principal a trigger seam starts a run as.
pub fn service_ctx(tenant: TenantId, app_key: &str) -> HandlerCtx {
    HandlerCtx {
        tenant,
        actor_id: Uuid::nil(),
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        channel: None,
        surface: None,
        pool: None,
        request_id: None,
        depth: 0,
        version: None,
        if_match: None,
        action: "workflow_runs.start",
        app_key: app_key.to_owned(),
        approval_id: None,
        usage: None,
        build: crate::build::BuildIdentity::from_env(),
        sources: crate::sources::IntegrationSources::from_env(),
    }
}

/// The one start path: validate the run's parents, then create, transition and enqueue it.
///
/// The workflow must already be resolved; a non-published row is refused here so no seam can
/// run a draft. Callers: the action (by id) and [`start_by_key_tx`] (the hook route and the
/// `workflow.start` worker kind).
#[allow(clippy::too_many_arguments)]
pub async fn start_published_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    workflow: &store::workflow::workflow::WorkflowRecord,
    project_id: Uuid,
    card_id: Option<Uuid>,
    inputs: Value,
    capability_agent_id: Option<Uuid>,
    // `(parent_run_id, process_step_id)` when a process `call` step starts this workflow. `None`
    // is the ordinary root (a schedule, a hook or `workflow_runs.start`); a child uses
    // `insert_child_run_tx` so the run tree's depth/one-live-child rules apply and the parent's
    // root slot is not collided with.
    parent: Option<(Uuid, Uuid)>,
) -> Result<(RunOut, String), ActionError> {
    let action = "workflow_runs.start";
    if workflow.status != "published" {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "{action}: the workflow is {}, not published",
                workflow.status
            ),
        ));
    }
    // §5.8 (conveyor#1589): a declaration names each scenario once and never blank — the shape
    // the database CHECKs enforce at the step write. Run creation is the first door and the only
    // one that can answer with a typed 4xx before a run exists. Gate nodes declare nothing and
    // are skipped; a document that does not decode is left to the executor's own refusal.
    let declared = declarations(&workflow.definition, &inputs);
    assert_declarations_well_formed(declared.as_ref())?;
    // A procedure node starts a child procedure under this run and step, and the executor
    // requires the run to be card-scoped for that edge (`node::Host::start_procedure`). Refuse
    // here, before any run row exists, rather than stranding the run on its first tick.
    assert_procedure_requires_card(workflow, &workflow.definition, card_id)?;

    let card = match card_id {
        Some(card_id) => {
            let card = store::card::get_card_tx(&mut *tx, ctx.tenant, card_id)
                .await
                .map_err(|error| crate::control::store_error(error, action))?
                .ok_or_else(|| ActionError::resource_not_found("card"))?;
            let board = store::board::get_board_tx(&mut *tx, ctx.tenant, card.board_id)
                .await
                .map_err(|error| crate::control::store_error(error, action))?
                .ok_or_else(|| ActionError::resource_not_found("board"))?;
            if board.project_id != project_id {
                return Err(invalid(
                    "project_id",
                    "mismatch",
                    format!(
                        "the card belongs to project {}, not {}",
                        board.project_id, project_id
                    ),
                ));
            }
            Some(card)
        }
        None => None,
    };

    // The one project-start authority (#2604): a ROOT workflow run may not start on a project
    // that is not active, whose tranche is unauthorised, whose typed `blocks` dependencies are
    // open, or whose inception outputs are unpublished. A child is a step already executing
    // inside a started process and is not re-gated.
    if parent.is_none() {
        crate::programme::assert_project_can_start(&mut *tx, ctx.tenant, project_id).await?;
    }

    // SPEC_V2 §5.8 (D69): a ROOT run on a work package starts only from an INVEST-ready spec —
    // the same gate `runs.create` and `cards.assign` take, so no seam can start what the
    // explicit entry point refuses. A project-scoped run has no card and a child is a step
    // already executing inside a started process; neither is re-gated.
    if parent.is_none()
        && let Some(card) = &card
    {
        crate::control::run_create::assert_work_package_ready_tx(&mut *tx, ctx.tenant, card.id)
            .await?;
        // #4593: a card the coach holds starts no workflow either.
        crate::process::runs::ensure_coach_admits_start_tx(&mut *tx, ctx, card.id, action).await?;
        // Issue #2601: a card carrying a WBS node runs only under the project that owns the
        // node; `project_id` was checked equal to the card's board project above, so it is the
        // run's project. Refused before any run row, trace step or tick.
        crate::control::run_create::assert_card_wbs_project_tx(
            &mut *tx, ctx.tenant, card.id, project_id, action,
        )
        .await?;
    }

    // The cord stops this row by its scope: the run's project, the project's programme and (when
    // the run names a card) that work package. A tenant cord still stops every row.
    crate::control::run_create::ensure_andon_tx(
        &mut *tx,
        ctx.tenant,
        project_id,
        card.as_ref().map(|card| card.id),
        action,
        "started",
    )
    .await?;

    // S15's run wiring: a run that names an executor carries that executor's capability. The
    // SAME readiness guard the process seam runs applies here — before the run row — so a
    // required pack nobody published refuses with `409 capability_not_ready` instead of a run
    // carrying `capability_id: None`. A run that names no executor declares no capability (an
    // `agent.run` node then carries its whole config, CONTRACT §17), so there is nothing to
    // check. A child run is a step already executing inside a started process, which passed
    // readiness itself; re-checking the packs there would break a live run when a pack changes.
    // The child is still new work: the insert refuses it when its capability is no longer active.
    let (capability_id, bound_agents) = match capability_agent_id {
        Some(agent_id) => {
            let agent = store::capability::get_agent_tx(&mut *tx, ctx.tenant, agent_id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, action, "read the workflow run's capability agent");
                    ActionError::internal()
                })?
                .ok_or_else(|| ActionError::resource_not_found("capability agent"))?;
            (Some(agent.capability_id), vec![agent_id])
        }
        None => (None, Vec::new()),
    };
    if parent.is_none() {
        crate::capability::readiness::ensure_run_start_ready_tx(
            &mut *tx,
            ctx.tenant,
            capability_id,
            &bound_agents,
            action,
        )
        .await?;
    }

    let inputs = if inputs.is_null() { json!({}) } else { inputs };
    let attempt = match &card {
        Some(card) => store::run::next_attempt_for_card_tx(&mut *tx, ctx.tenant, card.id)
            .await
            .map_err(|error| crate::control::store_error(error, action))?,
        None => 1,
    };
    let new_run = store::run::NewRun {
        card_id,
        project_id,
        attempt,
        correlation_id: None,
        process_id: None,
        inputs,
        // The executor's capability, resolved above and guarded before this row. The executor
        // id is the caller's: S13 step 8 added the column pass-through so a resolved
        // `capability_agent` reaches the step executor.
        capability_id,
        capability_agent_id,
        // A call step's workflow is a CHILD of the calling run; every other caller is a root.
        // `insert_child_run_tx` derives the depth and enforces the one-live-child rule.
        parent_run_id: parent.map(|(run_id, _)| run_id),
        step_id: parent.map(|(_, step_id)| step_id),
        // A workflow run started by a PROCESS `call` step keeps that process step as its edge;
        // a workflow step would only be used by a workflow parent (0037).
        workflow_step_id: None,
        depth: 0,
        process_version: 1,
        // A workflow run is typed as such; a child copies its parent's kind in the store.
        kind: store::run::RunKind::Workflow,
        // Workflow runs carry no organisation pin of their own (T0); a child inherits its
        // parent's pin inside `insert_child_run_tx`.
        job_binding_id: None,
        release_hash: None,
    };
    let run = match parent {
        Some((parent_run_id, _)) => {
            // §5.8 (conveyor#1589): a child inherits its parent's plan, so its declarations must
            // fit inside that plan exactly as a root's must. The parent row carries the plan a
            // child will run under; a refusal rolls this transaction back, before a child row
            // exists. A parent that records no plan has an empty plan, so any declaration is
            // outside it; a missing parent row is left to the insert to answer.
            match store::run::get_run_record_tx(&mut *tx, ctx.tenant, parent_run_id)
                .await
                .map_err(|error| crate::control::run_error(error, action))?
            {
                Some(parent_run) if parent_run.work_package_spec_version.is_some() => {
                    assert_declarations_in_plan(declared.as_ref(), &parent_run.scenario_keys)?;
                }
                Some(_) => assert_declarations_in_plan(declared.as_ref(), &[])?,
                None => {}
            }
            store::run::insert_child_run_tx(&mut *tx, ctx.tenant, parent_run_id, &new_run)
                .await
                .map_err(|error| crate::control::run_error(error, action))?
        }
        None => {
            // §5.8 (conveyor#1589): a root run with no card records no plan, so its plan is
            // empty and any declaration is outside it. Refuse before the run row exists; the
            // step write would refuse it later, untyped and permanently.
            if card_id.is_none() {
                assert_declarations_in_plan(declared.as_ref(), &[])?;
            }
            let run = store::run::insert_run_tx(&mut *tx, ctx.tenant, &new_run)
                .await
                .map_err(|error| match error {
                    // A root start refused by the one-live-run index is a WAIT on the target's
                    // slot, not a permanent refusal. Give it its own slug so the scheduled
                    // `workflow.start` seam can defer the occurrence until the slot frees instead
                    // of dead-lettering it; every other refusal keeps its existing status/slug.
                    store::RunStoreError::LiveRunExists => ActionError::new(
                        409,
                        "live_run_exists",
                        format!("{action}: the run target already has a live run"),
                    ),
                    other => crate::control::run_error(other, action),
                })?;
            // §5.8 (conveyor#1099): a ROOT run on a work-package card records the plan it
            // executes and pins the spec version. A child inherits its parent's plan in the
            // store; a project-scoped run has no card and records no plan.
            if let Some(card_id) = card_id {
                let (plan, version) =
                    crate::control::run_create::card_plan_tx(&mut *tx, ctx.tenant, card_id, action)
                        .await?;
                // §5.8 (conveyor#1589): every declaration the document makes must be inside the
                // plan this run records. A key outside it could never become a `run_step` row, so
                // the start refuses before the run is announced or enqueued.
                assert_declarations_in_plan(declared.as_ref(), &plan)?;
                store::run::set_run_plan_tx(&mut *tx, ctx.tenant, run.id, &plan, version)
                    .await
                    .map_err(|error| crate::control::run_error(error, action))?;
            }
            run
        }
    };
    crate::control::record_starter_tx(&mut *tx, ctx, run.id, action).await?;
    set_workflow_id_tx(&mut *tx, ctx.tenant, run.id, workflow.id)
        .await
        .map_err(|error| crate::control::store_error(error, action))?;

    let queued_record = read_record(tx, ctx, run.id, action).await?;
    let queued_out = run_out(&queued_record);
    emit_run_event(
        &mut *tx,
        ctx,
        run.id,
        "run.created",
        json!({"run_id": run.id, "card_id": run.card_id, "attempt": run.attempt}),
        serde_json::to_value(&queued_out).unwrap_or(Value::Null),
    )
    .await?;

    let started = store::run::transition_run_tx(&mut *tx, ctx.tenant, run.id, RunStatus::Running)
        .await
        .map_err(|error| crate::control::run_error(error, action))?;
    enqueue_workflow_node_tx(&mut *tx, ctx.tenant, run.id, 0)
        .await
        .map_err(|error| crate::control::store_error(error, action))?;

    let record = read_record(tx, ctx, started.id, action).await?;
    let out = run_out(&record);
    emit_run_event(
        &mut *tx,
        ctx,
        started.id,
        "run.started",
        json!({"run_id": started.id, "attempt": started.attempt}),
        serde_json::to_value(&out).unwrap_or(Value::Null),
    )
    .await?;

    Ok((out, started.version.etag()))
}

/// Resolve a **published** workflow by key and start it.
pub async fn start_by_key_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    workflow_key: &str,
    project_id: Uuid,
    card_id: Option<Uuid>,
    inputs: Value,
    capability_agent_id: Option<Uuid>,
) -> Result<(RunOut, String), ActionError> {
    let workflow =
        store::workflow::workflow::get_published_by_key_tx(&mut *tx, ctx.tenant, workflow_key)
            .await
            .map_err(|error| workflow_error(error, "workflow_runs.start"))?;
    start_published_tx(
        tx,
        ctx,
        &workflow,
        project_id,
        card_id,
        inputs,
        capability_agent_id,
        None,
    )
    .await
}

/// Refuse a card-less workflow start whose definition carries a procedure node.
///
/// A procedure node starts a child procedure under this run and step, and the workflow executor
/// requires the run to be card-scoped for that edge (`node::Host::start_procedure`). This holds
/// for a root and a child alike: a child copies its parent's `card_id`, so a card-less parent
/// yields a card-less child that would fail the same way on its first tick. Refuse with the same
/// typed field refusal `produce.run` raises for a procedure-bound blueprint, naming the workflow
/// and the procedure phase, before any run row, trace step or tick exists. A document that does
/// not decode is left to the executor's existing refusal.
fn assert_procedure_requires_card(
    workflow: &store::workflow::workflow::WorkflowRecord,
    definition: &Value,
    card_id: Option<Uuid>,
) -> Result<(), ActionError> {
    if card_id.is_some() {
        return Ok(());
    }
    let Ok(bytes) = serde_json::to_vec(definition) else {
        return Ok(());
    };
    let Ok(document) = conveyor_workflow::Definition::decode(&bytes) else {
        return Ok(());
    };
    if let Some(node) = document
        .nodes
        .iter()
        .find(|node| node.kind == conveyor_workflow::NodeKindTag::Procedure)
    {
        return Err(invalid(
            "card_id",
            "produce.procedure_requires_card",
            format!(
                "workflow {:?} procedure phase {:?} is a procedure step and needs a \
                 card-scoped run; name card_id",
                workflow.key, node.id
            ),
        ));
    }
    Ok(())
}

/// The document as this run executes it: a declaration that stands for the run's own scenarios is
/// bound to its inputs. `None` when the document does not decode.
fn declarations(definition: &Value, inputs: &Value) -> Option<conveyor_workflow::Definition> {
    let bytes = serde_json::to_vec(definition).ok()?;
    let mut document = conveyor_workflow::Definition::decode(&bytes).ok()?;
    document.bind_scenarios(inputs);
    Some(document)
}

/// Refuse a run whose workflow declares a scenario key its plan does not carry.
///
/// The node worker has no typed error surface (`NodeFailure` carries a message and a retry bit
/// only), so the typed `422 work_package_scenario_unknown` is raised here, at run creation, where
/// the definition and the card's plan are both known and the caller's transaction can roll back
/// before a run row exists. A gate declares nothing it verifies and is skipped. A definition that
/// does not decode is left to the executor's existing refusal: this check only adds the
/// declaration rule.
fn assert_declarations_in_plan(
    document: Option<&conveyor_workflow::Definition>,
    plan: &[String],
) -> Result<(), ActionError> {
    let Some(document) = document else {
        return Ok(());
    };
    for node in &document.nodes {
        if node.kind == conveyor_workflow::NodeKindTag::Gate {
            continue;
        }
        if let Some(key) = node.scenario_keys.iter().find(|key| !plan.contains(key)) {
            return Err(ActionError::new(
                422,
                "work_package_scenario_unknown",
                format!(
                    "workflow node {:?} declares scenario key {key:?}, which is outside the \
                     run's plan",
                    node.id
                ),
            ));
        }
    }
    Ok(())
}

/// Refuse a declaration that is not a scenario key at all.
///
/// The database refuses a blank or repeated `run_step.scenario_keys` entry (migration 0120), but
/// a CHECK violation reaches the executor only after a run exists and is recorded as a fault. A
/// malformed document is a caller error and is refused here, by name, before anything is written;
/// it does not depend on the card's plan, so it runs for a project-scoped run and a child too. A
/// gate declares nothing it verifies and is skipped; a document that does not decode is left to
/// the executor's existing refusal.
fn assert_declarations_well_formed(
    document: Option<&conveyor_workflow::Definition>,
) -> Result<(), ActionError> {
    let Some(document) = document else {
        return Ok(());
    };
    for node in &document.nodes {
        if node.kind == conveyor_workflow::NodeKindTag::Gate {
            continue;
        }
        let mut seen = std::collections::BTreeSet::new();
        for key in &node.scenario_keys {
            if key.trim().is_empty() {
                return Err(ActionError::new(
                    422,
                    "work_package_scenario_invalid",
                    format!("workflow node {:?} declares a blank scenario key", node.id),
                ));
            }
            if !seen.insert(key.as_str()) {
                return Err(ActionError::new(
                    422,
                    "work_package_scenario_invalid",
                    format!(
                        "workflow node {:?} declares scenario key {key:?} more than once",
                        node.id
                    ),
                ));
            }
        }
    }
    Ok(())
}

// ── workflow_runs.get ────────────────────────────────────────────────────────────────────

/// Read one workflow run.
#[crate::action(
    name = "workflow_runs.get",
    version = 1,
    kind = "internal",
    scopes = ["workflows:read"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn workflow_runs_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: WorkflowRunIn,
) -> Result<HandlerOutput<RunOut>, ActionError> {
    let record = read_record(tx, &ctx, input.run_id, "workflow_runs.get").await?;
    Ok(HandlerOutput::ok(run_out(&record)))
}

// ── workflow_runs.cancel ─────────────────────────────────────────────────────────────────

/// Cancel a live workflow run; pending gate approvals are voided with it.
#[crate::action(
    name = "workflow_runs.cancel",
    version = 1,
    kind = "internal",
    scopes = ["workflows:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn workflow_runs_cancel(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: WorkflowRunCancelIn,
) -> Result<HandlerOutput<RunOut>, ActionError> {
    let action = "workflow_runs.cancel";
    let current = store::run::get_run_tx(&mut *tx, ctx.tenant, input.run_id)
        .await
        .map_err(|error| crate::control::run_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;
    if !matches!(
        current.status,
        RunStatus::Queued | RunStatus::Running | RunStatus::WaitingApproval
    ) {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "run {} is {}; only a live run can be cancelled",
                current.id, current.status
            ),
        ));
    }
    let reason = input.reason.unwrap_or_else(|| "cancelled".to_owned());
    let cancelled = store::run::cancel_run_tx(&mut *tx, ctx.tenant, current.id, &reason)
        .await
        .map_err(|error| crate::control::run_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;
    // A pending gate on a cancelled run will never be answered; withdraw it so it does not hold
    // `uq_appr_pending` and the expiry sweep.
    crate::control::runs::void_run_approvals(&mut *tx, &ctx, cancelled.id).await?;
    // S7.2: an ask-linked run cancelled here gets its terminal failure answer in the same
    // transaction as the cancel and its event.
    crate::executor::write_back_ask_failure_tx(
        &mut *tx,
        ctx.tenant,
        cancelled.id,
        "run.cancelled",
        &reason,
    )
    .await
    .map_err(|failure| {
        tracing::error!(
            run = %cancelled.id,
            error = %failure.detail,
            retryable = failure.retryable,
            "write back the cancelled-workflow-run failure answer"
        );
        ActionError::internal()
    })?;
    let record = read_record(tx, &ctx, cancelled.id, action).await?;
    let out = run_out(&record);
    emit_run_event(
        &mut *tx,
        &ctx,
        cancelled.id,
        "run.cancelled",
        json!({"run_id": cancelled.id, "reason": reason}),
        serde_json::to_value(&out).unwrap_or(Value::Null),
    )
    .await?;
    Ok(HandlerOutput::ok(out))
}
