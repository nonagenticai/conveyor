//! SAFe 6.0's architectural runway and non-functional requirements (#1595 P9; SPEC_V2 §8.2
//! D79, proposed).
//!
//! A **non-functional requirement** is a measurable quality constraint on exactly one scope —
//! a programme, a project or a feature (an enabler is a `feature` row with `enabler_kind` set).
//! The quality attribute is the ISO/IEC 25010 product characteristic; target and measurement are
//! required, because an unmeasurable NFR is a wish. The enabler → architecture-artefact trace is
//! not a second table: it rides [`crate::trace_link`], which admits the `feature` and
//! `architecture_artifact` ends.
//!
//! Every query is a `_tx` function on the caller's scoped connection, and the named scope id is
//! resolved **in the caller's tenant before the write** — a single-column FK bypasses RLS, so a
//! foreign id would otherwise insert cleanly (CONTRACT §2). The module writes no event: the
//! action layer appends the one `nonfunctional_requirement.changed` row per mutation in the
//! same transaction.
//!
//! The list is unpaged: NFRs are a small tenant-owned register, like strategic themes.

use chrono::{DateTime, Utc};
use conveyor_domain::{TenantId, Version};
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

use crate::version_of;

/// The ISO/IEC 25010 product quality characteristics an NFR may carry.
pub const QUALITY_ATTRIBUTES: [&str; 8] = [
    "functional_suitability",
    "performance_efficiency",
    "compatibility",
    "usability",
    "reliability",
    "security",
    "maintainability",
    "portability",
];

/// The statuses an NFR may hold.
pub const NFR_STATUSES: [&str; 3] = ["proposed", "accepted", "retired"];

/// Why a non-functional-requirement read/write failed.
#[derive(Debug, thiserror::Error)]
pub enum RunwayStoreError {
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The row moved; the caller's `If-Match` precondition is stale.
    #[error("the row is at version {current}, not the expected version")]
    VersionMismatch {
        /// The version the row holds now.
        current: Version,
    },
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// One row of a static table must resolve in this tenant (a scope id, not user SQL).
async fn ensure_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    table: &'static str,
    id: Uuid,
    what: &'static str,
) -> Result<(), RunwayStoreError> {
    let sql = format!("SELECT EXISTS (SELECT 1 FROM {table} WHERE tenant_id = $1 AND id = $2)");
    let present: bool = sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    if present {
        Ok(())
    } else {
        Err(RunwayStoreError::NotFound(what))
    }
}

/// A non-functional requirement as the `nonfunctional_requirements.*` actions return it.
#[derive(Clone, Debug, PartialEq)]
pub struct NonfunctionalRequirementRecord {
    /// The row id.
    pub id: Uuid,
    /// The programme scope, when the NFR belongs to one.
    pub programme_id: Option<Uuid>,
    /// The project scope, when the NFR belongs to one.
    pub project_id: Option<Uuid>,
    /// The feature (enabler) scope, when the NFR belongs to one.
    pub feature_id: Option<Uuid>,
    /// The key, unique within the tenant.
    pub key: String,
    /// Display name.
    pub name: String,
    /// What the requirement constrains; empty when absent.
    pub description: String,
    /// One of [`QUALITY_ATTRIBUTES`].
    pub quality_attribute: String,
    /// The measurable target.
    pub target: String,
    /// How the target is measured.
    pub measurement: String,
    /// `proposed | accepted | retired`.
    pub status: String,
    /// Free metadata, read and written whole.
    pub meta: Value,
    /// The optimistic-concurrency version (`ETag`).
    pub version: Version,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

/// A non-functional requirement to create. Exactly one of the three scope ids is `Some`; the
/// action validates that, and the table's `nonfunctional_requirement_one_scope` check is the
/// raw-writer backstop.
#[derive(Clone, Debug)]
pub struct NewNonfunctionalRequirementRow {
    /// The programme scope.
    pub programme_id: Option<Uuid>,
    /// The project scope.
    pub project_id: Option<Uuid>,
    /// The feature (enabler) scope.
    pub feature_id: Option<Uuid>,
    /// The key, unique within the tenant.
    pub key: String,
    /// Display name.
    pub name: String,
    /// What the requirement constrains; empty when absent.
    pub description: String,
    /// One of [`QUALITY_ATTRIBUTES`].
    pub quality_attribute: String,
    /// The measurable target.
    pub target: String,
    /// How the target is measured.
    pub measurement: String,
    /// `proposed` when absent.
    pub status: Option<String>,
    /// Free metadata; `{}` when absent.
    pub meta: Value,
}

/// The editable fields of an NFR. `None` leaves the column unchanged; the scope ids and `key`
/// are identity, not editable fields.
#[derive(Clone, Debug, Default)]
pub struct NonfunctionalRequirementPatch {
    /// The new display name.
    pub name: Option<String>,
    /// The new description.
    pub description: Option<String>,
    /// The new quality attribute.
    pub quality_attribute: Option<String>,
    /// The new target.
    pub target: Option<String>,
    /// The new measurement.
    pub measurement: Option<String>,
    /// The new status.
    pub status: Option<String>,
    /// The new metadata.
    pub meta: Option<Value>,
}

/// The list's predicates; every field is optional and the set is `AND`ed.
#[derive(Clone, Debug, Default)]
pub struct NonfunctionalRequirementFilter {
    /// Only NFRs scoped to this programme.
    pub programme_id: Option<Uuid>,
    /// Only NFRs scoped to this project.
    pub project_id: Option<Uuid>,
    /// Only NFRs scoped to this feature.
    pub feature_id: Option<Uuid>,
    /// Only this quality attribute.
    pub quality_attribute: Option<String>,
    /// Only this status.
    pub status: Option<String>,
}

#[derive(Debug, sqlx::FromRow)]
struct NonfunctionalRequirementRow {
    id: Uuid,
    programme_id: Option<Uuid>,
    project_id: Option<Uuid>,
    feature_id: Option<Uuid>,
    key: String,
    name: String,
    description: String,
    quality_attribute: String,
    target: String,
    measurement: String,
    status: String,
    meta: Value,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<NonfunctionalRequirementRow> for NonfunctionalRequirementRecord {
    fn from(row: NonfunctionalRequirementRow) -> Self {
        Self {
            id: row.id,
            programme_id: row.programme_id,
            project_id: row.project_id,
            feature_id: row.feature_id,
            key: row.key,
            name: row.name,
            description: row.description,
            quality_attribute: row.quality_attribute,
            target: row.target,
            measurement: row.measurement,
            status: row.status,
            meta: row.meta,
            version: version_of(row.version),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const NONFUNCTIONAL_REQUIREMENT_COLUMNS: &str = "id, programme_id, project_id, feature_id, key, \
                                                 name, description, quality_attribute, target, \
                                                 measurement, status, meta, version, created_at, \
                                                 updated_at";

/// Resolve the one named scope in the caller's tenant.
async fn ensure_scope_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewNonfunctionalRequirementRow,
) -> Result<(), RunwayStoreError> {
    if let Some(id) = input.programme_id {
        ensure_exists_tx(conn, tenant, "programme", id, "programme").await?;
    }
    if let Some(id) = input.project_id {
        ensure_exists_tx(conn, tenant, "project", id, "project").await?;
    }
    if let Some(id) = input.feature_id {
        ensure_exists_tx(conn, tenant, "feature", id, "feature").await?;
    }
    Ok(())
}

/// Insert a non-functional requirement inside the caller's transaction.
pub async fn create_nonfunctional_requirement_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewNonfunctionalRequirementRow,
) -> Result<NonfunctionalRequirementRecord, RunwayStoreError> {
    ensure_scope_tx(conn, tenant, input).await?;
    let sql = format!(
        "INSERT INTO nonfunctional_requirement
            (tenant_id, programme_id, project_id, feature_id, key, name, description,
             quality_attribute, target, measurement, status, meta)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, coalesce($11, 'proposed'), $12)
         RETURNING {NONFUNCTIONAL_REQUIREMENT_COLUMNS}"
    );
    let row: NonfunctionalRequirementRow = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.programme_id)
        .bind(input.project_id)
        .bind(input.feature_id)
        .bind(&input.key)
        .bind(&input.name)
        .bind(&input.description)
        .bind(&input.quality_attribute)
        .bind(&input.target)
        .bind(&input.measurement)
        .bind(&input.status)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Read one non-functional requirement inside the caller's tenant; another tenant's id is
/// `None`.
pub async fn get_nonfunctional_requirement_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<NonfunctionalRequirementRecord>, RunwayStoreError> {
    let sql = format!(
        "SELECT {NONFUNCTIONAL_REQUIREMENT_COLUMNS} FROM nonfunctional_requirement
          WHERE tenant_id = $1 AND id = $2"
    );
    let row: Option<NonfunctionalRequirementRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Apply an edit guarded by `expected_version`, or write nothing.
pub async fn update_nonfunctional_requirement_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_version: Version,
    patch: &NonfunctionalRequirementPatch,
) -> Result<NonfunctionalRequirementRecord, RunwayStoreError> {
    let sql = format!(
        "SELECT {NONFUNCTIONAL_REQUIREMENT_COLUMNS} FROM nonfunctional_requirement
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<NonfunctionalRequirementRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let current: NonfunctionalRequirementRecord = row
        .ok_or(RunwayStoreError::NotFound("non-functional requirement"))?
        .into();
    if current.version != expected_version {
        return Err(RunwayStoreError::VersionMismatch {
            current: current.version,
        });
    }
    let sql = format!(
        "UPDATE nonfunctional_requirement
            SET name = COALESCE($3, name),
                description = COALESCE($4, description),
                quality_attribute = COALESCE($5, quality_attribute),
                target = COALESCE($6, target),
                measurement = COALESCE($7, measurement),
                status = COALESCE($8, status),
                meta = COALESCE($9, meta),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {NONFUNCTIONAL_REQUIREMENT_COLUMNS}"
    );
    let row: Option<NonfunctionalRequirementRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(patch.name.as_deref())
        .bind(patch.description.as_deref())
        .bind(patch.quality_attribute.as_deref())
        .bind(patch.target.as_deref())
        .bind(patch.measurement.as_deref())
        .bind(patch.status.as_deref())
        .bind(patch.meta.as_ref())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row
        .ok_or(RunwayStoreError::NotFound("non-functional requirement"))?
        .into())
}

/// Every non-functional requirement of the tenant, narrowed by the filter.
pub async fn list_nonfunctional_requirements_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    filter: &NonfunctionalRequirementFilter,
) -> Result<Vec<NonfunctionalRequirementRecord>, RunwayStoreError> {
    let sql = format!(
        "SELECT {NONFUNCTIONAL_REQUIREMENT_COLUMNS} FROM nonfunctional_requirement
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR programme_id = $2)
            AND ($3::uuid IS NULL OR project_id = $3)
            AND ($4::uuid IS NULL OR feature_id = $4)
            AND ($5::text IS NULL OR quality_attribute = $5)
            AND ($6::text IS NULL OR status = $6)
          ORDER BY key, id"
    );
    let rows: Vec<NonfunctionalRequirementRow> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(filter.programme_id)
        .bind(filter.project_id)
        .bind(filter.feature_id)
        .bind(filter.quality_attribute.as_deref())
        .bind(filter.status.as_deref())
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}
