#![forbid(unsafe_code)]
//! C4 — the agent-step → delivery evidence bridge (status overview 2026-12-27 §2.1).
//!
//! An `internal_agent` step on a development project may produce a structured delivery-evidence
//! output instead of (or beside) its draft: a JSON object naming one delivery step and its typed
//! evidence. This module turns that output into the existing delivery actions —
//! `development_projects.record_step` for a step, `development_projects.close` for the
//! acceptance — so the predecessor order, the typed evidence, the synced GitHub-fact check and
//! the gate semantics (a person other than the implementer decides a gate) are exactly the
//! operator path's, never a second implementation.
//!
//! The bridge is idempotent: the same step with the same evidence recorded twice is a no-op
//! (`already_recorded`); the same step with different evidence is refused `step_conflict`
//! (the step history is append-only). A project already closed is `already_closed`.
//!
//! **Refusals.** Every refusal the underlying action returns is propagated verbatim — e.g.
//! `409 github_fact_mismatch` when the agent's claim contradicts the synced GitHub facts,
//! `409 step_out_of_order` when a predecessor is missing, `409 gate_not_approved` for an
//! unapproved gate. The bridge never invents a decision and never records a step the action
//! refuses.

use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::development::{Step, validate_evidence};
use conveyor_store as store;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::invoke::{ActionError, Authority, InvokeRequest, invoke_with_build};
use crate::spec::FieldError;

/// The action name the refusal detail names.
const ACTION: &str = "evidence_bridge";

/// The bridge's typed `422 invalid_value` refusal: the top-level slug names the defect class and
/// the `errors[]` entry names the field and the exact message (the C4 contract the bridge tests
/// assert: `code == "invalid_value"` and `detail` names the bad step/evidence).
fn bridge_invalid(field: &str, detail: impl Into<String>) -> ActionError {
    let detail = detail.into();
    ActionError::new(422, "invalid_value", detail.clone()).with_errors(vec![FieldError {
        field: field.to_owned(),
        code: "invalid_value".to_owned(),
        detail,
    }])
}

/// The acceptance step: `step = "close"` records the closure through
/// `development_projects.close` once every required step and gate exists.
pub const CLOSE_STEP: &str = "close";

/// The structured delivery-evidence output an agent step produces.
///
/// It is the one bridge input: the delivery step to record and its typed evidence (the same
/// shape `development_projects.record_step` validates). `step = "close"` is the acceptance.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AgentStepOutput {
    /// `branch | pull_request | ci | merge | rollback_plan | deploy | live_verify |
    /// rollback_exercise`, or `close` for the acceptance.
    pub step: String,
    /// The step's typed evidence; absent/empty for `close`.
    #[serde(default)]
    pub evidence: Value,
}

/// What the bridge did.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AgentBridgeOutcome {
    /// `recorded | already_recorded | closed | already_closed`.
    pub outcome: String,
    /// The step the outcome is about (`close` for the acceptance).
    pub step: String,
    /// The recorded row: the `development_step` output, the existing step on an idempotent
    /// repeat, or the closure output for `close`.
    pub result: Value,
}

/// Extract the delivery-evidence object from an agent step's final text.
///
/// The agent's final text may be pure JSON, a fenced JSON block, or prose around one object —
/// the shared strict extractor `conveyor_blog::model_output::extract_json_object`. An output
/// that carries no JSON object with a `step` string is not a delivery-evidence output:
/// `Ok(None)`, so an ordinary draft is unaffected. An object that carries `step` but does not
/// deserialize to [`AgentStepOutput`] is a typed `422 invalid_value` naming the defect.
pub fn agent_step_from_output(text: &str) -> Result<Option<AgentStepOutput>, ActionError> {
    let value = match conveyor_blog::model_output::extract_json_object(text) {
        Ok(value) => value,
        Err(_) => return Ok(None),
    };
    if !value.get("step").is_some_and(Value::is_string) {
        return Ok(None);
    }
    serde_json::from_value::<AgentStepOutput>(value)
        .map(Some)
        .map_err(|error| {
            bridge_invalid(
                "step",
                format!(
                    "the agent's delivery-evidence output is not a typed AgentStepOutput \
                     ({{step, evidence}}): {error}"
                ),
            )
        })
}

/// Record one delivery-evidence output for a development project through the one action path.
///
/// * A delivery step (`branch | pull_request | ci | merge | rollback_plan | deploy |
///   live_verify | rollback_exercise`) is recorded through `development_projects.record_step`:
///   predecessor order, typed evidence, synced GitHub-fact verification and the merge/deploy
///   gates are unchanged. The same step with the same evidence recorded twice is a no-op
///   (`already_recorded`); the same step with different evidence is refused `step_conflict`.
/// * `close` is the acceptance: the closure is recorded through `development_projects.close`
///   (every required step, the three gates and the closure receipt's GitHub/live resolution
///   unchanged). A project already closed is `already_closed`.
///
/// `sources` carries the transport's GitHub read token and API base, exactly as the close
/// action reads them (a test points them at a stub).
pub async fn record_agent_step(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    actor_id: Uuid,
    development_project_id: Uuid,
    output: &AgentStepOutput,
    sources: crate::sources::IntegrationSources,
) -> Result<AgentBridgeOutcome, ActionError> {
    let raw = output.step.trim();
    if raw == CLOSE_STEP {
        return close_on_acceptance(
            pool,
            tenant,
            app_key,
            actor_id,
            development_project_id,
            sources,
        )
        .await;
    }
    let step = raw.parse::<Step>().map_err(|error| {
        bridge_invalid(
            "step",
            format!(
                "{error}: {raw:?} is not a delivery step (branch, pull_request, ci, merge, \
                 rollback_plan, deploy, live_verify, rollback_exercise) or `close`"
            ),
        )
    })?;
    validate_evidence(step, &output.evidence)
        .map_err(|error| bridge_invalid("evidence", error.to_string()))?;

    // Idempotency: the same step with the same evidence is a no-op; a different claim is a
    // conflict (the step history is append-only).
    let existing = {
        let mut tx = store::begin_scoped(pool, tenant)
            .await
            .map_err(|error| crate::control::store_error(error, ACTION))?;
        let row = store::development::step_tx(&mut tx, tenant, development_project_id, step)
            .await
            .map_err(bridge_store_error)?;
        tx.commit()
            .await
            .map_err(|error| crate::control::store_error(error, ACTION))?;
        row
    };
    if let Some(row) = existing {
        if evidence_matches(&output.evidence, &row.evidence) {
            return Ok(AgentBridgeOutcome {
                outcome: "already_recorded".to_owned(),
                step: step.as_str().to_owned(),
                result: step_out_json(&row),
            });
        }
        return Err(ActionError::new(
            409,
            "step_conflict",
            format!(
                "{ACTION}: the {} step is already recorded with different evidence; the step \
                 history is append-only, so a contradicting claim is refused",
                step.as_str()
            ),
        ));
    }

    let outcome = invoke_with_build(
        pool,
        crate::registry::registry(),
        tenant,
        invoke_request(
            "development_projects.record_step",
            json!({
                "development_project_id": development_project_id,
                "step": step.as_str(),
                "evidence": output.evidence.clone(),
            }),
            app_key,
            actor_id,
            development_project_id,
        ),
        crate::build::BuildIdentity::from_env(),
        sources,
    )
    .await?;
    Ok(AgentBridgeOutcome {
        outcome: "recorded".to_owned(),
        step: step.as_str().to_owned(),
        result: outcome.body.get("output").cloned().unwrap_or(Value::Null),
    })
}

/// Resolve a run's ordinary project to its development charter and, when the agent step's
/// final text carries a delivery-evidence object, record it through [`record_agent_step`].
///
/// A run on a project with no development charter returns `Ok(None)` without parsing its
/// output, so an ordinary agent run is unaffected. A run whose output carries no delivery
/// object returns `Ok(None)` too. This is the helper the `internal_agent` executor calls on an
/// accepted gate; it uses the process environment's integration credentials, as `invoke` does.
pub async fn bridge_run_output(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    actor_id: Uuid,
    project_id: Uuid,
    agent_output: &str,
) -> Result<Option<AgentBridgeOutcome>, ActionError> {
    let development = {
        let mut tx = store::begin_scoped(pool, tenant)
            .await
            .map_err(|error| crate::control::store_error(error, ACTION))?;
        let row = store::development::get_by_project_id_tx(&mut tx, tenant, project_id)
            .await
            .map_err(|error| crate::control::store_error(error, ACTION))?;
        tx.commit()
            .await
            .map_err(|error| crate::control::store_error(error, ACTION))?;
        row
    };
    let Some(development) = development else {
        return Ok(None);
    };
    let Some(output) = agent_step_from_output(agent_output)? else {
        return Ok(None);
    };
    let outcome = record_agent_step(
        pool,
        tenant,
        app_key,
        actor_id,
        development.id,
        &output,
        crate::sources::IntegrationSources::from_env(),
    )
    .await?;
    Ok(Some(outcome))
}

/// Record the acceptance closure through `development_projects.close`, idempotently.
async fn close_on_acceptance(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    actor_id: Uuid,
    development_project_id: Uuid,
    sources: crate::sources::IntegrationSources,
) -> Result<AgentBridgeOutcome, ActionError> {
    let existing = {
        let mut tx = store::begin_scoped(pool, tenant)
            .await
            .map_err(|error| crate::control::store_error(error, ACTION))?;
        let row = store::development::closure_tx(&mut tx, tenant, development_project_id)
            .await
            .map_err(bridge_store_error)?;
        tx.commit()
            .await
            .map_err(|error| crate::control::store_error(error, ACTION))?;
        row
    };
    if let Some(row) = existing {
        return Ok(AgentBridgeOutcome {
            outcome: "already_closed".to_owned(),
            step: CLOSE_STEP.to_owned(),
            result: closure_out_json(&row),
        });
    }
    let outcome = invoke_with_build(
        pool,
        crate::registry::registry(),
        tenant,
        invoke_request(
            "development_projects.close",
            json!({"development_project_id": development_project_id}),
            app_key,
            actor_id,
            development_project_id,
        ),
        crate::build::BuildIdentity::from_env(),
        sources,
    )
    .await?;
    Ok(AgentBridgeOutcome {
        outcome: "closed".to_owned(),
        step: CLOSE_STEP.to_owned(),
        result: outcome.body.get("output").cloned().unwrap_or(Value::Null),
    })
}

/// The invoke request the bridge sends: the same service actor and `Authority::Internal` lane
/// the executor's `documents.compose` call uses, with `depth = 1` (a composed leg).
fn invoke_request(
    action: &str,
    input: Value,
    app_key: &str,
    actor_id: Uuid,
    development_project_id: Uuid,
) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id,
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(format!("evidence_bridge:{development_project_id}:{action}")),
        trace_id: Some(format!("evidence_bridge:{development_project_id}")),
        depth: 1,
        app_key: app_key.to_owned(),
        usage: None,
        credential_alias: None,
    }
}

/// Whether a claimed step evidence matches a recorded step's evidence.
///
/// The stored evidence is the claimed evidence plus the `github_fact` reference the GitHub
/// channel verified (for `pull_request`, `ci` and `merge`). The comparison ignores that one
/// server-added key: the same claim recorded twice is the same step.
fn evidence_matches(claimed: &Value, stored: &Value) -> bool {
    let mut stored = stored.clone();
    if let Some(object) = stored.as_object_mut() {
        object.remove("github_fact");
    }
    &stored == claimed
}

/// A recorded step as `development_projects.record_step` returns it (`DevelopmentStepOut`).
pub(super) fn step_out_json(row: &store::development::DevelopmentStepRow) -> Value {
    json!({
        "step": row.step.clone(),
        "evidence": row.evidence.clone(),
        "recorded_by": row.recorded_by.map(|id| id.to_string()),
        "recorded_at": row.created_at,
    })
}

/// A recorded closure as `development_projects.close` returns it (`DevelopmentClosureOut`).
fn closure_out_json(row: &store::development::DevelopmentClosureRow) -> Value {
    let rollback = row
        .closure
        .get("rollback")
        .cloned()
        .filter(|value| !value.is_null());
    json!({
        "id": row.id.to_string(),
        "lane": row.lane.clone(),
        "pr_url": row.pr_url.clone(),
        "ci_run_id": row.ci_run_id.clone(),
        "ci_verdict": row.ci_verdict.clone(),
        "reviewer_id": row.reviewer_id.to_string(),
        "reviewer_decision": row
            .closure
            .get("review")
            .and_then(|review| review.get("decision"))
            .and_then(Value::as_str)
            .unwrap_or("approve"),
        "merge_sha": row.merge_sha.clone(),
        "deployed_digest": row.deployed_digest.clone(),
        "live_check": row.live_check.clone(),
        "rollback": rollback,
        "closure": row.closure.clone(),
        "closed_at": row.created_at,
    })
}

/// Map a development-store read error into the bridge's action error.
fn bridge_store_error(error: store::development::DevelopmentStoreError) -> ActionError {
    match error {
        store::development::DevelopmentStoreError::Database(error) => {
            crate::control::store_error(error, ACTION)
        }
        _ => ActionError::internal(),
    }
}
