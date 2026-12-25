#![forbid(unsafe_code)]
//! Master data: the master entity register, the source-of-truth matrix and the cross-system
//! identity crosswalk (conveyor#2784, H2-D1/H2-D2).
//!
//! `master_entity` and `source_of_truth_matrix` are global reference metadata (no tenant_id, no
//! RLS, like `gate_kind`); the caller's transaction is already tenant-scoped for the crosswalk.
//! `identity_crosswalk` is tenant-scoped with FORCE RLS, so the read and the write pin
//! `tenant_id` as well as letting the policy enforce it.
//!
//! A crosswalk entry is a **pinned reference**, never a copy of another system's row: the table
//! has no payload column and [`SetCrosswalk`] carries no payload field. The write enforces the
//! closed vocabularies and the `identity_crosswalk_approval` / `identity_crosswalk_merge_approval`
//! CHECK states here so a bad state is a typed refusal, not a database error.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use sqlx::{AssertSqlSafe, PgConnection};

/// The external systems a crosswalk entry may name (mirrors the CHECK in migration 0206).
pub const CROSSWALK_SYSTEMS: [&str; 5] = [
    "strata",
    "inference_router",
    "licensing",
    "github",
    "kubernetes",
];

/// The deterministic match rules a crosswalk entry may use and the one system each belongs to
/// (mirrors `docs/design/architecture/master-data.json` and the CHECK in migration 0206).
pub const CROSSWALK_MATCH_RULES: [(&str, &str); 8] = [
    ("strata", "pinned_reference"),
    ("strata", "exact_id"),
    ("strata", "content_hash"),
    ("inference_router", "provider_model_ref"),
    ("licensing", "licence_tenant_id"),
    ("licensing", "slug"),
    ("github", "repo_issue_ref"),
    ("kubernetes", "namespace_job_name"),
];

/// The identity crosswalk store's failures.
#[derive(Debug, thiserror::Error)]
pub enum MasterDataStoreError {
    /// The entry names a master entity absent from `master_entity`.
    #[error("master entity {0:?} is not in the master entity register")]
    UnknownEntity(String),
    /// The row violates a closed vocabulary, the CHECK states or the pinned-reference rule.
    #[error("{detail}")]
    Invalid {
        /// The input member that was refused.
        field: &'static str,
        /// What was wrong.
        detail: String,
    },
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// The fields `data.crosswalk_set` writes to one identity crosswalk entry.
///
/// Deliberately carries no external-row payload: a crosswalk entry is a pinned reference
/// (`(entity, record_id) ↔ (system, external_id)`), the table has no payload column and the
/// action input is closed (`deny_unknown_fields`), so a copied row is refused before SQL.
pub struct SetCrosswalk<'a> {
    /// The master entity (must exist in `master_entity`).
    pub entity: &'a str,
    /// The record ref inside the entity.
    pub record_id: &'a str,
    /// The external system.
    pub system: &'a str,
    /// The external identity.
    pub external_id: &'a str,
    /// The pinned source of the reference.
    pub source: &'a str,
    /// The deterministic match rule declared for the system.
    pub match_rule: &'a str,
    /// `pending | approved | rejected`.
    pub approval_state: &'a str,
    /// Who approved the entry; present exactly when `approval_state = approved`.
    pub approved_by: Option<&'a str>,
    /// When the entry was approved; present exactly when `approval_state = approved`.
    pub approved_at: Option<DateTime<Utc>>,
    /// The canonical record ref this entry was merged into; requires an approved entry.
    pub merged_into: Option<&'a str>,
}

fn invalid(field: &'static str, detail: impl Into<String>) -> MasterDataStoreError {
    MasterDataStoreError::Invalid {
        field,
        detail: detail.into(),
    }
}

fn validate_crosswalk(new: &SetCrosswalk<'_>) -> Result<(), MasterDataStoreError> {
    for (field, value) in [
        ("entity", new.entity),
        ("record_id", new.record_id),
        ("system", new.system),
        ("external_id", new.external_id),
        ("source", new.source),
        ("match_rule", new.match_rule),
    ] {
        if value.trim().is_empty() {
            return Err(invalid(field, format!("{field} must not be empty")));
        }
    }
    if !CROSSWALK_SYSTEMS.contains(&new.system) {
        return Err(invalid(
            "system",
            format!(
                "unknown crosswalk system {:?}; expected one of {}",
                new.system,
                CROSSWALK_SYSTEMS.join(", ")
            ),
        ));
    }
    if !CROSSWALK_MATCH_RULES
        .iter()
        .any(|(system, rule)| *system == new.system && *rule == new.match_rule)
    {
        return Err(invalid(
            "match_rule",
            format!(
                "match_rule {:?} is not a deterministic rule declared for system {:?}",
                new.match_rule, new.system
            ),
        ));
    }
    match new.approval_state {
        "approved" => {
            if new.approved_by.is_none() {
                return Err(invalid(
                    "approved_by",
                    "an approved crosswalk entry requires approved_by and approved_at",
                ));
            }
            if new.approved_at.is_none() {
                return Err(invalid(
                    "approved_at",
                    "an approved crosswalk entry requires approved_by and approved_at",
                ));
            }
            if let Some(target) = new.merged_into {
                let target = target.trim();
                if target.is_empty() {
                    return Err(invalid("merged_into", "merged_into must not be empty"));
                }
                if target == new.record_id.trim() {
                    return Err(invalid(
                        "merged_into",
                        "a crosswalk entry cannot merge a record into itself",
                    ));
                }
            }
        }
        "pending" | "rejected" => {
            if new.approved_by.is_some() || new.approved_at.is_some() {
                let field = if new.approved_by.is_some() {
                    "approved_by"
                } else {
                    "approved_at"
                };
                return Err(invalid(
                    field,
                    "approved_by and approved_at are only recorded when approval_state is approved",
                ));
            }
            if new.merged_into.is_some() {
                return Err(invalid(
                    "merged_into",
                    "a merge requires an approved crosswalk entry with a recorded approval",
                ));
            }
        }
        other => {
            return Err(invalid(
                "approval_state",
                format!(
                    "approval_state must be one of pending, approved or rejected, not {other:?}"
                ),
            ));
        }
    }
    Ok(())
}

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

/// One crosswalk entry of the tenant by its unique key, when it exists.
pub async fn get_crosswalk_entry_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    entity: &str,
    record_id: &str,
    system: &str,
) -> Result<Option<CrosswalkRecord>, sqlx::Error> {
    let sql = "SELECT entity, record_id, system, external_id, source, match_rule, \
                      approval_state, approved_by, approved_at, merged_into \
                 FROM identity_crosswalk \
                WHERE tenant_id = $1 \
                  AND entity = $2 \
                  AND record_id = $3 \
                  AND system = $4";
    sqlx::query_as::<_, CrosswalkRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(entity)
        .bind(record_id)
        .bind(system)
        .fetch_optional(&mut *conn)
        .await
}

/// Insert or replace the tenant's crosswalk entry for `(entity, record_id, system)`.
///
/// Validates the closed vocabularies, the match-rule/system pair, the approval and merge CHECK
/// states and the `master_entity` FK before the upsert, so a refusal is typed rather than a
/// database error. The row is a pinned reference only: no payload is accepted or stored.
pub async fn set_crosswalk_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: SetCrosswalk<'_>,
) -> Result<CrosswalkRecord, MasterDataStoreError> {
    validate_crosswalk(&new)?;
    let entity_known: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM master_entity WHERE entity = $1)")
            .bind(new.entity)
            .fetch_one(&mut *conn)
            .await
            .map_err(MasterDataStoreError::Database)?;
    if !entity_known {
        return Err(MasterDataStoreError::UnknownEntity(new.entity.to_owned()));
    }
    let sql = "INSERT INTO identity_crosswalk \
                   (tenant_id, entity, record_id, system, external_id, source, match_rule, \
                    approval_state, approved_by, approved_at, merged_into) \
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) \
               ON CONFLICT (tenant_id, entity, record_id, system) DO UPDATE SET \
                   external_id = EXCLUDED.external_id, \
                   source = EXCLUDED.source, \
                   match_rule = EXCLUDED.match_rule, \
                   approval_state = EXCLUDED.approval_state, \
                   approved_by = EXCLUDED.approved_by, \
                   approved_at = EXCLUDED.approved_at, \
                   merged_into = EXCLUDED.merged_into, \
                   updated_at = now() \
               RETURNING entity, record_id, system, external_id, source, match_rule, \
                         approval_state, approved_by, approved_at, merged_into";
    sqlx::query_as::<_, CrosswalkRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.entity)
        .bind(new.record_id)
        .bind(new.system)
        .bind(new.external_id)
        .bind(new.source)
        .bind(new.match_rule)
        .bind(new.approval_state)
        .bind(new.approved_by)
        .bind(new.approved_at)
        .bind(new.merged_into)
        .fetch_one(&mut *conn)
        .await
        .map_err(MasterDataStoreError::Database)
}
