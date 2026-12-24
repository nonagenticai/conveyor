//! `signup_approvals` — the early-access signup queue (conveyor#2441 P3).
//!
//! Ported from fr's signup core: one row per request, a partial unique index so only one
//! pending row exists per address, a one-approver claim (`approving_claim` /
//! `approving_until`) across replicas, and a JSON `steps` record of the provisioning
//! outcomes. The table is platform-wide (no RLS): the super-admin screen and the two
//! service doors are its only readers and writers.

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

/// Every column of `signup_approvals`, in one place so every query decodes the same row.
const SIGNUP_COLUMNS: &str = "id, email, name, company, message, locale, source, intake_client, \
     status, created_at, decided_at, decided_by, decided_via, decider_actor, approving_until, \
     approving_claim, tenant_name, tenant_slug, tenant_id, kc_user_id, identity_minted, steps, \
     steps_lease_until, steps_lease_token, steps_next_attempt_at, steps_attempts, reject_repair, \
     removal, retention_until";

/// The provisioning retry budget for an approved signup request.
///
/// `steps_attempts` counts failed provisioning/retry attempts; once it reaches this budget the
/// request is stuck and an operator resolves it (POST /api/signup-approvals/{id}/resolve)
/// instead of retrying again.
pub const PROVISIONING_RETRY_BUDGET: i32 = 3;

/// One `signup_approvals` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SignupRow {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub company: Option<String>,
    pub message: Option<String>,
    pub locale: Option<String>,
    pub source: String,
    pub intake_client: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub decided_at: Option<DateTime<Utc>>,
    pub decided_by: Option<String>,
    pub decided_via: Option<String>,
    pub decider_actor: Option<String>,
    pub approving_until: Option<DateTime<Utc>>,
    pub approving_claim: Option<Uuid>,
    pub tenant_name: Option<String>,
    pub tenant_slug: Option<String>,
    pub tenant_id: Option<Uuid>,
    pub kc_user_id: Option<Uuid>,
    pub identity_minted: bool,
    pub steps: Value,
    pub steps_lease_until: Option<DateTime<Utc>>,
    pub steps_lease_token: Option<Uuid>,
    pub steps_next_attempt_at: Option<DateTime<Utc>>,
    pub steps_attempts: i32,
    pub reject_repair: Option<Value>,
    pub removal: Option<Value>,
    pub retention_until: Option<DateTime<Utc>>,
}

/// A new intake request.
#[derive(Clone, Copy, Debug)]
pub struct NewSignup<'a> {
    pub email: &'a str,
    pub name: &'a str,
    pub company: Option<&'a str>,
    pub message: Option<&'a str>,
    pub locale: Option<&'a str>,
    pub source: &'a str,
    pub intake_client: Option<&'a str>,
}

/// The fields written when an approval succeeds.
#[derive(Clone, Copy, Debug)]
pub struct ApprovalDecision<'a> {
    pub tenant: Uuid,
    pub tenant_name: &'a str,
    pub tenant_slug: &'a str,
    pub kc_user_id: Uuid,
    pub steps: &'a Value,
    pub decided_by: Option<&'a str>,
    pub decided_via: &'a str,
    pub decider_actor: &'a str,
    pub complete: bool,
}

/// The fields written when a request is rejected.
#[derive(Clone, Copy, Debug)]
pub struct RejectDecision<'a> {
    pub decided_by: Option<&'a str>,
    pub decided_via: &'a str,
    pub decider_actor: &'a str,
    /// The initial `reject_repair` record used when an earlier approve left something behind.
    pub repair_initial: &'a Value,
}

/// The fields converged by a super-admin Retry of an approved row.
#[derive(Clone, Copy, Debug)]
pub struct RetryUpdate<'a> {
    pub tenant: Uuid,
    pub tenant_name: &'a str,
    pub tenant_slug: &'a str,
    pub kc_user_id: Uuid,
    pub steps: &'a Value,
    pub complete: bool,
}

/// Why a slug reservation failed.
#[derive(Debug, thiserror::Error)]
pub enum ReserveError {
    /// Another row (tenant or signup) already holds the slug.
    #[error("the slug is already reserved")]
    SlugTaken,
    /// The approval is no longer pending or another approver holds the claim.
    #[error("the approval is no longer pending or the claim was lost")]
    NotHeld,
    /// The database refused.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|db| db.code())
        .map(|code| code == "23505")
        .unwrap_or(false)
}

/// How many requests are pending.
pub async fn pending_count(pool: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*)::bigint FROM signup_approvals WHERE status = 'pending'")
        .fetch_one(pool)
        .await
}

/// Insert a pending request unless a pending row already exists for the address.
///
/// `None` is the de-duplicated re-submit (the silent no-op).
pub async fn insert_pending(
    pool: &PgPool,
    new: NewSignup<'_>,
) -> Result<Option<SignupRow>, sqlx::Error> {
    let sql = format!(
        "INSERT INTO signup_approvals (email, name, company, message, locale, source, intake_client)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT (lower(email)) WHERE status = 'pending' DO NOTHING
         RETURNING {SIGNUP_COLUMNS}"
    );
    let row: Option<SignupRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(new.email)
        .bind(new.name)
        .bind(new.company)
        .bind(new.message)
        .bind(new.locale)
        .bind(new.source)
        .bind(new.intake_client)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

/// One request by id.
pub async fn load(pool: &PgPool, id: Uuid) -> Result<Option<SignupRow>, sqlx::Error> {
    let sql = format!("SELECT {SIGNUP_COLUMNS} FROM signup_approvals WHERE id = $1");
    let row: Option<SignupRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

/// List requests newest first, optionally filtered by status or `needs_attention`.
pub async fn list(pool: &PgPool, status: Option<&str>) -> Result<Vec<SignupRow>, sqlx::Error> {
    if let Some(status) = status.filter(|value| *value != "needs_attention") {
        let sql = format!(
            "SELECT {SIGNUP_COLUMNS} FROM signup_approvals
              WHERE status = $1
              ORDER BY created_at DESC, id DESC"
        );
        let rows: Vec<SignupRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(status)
            .fetch_all(pool)
            .await?;
        return Ok(rows);
    }
    let sql = if status == Some("needs_attention") {
        format!(
            "SELECT {SIGNUP_COLUMNS} FROM signup_approvals
              WHERE (status = 'approved' AND COALESCE(steps->'email'->>'status', '') <> 'ok')
                 OR (status = 'rejected'
                     AND reject_repair->>'state' IN ('pending', 'failed', 'blocked'))
                 OR (status = 'removed'
                     AND removal->>'state' IN ('pending', 'failed', 'blocked'))
              ORDER BY created_at DESC, id DESC"
        )
    } else {
        format!("SELECT {SIGNUP_COLUMNS} FROM signup_approvals ORDER BY created_at DESC, id DESC")
    };
    let rows: Vec<SignupRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

/// Whether `slug` is already held by a tenant or another signup row.
pub async fn slug_taken(pool: &PgPool, slug: &str, exclude_id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM tenant WHERE slug = $1)
             OR EXISTS(SELECT 1 FROM signup_approvals WHERE tenant_slug = $1 AND id <> $2)",
    )
    .bind(slug)
    .bind(exclude_id)
    .fetch_one(pool)
    .await
}

/// Take the one-approver claim on a pending row. `None` means it is not pending or a live
/// claim already holds it.
pub async fn claim_approval(pool: &PgPool, id: Uuid) -> Result<Option<SignupRow>, sqlx::Error> {
    let sql = format!(
        "UPDATE signup_approvals
            SET approving_claim = uuidv7(),
                approving_until = now() + interval '5 minutes'
          WHERE id = $1
            AND status = 'pending'
            AND (approving_until IS NULL OR approving_until <= now())
         RETURNING {SIGNUP_COLUMNS}"
    );
    let row: Option<SignupRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

/// Release a claim this caller still holds (a no-op once the final write cleared it).
pub async fn release_claim(pool: &PgPool, id: Uuid, token: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE signup_approvals
            SET approving_claim = NULL, approving_until = NULL
          WHERE id = $1 AND approving_claim = $2",
    )
    .bind(id)
    .bind(token)
    .execute(pool)
    .await?;
    Ok(())
}

/// Reserve a workspace name + slug on the claimed row.
pub async fn reserve_slug(
    pool: &PgPool,
    id: Uuid,
    token: Uuid,
    tenant_name: &str,
    tenant_slug: &str,
) -> Result<SignupRow, ReserveError> {
    let sql = format!(
        "UPDATE signup_approvals
            SET tenant_name = $3, tenant_slug = $4
          WHERE id = $1 AND approving_claim = $2 AND status = 'pending'
         RETURNING {SIGNUP_COLUMNS}"
    );
    let row: Option<SignupRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(token)
        .bind(tenant_name)
        .bind(tenant_slug)
        .fetch_optional(pool)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                ReserveError::SlugTaken
            } else {
                ReserveError::Database(error)
            }
        })?;
    row.ok_or(ReserveError::NotHeld)
}

/// Release a workspace slug reserved by an attempt that failed before founding a tenant, so
/// the next attempt can pick the next free candidate.
pub async fn clear_slug(pool: &PgPool, id: Uuid, token: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE signup_approvals
            SET tenant_name = NULL, tenant_slug = NULL
          WHERE id = $1 AND approving_claim = $2 AND status = 'pending' AND tenant_id IS NULL",
    )
    .bind(id)
    .bind(token)
    .execute(pool)
    .await?;
    Ok(())
}

/// Replace the `steps` record (used to record a failed attempt before releasing the claim).
pub async fn set_steps(pool: &PgPool, id: Uuid, steps: &Value) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE signup_approvals SET steps = $2 WHERE id = $1")
        .bind(id)
        .bind(steps)
        .execute(pool)
        .await?;
    Ok(())
}

/// Mark a claimed pending row approved and write the tenant/identity record.
pub async fn mark_approved(
    pool: &PgPool,
    id: Uuid,
    token: Uuid,
    decision: ApprovalDecision<'_>,
) -> Result<Option<SignupRow>, sqlx::Error> {
    let sql = format!(
        "UPDATE signup_approvals
            SET status = 'approved',
                decided_at = now(),
                decided_by = $3,
                decided_via = $4,
                decider_actor = $5,
                tenant_id = $6,
                tenant_name = $7,
                tenant_slug = $8,
                kc_user_id = $9,
                identity_minted = true,
                steps = $10,
                approving_claim = NULL,
                approving_until = NULL,
                steps_attempts = 0,
                steps_next_attempt_at = CASE
                    WHEN $11 THEN NULL
                    ELSE now() + interval '60 seconds'
                END
          WHERE id = $1 AND approving_claim = $2 AND status = 'pending'
         RETURNING {SIGNUP_COLUMNS}"
    );
    let row: Option<SignupRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(token)
        .bind(decision.decided_by)
        .bind(decision.decided_via)
        .bind(decision.decider_actor)
        .bind(decision.tenant)
        .bind(decision.tenant_name)
        .bind(decision.tenant_slug)
        .bind(decision.kc_user_id)
        .bind(decision.steps)
        .bind(decision.complete)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

/// Mark a pending, unclaimed row rejected. `None` means it was not pending, was claimed, or
/// vanished; the caller re-reads to name the current state.
pub async fn mark_rejected(
    pool: &PgPool,
    id: Uuid,
    decision: RejectDecision<'_>,
) -> Result<Option<SignupRow>, sqlx::Error> {
    let sql = format!(
        "UPDATE signup_approvals
            SET status = 'rejected',
                decided_at = now(),
                decided_by = $2,
                decided_via = $3,
                decider_actor = $4,
                steps_next_attempt_at = NULL,
                reject_repair = CASE
                    WHEN identity_minted OR tenant_id IS NOT NULL OR steps ? 'provision'
                    THEN $5::jsonb
                    ELSE NULL
                END,
                tenant_slug = CASE
                    WHEN identity_minted OR tenant_id IS NOT NULL OR steps ? 'provision'
                    THEN tenant_slug
                    ELSE NULL
                END
          WHERE id = $1
            AND status = 'pending'
            AND (approving_until IS NULL OR approving_until <= now())
         RETURNING {SIGNUP_COLUMNS}"
    );
    let row: Option<SignupRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(decision.decided_by)
        .bind(decision.decided_via)
        .bind(decision.decider_actor)
        .bind(decision.repair_initial)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

/// Record a failed provisioning retry: replace `steps` and spend one unit of the retry budget.
///
/// The row stays `approved` so the operator can retry again until the budget is exhausted, or
/// resolve it; `steps_next_attempt_at` is cleared because no scheduler backs an immediate fix.
pub async fn record_step_failure(
    pool: &PgPool,
    id: Uuid,
    steps: &Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE signup_approvals
            SET steps = $2,
                steps_attempts = steps_attempts + 1,
                steps_next_attempt_at = NULL
          WHERE id = $1",
    )
    .bind(id)
    .bind(steps)
    .execute(pool)
    .await?;
    Ok(())
}

/// Record the removal or resolution state AND move an `approved` request to `removed`.
///
/// Guarded on `status = 'approved' AND removal IS NULL`: one transition wins, a concurrent
/// caller gets `None` and re-reads the current state. The request row and its evidence are
/// kept (only its status and `removal` change).
pub async fn mark_removed(
    pool: &PgPool,
    id: Uuid,
    removal: &Value,
) -> Result<Option<SignupRow>, sqlx::Error> {
    let sql = format!(
        "UPDATE signup_approvals
            SET status = 'removed', removal = $2
          WHERE id = $1 AND status = 'approved' AND removal IS NULL
         RETURNING {SIGNUP_COLUMNS}"
    );
    let row: Option<SignupRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(removal)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

/// Replace a row's `removal` evidence/progress record (used by removal execution and retry).
pub async fn update_removal(
    pool: &PgPool,
    id: Uuid,
    removal: &Value,
) -> Result<Option<SignupRow>, sqlx::Error> {
    let sql = format!(
        "UPDATE signup_approvals
            SET removal = $2
          WHERE id = $1
         RETURNING {SIGNUP_COLUMNS}"
    );
    let row: Option<SignupRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(removal)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

/// Converge an approved row's steps/tenant record on a Retry.
pub async fn update_after_retry(
    pool: &PgPool,
    id: Uuid,
    update: RetryUpdate<'_>,
) -> Result<Option<SignupRow>, sqlx::Error> {
    let sql = format!(
        "UPDATE signup_approvals
            SET tenant_id = $2,
                tenant_name = $3,
                tenant_slug = $4,
                kc_user_id = $5,
                steps = $6,
                steps_attempts = 0,
                steps_next_attempt_at = CASE
                    WHEN $7 THEN NULL
                    ELSE now() + interval '60 seconds'
                END
          WHERE id = $1 AND status = 'approved'
         RETURNING {SIGNUP_COLUMNS}"
    );
    let row: Option<SignupRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(update.tenant)
        .bind(update.tenant_name)
        .bind(update.tenant_slug)
        .bind(update.kc_user_id)
        .bind(update.steps)
        .bind(update.complete)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}
