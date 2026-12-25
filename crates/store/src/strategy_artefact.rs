#![forbid(unsafe_code)]
//! WP-IGC — GTM strategy artefact store (migration 0259).
//!
//! A strategy artefact is one governed, versioned record per (strategy set, category) over the
//! seven strategic output-standard categories seeded 2026-12-22. The authored content is the
//! existing governed `document` row linked by `document_id`; this module stores the record
//! metadata (`title`, `structure`, `version`) and the claim links, and never duplicates the
//! document store. Every query binds `tenant_id` explicitly beside the FORCE-RLS policy.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// The seven strategic-architecture output-standard categories (seeded 2026-12-22, templates
/// only). The migration's `CHECK` lists the same seven values.
pub const STRATEGIC_ARTEFACT_CATEGORIES: [&str; 7] = [
    "business-model-canvas",
    "target-operating-model",
    "go-to-market",
    "three-horizon-planning",
    "enterprise-continuum",
    "swot-balanced-scorecard",
    "strategic-workshop-sequence",
];

/// Whether `category` is one of the seven strategic artefact categories.
pub fn is_strategic_artefact_category(category: &str) -> bool {
    STRATEGIC_ARTEFACT_CATEGORIES.contains(&category)
}

/// Why a strategy artefact write did not land.
#[derive(Debug, thiserror::Error)]
pub enum StrategyArtefactStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// One artefact per (strategy set, category) already exists
    /// (`strategy_artefact_tenant_set_category_key`).
    #[error("this strategy artefact category already exists on the strategy set")]
    CategoryConflict,
}

fn constraint_is(error: &sqlx::Error, constraint: &str) -> bool {
    error
        .as_database_error()
        .and_then(|database| database.constraint())
        .is_some_and(|name| name == constraint)
}

/// One `strategy_artefact` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct StrategyArtefactRecord {
    /// Row id.
    pub id: Uuid,
    /// The owning strategy set.
    pub strategy_set_id: Uuid,
    /// One of the seven strategic categories.
    pub category: String,
    /// Display title.
    pub title: String,
    /// The governed document carrying the authored content.
    pub document_id: Uuid,
    /// Structured artefact metadata/entries (JSON object).
    pub structure: Value,
    /// Monotonic version, incremented on every update.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// An artefact to insert.
#[derive(Clone, Debug)]
pub struct NewStrategyArtefact<'a> {
    /// The pre-minted row id (also carried in the governed document's metadata).
    pub id: Uuid,
    /// The owning strategy set.
    pub strategy_set_id: Uuid,
    /// One of the seven strategic categories.
    pub category: &'a str,
    /// Display title.
    pub title: &'a str,
    /// The governed document.
    pub document_id: Uuid,
    /// Structured metadata/entries.
    pub structure: &'a Value,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const ARTEFACT_COLUMNS: &str = "id, strategy_set_id, category, title, document_id, structure, \
                                version, created_at, updated_at";

/// Insert one strategy artefact; one record per (strategy set, category).
pub async fn insert_artefact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewStrategyArtefact<'_>,
) -> Result<StrategyArtefactRecord, StrategyArtefactStoreError> {
    let sql = format!(
        "INSERT INTO strategy_artefact
             (id, tenant_id, strategy_set_id, category, title, document_id, structure,
              created_by, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $8)
         RETURNING {ARTEFACT_COLUMNS}"
    );
    sqlx::query_as::<_, StrategyArtefactRecord>(AssertSqlSafe(sql))
        .bind(new.id)
        .bind(tenant.as_uuid())
        .bind(new.strategy_set_id)
        .bind(new.category)
        .bind(new.title)
        .bind(new.document_id)
        .bind(new.structure)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "strategy_artefact_tenant_set_category_key") {
                StrategyArtefactStoreError::CategoryConflict
            } else {
                StrategyArtefactStoreError::Database(error)
            }
        })
}

/// Read one strategy artefact in the caller's tenant.
pub async fn get_artefact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<StrategyArtefactRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {ARTEFACT_COLUMNS} FROM strategy_artefact WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as::<_, StrategyArtefactRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// Read the artefact of one (strategy set, category) in the caller's tenant.
pub async fn get_artefact_by_category_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    strategy_set_id: Uuid,
    category: &str,
) -> Result<Option<StrategyArtefactRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {ARTEFACT_COLUMNS} FROM strategy_artefact
          WHERE tenant_id = $1 AND strategy_set_id = $2 AND category = $3"
    );
    sqlx::query_as::<_, StrategyArtefactRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(strategy_set_id)
        .bind(category)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of strategy artefacts in the caller's tenant, newest first, optionally filtered by
/// strategy set and category.
pub async fn list_artefacts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    strategy_set_id: Option<Uuid>,
    category: Option<&str>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<StrategyArtefactRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {ARTEFACT_COLUMNS} FROM strategy_artefact
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR strategy_set_id = $2)
            AND ($3::text IS NULL OR category = $3)
            AND ($4::timestamptz IS NULL
                 OR (created_at, id) < ($4::timestamptz, $5::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $6"
    );
    let (cursor_at, cursor_id) = match cursor {
        Some((at, id)) => (Some(at), Some(id)),
        None => (None, None),
    };
    sqlx::query_as::<_, StrategyArtefactRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(strategy_set_id)
        .bind(category)
        .bind(cursor_at)
        .bind(cursor_id)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// Update one strategy artefact in the caller's tenant and bump its version.
pub async fn update_artefact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    title: &str,
    structure: &Value,
    updated_by: Option<Uuid>,
) -> Result<Option<StrategyArtefactRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE strategy_artefact
            SET title = $3, structure = $4, updated_by = $5,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {ARTEFACT_COLUMNS}"
    );
    sqlx::query_as::<_, StrategyArtefactRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(title)
        .bind(structure)
        .bind(updated_by)
        .fetch_optional(&mut *conn)
        .await
}

// ── strategy_artefact_claim ───────────────────────────────────────────────────────────────

/// Link one strategy claim to a strategy artefact.
pub async fn insert_artefact_claim_link_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    artefact_id: Uuid,
    claim_id: Uuid,
    created_by: Option<Uuid>,
) -> Result<(), StrategyArtefactStoreError> {
    sqlx::query(
        "INSERT INTO strategy_artefact_claim
             (tenant_id, artefact_id, claim_id, created_by)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(tenant.as_uuid())
    .bind(artefact_id)
    .bind(claim_id)
    .bind(created_by)
    .execute(&mut *conn)
    .await
    .map_err(|error| {
        if constraint_is(&error, "strategy_artefact_claim_tenant_artefact_claim_key") {
            StrategyArtefactStoreError::CategoryConflict
        } else {
            StrategyArtefactStoreError::Database(error)
        }
    })?;
    Ok(())
}

/// Remove every claim link of one strategy artefact (the action layer replaces the set).
pub async fn delete_artefact_claim_links_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    artefact_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM strategy_artefact_claim WHERE tenant_id = $1 AND artefact_id = $2")
        .bind(tenant.as_uuid())
        .bind(artefact_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// The claim ids linked to one strategy artefact in the caller's tenant, in link order.
pub async fn list_artefact_claim_ids_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    artefact_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT claim_id FROM strategy_artefact_claim
          WHERE tenant_id = $1 AND artefact_id = $2
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(artefact_id)
    .fetch_all(&mut *conn)
    .await
}
