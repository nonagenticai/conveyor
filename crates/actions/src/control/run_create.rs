#![forbid(unsafe_code)]
//! The one run-creation path for a card's root run.
//!
//! Two entry points create a bound card run — `runs.create` (an explicit start) and
//! `cards.assign` (the handoff) — and both commit the same four facts in the caller's
//! transaction: the andon gate, the card's next attempt, the `queued` row with its `run.execute`
//! job, and the `run.created` event. Keeping them here means a handoff cannot drift from the
//! cord, the binding's pin or the event.

use conveyor_domain::Card;
use conveyor_domain::work_package_spec::readiness;
use conveyor_store as store;
use conveyor_store::run::{NewRun, RunRecord};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::capability::readiness::ensure_run_start_ready_tx;
use crate::invoke::{ActionError, HandlerCtx, ensure_binding_budget};

use super::runs::{emit_run_event, read_record, run_out};
use super::views::RunOut;
use super::{run_error, store_error};

/// Refuse while the tenant's cord is pulled, or a cord is engaged for this row's scope.
///
/// The row's scopes are its work package (when it has a card), its project and the project's
/// programme ([`store::andon::row_scopes_tx`]). The engaged rows are read on every decision,
/// never a cache: a tenant cord stops every row, a local cord stops only a row whose scope it
/// names (SPEC_V2 D78, issue #1258 P3).
///
/// Public inside the crate so a composing action (`cards.assign`) can take the refusal before
/// its own first write, and so the two other start seams (`workflow_runs.start`,
/// `process_runs.start`) take the one refusal; the run creation below takes it again in the
/// same transaction.
pub(crate) async fn ensure_andon_tx(
    conn: &mut PgConnection,
    tenant: conveyor_store::TenantId,
    project_id: Uuid,
    card_id: Option<Uuid>,
    action: &str,
    refusing: &str,
) -> Result<(), ActionError> {
    let scopes = store::andon::row_scopes_tx(&mut *conn, tenant, project_id, card_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "resolve the row's andon scopes");
            ActionError::internal()
        })?;
    let engaged = store::andon::engaged_scopes_tx(&mut *conn, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "read andon state");
            ActionError::internal()
        })?;
    let Some(stop) = engaged
        .iter()
        .find(|stop| scopes.iter().any(|scope| stop.covers(scope)))
    else {
        return Ok(());
    };
    // The tenant cord keeps its existing wording; a local cord names the scope that stops the
    // row, because "the tenant's cord" would be a lie about what was pulled.
    let detail = if stop.kind() == "tenant" {
        format!("the tenant's andon cord is pulled; no run may be {refusing} while it is engaged")
    } else {
        format!(
            "the {} andon cord is pulled for this row; no run may be {refusing} while it is \
             engaged",
            stop.kind()
        )
    };
    Err(ActionError::new(409, "andon-engaged", detail))
}

/// Refuse a root run on a work package whose §5.8 definition of ready is unmet.
///
/// SPEC_V2 §5.8 (D69): a work package starts only from an INVEST-ready spec. This is the one
/// gate: [`create_bound_run_tx`] takes it for `runs.create` and `cards.assign`, and every other
/// entry point that creates a ROOT run on a card (`process_runs.start`, `workflow_runs.start`)
/// calls it before its first write, so no seam can start what the explicit entry point refuses.
/// An absent spec and an unmet criterion are the same refusal — the work is not ready to start —
/// and a card that is not a work package is untouched. A refusal here adds no run row, no job and
/// no event, because every caller runs it ahead of its writes.
pub(crate) async fn assert_work_package_ready_tx(
    conn: &mut PgConnection,
    tenant: conveyor_store::TenantId,
    card_id: Uuid,
) -> Result<(), ActionError> {
    let action = "work_package_dor";
    if !store::work_package_spec::is_work_package_card_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return Ok(());
    }
    let spec = store::work_package_spec::get_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| spec_store_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                422,
                "work_package_dor_unmet",
                "the work package has no spec; a run starts only from its INVEST-ready \
                 definition of ready",
            )
        })?;
    let ready = readiness(&spec.dor)
        .map_err(|error| ActionError::new(422, "work_package_dor_unmet", error.to_string()))?;
    if !ready {
        return Err(ActionError::new(
            422,
            "work_package_dor_unmet",
            "the work package's definition of ready is unmet; every INVEST criterion must \
             be met with evidence before a run starts",
        ));
    }
    Ok(())
}

/// Insert the card's next root run, enqueue its driving job and announce it.
///
/// `job_binding_id` is already resolved by the caller: `runs.create` applies the card-binding
/// mismatch rule, and `cards.assign` validated the assignment. The store still refuses a retired
/// binding or a stale pin (`409`) before the INSERT, and `uq_run_live` refuses a second live run.
/// The run-specific fields the two creation paths (`runs.create`, `cards.assign`) pass to
/// [`create_bound_run_tx`].
pub(crate) struct BoundRun {
    /// The organisation binding the run executes under.
    pub job_binding_id: Option<Uuid>,
    /// Links the run to the trigger that created it.
    pub correlation_id: Option<Uuid>,
    /// The release pin the caller expects.
    pub release_hash: Option<String>,
    /// The run's own inputs; `limits.cost_budget_usd` is the spend ceiling (D45).
    pub inputs: serde_json::Value,
    /// The §5.8 scenario plan the caller named; `None` records an empty plan, so the run
    /// certifies no scenario by default and the caller must name the keys it executes.
    pub scenario_keys: Option<Vec<String>>,
}

pub(crate) async fn create_bound_run_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card: &Card,
    run: BoundRun,
    action: &str,
) -> Result<(RunRecord, RunOut), ActionError> {
    // SPEC_V2 §5.8 (D69): a work package starts only from an INVEST-ready spec. The gate lives
    // here, not in `runs.create`, because this is the one path both it and `cards.assign` take:
    // a handoff must not be able to start a run the explicit entry point would refuse. It sits
    // ahead of every write below, so a refusal adds no run row, no job and no event.
    assert_work_package_ready_tx(&mut *tx, ctx.tenant, card.id).await?;
    let BoundRun {
        job_binding_id,
        correlation_id,
        release_hash,
        inputs,
        scenario_keys,
    } = run;
    // §5.8: the run records the scenario plan it executes and pins the spec version it started
    // from. The refusal runs here, ahead of every write below, so an unknown key adds no run.
    let (scenario_plan, work_package_spec_version) = work_package_plan_tx(
        &mut *tx,
        ctx.tenant,
        card.id,
        scenario_keys.as_deref(),
        action,
    )
    .await?;
    // An absent `inputs` is an empty object, never a SQL NULL: the column is jsonb and the
    // budget guard reads `inputs.limits`.
    let mut inputs = if inputs.is_null() {
        serde_json::json!({})
    } else {
        inputs
    };
    let board = store::board::get_board_tx(&mut *tx, ctx.tenant, card.board_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("board"))?;
    // SPEC_V2 §5.1: the binding read path resolves the project's effective configuration from
    // its programme's `shared_config` and the project overrides. When the resolved document
    // carries a `binding` section the run input names it, so a project binding inherits its
    // programme's default rather than reading either raw document.
    if let Some(effective) =
        store::portfolio::binding_effective_config_tx(&mut *tx, ctx.tenant, board.project_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "resolve the project's binding config");
                ActionError::internal()
            })?
    {
        let has_binding = effective
            .get("values")
            .and_then(serde_json::Value::as_object)
            .and_then(|values| values.get("binding"))
            .is_some_and(|value| !value.is_null());
        if has_binding && let serde_json::Value::Object(map) = &mut inputs {
            map.insert("effective_config".to_owned(), effective);
        }
    }
    // SPEC_V2 §7.3: a run with no named binding routes its job/capability through laya when
    // the tenant has an effective `job.route` policy; the answer names an active binding id
    // or a capability code, never the caller's default.
    let mut job_binding_id = job_binding_id;
    if job_binding_id.is_none() {
        let routes: Vec<(Uuid, String)> =
            store::organisation::active_bindings_routes_tx(&mut *tx, ctx.tenant)
                .await
                .map_err(|error| {
                    tracing::error!(%error, action, "list active bindings for routing");
                    ActionError::internal()
                })?
                // A binding with no capability is not a routing candidate: the policy chooses
                // over capability families, so only capability-tagged active bindings can be
                // matched to the answer. With none, the pre-laya card-type path applies.
                .into_iter()
                .filter(|(_, capability)| !capability.trim().is_empty())
                .collect();
        let route_facts = serde_json::json!({
            "card_id": card.id,
            "project_id": board.project_id,
            "bindings": routes
                .iter()
                .map(|(id, capability)| serde_json::json!({
                    "id": id.to_string(),
                    "capability": capability,
                }))
                .collect::<Vec<_>>(),
        });
        if !routes.is_empty()
            && let Some(decision) = crate::decision_case::decide(
                &mut *tx,
                ctx,
                crate::decision_case::CaseInput {
                    kind: "job.route",
                    gate: None,
                    question: "Which job or capability should route this work?",
                    facts: &route_facts,
                    project_id: Some(board.project_id),
                    card_id: Some(card.id),
                    meta: Some(serde_json::json!({"action": action})),
                },
            )
            .await?
        {
            if !decision.accepted() {
                return Err(crate::decision_case::refusal("job.route", &decision));
            }
            let answer = decision.answer.trim();
            let chosen = if let Ok(id) = Uuid::parse_str(answer) {
                routes
                    .iter()
                    .find(|(route_id, _)| *route_id == id)
                    .map(|(route_id, _)| *route_id)
            } else {
                routes
                    .iter()
                    .find(|(_, capability)| capability == answer)
                    .map(|(route_id, _)| *route_id)
            };
            let Some(chosen) = chosen else {
                return Err(ActionError::new(
                    503,
                    "gate_unavailable",
                    format!(
                        "the job.route decision answered {answer:?}, which matches no active \
                         binding or capability"
                    ),
                ));
            };
            job_binding_id = Some(chosen);
        }
    }

    // #2604: this is the one root-run path for `runs.create` and `cards.assign`; the same
    // project-start authority every launch path calls (active status, authorised tranche, typed
    // `blocks` dependencies, inception outputs) refuses an ungoverned start before any write.
    crate::programme::assert_project_can_start(&mut *tx, ctx.tenant, board.project_id).await?;

    // A card materialised from the WBS only runs under the project that owns its node; a card
    // sitting on another project's board is refused before any write, so no run row lands.
    assert_card_wbs_project_tx(&mut *tx, ctx.tenant, card.id, board.project_id, action).await?;

    ensure_andon_tx(
        &mut *tx,
        ctx.tenant,
        board.project_id,
        Some(card.id),
        action,
        "created",
    )
    .await?;

    // S15's run wiring: a plain run executes under the capability its card's type binds — the
    // same resolution `process_runs.start` uses. A card type that binds nothing is the
    // explicit-input path. The shared readiness guard runs before the run row, so a required
    // pack nobody published refuses `409 capability_not_ready` with zero run rows.
    let capability =
        store::capability::capability_for_card_type_tx(&mut *tx, ctx.tenant, card.card_type_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "resolve the card type's capability");
                ActionError::internal()
            })?;
    let (capability_id, mut capability_agent_id) = match capability {
        Some(capability) => {
            let agents =
                store::capability::list_agents_tx(&mut *tx, ctx.tenant, Some(capability.id), 100)
                    .await
                    .map_err(|error| {
                        tracing::error!(%error, action, "list the capability's executors");
                        ActionError::internal()
                    })?;
            let active: Vec<_> = agents
                .into_iter()
                .filter(|agent| agent.status == "active")
                .collect();
            let agent_id = (active.len() == 1).then(|| active[0].id);
            (Some(capability.id), agent_id)
        }
        None => (None, None),
    };
    let bound_agents: Vec<Uuid> = capability_agent_id.into_iter().collect();
    ensure_run_start_ready_tx(&mut *tx, ctx.tenant, capability_id, &bound_agents, action).await?;

    let attempt = store::run::next_attempt_for_card_tx(&mut *tx, ctx.tenant, card.id)
        .await
        .map_err(|error| store_error(error, action))?;

    // v1-w1a-5 (SPEC_V2 §4.4): the kind comes from the run's claim. A request that names (or
    // inherits) a binding, or claims a release pin, is a job run; a plain request with neither is
    // the typed project run and keeps the plain-run path. A release claim with no binding is a
    // job run with no pin, which the store refuses `422 binding_required` before the INSERT.
    let kind = if job_binding_id.is_some() || release_hash.is_some() {
        store::run::RunKind::Job
    } else {
        store::run::RunKind::Project
    };

    // v1-p44-1 (SPEC_V2 §4.4): a ROOT run's executor is the agent its binding pins.
    if let Some(binding_id) = job_binding_id {
        let binding = store::organisation::job_binding_get_tx(&mut *tx, ctx.tenant, binding_id)
            .await
            .map_err(|error| run_error(store::RunStoreError::from(error), action))?;
        capability_agent_id = binding.capability_agent_id;
        // #526 / D45: an internal-agent binding must itself declare the ceiling, or the run
        // must declare one; the run's declaration is the `inputs` this caller passed, never
        // `Null` (which made every run look undeclared).
        ensure_binding_budget(&mut *tx, ctx.tenant, binding_id, &inputs).await?;
    }

    let run = store::run::insert_run_tx(
        &mut *tx,
        ctx.tenant,
        &NewRun {
            card_id: Some(card.id),
            project_id: board.project_id,
            attempt,
            correlation_id,
            process_id: None,
            inputs,
            capability_id,
            capability_agent_id,
            // A root run has no parent, no step and pins no process.
            parent_run_id: None,
            step_id: None,
            workflow_step_id: None,
            depth: 0,
            process_version: 1,
            kind,
            job_binding_id,
            release_hash,
        },
    )
    .await
    .map_err(|error| run_error(error, action))?;

    // The plan is written in the same transaction as the row: a run never exists without the
    // snapshot its steps are checked against.
    store::run::set_run_plan_tx(
        &mut *tx,
        ctx.tenant,
        run.id,
        &scenario_plan,
        work_package_spec_version,
    )
    .await
    .map_err(|error| run_error(error, action))?;

    // The run records who started it (`run.started_by`): the delivery executor opens its review
    // and merge gates with the agent actor as `requested_by`, so the run's own starter record is
    // what lets the decision writer refuse a gate decision by the person who started the run.
    // A nil actor (the system itself: `wip.pull`'s delivery admission, a process/workflow step)
    // records the documented `SYSTEM_STARTER` sentinel — never a silent NULL.
    //
    // Known limit: when an agent principal starts the run, `started_by` records the agent's own
    // `app_user` id, not the person who invoked the agent — `HandlerCtx` carries no accountable
    // human behind an agent (`actor_kind = "agent"` acts as its own principal), so the person
    // behind it is not known on this path and the starter exclusion names the agent only.
    store::run::set_run_started_by_tx(&mut *tx, ctx.tenant, run.id, ctx.actor_id)
        .await
        .map_err(|error| run_error(error, action))?;

    store::run::enqueue_run_execute_tx(&mut *tx, ctx.tenant, run.id)
        .await
        .map_err(|error| store_error(error, action))?;

    let record = read_record(tx, ctx, run.id, action).await?;
    let out = run_out(&record);
    emit_run_event(
        &mut *tx,
        ctx,
        run.id,
        "run.created",
        serde_json::json!({
            "run_id": run.id,
            "card_id": run.card_id,
            "attempt": run.attempt,
        }),
        serde_json::to_value(&out).unwrap_or(serde_json::Value::Null),
    )
    .await?;

    Ok((record, out))
}

/// Refuse a run when the card carries a `wbs_node_id` whose node belongs to another project.
///
/// Materialisation cards the deliverable on its own project's board; this is the execution-time
/// guard that a card moved or created on another project's board cannot start a run scoped to a
/// project other than the one that owns the WBS node (issue #2601). A card with no
/// `wbs_node_id` in its meta — or a link to a node that no longer exists — is untouched.
pub(crate) async fn assert_card_wbs_project_tx(
    conn: &mut PgConnection,
    tenant: conveyor_store::TenantId,
    card_id: Uuid,
    board_project_id: Uuid,
    action: &str,
) -> Result<(), ActionError> {
    let card_meta: Option<serde_json::Value> =
        sqlx::query_scalar("SELECT meta FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(card_id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(|error| store_error(error, action))?;
    let Some(card_meta) = card_meta else {
        return Ok(());
    };
    let Some(node_id) = card_meta
        .get("wbs_node_id")
        .and_then(serde_json::Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
    else {
        return Ok(());
    };
    let node_project: Option<Uuid> =
        sqlx::query_scalar("SELECT project_id FROM wbs_node WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(node_id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(|error| store_error(error, action))?;
    let Some(node_project) = node_project else {
        return Ok(());
    };
    if node_project != board_project_id {
        return Err(ActionError::new(
            409,
            "project_mismatch",
            format!(
                "card {card_id} sits on project {board_project_id}'s board but its wbs_node \
                 {node_id} belongs to project {node_project}; a run cannot be scoped to a \
                 different project than its work package node"
            ),
        ));
    }
    Ok(())
}

/// The §5.8 plan a run records: the parsed spec's scenario keys and the version they came from.
///
/// `explicit` is what the caller named. `None` records an **empty** plan: a run executes and
/// certifies only the scenarios its creator named, so an unnamed run cannot verify a scenario
/// by default. The version is still pinned, because the DoD binds evidence to the spec version
/// the run started from. A named key that resolves to no scenario is `422
/// work_package_scenario_unknown`, and a card that is not a work package — which has no
/// scenarios — refuses any named key the same way.
async fn work_package_plan_tx(
    conn: &mut PgConnection,
    tenant: conveyor_store::TenantId,
    card_id: Uuid,
    explicit: Option<&[String]>,
    action: &str,
) -> Result<(Vec<String>, Option<i64>), ActionError> {
    let is_work_package =
        store::work_package_spec::is_work_package_card_tx(&mut *conn, tenant, card_id)
            .await
            .map_err(|error| store_error(error, action))?;
    let spec = if is_work_package {
        store::work_package_spec::get_tx(&mut *conn, tenant, card_id)
            .await
            .map_err(|error| spec_store_error(error, action))?
    } else {
        None
    };
    let Some(spec) = spec else {
        if let Some(key) = explicit.and_then(|keys| keys.first()) {
            return Err(unknown_scenario(key));
        }
        return Ok((Vec::new(), None));
    };
    let scenarios = parse_stored_spec(&spec)?;
    let known: Vec<String> = scenarios.into_iter().map(|scenario| scenario.key).collect();
    let plan = match explicit {
        Some(keys) => {
            // A plan names each scenario once: a repeated or blank key would make the count
            // lie, and the database CHECK is only the second door.
            let mut seen = std::collections::BTreeSet::new();
            for key in keys {
                if key.trim().is_empty() || !known.contains(key) {
                    return Err(unknown_scenario(key));
                }
                if !seen.insert(key.as_str()) {
                    return Err(ActionError::new(
                        422,
                        "work_package_scenario_unknown",
                        format!(
                            "scenario key {key:?} is named more than once; a scenario plan names \
                             each scenario once"
                        ),
                    ));
                }
            }
            keys.to_vec()
        }
        None => Vec::new(),
    };
    Ok((plan, Some(spec.version)))
}

/// The card's whole plan, named explicitly (conveyor#1099).
///
/// `process_runs.start` and `workflow_runs.start` execute the card's whole plan, so they take
/// this after inserting a ROOT run on a work-package card: the helper resolves the stored spec's
/// keys and hands them to the same validator an explicit caller uses, making the plan a recorded
/// fact rather than a default. A child run inherits its parent's plan in `insert_child_run_tx`.
/// A card that is not a work package records an empty plan and no version, the honest snapshot.
pub(crate) async fn card_plan_tx(
    conn: &mut PgConnection,
    tenant: conveyor_store::TenantId,
    card_id: Uuid,
    action: &str,
) -> Result<(Vec<String>, Option<i64>), ActionError> {
    let spec = store::work_package_spec::get_tx(&mut *conn, tenant, card_id)
        .await
        .map_err(|error| spec_store_error(error, action))?;
    let known: Vec<String> = match spec {
        Some(spec) => parse_stored_spec(&spec)?
            .into_iter()
            .map(|scenario| scenario.key)
            .collect(),
        None => Vec::new(),
    };
    work_package_plan_tx(conn, tenant, card_id, Some(&known), action).await
}

/// Parse a stored spec's scenarios; a spec that no longer validates is the typed `409`
/// [`crate::board::work_package_specs::unsupported_stored_spec`] (conveyor#1694).
fn parse_stored_spec(
    record: &store::work_package_spec::WorkPackageSpecRecord,
) -> Result<Vec<conveyor_domain::work_package_spec::Scenario>, ActionError> {
    let input = conveyor_domain::work_package_spec::WorkPackageSpecIn {
        story_persona: record.story_persona.clone(),
        story_action: record.story_action.clone(),
        story_benefit: record.story_benefit.clone(),
        feature: record.feature.clone(),
        dor: record.dor.clone(),
    };
    conveyor_domain::work_package_spec::validate(&input).map_err(|error| {
        crate::board::work_package_specs::unsupported_stored_spec(record.card_id, &error)
    })
}

/// The refusal §5.8 names for a key that resolves to no scenario.
fn unknown_scenario(key: &str) -> ActionError {
    ActionError::new(
        422,
        "work_package_scenario_unknown",
        format!("scenario key {key:?} names no scenario in the work package's spec"),
    )
}

/// A work-package-spec read failure as the run-start refusal.
///
/// The card was resolved in this tenant before the spec read, so a parent refusal can only be a
/// race; it still maps through the shared parent rule rather than inventing a `500`.
fn spec_store_error(
    error: store::work_package_spec::WorkPackageSpecStoreError,
    action: &str,
) -> ActionError {
    match error {
        store::work_package_spec::WorkPackageSpecStoreError::Parent(parent) => {
            crate::board::parent_error(parent, action)
        }
        store::work_package_spec::WorkPackageSpecStoreError::Id(error) => {
            tracing::error!(%error, action, "a stored work-package spec carries an undecodable id");
            ActionError::internal()
        }
        store::work_package_spec::WorkPackageSpecStoreError::Database(error) => {
            store_error(error, action)
        }
    }
}

/// Record who started a run that a process, a workflow or the GTM engine just made: the account
/// that called, and never the account a service acts for (conveyor#4717).
pub(crate) async fn record_starter_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    run_id: Uuid,
    action: &str,
) -> Result<(), ActionError> {
    let account = (ctx.actor_kind != "service" && !ctx.actor_id.is_nil()).then_some(ctx.actor_id);
    store::run::record_run_starter_tx(&mut *tx, ctx.tenant, run_id, account)
        .await
        .map_err(|error| run_error(error, action))
}
