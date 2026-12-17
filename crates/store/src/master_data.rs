#![forbid(unsafe_code)]
//! Master data reads: the master entity register, the source-of-truth matrix and the
//! cross-system identity crosswalk (conveyor#2784, H2-D1/H2-D2).
//!
//! `master_entity` and `source_of_truth_matrix` are global reference metadata (no tenant_id, no
//! RLS, like `gate_kind`); the caller's transaction is already tenant-scoped for the crosswalk.
//! `identity_crosswalk` is tenant-scoped with FORCE RLS, so the read pins `tenant_id` as well as
//! letting the policy enforce it.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use sqlx::{AssertSqlSafe, PgConnection};

/// One `master_entity` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct MasterEntityRecord {
    /// Stable entity name.
    pub entity: String,
    /// Entity family.
    pub family: String,
    /// Record table holding the entity.
    pub record_table: String,
    /// Column carrying the canonical key.
    pub canonical_key: String,
    /// Column list carrying the natural key.
    pub natural_key: String,
    /// The single system of record.
    pub system_of_record: String,
    /// The accountable owner.
    pub owner: String,
    /// Authored description.
    pub description: String,
}

/// One `source_of_truth_matrix` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SourceOfTruthRecord {
    /// The ownership concern.
    pub concern: String,
    /// The master entity this row governs, when it names one.
    pub entity: Option<String>,
    /// The system of record for this concern.
    pub system_of_record: String,
    /// Who consumes the record.
    pub consumer: String,
}

/// One `identity_crosswalk` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CrosswalkRecord {
    /// The master entity.
    pub entity: String,
    /// The record ref inside the entity.
    pub record_id: String,
    /// The external system.
    pub system: String,
    /// The external identity.
    pub external_id: String,
    /// The pinned source of the reference.
    pub source: String,
    /// The deterministic match rule that produced it.
    pub match_rule: String,
    /// `pending | approved | rejected`.
    pub approval_state: String,
    /// Who approved the entry, when approved.
    pub approved_by: Option<String>,
    /// When the entry was approved, when approved.
    pub approved_at: Option<DateTime<Utc>>,
    /// The canonical record ref this entry was merged into, when merged.
    pub merged_into: Option<String>,
}

/// Every master entity register row, ordered by entity.
pub async fn list_master_entities_tx(
    conn: &mut PgConnection,
) -> Result<Vec<MasterEntityRecord>, sqlx::Error> {
    let sql = "SELECT entity, family, record_table, canonical_key, natural_key, \
                      system_of_record, owner, description \
                 FROM master_entity \
                ORDER BY entity ASC";
    sqlx::query_as::<_, MasterEntityRecord>(AssertSqlSafe(sql))
        .fetch_all(&mut *conn)
        .await
}

/// Every source-of-truth matrix row, ordered by concern.
pub async fn list_source_of_truth_tx(
    conn: &mut PgConnection,
) -> Result<Vec<SourceOfTruthRecord>, sqlx::Error> {
    let sql = "SELECT concern, entity, system_of_record, consumer \
                 FROM source_of_truth_matrix \
                ORDER BY concern ASC";
    sqlx::query_as::<_, SourceOfTruthRecord>(AssertSqlSafe(sql))
        .fetch_all(&mut *conn)
        .await
}

/// The tenant's crosswalk entries, narrowed by the optional filters.
pub async fn list_crosswalk_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    entity: Option<&str>,
    record_id: Option<&str>,
    system: Option<&str>,
) -> Result<Vec<CrosswalkRecord>, sqlx::Error> {
    let sql = "SELECT entity, record_id, system, external_id, source, match_rule, \
                      approval_state, approved_by, approved_at, merged_into \
                 FROM identity_crosswalk \
                WHERE tenant_id = $1 \
                  AND ($2::text IS NULL OR entity = $2) \
                  AND ($3::text IS NULL OR record_id = $3) \
                  AND ($4::text IS NULL OR system = $4) \
                ORDER BY entity ASC, record_id ASC, system ASC, external_id ASC";
    sqlx::query_as::<_, CrosswalkRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(entity)
        .bind(record_id)
        .bind(system)
        .fetch_all(&mut *conn)
        .await
}
