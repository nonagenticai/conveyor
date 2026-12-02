//! Tenant erasure: the radius plan and the one irreversible transaction.
//!
//! Owner decision 2026-12-01 (conveyor#1209): the agent platform's erasure run calls this service
//! so an erased tenant leaves no licence record behind. The route is guarded by a dedicated realm
//! role (`tenant-erasure`), the plan hash makes the caller confirm the exact radius it was shown,
//! and the transaction is all-or-nothing.
//!
//! What is deleted, in FK order: the tenant's tokens (they cascade from `license`, deleted
//! explicitly so the count is reported), its licences, its dependency grants, its bundles, its app
//! grants, its BYO-mode rows, the subjects that hold no licence ANYWHERE once this tenant's rows are
//! gone (a subject can serve several tenants; only an orphan is removed), and finally the tenant
//! row itself. `tenant_owner` is never touched — an owner is shared between tenants.

use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Row};
use uuid::Uuid;

/// The radius a dry run reports and the execute re-measures under the plan hash.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ErasePlan {
    pub tenant_id: Uuid,
    pub name: String,
    pub archived: bool,
    pub licences: i64,
    /// Stored-active, unrevoked, not soft-deleted — the rows that make the tenant non-quiescent.
    pub active_licences: i64,
    pub tokens: i64,
    pub subjects: i64,
    pub grants: i64,
    pub bundles: i64,
    pub dependency_grants: i64,
    pub byo_modes: i64,
    /// sha256 over the tenant and every count, hex — the value the execute must echo back.
    pub plan_hash: String,
}

/// What the execute destroyed.
#[derive(Debug, Clone, serde::Serialize)]
pub struct EraseCounts {
    pub licences: i64,
    pub tokens: i64,
    pub subjects: i64,
    pub grants: i64,
    pub bundles: i64,
    pub dependency_grants: i64,
    pub byo_modes: i64,
}

/// The predicate the quiescence guard uses: a licence is live while it is stored-active, not
/// revoked and not soft-deleted — the same three-part rule as the user-licence routes.
const ACTIVE_LICENCE: &str =
    "l.status = 'active' AND l.revoked_at IS NULL AND l.deleted_at IS NULL";

/// One tenant's erase radius, or `None` when the tenant does not exist.
pub async fn plan(pool: &PgPool, tenant_id: Uuid) -> Result<Option<ErasePlan>, sqlx::Error> {
    let tenant = sqlx::query("SELECT id, name, archived_at FROM tenants WHERE id = $1")
        .bind(tenant_id)
        .fetch_optional(pool)
        .await?;
    let Some(row) = tenant else {
        return Ok(None);
    };
    let name: String = row.try_get("name")?;
    let archived_at: Option<DateTime<Utc>> = row.try_get("archived_at")?;

    let counts = sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT \
           (SELECT count(*) FROM license WHERE tenant_id = $1) AS licences, \
           (SELECT count(*) FROM license l WHERE l.tenant_id = $1 AND {ACTIVE_LICENCE}) AS active_licences, \
           (SELECT count(*) FROM token t JOIN license l ON l.id = t.license_id WHERE l.tenant_id = $1) AS tokens, \
           (SELECT count(*) FROM subject WHERE tenant_id = $1) AS subjects, \
           (SELECT count(*) FROM tenant_app_grant WHERE tenant_id = $1) AS grants, \
           (SELECT count(*) FROM tenant_bundle WHERE tenant_id = $1) AS bundles, \
           (SELECT count(*) FROM tenant_dependency_grant WHERE tenant_id = $1) AS dependency_grants, \
           (SELECT count(*) FROM tenant_app_byo_mode WHERE tenant_id = $1) AS byo_modes"
    )))
    .bind(tenant_id)
    .fetch_one(pool)
    .await?;

    let licences: i64 = counts.try_get("licences")?;
    let active_licences: i64 = counts.try_get("active_licences")?;
    let tokens: i64 = counts.try_get("tokens")?;
    let subjects: i64 = counts.try_get("subjects")?;
    let grants: i64 = counts.try_get("grants")?;
    let bundles: i64 = counts.try_get("bundles")?;
    let dependency_grants: i64 = counts.try_get("dependency_grants")?;
    let byo_modes: i64 = counts.try_get("byo_modes")?;

    let archived = archived_at.is_some();
    let plan_hash = hash(
        tenant_id,
        &name,
        archived,
        licences,
        active_licences,
        tokens,
        subjects,
        grants,
        bundles,
        dependency_grants,
        byo_modes,
    );
    Ok(Some(ErasePlan {
        tenant_id,
        name,
        archived,
        licences,
        active_licences,
        tokens,
        subjects,
        grants,
        bundles,
        dependency_grants,
        byo_modes,
        plan_hash,
    }))
}

/// `plan_hash` for a set of counts. Deterministic and order-independent of how the counts were
/// read; the execute recomputes it and refuses a mismatch (`plan_changed`).
#[allow(clippy::too_many_arguments)]
pub fn hash(
    tenant_id: Uuid,
    name: &str,
    archived: bool,
    licences: i64,
    active_licences: i64,
    tokens: i64,
    subjects: i64,
    grants: i64,
    bundles: i64,
    dependency_grants: i64,
    byo_modes: i64,
) -> String {
    let canonical = format!(
        "{tenant_id}|{name}|{archived}|{licences}|{active_licences}|{tokens}|{subjects}|{grants}|{bundles}|{dependency_grants}|{byo_modes}"
    );
    let digest = Sha256::digest(canonical.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Delete every row `plan` counted, in one transaction. The caller has already verified the
/// guards and the plan hash; a failure rolls the whole delete back (the tenant stays and a retry
/// recomputes the same plan).
pub async fn erase(pool: &PgPool, tenant_id: Uuid) -> Result<EraseCounts, sqlx::Error> {
    let mut tx = pool.begin().await?;

    let tokens = sqlx::query(
        "DELETE FROM token t USING license l \
         WHERE t.license_id = l.id AND l.tenant_id = $1",
    )
    .bind(tenant_id)
    .execute(&mut *tx)
    .await?
    .rows_affected() as i64;

    let licences = sqlx::query("DELETE FROM license WHERE tenant_id = $1")
        .bind(tenant_id)
        .execute(&mut *tx)
        .await?
        .rows_affected() as i64;

    let dependency_grants = sqlx::query("DELETE FROM tenant_dependency_grant WHERE tenant_id = $1")
        .bind(tenant_id)
        .execute(&mut *tx)
        .await?
        .rows_affected() as i64;

    let bundles = sqlx::query("DELETE FROM tenant_bundle WHERE tenant_id = $1")
        .bind(tenant_id)
        .execute(&mut *tx)
        .await?
        .rows_affected() as i64;

    let grants = sqlx::query("DELETE FROM tenant_app_grant WHERE tenant_id = $1")
        .bind(tenant_id)
        .execute(&mut *tx)
        .await?
        .rows_affected() as i64;

    let byo_modes = sqlx::query("DELETE FROM tenant_app_byo_mode WHERE tenant_id = $1")
        .bind(tenant_id)
        .execute(&mut *tx)
        .await?
        .rows_affected() as i64;

    // A subject survives while any OTHER tenant still holds one of its licences.
    let subjects = sqlx::query(
        "DELETE FROM subject s WHERE s.tenant_id = $1 \
         AND NOT EXISTS (SELECT 1 FROM license l WHERE l.subject_id = s.id)",
    )
    .bind(tenant_id)
    .execute(&mut *tx)
    .await?
    .rows_affected() as i64;

    // A subject survives while any OTHER tenant still holds one of its licences. It must not
    // keep pointing at the erased tenant: fk_subject_tenant is RESTRICT, and a subject shared
    // across tenants has no single tenant. Clear it after the archived licences are gone and
    // before the tenant row, in the same transaction.
    sqlx::query(
        "UPDATE subject SET tenant_id = NULL \
         WHERE tenant_id = $1 \
           AND EXISTS (SELECT 1 FROM license l WHERE l.subject_id = subject.id)",
    )
    .bind(tenant_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query("DELETE FROM tenants WHERE id = $1")
        .bind(tenant_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;
    Ok(EraseCounts {
        licences,
        tokens,
        subjects,
        grants,
        bundles,
        dependency_grants,
        byo_modes,
    })
}
