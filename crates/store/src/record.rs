//! `record_snapshot` — the served standards record's event-driven snapshot (#1212).
//!
//! The record is no longer a GitHub ref behind a cache: a record-changing mutation calls
//! [`bump_tx`] in its own transaction, which advances `record_state.version` and writes one
//! `record_refresh` row (the durable event). The worker writes a [`RecordSnapshotRow`] for a
//! version; the route reads the newest row. The `record-live` ref remains the static/offline
//! export.
//!
//! The mutation and its outbox row share the caller's transaction, so a rolled-back write leaves
//! no refresh. Reads open their own read-only, tenant-scoped transaction.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::TenantId;
use crate::scope::begin_scoped_read_only;

/// The one row per tenant that names the current record version and its served snapshot.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RecordStateRow {
    pub tenant_id: Uuid,
    pub version: i64,
    pub current_snapshot_id: Option<Uuid>,
    pub updated_at: DateTime<Utc>,
}

/// One published snapshot of the record at a version.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RecordSnapshotRow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub version: i64,
    pub source_sha: Option<String>,
    pub generated_at: DateTime<Utc>,
    pub json: String,
}

/// One pending refresh in the outbox.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RecordRefreshRow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub version: i64,
}

/// Advance the record version and append the outbox row, in the caller's transaction.
///
/// Returns the new version. The first bump creates the state row at version 1.
pub async fn bump_tx(tx: &mut PgConnection, tenant: TenantId) -> Result<i64, sqlx::Error> {
    let version: i64 = sqlx::query_scalar(
        "INSERT INTO record_state (tenant_id, version) VALUES ($1, 1) \
         ON CONFLICT (tenant_id) DO UPDATE \
         SET version = record_state.version + 1, updated_at = now() \
         RETURNING version",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO record_refresh (tenant_id, version) VALUES ($1, $2)")
        .bind(tenant.as_uuid())
        .bind(version)
        .execute(&mut *tx)
        .await?;
    Ok(version)
}

/// The tenant's current record state, if it has ever been bumped.
pub async fn state(pool: &PgPool, tenant: TenantId) -> Result<Option<RecordStateRow>, sqlx::Error> {
    let mut tx = begin_scoped_read_only(pool, tenant).await?;
    let row = sqlx::query_as::<_, RecordStateRow>(
        "SELECT tenant_id, version, current_snapshot_id, updated_at \
         FROM record_state WHERE tenant_id = $1",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row)
}

/// The newest snapshot for the tenant; the route serves this.
pub async fn latest_snapshot(
    pool: &PgPool,
    tenant: TenantId,
) -> Result<Option<RecordSnapshotRow>, sqlx::Error> {
    let mut tx = begin_scoped_read_only(pool, tenant).await?;
    let row = sqlx::query_as::<_, RecordSnapshotRow>(
        "SELECT id, tenant_id, version, source_sha, generated_at, json \
         FROM record_snapshot WHERE tenant_id = $1 \
         ORDER BY version DESC, id DESC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(row)
}

/// Write a snapshot at `version` and make it the current one, in the caller's transaction.
pub async fn insert_snapshot_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    version: i64,
    source_sha: Option<&str>,
    generated_at: DateTime<Utc>,
    json: &str,
) -> Result<Uuid, sqlx::Error> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO record_snapshot (tenant_id, version, source_sha, generated_at, json) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(version)
    .bind(source_sha)
    .bind(generated_at)
    .bind(json)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE record_state SET current_snapshot_id = $2, updated_at = now() \
         WHERE tenant_id = $1",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .execute(&mut *tx)
    .await?;
    Ok(id)
}

/// The oldest uncompleted refresh, claimed for five minutes. The worker calls this next.
pub async fn claim_refresh(
    pool: &PgPool,
    tenant: TenantId,
) -> Result<Option<RecordRefreshRow>, sqlx::Error> {
    let mut tx = crate::scope::begin_scoped(pool, tenant).await?;
    let row = sqlx::query_as::<_, RecordRefreshRow>(
        "SELECT id, tenant_id, version FROM record_refresh \
         WHERE tenant_id = $1 AND completed_at IS NULL \
           AND (claimed_at IS NULL OR claimed_at < now() - interval '5 minutes') \
         ORDER BY requested_at, id LIMIT 1 FOR UPDATE SKIP LOCKED",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *tx)
    .await?;
    if let Some(refresh) = row.as_ref() {
        sqlx::query("UPDATE record_refresh SET claimed_at = now() WHERE id = $1")
            .bind(refresh.id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(row)
}

/// Mark the refresh complete (or failed with `error`) in the caller's transaction.
pub async fn complete_refresh_tx(
    tx: &mut PgConnection,
    id: Uuid,
    error: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE record_refresh SET completed_at = now(), error = $2, claimed_at = NULL \
         WHERE id = $1",
    )
    .bind(id)
    .bind(error)
    .execute(&mut *tx)
    .await?;
    Ok(())
}
