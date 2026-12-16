//! Tenant schedulability: whether one tenant is provisioned and able to run its first job.
//!
//! This is a per-tenant content read, separate from `/health/ready`'s process-level components
//! (#2692): one tenant's missing catalogue must not pull every API pod out of service, and a
//! fresh worker heartbeat must not hide a tenant that has no catalogue to schedule against.

use conveyor_domain::TenantId;
use sqlx::PgPool;

use crate::schedule::missing_default_schedules;
use crate::scope::begin_scoped;

/// The tenant is missing one or more `DEFAULT_SCHEDULES` rows.
pub const GAP_DEFAULT_SCHEDULES: &str = "default_schedules";
/// The tenant has no published process catalogue.
pub const GAP_PROCESS_CATALOGUE: &str = "process_catalogue";
/// The tenant has no active prompt catalogue (process agents pin `prompt_ref = agent@1`).
pub const GAP_PROMPT_CATALOGUE: &str = "prompt_catalogue";

/// The readiness read of one tenant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantReadiness {
    /// The tenant's id.
    pub tenant_id: TenantId,
    /// The tenant's slug.
    pub slug: String,
    /// True when the tenant can schedule its first job: no gaps.
    pub schedulable: bool,
    /// The named gaps, in this order: default schedules, process catalogue, prompt catalogue.
    pub gaps: Vec<&'static str>,
}

/// Read whether `tenant` is schedulable: default schedules present, at least one published
/// process, at least one active prompt.
///
/// Returns `None` when the tenant row does not exist. The process and prompt reads run inside
/// the tenant's scoped transaction (RLS), so another tenant's rows are never visible.
pub async fn read(pool: &PgPool, tenant: TenantId) -> Result<Option<TenantReadiness>, sqlx::Error> {
    let slug: Option<String> = sqlx::query_scalar("SELECT slug FROM tenant WHERE id = $1")
        .bind(tenant.as_uuid())
        .fetch_optional(pool)
        .await?;
    let Some(slug) = slug else {
        return Ok(None);
    };

    let mut tx = begin_scoped(pool, tenant).await?;
    let has_process: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM process WHERE tenant_id = $1 AND status = 'published')",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await?;
    let has_prompt: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM prompt WHERE tenant_id = $1 AND status = 'active')",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    let mut gaps = Vec::new();
    if !missing_default_schedules(pool, tenant).await?.is_empty() {
        gaps.push(GAP_DEFAULT_SCHEDULES);
    }
    if !has_process {
        gaps.push(GAP_PROCESS_CATALOGUE);
    }
    if !has_prompt {
        gaps.push(GAP_PROMPT_CATALOGUE);
    }
    Ok(Some(TenantReadiness {
        tenant_id: tenant,
        slug,
        schedulable: gaps.is_empty(),
        gaps,
    }))
}
