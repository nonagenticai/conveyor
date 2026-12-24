#![forbid(unsafe_code)]
//! GTM G3 / WP-M5B-M4 — the `produce.qc` findings read model over recorded procedure runs and
//! direct invocations.
//!
//! `produce.qc` is a read action: its verdict, findings and judged evidence are returned to the
//! caller. Inside a procedure run the engine records them on the run's step row
//! (`run_step.output`); a direct invocation outside a procedure step persists the same verdict,
//! findings, judged media evidence and judged deck evidence as one append-only
//! `produce_qc_result` row (`migrations/0283_produce_qc_result.sql`), optionally anchored to the
//! caller's `project_id`.
//!
//! The run-step linkage is the campaign's project anchor: `campaign.project_id = run.project_id`.
//! Every query binds `tenant_id` explicitly; the action layer resolves the campaign in the
//! caller's tenant before calling this read.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// One `produce.qc` step recorded on a run in the campaign's project.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct QcRunStepRecord {
    /// The run the step belongs to.
    pub run_id: Uuid,
    /// The step row id.
    pub run_step_id: Uuid,
    /// The project the run executes under (the campaign's project anchor).
    pub project_id: Uuid,
    /// The run's terminal or current status.
    pub run_status: String,
    /// The card the run executes, when it is card-scoped.
    pub card_id: Option<Uuid>,
    /// When the run was created.
    pub run_created_at: DateTime<Utc>,
    /// The step's 1-based position in the run.
    pub position: i32,
    /// The attempt number (a retry appends).
    pub attempt: i32,
    /// The step's status (`succeeded`, `failed`, …).
    pub step_status: String,
    /// The verdict recorded on the step output (`pass` or `fail`), when present.
    pub verdict: Option<String>,
    /// The findings array recorded on the step output, or an empty array when absent.
    pub findings: Value,
    /// The judged evidence array recorded on the step output, or an empty array when absent.
    pub evidence: Value,
    /// The judged deck evidence array recorded on the step output, or an empty array when absent.
    pub decks: Value,
    /// The step failure message, when the step failed.
    pub step_error: Option<String>,
    /// When the step finished, when recorded.
    pub step_finished_at: Option<DateTime<Utc>>,
}

const QC_STEP_SELECT: &str = "SELECT rs.run_id, rs.id AS run_step_id, r.project_id, \
     r.status AS run_status, r.card_id, r.created_at AS run_created_at, \
     rs.position, rs.attempt, rs.status AS step_status, \
     rs.output->>'verdict' AS verdict, \
     COALESCE(rs.output->'findings', '[]'::jsonb) AS findings, \
     COALESCE(rs.output->'evidence', '[]'::jsonb) AS evidence, \
     COALESCE(rs.output->'decks', '[]'::jsonb) AS decks, \
     rs.error AS step_error, rs.finished_at AS step_finished_at \
     FROM run_step rs \
     JOIN run r ON r.tenant_id = rs.tenant_id AND r.id = rs.run_id \
     WHERE rs.tenant_id = $1 \
       AND r.project_id = $2 \
       AND rs.action = 'produce.qc' \
     ORDER BY r.created_at DESC, rs.position DESC, rs.attempt DESC, rs.id DESC \
     LIMIT $3";

/// List the `produce.qc` run steps of a project in the caller's tenant, newest run first.
pub async fn list_project_qc_steps_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    limit: i64,
) -> Result<Vec<QcRunStepRecord>, sqlx::Error> {
    sqlx::query_as::<_, QcRunStepRecord>(AssertSqlSafe(QC_STEP_SELECT))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// A direct `produce.qc` invocation result to persist.
///
/// `action_invocation` is written after the handler returns, so this read model records the
/// available provenance (`request_id`, `actor_id`) and never fabricates an invocation id.
pub struct NewDirectQcResult<'a> {
    /// The caller's tenant (bound explicitly and by RLS).
    pub tenant: TenantId,
    /// The optional project anchor the caller named; validated tenant-scoped by the handler.
    pub project_id: Option<Uuid>,
    /// The request id the audit row records, when the caller supplied one.
    pub request_id: Option<&'a str>,
    /// The acting user.
    pub actor_id: Option<Uuid>,
    /// The verdict (`pass` or `fail`).
    pub verdict: &'a str,
    /// The findings array returned to the caller.
    pub findings: &'a Value,
    /// The judged media evidence array returned to the caller.
    pub evidence: &'a Value,
    /// The judged deck evidence array returned to the caller.
    pub decks: &'a Value,
}

/// Persist one direct `produce.qc` invocation's verdict/findings/evidence (append-only).
pub async fn insert_direct_qc_result_tx(
    conn: &mut PgConnection,
    new: NewDirectQcResult<'_>,
) -> Result<Uuid, sqlx::Error> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO produce_qc_result
             (tenant_id, project_id, action, request_id, actor_id, verdict, findings,
              evidence, decks)
         VALUES ($1, $2, 'produce.qc', $3, $4, $5, $6, $7, $8)
         RETURNING id",
    )
    .bind(new.tenant.as_uuid())
    .bind(new.project_id)
    .bind(new.request_id)
    .bind(new.actor_id)
    .bind(new.verdict)
    .bind(new.findings)
    .bind(new.evidence)
    .bind(new.decks)
    .fetch_one(&mut *conn)
    .await?;
    Ok(id)
}

/// One direct `produce.qc` invocation result recorded in the caller's tenant.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct QcDirectResultRecord {
    /// The append-only result row id.
    pub id: Uuid,
    /// The project anchor the caller named, when present.
    pub project_id: Option<Uuid>,
    /// The request id recorded for the invocation, when present.
    pub request_id: Option<String>,
    /// The acting user, when recorded.
    pub actor_id: Option<Uuid>,
    /// The verdict (`pass` or `fail`).
    pub verdict: String,
    /// The findings array returned to the caller.
    pub findings: Value,
    /// The judged media evidence array returned to the caller.
    pub evidence: Value,
    /// The judged deck evidence array returned to the caller.
    pub decks: Value,
    /// When the direct result was recorded.
    pub created_at: DateTime<Utc>,
}

const QC_DIRECT_SELECT: &str = "SELECT id, project_id, request_id, actor_id, verdict, \
     findings, evidence, decks, created_at \
     FROM produce_qc_result \
     WHERE tenant_id = $1 \
       AND ($2::uuid IS NULL OR project_id = $2) \
       AND action = 'produce.qc' \
     ORDER BY created_at DESC, id DESC \
     LIMIT $3";

/// List direct `produce.qc` invocation results in the caller's tenant, newest first.
///
/// `project_id = Some(id)` scopes the read to that project anchor; `None` lists every direct
/// result in the tenant. Every query binds `tenant_id` explicitly and RLS enforces it too.
pub async fn list_direct_qc_results_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<QcDirectResultRecord>, sqlx::Error> {
    sqlx::query_as::<_, QcDirectResultRecord>(AssertSqlSafe(QC_DIRECT_SELECT))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}
