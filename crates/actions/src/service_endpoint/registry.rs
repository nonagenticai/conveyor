#![forbid(unsafe_code)]
//! The v2 `tenant_service_endpoint` rows (conveyor#3209 P1).
//!
//! The store module keeps its legacy read/write helpers for the prior release; this module owns
//! the v2 fields (`provider`, `api_format`, `model`, nullable `destination_url`) used by the
//! tenant-services API, the probe, and the model gateway. Every query is issued on the caller's
//! scoped connection so FORCE RLS keeps the tenant boundary.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::Value;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

/// One v2 registration row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct EndpointRecord {
    /// The tenant that owns the row.
    pub tenant_id: Uuid,
    /// The canonical service key.
    pub service: String,
    /// The registered base URL; nullable for a strata token-only override.
    pub destination_url: Option<String>,
    /// The registered provider label.
    pub provider: Option<String>,
    /// The registered API format.
    pub api_format: Option<String>,
    /// The registered model.
    pub model: Option<String>,
    /// The closed provider settings object.
    pub settings: Option<Value>,
    /// The actor that last wrote the row.
    pub updated_by: Option<Uuid>,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last update time.
    pub updated_at: DateTime<Utc>,
}

/// Read one registration row inside the caller's tenant scope.
pub async fn read_row(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: &str,
) -> Result<Option<EndpointRecord>, sqlx::Error> {
    sqlx::query_as::<_, EndpointRecord>(
        "SELECT tenant_id, service, destination_url, provider, api_format, model, \
                settings, updated_by, created_at, updated_at
           FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = $2",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .fetch_optional(conn)
    .await
}

/// Read one registration row in a short read transaction of its own.
pub async fn load_for_tenant(
    pool: &PgPool,
    tenant: TenantId,
    service: &str,
) -> Result<Option<EndpointRecord>, sqlx::Error> {
    let mut tx = store::begin_scoped(pool, tenant).await?;
    let row = read_row(&mut tx, tenant, service).await;
    let _ = tx.rollback().await;
    row
}

/// Every registration row for the tenant, ordered by service key.
pub async fn list_rows(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<EndpointRecord>, sqlx::Error> {
    sqlx::query_as::<_, EndpointRecord>(
        "SELECT tenant_id, service, destination_url, provider, api_format, model, \
                settings, updated_by, created_at, updated_at
           FROM tenant_service_endpoint
          WHERE tenant_id = $1
          ORDER BY service",
    )
    .bind(tenant.as_uuid())
    .fetch_all(conn)
    .await
}

/// The fields a write supplies; omitted `None` values preserve the stored member on conflict
/// unless `clear_destination_url` is set (a strata token-only override clears the stored
/// destination so the deployment URL is used).
#[derive(Clone, Copy, Debug)]
pub struct EndpointWrite<'a> {
    /// The destination URL (nullable for strata token-only rows).
    pub destination_url: Option<&'a str>,
    /// The provider label.
    pub provider: Option<&'a str>,
    /// The API format.
    pub api_format: Option<&'a str>,
    /// The model.
    pub model: Option<&'a str>,
    /// The closed settings object.
    pub settings: Option<&'a Value>,
    /// Explicitly clear the stored destination URL (strata token-only PUT).
    pub clear_destination_url: bool,
}

/// Insert or update one registration row.
pub async fn upsert_row(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: &str,
    write: EndpointWrite<'_>,
    updated_by: Option<Uuid>,
) -> Result<EndpointRecord, sqlx::Error> {
    sqlx::query_as::<_, EndpointRecord>(
        "INSERT INTO tenant_service_endpoint
            (tenant_id, service, destination_url, provider, api_format, model, settings, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         ON CONFLICT (tenant_id, service) DO UPDATE
            SET destination_url = CASE WHEN $9::bool THEN NULL
                                       ELSE COALESCE(excluded.destination_url,
                                                     tenant_service_endpoint.destination_url)
                                  END,
                provider = COALESCE(excluded.provider, tenant_service_endpoint.provider),
                api_format = COALESCE(excluded.api_format, tenant_service_endpoint.api_format),
                model = COALESCE(excluded.model, tenant_service_endpoint.model),
                settings = COALESCE(excluded.settings, tenant_service_endpoint.settings),
                updated_by = COALESCE(excluded.updated_by, tenant_service_endpoint.updated_by),
                updated_at = now()
         RETURNING tenant_id, service, destination_url, provider, api_format, model,
                   settings, updated_by, created_at, updated_at",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .bind(write.destination_url)
    .bind(write.provider)
    .bind(write.api_format)
    .bind(write.model)
    .bind(write.settings)
    .bind(updated_by)
    .bind(write.clear_destination_url)
    .fetch_one(conn)
    .await
}

/// Delete one registration row; `true` when a row was removed.
pub async fn delete_row(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: &str,
) -> Result<bool, sqlx::Error> {
    let result =
        sqlx::query("DELETE FROM tenant_service_endpoint WHERE tenant_id = $1 AND service = $2")
            .bind(tenant.as_uuid())
            .bind(service)
            .execute(conn)
            .await?;
    Ok(result.rows_affected() > 0)
}
