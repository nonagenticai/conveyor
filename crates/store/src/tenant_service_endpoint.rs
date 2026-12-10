#![forbid(unsafe_code)]
//! The tenant's registered service destinations (conveyor#1725 P6, M5T tool-estate spec §5).
//!
//! One row per (tenant, service). The destination is ordinary configuration — a console may show
//! it — while the credential stays the sealed `<service>.token` secret and is never readable back.
//! Every function takes the caller's already-scoped connection plus the tenant it binds.
//!
//! `destination` returning `None` is a contract, not an empty answer: the caller falls through to
//! `CONVEYOR_EXTERNAL_<SERVICE>_URL` and then to a visible `unconfigured`; this read never invents
//! a default.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use sqlx::PgConnection;
use uuid::Uuid;

/// Why a registry read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ServiceEndpointStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// A destination this layer will not write: a tenant destination is never plaintext.
    ///
    /// The table's own check accepts `http` because the record the registry inherited holds an
    /// in-cluster plain-http row (#1991); this guard is the write rule that keeps every NEW
    /// destination https-only, so the widened constraint never becomes a widened surface.
    #[error("a service destination must be an https URL with no whitespace")]
    InvalidDestination,
}

/// One registered destination: the row behind a (tenant, service) pair.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ServiceEndpoint {
    /// The tenant that owns the row.
    pub tenant_id: Uuid,
    /// The vocabulary key (`inference`, `tts`, ...); never the legacy `llm` alias.
    pub service: String,
    /// The base URL the engine appends the service path to.
    pub destination_url: String,
    /// The closed provider settings registered with the destination; `None` means none
    /// (conveyor#2030, 0160).
    pub settings: Option<serde_json::Value>,
    /// The actor that last wrote the row, or `None` once that account is deleted.
    pub updated_by: Option<Uuid>,
    /// When the row was first registered.
    pub created_at: DateTime<Utc>,
    /// When the destination last changed.
    pub updated_at: DateTime<Utc>,
}

/// The destination registered for `service`, or `None` when the tenant registered none.
///
/// The caller falls back to the environment and refuses `unconfigured` when both are absent; the
/// store never invents a host.
pub async fn destination(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: &str,
) -> Result<Option<String>, ServiceEndpointStoreError> {
    let destination = sqlx::query_scalar::<_, String>(
        "SELECT destination_url FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = $2",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .fetch_optional(conn)
    .await?;
    Ok(destination)
}

/// The closed provider settings registered for `service`, or `None` when the tenant registered
/// none. Like [`destination`], this never invents a default.
pub async fn settings(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: &str,
) -> Result<Option<serde_json::Value>, ServiceEndpointStoreError> {
    let settings = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT settings FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = $2 AND settings IS NOT NULL",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .fetch_optional(conn)
    .await?;
    Ok(settings)
}

/// Every destination the tenant has registered, in service-key order.
pub async fn list(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<ServiceEndpoint>, ServiceEndpointStoreError> {
    let rows = sqlx::query_as::<_, ServiceEndpoint>(
        "SELECT tenant_id, service, destination_url, settings, updated_by, created_at, updated_at
           FROM tenant_service_endpoint
          WHERE tenant_id = $1
          ORDER BY service",
    )
    .bind(tenant.as_uuid())
    .fetch_all(conn)
    .await?;
    Ok(rows)
}

/// Register or replace one service destination, and optionally its provider settings.
///
/// `settings: None` leaves the stored settings untouched — the same contract the credential
/// keeps — so a destination change does not silently drop the provider configuration
/// (conveyor#2030).
pub async fn set_destination(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: &str,
    destination_url: &str,
    settings: Option<&serde_json::Value>,
    updated_by: Uuid,
) -> Result<ServiceEndpoint, ServiceEndpointStoreError> {
    // The table's check admits `http` for the row the migration carries over; a write must not
    // use that door, so the https rule lives here as well as at the action layer.
    let trimmed = destination_url.trim();
    if trimmed != destination_url
        || !trimmed.starts_with("https://")
        || trimmed["https://".len()..].trim().is_empty()
        || trimmed.chars().any(char::is_whitespace)
    {
        return Err(ServiceEndpointStoreError::InvalidDestination);
    }
    let row = sqlx::query_as::<_, ServiceEndpoint>(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url, settings, updated_by)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (tenant_id, service) DO UPDATE
            SET destination_url = excluded.destination_url,
                settings = COALESCE(excluded.settings, tenant_service_endpoint.settings),
                updated_by = excluded.updated_by,
                updated_at = now()
         RETURNING tenant_id, service, destination_url, settings, updated_by, created_at, updated_at",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .bind(destination_url)
    .bind(settings)
    .bind(updated_by)
    .fetch_one(conn)
    .await?;
    Ok(row)
}

/// Remove one service destination; `true` when a row was removed.
pub async fn delete_destination(
    conn: &mut PgConnection,
    tenant: TenantId,
    service: &str,
) -> Result<bool, ServiceEndpointStoreError> {
    let result =
        sqlx::query("DELETE FROM tenant_service_endpoint WHERE tenant_id = $1 AND service = $2")
            .bind(tenant.as_uuid())
            .bind(service)
            .execute(conn)
            .await?;
    Ok(result.rows_affected() > 0)
}
