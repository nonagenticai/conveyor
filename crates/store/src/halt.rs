//! The tenant halt row, read at the invoke boundary before any effect (#2377 P5a).
//!
//! A tenant is halted exactly while its row exists; release deletes it. The audit trail is the
//! `action_invocation` row each `authority.halt_set` call writes, not a second table here, so
//! there is nothing to append on set or clear.
//!
//! Every statement binds the caller's tenant as `$1`; RLS on `tenant_halt` is the backstop, so a
//! query that forgot the predicate still cannot read or write another tenant's row.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use sqlx::PgConnection;
use uuid::Uuid;

/// Why a halt read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum HaltStoreError {
    /// A halt must say why; a blank reason says nothing.
    #[error("a halt needs a non-blank reason")]
    BlankReason,
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// One tenant's halt row. Present exactly while the tenant is halted.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct HaltRecord {
    /// The halted tenant.
    pub tenant_id: Uuid,
    /// When the tenant was first halted.
    pub halted_at: DateTime<Utc>,
    /// Who set the halt; `None` for a system-set halt.
    pub actor_id: Option<Uuid>,
    /// Why the tenant is halted; never blank.
    pub reason: String,
    /// Bumped on every set while halted; starts at 1.
    pub version: i64,
}

/// Read the caller's halt row, or `None` while the tenant is not halted.
pub async fn get_halt_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Option<HaltRecord>, HaltStoreError> {
    let row: Option<HaltRecord> = sqlx::query_as(
        "SELECT tenant_id, halted_at, actor_id, reason, version
           FROM tenant_halt
          WHERE tenant_id = $1",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row)
}

/// Halt the tenant, or update the reason and actor of an existing halt.
///
/// The first set starts at version 1 with `halted_at = now()`; a later set keeps the original
/// `halted_at`, bumps `version`, and refreshes `updated_at`.
pub async fn set_halt_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor_id: Option<Uuid>,
    reason: &str,
) -> Result<HaltRecord, HaltStoreError> {
    if reason.trim().is_empty() {
        return Err(HaltStoreError::BlankReason);
    }
    let row: HaltRecord = sqlx::query_as(
        "INSERT INTO tenant_halt (tenant_id, actor_id, reason)
              VALUES ($1, $2, $3)
         ON CONFLICT (tenant_id) DO UPDATE
              SET actor_id   = EXCLUDED.actor_id,
                  reason     = EXCLUDED.reason,
                  version    = tenant_halt.version + 1,
                  updated_at = now()
         RETURNING tenant_id, halted_at, actor_id, reason, version",
    )
    .bind(tenant.as_uuid())
    .bind(actor_id)
    .bind(reason)
    .fetch_one(&mut *conn)
    .await?;
    Ok(row)
}

/// Release the tenant. Returns whether a halt row existed to delete.
pub async fn clear_halt_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<bool, HaltStoreError> {
    let done = sqlx::query("DELETE FROM tenant_halt WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .execute(&mut *conn)
        .await?;
    Ok(done.rows_affected() > 0)
}
