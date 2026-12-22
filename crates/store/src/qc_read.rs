#![forbid(unsafe_code)]
//! WP-M5B-M4 — the `produce.qc` findings read model over recorded procedure runs.
//!
//! `produce.qc` is a read action: its verdict, findings and judged evidence are returned to the
//! caller and recorded on the procedure run's step row (`run_step.output`). A direct invocation
//! outside a procedure run leaves only the `action_invocation` metadata row (action, outcome,
//! input hash) and no persisted verdict or findings, so this read model reports what the
//! recorded run steps actually hold and says so when the campaign has no project anchor.
//!
//! The linkage is the campaign's project anchor: `campaign.project_id = run.project_id`. Every
//! query binds `tenant_id` explicitly; the action layer resolves the campaign in the caller's
//! tenant before calling this read.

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
