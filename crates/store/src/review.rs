#![forbid(unsafe_code)]
//! The needs-review queue (conveyor#1821, W2V gap U3).
//!
//! A reviewer puts a run into a tenant-scoped queue with [`request_tx`], reads it with
//! [`list_open_tx`], and clears an item with [`dismiss_tx`] recording the actor, instant and
//! reason. A run is queued only by an explicit request — there is no run status to read — and a
//! repeated request on the same run keeps exactly one open item (the partial unique index in
//! `0154_review_item.sql` is the database's copy of the rule, so a direct INSERT cannot open a
//! second item either).
//!
//! The 24-hour reminder is two steps: [`due_reminders_tx`] returns the open items whose
//! `reminded_at` is still null and whose `created_at` is older than 24 hours, the caller emits one
//! reminder per item, then [`mark_reminded_tx`] stamps `reminded_at`. The stamp is guarded by
//! `reminded_at IS NULL`, so a second pass never re-reminds.
//!
//! ⚠️ **The reminder pass is tenant-scoped at the caller.** `review_item` is FORCE RLS and there
//! is no `BYPASSRLS` role (S2-D3), so an unscoped read returns zero rows — exactly the failure
//! `prune`/`andon::gauge_snapshot` warn about. The worker enumerates `tenants::active_ids` and
//! runs [`due_reminders_tx`]/[`mark_reminded_tx`] inside a [`begin_scoped`](crate::begin_scoped)
//! transaction per tenant; RLS then confines the global query to that tenant.
//!
//! Every function is `_tx`: the caller has opened the tenant-scoped transaction (CONTRACT §7).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde::Serialize;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// The columns every read returns, in the order [`ReviewItem`] declares them.
const COLUMNS: &str = "id, tenant_id, run_id, requested_by, state, dismiss_reason, dismissed_by, \
                       dismissed_at, reminded_at, created_at, updated_at";

/// How long an item may sit open before the reminder pass picks it up.
pub const REMINDER_AFTER_HOURS: i64 = 24;

/// One `review_item` row.
#[derive(Clone, Debug, sqlx::FromRow, Serialize)]
pub struct ReviewItem {
    /// Row id.
    pub id: Uuid,
    /// The tenant.
    pub tenant_id: Uuid,
    /// The run awaiting review.
    pub run_id: Uuid,
    /// The principal who requested the review.
    pub requested_by: String,
    /// `open` or `dismissed`.
    pub state: String,
    /// Why the item was dismissed, once it is dismissed.
    pub dismiss_reason: Option<String>,
    /// The principal who dismissed it, once it is dismissed.
    pub dismissed_by: Option<String>,
    /// When it was dismissed.
    pub dismissed_at: Option<DateTime<Utc>>,
    /// When the one reminder was emitted; `None` until the pass runs.
    pub reminded_at: Option<DateTime<Utc>>,
    /// When the run was queued.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// What the review store refuses.
#[derive(Debug, thiserror::Error)]
pub enum ReviewStoreError {
    /// No such review item in this tenant.
    #[error("review item {0} does not exist in this tenant")]
    NotFound(Uuid),
    /// The item exists but is not open, so it cannot be dismissed.
    #[error("review item {id} is {state}, not open")]
    NotOpen {
        /// The row.
        id: Uuid,
        /// Its current state.
        state: String,
    },
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// Queue a run for review, idempotently.
///
/// If an open item already exists for this run it is returned unchanged; otherwise a new open
/// item is inserted. The partial unique index `(tenant_id, run_id) WHERE state = 'open'` makes the
/// single statement race-safe: concurrent requests collapse onto one open row rather than failing.
pub async fn request_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    requested_by: &str,
) -> Result<ReviewItem, ReviewStoreError> {
    let sql = format!(
        "INSERT INTO review_item (tenant_id, run_id, requested_by) \
         VALUES ($1, $2, $3) \
         ON CONFLICT (tenant_id, run_id) WHERE state = 'open' \
         DO UPDATE SET requested_by = review_item.requested_by \
         RETURNING {COLUMNS}"
    );
    let item = sqlx::query_as::<_, ReviewItem>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(run_id)
        .bind(requested_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(item)
}

/// This tenant's open review items, oldest first.
pub async fn list_open_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<ReviewItem>, ReviewStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM review_item \
          WHERE tenant_id = $1 AND state = 'open' \
          ORDER BY created_at ASC, id ASC"
    );
    let rows = sqlx::query_as::<_, ReviewItem>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// One review item in this tenant, or `None`.
pub async fn get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ReviewItem>, ReviewStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM review_item WHERE tenant_id = $1 AND id = $2");
    let row = sqlx::query_as::<_, ReviewItem>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Dismiss an open item, recording the actor, the reason and the instant.
///
/// Only an `open` item can be dismissed. An unknown id returns [`ReviewStoreError::NotFound`]; an
/// item already dismissed (or otherwise not open) returns [`ReviewStoreError::NotOpen`], and the
/// row is left untouched.
pub async fn dismiss_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    actor: &str,
    reason: &str,
) -> Result<ReviewItem, ReviewStoreError> {
    let sql = format!(
        "UPDATE review_item SET \
             state = 'dismissed', dismiss_reason = $4, dismissed_by = $3, \
             dismissed_at = now(), updated_at = now() \
         WHERE tenant_id = $1 AND id = $2 AND state = 'open' \
         RETURNING {COLUMNS}"
    );
    let row = sqlx::query_as::<_, ReviewItem>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(actor)
        .bind(reason)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => match get_tx(&mut *conn, tenant, id).await? {
            None => Err(ReviewStoreError::NotFound(id)),
            Some(current) => Err(ReviewStoreError::NotOpen {
                id,
                state: current.state,
            }),
        },
    }
}

/// The open items that are due a reminder: none reminded yet, all older than
/// [`REMINDER_AFTER_HOURS`] relative to `now`.
///
/// The query carries no `tenant_id`: the caller runs it inside a tenant-scoped transaction and RLS
/// confines it to that tenant. See the module docs for why an unscoped call returns nothing.
pub async fn due_reminders_tx(
    conn: &mut PgConnection,
    now: DateTime<Utc>,
) -> Result<Vec<ReviewItem>, ReviewStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM review_item \
          WHERE state = 'open' AND reminded_at IS NULL \
            AND created_at < $1 - make_interval(hours => {REMINDER_AFTER_HOURS}) \
          ORDER BY created_at ASC, id ASC"
    );
    let rows = sqlx::query_as::<_, ReviewItem>(AssertSqlSafe(sql))
        .bind(now)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Stamp an item as reminded. Guarded by `reminded_at IS NULL` so a second pass writes nothing.
///
/// No `tenant_id`: like [`due_reminders_tx`], the caller runs it inside the tenant's scoped
/// transaction and RLS confines the write.
pub async fn mark_reminded_tx(
    conn: &mut PgConnection,
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<(), ReviewStoreError> {
    sqlx::query(
        "UPDATE review_item SET reminded_at = $2, updated_at = now() \
          WHERE id = $1 AND state = 'open' AND reminded_at IS NULL",
    )
    .bind(id)
    .bind(now)
    .execute(&mut *conn)
    .await?;
    Ok(())
}
