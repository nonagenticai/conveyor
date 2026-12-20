#![forbid(unsafe_code)]
//! The capability domain vocabulary (#2377 P3a; conveyor#3147 C-U1): seven per-tenant default
//! domains and the actions a capability covers by pattern.
//!
//! The seven default codes are seeded lazily: [`ensure_capability_domains_tx`] inserts any of the
//! seven default rows a tenant is missing and returns the full set. A domain's label is editable
//! under an If-Match version; its `code` is identity and is never rewritten. The code set is a
//! default, not a closed vocabulary: tenants may add their own codes.
//!
//! Every function is `_tx` and takes the caller's connection, and every query filters
//! `tenant_id = $1` even though RLS is FORCE-enabled — the explicit predicate is the first line of
//! defence, the policy the second.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::capability::CapabilityStoreError;

/// The seven default domain codes and labels, in the order the schema seeds them (0232).
pub const DOMAIN_CODES: [(&str, &str); 7] = [
    ("strategy_architecture", "Strategy & architecture"),
    ("programme_benefits", "Programme & benefits"),
    ("organisation_governance", "Organisation & governance"),
    ("delivery_operations", "Delivery & operations"),
    ("market_content", "Market & content"),
    ("measurement_data", "Measurement & data"),
    ("platform_tools", "Platform & tools"),
];

/// A capability domain row as stored.
#[derive(Clone, Debug, FromRow)]
pub struct DomainRecord {
    /// The row id.
    pub id: Uuid,
    /// The stable code (`^[a-z][a-z0-9_]*$`).
    pub code: String,
    /// The display label.
    pub label: String,
    /// The optimistic-concurrency version.
    pub version: i64,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last change time.
    pub updated_at: DateTime<Utc>,
}

/// Ensure the seven default domains exist for `tenant`, then return all of the tenant's domains in
/// code order. Idempotent: an existing `(tenant_id, code)` row is left untouched.
pub async fn ensure_capability_domains_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<DomainRecord>, CapabilityStoreError> {
    for (code, label) in DOMAIN_CODES {
        sqlx::query(
            "INSERT INTO capability_domain (tenant_id, code, label)
             VALUES ($1, $2, $3)
             ON CONFLICT (tenant_id, code) DO NOTHING",
        )
        .bind(tenant.as_uuid())
        .bind(code)
        .bind(label)
        .execute(&mut *conn)
        .await?;
    }
    list_capability_domains_tx(conn, tenant).await
}

/// List the tenant's capability domains in code order.
pub async fn list_capability_domains_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<DomainRecord>, CapabilityStoreError> {
    let rows: Vec<DomainRecord> = sqlx::query_as(
        "SELECT id, code, label, version, created_at, updated_at
           FROM capability_domain
          WHERE tenant_id = $1
          ORDER BY code",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

/// Rename one domain under the caller's `If-Match` version. The code is identity and is not
/// editable; a blank label is refused before the column's CHECK would surface as a 500.
pub async fn update_capability_domain_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: i64,
    label: &str,
) -> Result<DomainRecord, CapabilityStoreError> {
    if label.trim().is_empty() {
        return Err(CapabilityStoreError::Blank("label"));
    }
    let row: Option<DomainRecord> = sqlx::query_as(
        "UPDATE capability_domain
            SET label = $4, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
         RETURNING id, code, label, version, created_at, updated_at",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(expected_version)
    .bind(label)
    .fetch_optional(&mut *conn)
    .await?;
    match row {
        Some(row) => Ok(row),
        None => {
            let current: Option<i64> = sqlx::query_scalar(
                "SELECT version FROM capability_domain WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
            match current {
                None => Err(CapabilityStoreError::NotFound),
                Some(current) => Err(CapabilityStoreError::VersionMismatch { current }),
            }
        }
    }
}

/// Resolve a domain code to its row id inside the tenant, or `None` when the tenant has no such
/// domain (the caller decides whether to ensure the vocabulary first).
pub async fn domain_id_for_code_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    code: &str,
) -> Result<Option<Uuid>, CapabilityStoreError> {
    let id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM capability_domain WHERE tenant_id = $1 AND code = $2")
            .bind(tenant.as_uuid())
            .bind(code)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(id)
}

/// Read one domain row by id inside the tenant.
pub async fn get_capability_domain_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<DomainRecord>, CapabilityStoreError> {
    let row: Option<DomainRecord> = sqlx::query_as(
        "SELECT id, code, label, version, created_at, updated_at
           FROM capability_domain
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row)
}

/// The tenant's fallback domain for a capability that names none: `organisation_governance` when
/// present, otherwise the tenant's first domain in code order (C-U1). `None` only when the tenant
/// has no domain rows at all.
pub async fn default_domain_id_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Option<Uuid>, CapabilityStoreError> {
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id
           FROM capability_domain
          WHERE tenant_id = $1
          ORDER BY (code = 'organisation_governance') DESC, code
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *conn)
    .await?;
    Ok(id)
}
