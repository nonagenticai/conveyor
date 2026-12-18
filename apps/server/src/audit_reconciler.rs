//! The audit reconciler: a bounded sweep that fails orphaned `running` audit rows.
//!
//! `eval_audit` and `prompt_audit` are advanced by one job each (`eval.audit.run`,
//! `prompt_audit.run`). A worker killed between committing the `running` transition and
//! recording a terminal state — or one whose failure-recording write itself failed and then
//! dead-lettered — leaves the row `running` forever. Every worker tick calls [`reconcile`] once
//! per active tenant (beside the cadence tick), inside that tenant's scope: a `running` audit
//! whose owning job is gone (missing, or no longer `pending`/`running`) and whose row has not
//! moved for [`STALE_AFTER`] is moved to `failed` with [`RECONCILED_REASON`].
//!
//! The transition goes through the ordinary state-machine helpers, so a row that became
//! terminal meanwhile is never rewritten, and the sweep is bounded per pass ([`BATCH`]) so one
//! tenant's backlog cannot stall the tick. It preserves tenant scoping: the pool calls scope to
//! one tenant and every query binds that tenant id explicitly.
//!
//! `eval_audit` and `prompt_audit` publish `*.completed` with `status: "failed"` exactly as their
//! normal failure path does, so a reconciled row is announced like any other failure.

use chrono::{Duration, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::prompt_audit::AuditStatus;
use conveyor_store as store;
use serde_json::json;
use sqlx::PgPool;

use crate::worker::JobFailure;

/// How long an orphaned `running` audit must have been unchanged before the sweep fails it.
///
/// Five minutes leaves a freshly transitioned row alone while a claimed job starts, and is the
/// same window `eval_worker` uses for an unpolled run.
pub const STALE_AFTER: Duration = Duration::minutes(5);

/// The reason recorded on a reconciled audit row.
pub const RECONCILED_REASON: &str = "reconciled: job gone";

/// The most orphaned audits each table reconciles in one tick.
pub const BATCH: i64 = 100;

fn db(error: sqlx::Error) -> JobFailure {
    JobFailure::retryable(format!("database: {error}"))
}

fn eval_db(error: store::eval::EvalStoreError) -> JobFailure {
    JobFailure::retryable(format!("database: {error}"))
}

fn prompt_db(error: store::prompt_audit::PromptAuditStoreError) -> JobFailure {
    JobFailure::retryable(format!("database: {error}"))
}

/// Fail every orphaned running eval or prompt audit in one tenant.
///
/// Idempotent: a second pass finds no orphaned row it already failed (the row is terminal and
/// the transition helper refuses to rewrite it). A database error on one pass is returned for
/// the caller to log and retry on the next tick.
pub async fn reconcile(pool: &PgPool, tenant: TenantId) -> Result<(), JobFailure> {
    let cutoff = Utc::now() - STALE_AFTER;
    reconcile_eval_audits(pool, tenant, cutoff).await?;
    reconcile_prompt_audits(pool, tenant, cutoff).await?;
    Ok(())
}

async fn reconcile_eval_audits(
    pool: &PgPool,
    tenant: TenantId,
    cutoff: chrono::DateTime<Utc>,
) -> Result<(), JobFailure> {
    let audits = {
        let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
        let audits = store::eval::orphaned_running_audits_tx(&mut tx, tenant, cutoff, BATCH)
            .await
            .map_err(eval_db)?;
        tx.commit().await.map_err(db)?;
        audits
    };

    for audit in audits {
        let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
        match store::eval::transition_audit_tx(
            &mut tx,
            tenant,
            audit.id,
            "failed",
            None,
            None,
            None,
            None,
            None,
            Some(RECONCILED_REASON),
        )
        .await
        {
            Ok(row) => {
                let event = store::NewEvent {
                    topic: format!("eval:{}", row.eval_id),
                    event_type: "eval_audit.completed".to_owned(),
                    aggregate_type: "eval".to_owned(),
                    aggregate_id: row.eval_id,
                    payload: json!({"id": row.id, "status": "failed"}),
                    correlation_id: None,
                    causation_id: None,
                };
                store::outbox::append(&mut tx, tenant, &event)
                    .await
                    .map_err(|error| JobFailure::retryable(format!("outbox: {error}")))?;
                tx.commit().await.map_err(db)?;
                tracing::warn!(
                    audit = %row.id,
                    eval = %row.eval_id,
                    reason = RECONCILED_REASON,
                    "reconciled an orphaned eval audit"
                );
            }
            Err(error @ store::eval::EvalStoreError::Database(_)) => {
                let _ = tx.rollback().await;
                return Err(eval_db(error));
            }
            Err(error) => {
                // The audit moved underneath the sweep (a worker finished or failed it).
                let _ = tx.rollback().await;
                tracing::debug!(audit = %audit.id, %error, "the eval audit left the running set");
            }
        }
    }
    Ok(())
}

async fn reconcile_prompt_audits(
    pool: &PgPool,
    tenant: TenantId,
    cutoff: chrono::DateTime<Utc>,
) -> Result<(), JobFailure> {
    let audits = {
        let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
        let audits =
            store::prompt_audit::orphaned_running_audits_tx(&mut tx, tenant, cutoff, BATCH)
                .await
                .map_err(prompt_db)?;
        tx.commit().await.map_err(db)?;
        audits
    };

    for audit in audits {
        let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
        match store::prompt_audit::transition_audit_tx(
            &mut tx,
            tenant,
            audit.id,
            AuditStatus::Failed,
            None,
            Some(RECONCILED_REASON),
        )
        .await
        {
            Ok(row) => {
                let event = store::NewEvent {
                    topic: format!("prompt_audit:{}", row.id),
                    event_type: "prompt_audit.completed".to_owned(),
                    aggregate_type: "prompt_audit".to_owned(),
                    aggregate_id: row.id,
                    payload: json!({"id": row.id, "status": "failed"}),
                    correlation_id: None,
                    causation_id: None,
                };
                store::outbox::append(&mut tx, tenant, &event)
                    .await
                    .map_err(|error| JobFailure::retryable(format!("outbox: {error}")))?;
                tx.commit().await.map_err(db)?;
                tracing::warn!(
                    audit = %row.id,
                    reason = RECONCILED_REASON,
                    "reconciled an orphaned prompt audit"
                );
            }
            Err(error @ store::prompt_audit::PromptAuditStoreError::Database(_)) => {
                let _ = tx.rollback().await;
                return Err(prompt_db(error));
            }
            Err(error) => {
                let _ = tx.rollback().await;
                tracing::debug!(audit = %audit.id, %error, "the prompt audit left the running set");
            }
        }
    }
    Ok(())
}
