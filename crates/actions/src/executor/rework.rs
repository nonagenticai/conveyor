//! What happens after a reviewer rejected the agent's change or its checks were red
//! (`docs/plans/delivery-authoring-step.md`, conveyor#4713).
//!
//! The run that ended stays as it is. `err.card` starts a new run with the same settings, which
//! gets the finding and continues on the same branch. After [`MAX_REWORKS`] of them the package
//! goes to the coach like any other failure, and no run on the same text of the package writes
//! again.

use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::delivery_rework::EndedDelivery;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::board::pull::service_request;
use crate::development::REVIEW_GATE;
use crate::invoke::{ActionError, invoke};
use crate::registry::registry;

use super::delivery::authoring::STEP_PUSH;

/// A reviewer rejected the change at one of the delivery gates.
pub(crate) const REVIEW_REJECTED: &str = "delivery_review_rejected";
/// A person rejected the agent's question instead of answering it.
const QUESTION_REJECTED: &str = "delivery_question_rejected";
/// A required check of the repository failed on the change.
pub(crate) const CI_RED: &str = "delivery_ci_red";
/// The reworks are used up.
pub(crate) const REWORK_EXHAUSTED: &str = "delivery_rework_exhausted";

/// How often conveyor starts the work again by itself.
pub(crate) const MAX_REWORKS: usize = 3;

/// The ends that a new run can repair, because they say what is wrong with the change.
const FINDINGS: [&str; 2] = [REVIEW_REJECTED, CI_RED];

/// The class of a delivery run that ended because `gate` was rejected.
pub(crate) fn rejection_class(gate: &str) -> &'static str {
    match gate {
        REVIEW_GATE | crate::development::MERGE_GATE => REVIEW_REJECTED,
        _ => QUESTION_REJECTED,
    }
}

/// The findings on the agent's changes to `card_id` that no later run has settled, newest first.
///
/// `run_id` bounds them in time: a run that is starting asks about its past, a run that ended
/// asks about itself and its past.
pub(crate) async fn findings(
    pool: &PgPool,
    tenant: TenantId,
    card_id: Uuid,
    run_id: Uuid,
) -> Result<Vec<EndedDelivery>, sqlx::Error> {
    let mut tx = store::begin_scoped_read_only(pool, tenant).await?;
    let ended = store::delivery_rework::ended_deliveries_tx(
        &mut tx, tenant, card_id, &FINDINGS, STEP_PUSH, run_id,
    )
    .await?;
    tx.commit().await?;
    Ok(ended)
}

/// How many of the findings are about the same text of the package.
pub(crate) fn count_for(findings: &[EndedDelivery], spec_version: Option<i64>) -> usize {
    findings
        .iter()
        .filter(|ended| ended.work_package_spec_version == spec_version)
        .count()
}

/// What was done about a run that ended with a finding.
pub(crate) enum Rework {
    /// This run continues the work, as rework number `number`.
    Started { run_id: Uuid, number: usize },
    /// The limit is reached; the package needs the coach.
    Exhausted,
    /// The run is not one whose change can be reworked, or its rework could not be started.
    None,
}

/// Start the run that repairs what `run_id` was told, when there is a finding and room for it.
///
/// Safe to repeat: the new run is created under a key made from the ended one.
pub(crate) async fn start(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    card_id: Uuid,
    run_id: Uuid,
    error_class: Option<&str>,
) -> Result<Rework, ActionError> {
    if !error_class.is_some_and(|class| FINDINGS.contains(&class)) {
        return Ok(Rework::None);
    }
    let findings = findings(pool, tenant, card_id, run_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %run_id, "err.card: read the earlier delivery runs");
            ActionError::internal()
        })?;
    // The run itself comes first, unless a later one already succeeded or it pushed nothing.
    let Some(ended) = findings.first().filter(|ended| ended.id == run_id) else {
        return Ok(Rework::None);
    };
    let number = count_for(&findings, ended.work_package_spec_version);
    if number > MAX_REWORKS {
        return Ok(Rework::Exhausted);
    }
    let mut request = service_request(
        app_key,
        "runs.create",
        json!({
            "card_id": card_id,
            "job_binding_id": ended.job_binding_id,
            "release_hash": ended.release_hash,
            "correlation_id": run_id,
            "inputs": ended.inputs,
            "scenario_keys": ended.scenario_keys,
        }),
        format!("err.card:rework:{run_id}"),
    );
    // Whoever started the work stays its requester, so they cannot approve the rework either.
    request.actor_id = ended.started_by.unwrap_or(request.actor_id);
    let created = match invoke(pool, registry(), tenant, request).await {
        Ok(created) => created,
        Err(error) if error.status >= 500 => return Err(error),
        Err(error) => {
            tracing::warn!(%error, %run_id, "err.card: the rework was refused");
            return Ok(Rework::None);
        }
    };
    let started = created
        .body
        .pointer("/output/id")
        .and_then(Value::as_str)
        .and_then(|id| Uuid::parse_str(id).ok());
    match started {
        Some(run_id) => Ok(Rework::Started { run_id, number }),
        None => {
            tracing::error!(%run_id, "err.card: runs.create answered no run id");
            Err(ActionError::internal())
        }
    }
}
