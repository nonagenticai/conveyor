#![forbid(unsafe_code)]
//! The per-capability autonomy ceiling, with an optional programme override (#2377 P4a).
//!
//! One capability has one ceiling — `off` < `assist` < `approval` < `automatic` — and a programme
//! may override it. The two scopes are separate rows in `capability_autonomy`
//! (`migrations/0183_capability_autonomy.sql`): `programme_id IS NULL` is the tenant-wide default
//! and a named `programme_id` is that programme's override. [`get_ceiling_tx`] resolves the
//! programme row first and falls back to the tenant row; [`set_ceiling_tx`] upserts one scope;
//! [`delete_ceiling_tx`] removes one.
//!
//! Every function is `_tx`: the caller has opened the tenant-scoped transaction, so the ceiling
//! write shares the handler's transaction. Every statement binds `tenant_id` explicitly; the
//! table's FORCE RLS is the backstop, not the only filter.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::capability::CapabilityStoreError;

/// The ceilings the `ceiling` column accepts, in ascending reach.
const CEILINGS: [&str; 4] = ["off", "assist", "approval", "automatic"];

/// The columns [`AutonomyRecord`] reads, in its field order.
const COLUMNS: &str = "id, capability_id, programme_id, ceiling, version, created_at, updated_at";

/// One `capability_autonomy` row.
#[derive(Clone, Debug, FromRow)]
pub struct AutonomyRecord {
    /// Row id.
    pub id: Uuid,
    /// The capability the ceiling governs.
    pub capability_id: Uuid,
    /// The programme this row overrides, or `None` for the tenant-wide default.
    pub programme_id: Option<Uuid>,
    /// `off` | `assist` | `approval` | `automatic`.
    pub ceiling: String,
    /// The optimistic version; every write increments it.
    pub version: i64,
    /// When the row was written.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// The ceiling in force for `(capability, programme)`: the programme's own row when one is named,
/// else the tenant-wide row (`programme_id IS NULL`).
pub async fn get_ceiling_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Uuid,
    programme_id: Option<Uuid>,
) -> Result<Option<AutonomyRecord>, CapabilityStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM capability_autonomy \
         WHERE tenant_id = $1 AND capability_id = $2 \
           AND programme_id IS NOT DISTINCT FROM $3"
    );
    let row: Option<AutonomyRecord> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(capability_id)
        .bind(programme_id)
        .fetch_optional(conn)
        .await?;
    Ok(row)
}

/// Upsert one scope's ceiling and increment its version.
///
/// When the scope already has a row and `expected_version` is `Some` and differs, nothing is
/// written and [`CapabilityStoreError::VersionMismatch`] is returned with the row's current
/// version. A first write inserts at version `1` regardless of `expected_version`; the guard
/// applies to an existing row only.
pub async fn set_ceiling_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Uuid,
    programme_id: Option<Uuid>,
    ceiling: &str,
    expected_version: Option<i64>,
) -> Result<AutonomyRecord, CapabilityStoreError> {
    if !CEILINGS.contains(&ceiling) {
        return Err(CapabilityStoreError::UnknownCeiling(ceiling.to_owned()));
    }
    // The FK cannot see RLS: resolve both parents inside this tenant before the write.
    let capability_present: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM capability WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(capability_id)
    .fetch_one(&mut *conn)
    .await?;
    if !capability_present {
        return Err(CapabilityStoreError::NotFound);
    }
    if let Some(programme) = programme_id {
        let programme_present: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM programme WHERE tenant_id = $1 AND id = $2)",
        )
        .bind(tenant.as_uuid())
        .bind(programme)
        .fetch_one(&mut *conn)
        .await?;
        if !programme_present {
            return Err(CapabilityStoreError::NotFound);
        }
    }
    let sql = format!(
        "INSERT INTO capability_autonomy \
             (tenant_id, capability_id, programme_id, ceiling, version) \
         VALUES ($1, $2, $3, $4, 1) \
         ON CONFLICT (tenant_id, capability_id, programme_id) DO UPDATE \
            SET ceiling = excluded.ceiling, \
                version = capability_autonomy.version + 1, \
                updated_at = now() \
          WHERE $5::bigint IS NULL OR capability_autonomy.version = $5 \
         RETURNING {COLUMNS}"
    );
    let row: Option<AutonomyRecord> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(capability_id)
        .bind(programme_id)
        .bind(ceiling)
        .bind(expected_version)
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(row) => Ok(row),
        None => {
            // The only reason no row comes back is the guarded `WHERE` refusing the update.
            let current = get_ceiling_tx(&mut *conn, tenant, capability_id, programme_id)
                .await?
                .ok_or(CapabilityStoreError::NotFound)?;
            Err(CapabilityStoreError::VersionMismatch {
                current: current.version,
            })
        }
    }
}

/// Remove one scope's ceiling. `true` when a row was deleted, `false` when the scope had none.
pub async fn delete_ceiling_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    capability_id: Uuid,
    programme_id: Option<Uuid>,
) -> Result<bool, CapabilityStoreError> {
    let result = sqlx::query(
        "DELETE FROM capability_autonomy \
         WHERE tenant_id = $1 AND capability_id = $2 \
           AND programme_id IS NOT DISTINCT FROM $3",
    )
    .bind(tenant.as_uuid())
    .bind(capability_id)
    .bind(programme_id)
    .execute(conn)
    .await?;
    Ok(result.rows_affected() > 0)
}
