#![forbid(unsafe_code)]
//! Wave E.7 (U8) — the GTM engine store (migration 0249).
//!
//! The GTM engine owns five tenant-scoped tables: a plan anchored to an approved strategy set,
//! a cadence, a governed loop run, its steps (each proven by a real `action_invocation` row)
//! and the diagnostics measurement that closes publish -> proof. Every table carries
//! ENABLE + FORCE RLS on `app_current_tenant()`; every function here takes the caller's
//! already-scoped connection and also binds `tenant_id` explicitly (CONTRACT §2).
//!
//! The engine keeps no second procedure store, no second run store and no sales pipeline
//! (ruling 26): a run pins the published `gtm.loop` procedure row and the existing `run` row,
//! and the stage vocabulary stops at handover.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// Why a GTM engine write did not land.
#[derive(Debug, thiserror::Error)]
pub enum GtmStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// The tenant already has an active plan for this subject (`uq_gtm_plan_active_subject`).
    #[error("an active GTM plan for this subject already exists")]
    ActivePlanExists,
    /// The plan already has a running loop (`uq_gtm_run_live_plan`).
    #[error("a live GTM run for this plan already exists")]
    LiveRunExists,
    /// This action invocation is already a step of the run (`uq_gtm_run_step_invocation`).
    #[error("this action invocation is already recorded as a step of the run")]
    StepExists,
    /// This action invocation already has a measurement (`uq_gtm_measurement_invocation`).
    #[error("this action invocation already has a measurement")]
    MeasurementExists,
    /// The run is not in `running` status.
    #[error("the GTM run is not running")]
    RunNotRunning,
}

fn constraint_is(error: &sqlx::Error, constraint: &str) -> bool {
    error
        .as_database_error()
        .and_then(|database| database.constraint())
        .is_some_and(|name| name == constraint)
}

// ── plan ────────────────────────────────────────────────────────────────────────────────

/// One `gtm_plan` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct GtmPlanRecord {
    /// Row id.
    pub id: Uuid,
    /// The subject the plan serves (e.g. `conveyor`).
    pub subject: String,
    /// Display title.
    pub title: String,
    /// The approved strategy set the plan executes.
    pub strategy_set_id: Uuid,
    /// The programme anchor.
    pub programme_id: Uuid,
    /// The project anchor.
    pub project_id: Uuid,
    /// The accountable seat (`app_user.id`).
    pub accountable_seat: Uuid,
    /// `active | retired`.
    pub status: String,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A plan to insert.
#[derive(Clone, Debug)]
pub struct NewGtmPlan<'a> {
    /// The subject.
    pub subject: &'a str,
    /// Display title.
    pub title: &'a str,
    /// The anchored strategy set.
    pub strategy_set_id: Uuid,
    /// The programme anchor.
    pub programme_id: Uuid,
    /// The project anchor.
    pub project_id: Uuid,
    /// The accountable seat.
    pub accountable_seat: Uuid,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const PLAN_COLUMNS: &str = "id, subject, title, strategy_set_id, programme_id, project_id, \
                            accountable_seat, status, version, created_at, updated_at";

/// Insert one plan; the partial unique index allows one active plan per subject in a tenant.
pub async fn insert_plan_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewGtmPlan<'_>,
) -> Result<GtmPlanRecord, GtmStoreError> {
    let sql = format!(
        "INSERT INTO gtm_plan
             (tenant_id, subject, title, strategy_set_id, programme_id, project_id,
              accountable_seat, created_by, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $8)
         RETURNING {PLAN_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.subject)
        .bind(new.title)
        .bind(new.strategy_set_id)
        .bind(new.programme_id)
        .bind(new.project_id)
        .bind(new.accountable_seat)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "uq_gtm_plan_active_subject") {
                GtmStoreError::ActivePlanExists
            } else {
                GtmStoreError::Database(error)
            }
        })
}

/// Read one plan in the caller's tenant.
pub async fn get_plan_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<GtmPlanRecord>, sqlx::Error> {
    let sql = format!("SELECT {PLAN_COLUMNS} FROM gtm_plan WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of plans, newest first.
pub async fn list_plans_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    after: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<GtmPlanRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {PLAN_COLUMNS} FROM gtm_plan
          WHERE tenant_id = $1
            AND ($2::timestamptz IS NULL OR (created_at, id) < ($2, $3))
          ORDER BY created_at DESC, id DESC
          LIMIT $4"
    );
    let (created_at, id) = match after {
        Some((created_at, id)) => (Some(created_at), Some(id)),
        None => (None, None),
    };
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(created_at)
        .bind(id)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

// ── strategy set approval probe ─────────────────────────────────────────────────────────

/// The approval-relevant facts of a strategy set: its anchors, its governed document and the
/// claim/identity approval state. A set is approved only when the document is active and
/// published AND every claim and the brand identity (when present) is approved. The claim and
/// identity checks mirror the canonical `claim_approval_holds_tx` / `identity_approval_holds_tx`
/// in `crates/actions/src/strategy.rs`: the row is approved for its current version, its
/// `approval_id` is the latest approved decision for the canonical gate/target, and (for a claim)
/// its source document is still active and published.
#[derive(Clone, Debug)]
pub struct StrategySetApproval {
    /// The strategy set id.
    pub strategy_set_id: Uuid,
    /// The programme anchor, when set.
    pub programme_id: Option<Uuid>,
    /// The portfolio anchor, when set.
    pub portfolio_id: Option<Uuid>,
    /// The governed document.
    pub document_id: Uuid,
    /// The document status (`active` for a live governed set).
    pub document_status: String,
    /// Whether the document entered the public window.
    pub document_published: bool,
    /// Whether every strategy claim is approved.
    pub claims_approved: bool,
    /// Whether the brand identity (when one exists) is approved.
    pub identity_approved: bool,
}

impl StrategySetApproval {
    /// Whether the set is an approved strategy set the engine may execute.
    pub fn approved(&self) -> bool {
        self.document_status == "active"
            && self.document_published
            && self.claims_approved
            && self.identity_approved
    }
}

#[derive(sqlx::FromRow)]
struct StrategySetApprovalRow {
    id: Uuid,
    programme_id: Option<Uuid>,
    portfolio_id: Option<Uuid>,
    document_id: Uuid,
    document_status: String,
    document_published: bool,
    claims_approved: bool,
    identity_approved: bool,
}

/// Read the approval facts for one strategy set in the caller's tenant, or `None` when absent.
pub async fn strategy_set_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    strategy_set_id: Uuid,
) -> Result<Option<StrategySetApproval>, sqlx::Error> {
    let row: Option<StrategySetApprovalRow> = sqlx::query_as(
        "SELECT s.id,
                s.programme_id,
                s.portfolio_id,
                s.document_id,
                d.status AS document_status,
                (d.published_at IS NOT NULL) AS document_published,
                NOT EXISTS (
                    SELECT 1 FROM strategy_claim c
                     WHERE c.tenant_id = s.tenant_id
                       AND c.strategy_set_id = s.id
                       AND (
                           c.status <> 'approved'
                           OR c.approved_by IS NULL
                           OR c.approved_at IS NULL
                           OR c.approval_id IS NULL
                           OR c.approved_version IS DISTINCT FROM c.version
                           OR (
                               SELECT a.id
                                 FROM approval a
                                WHERE a.tenant_id = c.tenant_id
                                  AND a.gate = 'strategy.claim.approve'
                                  AND a.status = 'approved'
                                  AND a.meta->>'target' = 'strategy_claim/' || c.id::text
                                  AND a.created_at >= c.updated_at
                                  AND EXISTS (
                                      SELECT 1 FROM approval_decision dec
                                       WHERE dec.tenant_id = a.tenant_id
                                         AND dec.approval_id = a.id
                                         AND dec.decision = 'approve'
                                  )
                                ORDER BY a.created_at DESC, a.id DESC
                                LIMIT 1
                           ) IS DISTINCT FROM c.approval_id
                           OR NOT EXISTS (
                               SELECT 1 FROM document src
                                WHERE src.tenant_id = c.tenant_id
                                  AND src.id = c.source_document_id
                                  AND src.status = 'active'
                                  AND src.published_at IS NOT NULL
                           )
                       )
                ) AS claims_approved,
                NOT EXISTS (
                    SELECT 1 FROM strategy_brand_identity i
                     WHERE i.tenant_id = s.tenant_id
                       AND i.strategy_set_id = s.id
                       AND (
                           i.status <> 'approved'
                           OR i.approved_by IS NULL
                           OR i.approved_at IS NULL
                           OR i.approval_id IS NULL
                           OR i.approved_version IS DISTINCT FROM i.version
                           OR (
                               SELECT a.id
                                 FROM approval a
                                WHERE a.tenant_id = i.tenant_id
                                  AND a.gate = 'strategy.brand_identity.approve'
                                  AND a.status = 'approved'
                                  AND a.meta->>'target' = 'strategy_brand_identity/' || i.id::text
                                  AND a.created_at >= i.updated_at
                                  AND EXISTS (
                                      SELECT 1 FROM approval_decision dec
                                       WHERE dec.tenant_id = a.tenant_id
                                         AND dec.approval_id = a.id
                                         AND dec.decision = 'approve'
                                  )
                                ORDER BY a.created_at DESC, a.id DESC
                                LIMIT 1
                           ) IS DISTINCT FROM i.approval_id
                       )
                ) AS identity_approved
           FROM strategy_set s
           JOIN document d
             ON d.tenant_id = s.tenant_id AND d.id = s.document_id
          WHERE s.tenant_id = $1 AND s.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(strategy_set_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(|row| StrategySetApproval {
        strategy_set_id: row.id,
        programme_id: row.programme_id,
        portfolio_id: row.portfolio_id,
        document_id: row.document_id,
        document_status: row.document_status,
        document_published: row.document_published,
        claims_approved: row.claims_approved,
        identity_approved: row.identity_approved,
    }))
}

// ── cadence ─────────────────────────────────────────────────────────────────────────────

/// One `gtm_cadence` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct GtmCadenceRecord {
    /// Row id.
    pub id: Uuid,
    /// The owning plan.
    pub plan_id: Uuid,
    /// The cadence name within the plan (`default` when unnamed).
    pub name: String,
    /// The five-field cron expression.
    pub cron: String,
    /// Whether the cadence is enabled.
    pub enabled: bool,
    /// The next occurrence the cadence parser computed.
    pub next_run_at: DateTime<Utc>,
    /// When a loop last started from this cadence.
    pub last_run_at: Option<DateTime<Utc>>,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A cadence upsert.
#[derive(Clone, Debug)]
pub struct NewGtmCadence<'a> {
    /// The owning plan.
    pub plan_id: Uuid,
    /// The cadence name.
    pub name: &'a str,
    /// The five-field cron expression.
    pub cron: &'a str,
    /// Whether the cadence is enabled.
    pub enabled: bool,
    /// The next occurrence computed from the same cron value stored.
    pub next_run_at: DateTime<Utc>,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const CADENCE_COLUMNS: &str = "id, plan_id, name, cron, enabled, next_run_at, last_run_at, \
                               version, created_at, updated_at";

/// Insert or replace one cadence for a plan/name. When the cron and enabled state are unchanged
/// the already-computed next occurrence is kept (the schedule_upsert rule).
pub async fn upsert_cadence_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewGtmCadence<'_>,
) -> Result<GtmCadenceRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO gtm_cadence
             (tenant_id, plan_id, name, cron, enabled, next_run_at, created_by, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7)
         ON CONFLICT (tenant_id, plan_id, name) DO UPDATE
             SET cron = excluded.cron,
                 enabled = excluded.enabled,
                 next_run_at = CASE
                     WHEN gtm_cadence.cron = excluded.cron
                      AND gtm_cadence.enabled = excluded.enabled
                     THEN gtm_cadence.next_run_at
                     ELSE excluded.next_run_at
                 END,
                 updated_by = excluded.updated_by,
                 version = gtm_cadence.version + 1,
                 updated_at = now()
         RETURNING {CADENCE_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.plan_id)
        .bind(new.name)
        .bind(new.cron)
        .bind(new.enabled)
        .bind(new.next_run_at)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
}

/// Read one cadence in the caller's tenant.
pub async fn get_cadence_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<GtmCadenceRecord>, sqlx::Error> {
    let sql = format!("SELECT {CADENCE_COLUMNS} FROM gtm_cadence WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of cadences, optionally for one plan.
pub async fn list_cadences_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    plan_id: Option<Uuid>,
    after: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<GtmCadenceRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {CADENCE_COLUMNS} FROM gtm_cadence
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR plan_id = $2)
            AND ($3::timestamptz IS NULL OR (created_at, id) < ($3, $4))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    let (created_at, id) = match after {
        Some((created_at, id)) => (Some(created_at), Some(id)),
        None => (None, None),
    };
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(plan_id)
        .bind(created_at)
        .bind(id)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// Record that a loop started from this cadence and advance its next occurrence.
pub async fn mark_cadence_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    next_run_at: DateTime<Utc>,
) -> Result<Option<GtmCadenceRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE gtm_cadence
            SET last_run_at = now(), next_run_at = $3,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {CADENCE_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(next_run_at)
        .fetch_optional(&mut *conn)
        .await
}

// ── run ─────────────────────────────────────────────────────────────────────────────────

/// One `gtm_run` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct GtmRunRecord {
    /// Row id.
    pub id: Uuid,
    /// The plan the run executes.
    pub plan_id: Uuid,
    /// The cadence that started it, when one did.
    pub cadence_id: Option<Uuid>,
    /// The strategy set snapshot anchor.
    pub strategy_set_id: Uuid,
    /// The programme anchor.
    pub programme_id: Uuid,
    /// The project anchor.
    pub project_id: Uuid,
    /// The published `gtm.loop` procedure row the run pins.
    pub procedure_id: Uuid,
    /// The canonical procedure key (`gtm.loop`).
    pub procedure_key: String,
    /// The governed `run` row.
    pub run_id: Option<Uuid>,
    /// `running | completed | failed | cancelled`.
    pub status: String,
    /// The current stage, or `complete`.
    pub current_stage: String,
    /// The campaign the engine created for this run, when one exists.
    pub campaign_id: Option<Uuid>,
    /// Failure class, when failed.
    pub error_class: Option<String>,
    /// Failure detail, when failed.
    pub error_message: Option<String>,
    /// When the run started.
    pub started_at: DateTime<Utc>,
    /// When the run reached completed or failed.
    pub completed_at: Option<DateTime<Utc>>,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A run to insert.
#[derive(Clone, Debug)]
pub struct NewGtmRun<'a> {
    /// The plan.
    pub plan_id: Uuid,
    /// The cadence, when one started it.
    pub cadence_id: Option<Uuid>,
    /// The strategy set anchor.
    pub strategy_set_id: Uuid,
    /// The programme anchor.
    pub programme_id: Uuid,
    /// The project anchor.
    pub project_id: Uuid,
    /// The published `gtm.loop` procedure row.
    pub procedure_id: Uuid,
    /// The canonical procedure key.
    pub procedure_key: &'a str,
    /// The governed `run` row.
    pub run_id: Uuid,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const RUN_COLUMNS: &str = "id, plan_id, cadence_id, strategy_set_id, programme_id, project_id, \
                           procedure_id, procedure_key, run_id, status, current_stage, \
                           campaign_id, error_class, error_message, started_at, completed_at, \
                           version, created_at, updated_at";

/// Insert one governed loop run; the partial unique index allows one live run per plan.
pub async fn insert_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewGtmRun<'_>,
) -> Result<GtmRunRecord, GtmStoreError> {
    let sql = format!(
        "INSERT INTO gtm_run
             (tenant_id, plan_id, cadence_id, strategy_set_id, programme_id, project_id,
              procedure_id, procedure_key, run_id, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING {RUN_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.plan_id)
        .bind(new.cadence_id)
        .bind(new.strategy_set_id)
        .bind(new.programme_id)
        .bind(new.project_id)
        .bind(new.procedure_id)
        .bind(new.procedure_key)
        .bind(new.run_id)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "uq_gtm_run_live_plan") {
                GtmStoreError::LiveRunExists
            } else {
                GtmStoreError::Database(error)
            }
        })
}

/// Read one run in the caller's tenant.
pub async fn get_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<GtmRunRecord>, sqlx::Error> {
    let sql = format!("SELECT {RUN_COLUMNS} FROM gtm_run WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of runs, optionally for one plan, newest first.
pub async fn list_runs_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    plan_id: Option<Uuid>,
    after: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<GtmRunRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {RUN_COLUMNS} FROM gtm_run
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR plan_id = $2)
            AND ($3::timestamptz IS NULL OR (created_at, id) < ($3, $4))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    let (created_at, id) = match after {
        Some((created_at, id)) => (Some(created_at), Some(id)),
        None => (None, None),
    };
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(plan_id)
        .bind(created_at)
        .bind(id)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// Attach the campaign the engine created (or measured) to the run.
pub async fn set_run_campaign_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    campaign_id: Uuid,
) -> Result<Option<GtmRunRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE gtm_run
            SET campaign_id = coalesce(campaign_id, $3),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
            AND (campaign_id IS NULL OR campaign_id = $3)
         RETURNING {RUN_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(campaign_id)
        .fetch_optional(&mut *conn)
        .await
}

/// Move a running loop to its current stage.
pub async fn set_run_stage_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    stage: &str,
) -> Result<Option<GtmRunRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE gtm_run
            SET current_stage = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'running'
         RETURNING {RUN_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(stage)
        .fetch_optional(&mut *conn)
        .await
}

/// Complete one running loop; `None` when the row is absent or no longer running.
pub async fn complete_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<GtmRunRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE gtm_run
            SET status = 'completed', current_stage = 'complete', completed_at = now(),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'running'
         RETURNING {RUN_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// Fail one running loop; `None` when the row is absent or no longer running.
pub async fn fail_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    error_class: &str,
    error_message: &str,
) -> Result<Option<GtmRunRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE gtm_run
            SET status = 'failed', error_class = $3, error_message = $4, completed_at = now(),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'running'
         RETURNING {RUN_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(error_class)
        .bind(error_message)
        .fetch_optional(&mut *conn)
        .await
}

// ── step ────────────────────────────────────────────────────────────────────────────────

/// One `gtm_run_step` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct GtmStepRecord {
    /// Row id.
    pub id: Uuid,
    /// The owning loop run.
    pub run_id: Uuid,
    /// The stage.
    pub stage: String,
    /// The action that performed the step (copied from the invocation).
    pub action: String,
    /// The `action_invocation` row, when still present after retention.
    pub action_invocation_id: Option<Uuid>,
    /// The invocation's canonical input hash.
    pub input_hash: String,
    /// Always `ok`: only a successful invocation is a step.
    pub outcome: String,
    /// The typed reference kind, when one was recorded.
    pub ref_kind: Option<String>,
    /// The referenced row id, when one was recorded.
    pub ref_id: Option<Uuid>,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// A step to insert.
#[derive(Clone, Debug)]
pub struct NewGtmStep<'a> {
    /// The owning loop run.
    pub run_id: Uuid,
    /// The stage.
    pub stage: &'a str,
    /// The action (copied from the invocation).
    pub action: &'a str,
    /// The `action_invocation` row.
    pub action_invocation_id: Uuid,
    /// The invocation's canonical input hash.
    pub input_hash: &'a str,
    /// The typed reference kind, when one was recorded.
    pub ref_kind: Option<&'a str>,
    /// The referenced row id, when one was recorded.
    pub ref_id: Option<Uuid>,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const STEP_COLUMNS: &str = "id, run_id, stage, action, action_invocation_id, input_hash, \
                            outcome, ref_kind, ref_id, created_by, created_at";

/// Insert one step; the unique index refuses recording the same invocation twice on a run.
pub async fn insert_step_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewGtmStep<'_>,
) -> Result<GtmStepRecord, GtmStoreError> {
    let sql = format!(
        "INSERT INTO gtm_run_step
             (tenant_id, run_id, stage, action, action_invocation_id, input_hash, outcome,
              ref_kind, ref_id, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, 'ok', $7, $8, $9)
         RETURNING {STEP_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.run_id)
        .bind(new.stage)
        .bind(new.action)
        .bind(new.action_invocation_id)
        .bind(new.input_hash)
        .bind(new.ref_kind)
        .bind(new.ref_id)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "uq_gtm_run_step_invocation") {
                GtmStoreError::StepExists
            } else {
                GtmStoreError::Database(error)
            }
        })
}

/// Every step of one run, in recording order.
pub async fn list_steps_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Vec<GtmStepRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {STEP_COLUMNS} FROM gtm_run_step
          WHERE tenant_id = $1 AND run_id = $2
          ORDER BY created_at, id"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_all(&mut *conn)
        .await
}

/// Read one step in the caller's tenant.
pub async fn get_step_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<GtmStepRecord>, sqlx::Error> {
    let sql = format!("SELECT {STEP_COLUMNS} FROM gtm_run_step WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of steps, optionally for one run, newest first.
pub async fn list_steps_page_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Option<Uuid>,
    after: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<GtmStepRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {STEP_COLUMNS} FROM gtm_run_step
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR run_id = $2)
            AND ($3::timestamptz IS NULL
                 OR (created_at, id) < ($3::timestamptz, $4::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    let (cursor_at, cursor_id) = match after {
        Some((at, id)) => (Some(at), Some(id)),
        None => (None, None),
    };
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .bind(cursor_at)
        .bind(cursor_id)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

// ── action_invocation proof ─────────────────────────────────────────────────────────────

/// The `action_invocation` columns the engine reads as proof.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct InvocationRecord {
    /// The invocation row id.
    pub id: Uuid,
    /// The action name.
    pub action: String,
    /// The canonical input hash.
    pub input_hash: String,
    /// `ok | refused | error | timeout`.
    pub outcome: String,
    /// The acting principal.
    pub actor_id: Option<Uuid>,
    /// The trace id.
    pub trace_id: Option<String>,
    /// When the invocation was recorded.
    pub created_at: DateTime<Utc>,
}

/// Read one action invocation in the caller's tenant.
pub async fn get_invocation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<InvocationRecord>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, action, input_hash, outcome, actor_id, trace_id, created_at
           FROM action_invocation
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await
}

// ── measurement ─────────────────────────────────────────────────────────────────────────

/// One `gtm_measurement` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct GtmMeasurementRecord {
    /// Row id.
    pub id: Uuid,
    /// The owning loop run.
    pub run_id: Uuid,
    /// The campaign measured.
    pub campaign_id: Uuid,
    /// The `analyse.*` invocation that produced the measurement, when still present.
    pub action_invocation_id: Option<Uuid>,
    /// The diagnostics action name.
    pub action: String,
    /// The invocation's canonical input hash.
    pub input_hash: String,
    /// Always `ok`.
    pub outcome: String,
    /// The stored page document measured, when named.
    pub document_id: Option<Uuid>,
    /// The caller's measurement summary object.
    pub metric: Value,
    /// An optional note.
    pub note: Option<String>,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

/// A measurement to insert.
#[derive(Clone, Debug)]
pub struct NewGtmMeasurement<'a> {
    /// The owning loop run.
    pub run_id: Uuid,
    /// The campaign measured.
    pub campaign_id: Uuid,
    /// The `analyse.*` invocation.
    pub action_invocation_id: Uuid,
    /// The diagnostics action name.
    pub action: &'a str,
    /// The invocation's canonical input hash.
    pub input_hash: &'a str,
    /// The stored page document measured, when named.
    pub document_id: Option<Uuid>,
    /// The caller's measurement summary object.
    pub metric: &'a Value,
    /// An optional note.
    pub note: Option<&'a str>,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const MEASUREMENT_COLUMNS: &str = "id, run_id, campaign_id, action_invocation_id, action, \
                                   input_hash, outcome, document_id, metric, note, created_by, \
                                   created_at";

/// Insert one measurement; the unique index refuses a second measurement for the same
/// `action_invocation` in the tenant (one invocation is measured once, whatever the run).
pub async fn insert_measurement_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewGtmMeasurement<'_>,
) -> Result<GtmMeasurementRecord, GtmStoreError> {
    let sql = format!(
        "INSERT INTO gtm_measurement
             (tenant_id, run_id, campaign_id, action_invocation_id, action, input_hash, outcome,
              document_id, metric, note, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, 'ok', $7, $8, $9, $10)
         RETURNING {MEASUREMENT_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.run_id)
        .bind(new.campaign_id)
        .bind(new.action_invocation_id)
        .bind(new.action)
        .bind(new.input_hash)
        .bind(new.document_id)
        .bind(new.metric)
        .bind(new.note)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "uq_gtm_measurement_invocation") {
                GtmStoreError::MeasurementExists
            } else {
                GtmStoreError::Database(error)
            }
        })
}

/// Every measurement of one run, in recording order.
pub async fn list_measurements_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Vec<GtmMeasurementRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {MEASUREMENT_COLUMNS} FROM gtm_measurement
          WHERE tenant_id = $1 AND run_id = $2
          ORDER BY created_at, id"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .fetch_all(&mut *conn)
        .await
}

/// Read one measurement in the caller's tenant.
pub async fn get_measurement_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<GtmMeasurementRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {MEASUREMENT_COLUMNS} FROM gtm_measurement WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// Every measurement of the caller's tenant, in recording order.
pub async fn list_all_measurements_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<GtmMeasurementRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {MEASUREMENT_COLUMNS} FROM gtm_measurement
          WHERE tenant_id = $1
          ORDER BY created_at, id"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await
}
