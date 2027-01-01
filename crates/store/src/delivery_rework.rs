//! What earlier delivery runs of one work package left behind (conveyor#4713).
//!
//! A delivery run that writes code may follow one whose change was rejected or whose checks were
//! red. These reads answer how often that happened, what those runs pushed and what a reviewer
//! accepted, and how much one run has used so far. The runs, their steps and their approvals are
//! the record. The one thing written here is what a model call may cost while nobody knows what it
//! did cost.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// A delivery run that ended with a finding on a change it had pushed.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct EndedDelivery {
    /// The run.
    pub id: Uuid,
    /// Why it ended.
    pub error_class: String,
    /// Which version of the work package it worked from.
    pub work_package_spec_version: Option<i64>,
    /// Who started it.
    pub started_by: Option<Uuid>,
    /// The job binding it ran under.
    pub job_binding_id: Option<Uuid>,
    /// The release that binding pinned.
    pub release_hash: Option<String>,
    /// The inputs it was started with.
    pub inputs: Value,
    /// The scenarios it had to satisfy.
    pub scenario_keys: Vec<String>,
    /// What it recorded about its push.
    pub push: Value,
}

/// The delivery runs of `card_id` that ended with one of `classes` after they pushed (their step
/// at `push_position` succeeded), newest first, since the last delivery run that succeeded.
///
/// Runs created after `until` are left out, so a run asks about its past only.
pub async fn ended_deliveries_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    classes: &[&str],
    push_position: i32,
    until: Uuid,
) -> Result<Vec<EndedDelivery>, sqlx::Error> {
    sqlx::query_as(
        "SELECT r.id, r.error_class, r.work_package_spec_version, r.started_by, r.job_binding_id,
                r.release_hash, r.inputs, r.scenario_keys, s.output AS push
           FROM run r
           JOIN run_step s
             ON s.tenant_id = r.tenant_id AND s.run_id = r.id AND s.position = $4
            AND s.attempt = 1 AND s.status = 'succeeded'
          WHERE r.tenant_id = $1 AND r.card_id = $2 AND r.error_class = ANY($3)
            AND r.status IN ('failed', 'cancelled')
            AND r.created_at <= (SELECT created_at FROM run WHERE tenant_id = $1 AND id = $5)
            AND r.created_at > COALESCE(
                    (SELECT max(done.created_at) FROM run done
                      WHERE done.tenant_id = $1 AND done.card_id = $2
                        AND done.executor_kind = 'delivery' AND done.status = 'succeeded'),
                    '-infinity')
          ORDER BY r.created_at DESC, r.id DESC",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(classes.iter().map(|c| (*c).to_owned()).collect::<Vec<_>>())
    .bind(push_position)
    .bind(until)
    .fetch_all(&mut *conn)
    .await
}

/// Every push the delivery runs of `card_id` recorded at `push_position`, newest first.
pub async fn pushes_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    push_position: i32,
) -> Result<Vec<Value>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT s.output
           FROM run_step s
           JOIN run r ON r.tenant_id = s.tenant_id AND r.id = s.run_id
          WHERE s.tenant_id = $1 AND r.card_id = $2 AND r.executor_kind = 'delivery'
            AND s.position = $3 AND s.attempt = 1 AND s.status = 'succeeded'
          ORDER BY s.created_at DESC, s.id DESC",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(push_position)
    .fetch_all(&mut *conn)
    .await
}

/// The commits of `card_id` that a reviewer accepted under `gate` and that no later gate of the
/// same run rejected.
pub async fn accepted_heads_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    gate: &str,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT a.meta->>'head_sha'
           FROM approval a
           JOIN run r ON r.tenant_id = a.tenant_id AND r.id = a.run_id
          WHERE a.tenant_id = $1 AND r.card_id = $2 AND a.gate = $3 AND a.status = 'approved'
            AND a.meta->>'head_sha' IS NOT NULL
            AND NOT EXISTS (
                SELECT 1 FROM approval refused
                 WHERE refused.tenant_id = a.tenant_id AND refused.run_id = a.run_id
                   AND refused.status = 'rejected'
                   AND refused.meta->>'head_sha' = a.meta->>'head_sha')",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(gate)
    .fetch_all(&mut *conn)
    .await
}

/// What one run has used so far, over every dispatch.
#[derive(Clone, Copy, Debug, sqlx::FromRow)]
pub struct RunUse {
    /// The model calls recorded for it.
    pub model_calls: i64,
    /// The seconds since it started, without the time it waited for a decision.
    pub worked_secs: i64,
}

/// Read what a run has used; `None` when the tenant has no such run.
pub async fn run_use_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    now: DateTime<Utc>,
) -> Result<Option<RunUse>, sqlx::Error> {
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM inference_call c
                  WHERE c.tenant_id = $1 AND c.run_id = $2) AS model_calls,
                (extract(epoch FROM $3::timestamptz - COALESCE(r.started_at, r.created_at))
                 - COALESCE((SELECT sum(extract(epoch FROM waited.to_at - waited.from_at))
                               FROM (SELECT a.created_at AS from_at,
                                            COALESCE(max(d.created_at), $3) AS to_at
                                       FROM approval a
                                       LEFT JOIN approval_decision d
                                         ON d.tenant_id = a.tenant_id AND d.approval_id = a.id
                                      WHERE a.tenant_id = $1 AND a.run_id = $2
                                      GROUP BY a.id, a.created_at) waited), 0))::bigint
                    AS worked_secs
           FROM run r
          WHERE r.tenant_id = $1 AND r.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(now)
    .fetch_optional(&mut *conn)
    .await
}

/// Note under `step_id` that `call` is about to be sent and may cost `usd`.
///
/// The note stays until [`settle_call_tx`] removes it, so a call that was cut off, or whose
/// process ended, keeps counting.
pub async fn open_call_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    step_id: Uuid,
    call: Uuid,
    usd: Decimal,
) -> Result<(), sqlx::Error> {
    let noted = sqlx::query(
        "UPDATE run_step
            SET output = jsonb_set(output, '{open_calls}',
                    COALESCE(output->'open_calls', '{}'::jsonb)
                        || jsonb_build_object($3::text, $4::numeric)),
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(step_id)
    .bind(call.to_string())
    .bind(usd)
    .execute(&mut *conn)
    .await?;
    if noted.rows_affected() == 1 {
        Ok(())
    } else {
        Err(sqlx::Error::RowNotFound)
    }
}

/// Remove the note of `call`: its cost is recorded, or it was refused and cost nothing.
pub async fn settle_call_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    step_id: Uuid,
    call: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE run_step
            SET output = output #- ARRAY['open_calls', $3::text], updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(step_id)
    .bind(call.to_string())
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// The notes left under one step, for the record that replaces its output.
pub async fn open_calls_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    step_id: Uuid,
) -> Result<Option<Value>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT output->'open_calls' FROM run_step
          WHERE tenant_id = $1 AND id = $2 AND output->'open_calls' <> '{}'::jsonb",
    )
    .bind(tenant.as_uuid())
    .bind(step_id)
    .fetch_optional(&mut *conn)
    .await
}

/// What the calls of `run_id` with a note may have cost together.
pub async fn open_cost_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Decimal, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COALESCE(sum(call.value::text::numeric), 0)
           FROM run_step s, jsonb_each(s.output->'open_calls') call
          WHERE s.tenant_id = $1 AND s.run_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_one(&mut *conn)
    .await
}
