#![forbid(unsafe_code)]
//! The tenant's one work-package memory store in `strata_rag`: resolved through
//! `tenant_memory_store` under a per-tenant advisory lock, created on first use, and adopted
//! when a pre-existing parentless leaf is already present.

use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::memory::MemoryStoreError;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::strata::{Strata, StrataError};

/// Why the tenant memory store could not be resolved.
#[derive(Debug, thiserror::Error)]
pub enum MemoryStoreResolveError {
    /// The local store read/write failed.
    #[error(transparent)]
    Memory(#[from] MemoryStoreError),
    /// The upstream store listing/creation failed.
    #[error(transparent)]
    Strata(#[from] StrataError),
}

/// Resolve the tenant's one memory store.
///
/// The id is cached in `tenant_memory_store`. On a miss the per-tenant advisory lock is taken,
/// the cache is re-read, an existing parentless `leaf` is adopted, and (only when
/// `create_if_missing`) a new root leaf is created. Two concurrent callers therefore never
/// create two root leaves and the winner writes the single mapping row.
pub async fn resolve_memory_store(
    conn: &mut PgConnection,
    client: &Strata,
    token: &str,
    tenant: TenantId,
    create_if_missing: bool,
) -> Result<Option<Uuid>, MemoryStoreResolveError> {
    if let Some(store_id) = store::memory::tenant_memory_store_tx(&mut *conn, tenant).await? {
        return Ok(Some(store_id));
    }
    store::memory::lock_memory_store_tx(&mut *conn, tenant).await?;
    if let Some(store_id) = store::memory::tenant_memory_store_tx(&mut *conn, tenant).await? {
        return Ok(Some(store_id));
    }
    let stores = client.stores(token, tenant).await?;
    if let Some(existing) = stores
        .iter()
        .find(|store| store.parent_id.is_none() && store.kind == "leaf")
    {
        let store_id =
            store::memory::set_tenant_memory_store_tx(&mut *conn, tenant, existing.id).await?;
        return Ok(Some(store_id));
    }
    if !create_if_missing {
        return Ok(None);
    }
    let created = client
        .create_root_store(token, tenant, "conveyor-memory")
        .await?;
    let store_id = store::memory::set_tenant_memory_store_tx(&mut *conn, tenant, created).await?;
    Ok(Some(store_id))
}
