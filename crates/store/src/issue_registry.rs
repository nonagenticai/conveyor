//! `issue_registry_snapshot` — the last good issue list per tenant repository (#4779).
//!
//! One row per `(tenant, repository)` keeps the last complete GitHub issue list loaded for that
//! repository, so a fresh server answers from it at once with its real age while a new list is
//! loaded in the background. `loaded_at` is the moment the list was loaded; `confirmed_at` is
//! renewed when the same list is loaded again; `written_at` is the last changed write, which is
//! followed by a pause before another changed list replaces it.
//!
//! The table is FORCE RLS with `tenant_isolation`; reads and writes open a tenant-scoped
//! transaction (`begin_scoped_read_only` / `begin_scoped`). A tenant or repository delete
//! removes the row through the table's foreign keys.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::TenantId;
use crate::scope::{begin_scoped, begin_scoped_read_only};

/// The pause between two changed-list writes for one repository, in seconds.
pub const CHANGED_WRITE_PAUSE_SECS: i64 = 30;

/// One tenant repository's stored copy of the last complete issue list.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct SnapshotRow {
    pub tenant_id: Uuid,
    pub repository_id: Uuid,
    /// The issue rows as a JSON array (`issue-registry/v1` row shape).
    pub issues: String,
    /// When the list's data was loaded (the moment the age counts from).
    pub loaded_at: DateTime<Utc>,
    /// When the same list was last confirmed unchanged.
    pub confirmed_at: DateTime<Utc>,
    /// When the list's content last changed.
    pub written_at: DateTime<Utc>,
}

/// What one [`save`] call did to the stored copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveOutcome {
    /// No row existed; the list was inserted.
    Written,
    /// The list changed and replaced the stored copy.
    Replaced,
    /// The same list was loaded again; only `confirmed_at` was renewed.
    Confirmed,
    /// The stored copy was kept unchanged (incomplete, older, or inside the pause).
    Skipped,
}

/// The stored copy for one tenant repository, or `None` when it has none.
pub async fn load(
    pool: &PgPool,
    tenant: TenantId,
    repository_id: Uuid,
) -> Result<Option<SnapshotRow>, sqlx::Error> {
    let mut tx = begin_scoped_read_only(pool, tenant).await?;
    let row = load_tx(&mut tx, tenant, repository_id).await?;
    tx.commit().await?;
    Ok(row)
}

/// [`load`] in the caller's tenant-scoped transaction.
pub async fn load_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
) -> Result<Option<SnapshotRow>, sqlx::Error> {
    sqlx::query_as::<_, SnapshotRow>(
        "SELECT tenant_id, repository_id, issues, loaded_at, confirmed_at, written_at \
         FROM issue_registry_snapshot \
         WHERE tenant_id = $1 AND repository_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(repository_id)
    .fetch_optional(&mut *conn)
    .await
}

/// Save one complete issue list for `(tenant, repository)`.
///
/// * an incomplete list (`complete == false`) never replaces a stored copy;
/// * a list loaded earlier than the stored copy never replaces it;
/// * the same list only renews `confirmed_at` (its `loaded_at` and age stay);
/// * a changed list replaces the copy only after [`CHANGED_WRITE_PAUSE_SECS`] since the last
///   changed write.
pub async fn save(
    pool: &PgPool,
    tenant: TenantId,
    repository_id: Uuid,
    issues: &str,
    loaded_at: DateTime<Utc>,
    complete: bool,
) -> Result<SaveOutcome, sqlx::Error> {
    save_at(
        pool,
        tenant,
        repository_id,
        issues,
        loaded_at,
        complete,
        Utc::now(),
    )
    .await
}

/// [`save`] with an explicit wall clock, so the pause and confirmation are testable.
#[allow(clippy::too_many_arguments)]
pub async fn save_at(
    pool: &PgPool,
    tenant: TenantId,
    repository_id: Uuid,
    issues: &str,
    loaded_at: DateTime<Utc>,
    complete: bool,
    now: DateTime<Utc>,
) -> Result<SaveOutcome, sqlx::Error> {
    if !complete {
        return Ok(SaveOutcome::Skipped);
    }
    let mut tx = begin_scoped(pool, tenant).await?;
    let existing = load_tx(&mut tx, tenant, repository_id).await?;
    let outcome = match existing {
        None => {
            sqlx::query(
                "INSERT INTO issue_registry_snapshot \
                 (tenant_id, repository_id, issues, loaded_at, confirmed_at, written_at) \
                 VALUES ($1, $2, $3, $4, $5, $5)",
            )
            .bind(tenant.as_uuid())
            .bind(repository_id)
            .bind(issues)
            .bind(loaded_at)
            .bind(now)
            .execute(&mut *tx)
            .await?;
            SaveOutcome::Written
        }
        Some(row) => {
            if loaded_at < row.loaded_at {
                SaveOutcome::Skipped
            } else if row.issues == issues {
                sqlx::query(
                    "UPDATE issue_registry_snapshot SET confirmed_at = $3 \
                     WHERE tenant_id = $1 AND repository_id = $2",
                )
                .bind(tenant.as_uuid())
                .bind(repository_id)
                .bind(now)
                .execute(&mut *tx)
                .await?;
                SaveOutcome::Confirmed
            } else if now.signed_duration_since(row.written_at)
                < chrono::Duration::seconds(CHANGED_WRITE_PAUSE_SECS)
            {
                SaveOutcome::Skipped
            } else {
                sqlx::query(
                    "UPDATE issue_registry_snapshot \
                     SET issues = $3, loaded_at = $4, confirmed_at = $5, written_at = $5 \
                     WHERE tenant_id = $1 AND repository_id = $2",
                )
                .bind(tenant.as_uuid())
                .bind(repository_id)
                .bind(issues)
                .bind(loaded_at)
                .bind(now)
                .execute(&mut *tx)
                .await?;
                SaveOutcome::Replaced
            }
        }
    };
    tx.commit().await?;
    Ok(outcome)
}
