//! R15-D of the research capability (docs/plans/research-capability/README.md §4.7; PLAN.md
//! § R15-D; tracking issue #3423): the ordinary (non-canonical) legal guideline registry.
//!
//! An ordinary guideline is a published guideline document indexed for legal research: title,
//! issuer, jurisdiction, authority type, optional publication year, anchored to a `document`
//! or a `research_source` row. It is **ordinary-source metadata only** — the table's
//! `canonicity` column is pinned to `ordinary`, and the canonical regulatory model
//! (`research_normative_work`, `research_normative_edition`, `research_recommendation`,
//! `research_regulatory_provision`, `research_regulatory_effect`, `research_mapping`) stays
//! behind the regulatory ADR and the denylist (`crate::research_denylist`).
//!
//! The table is append-only (the runtime grants revoke UPDATE/DELETE and the 0262 trigger
//! refuses them), tenant-scoped with forced RLS, and every query binds `tenant_id` explicitly.

use crate::research_bitemporal::BitemporalInterval;
use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// The only canonicity an ordinary guideline registry row carries.
pub const ORDINARY_CANONICITY: &str = "ordinary";

/// Why a guideline registry read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchGuidelineStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the registry model refuses.
    #[error("research_guideline_invalid: {0}")]
    Invalid(&'static str),
}

/// One `research_guideline` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchGuidelineRow {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the entry is anchored to.
    pub protocol_version_id: Uuid,
    /// The immutable document the guideline is stored in, when named.
    pub document_id: Option<Uuid>,
    /// The bibliographic research source, when named.
    pub research_source_id: Option<Uuid>,
    /// The guideline's title.
    pub title: String,
    /// The issuing body.
    pub issuer: String,
    /// The jurisdiction (validated against the pinned profile's vocabulary by the action).
    pub jurisdiction: String,
    /// The authority type (`statute | regulation | guideline | case_law | secondary`).
    pub authority_type: String,
    /// The publication year, when known.
    pub published_year: Option<i32>,
    /// Always `ordinary`: the registry is not the canonical regulatory model.
    pub canonicity: String,
    /// Free metadata (a JSON object).
    pub meta: Value,
    /// The registering actor.
    pub created_by: Option<Uuid>,
    /// Registration instant.
    pub created_at: DateTime<Utc>,
    /// Start of the valid-time interval (`[valid_from, valid_to)`, R20-N).
    pub valid_from: DateTime<Utc>,
    /// End of the valid-time interval, when closed (R20-N).
    pub valid_to: Option<DateTime<Utc>>,
    /// Start of the knowledge-time interval (`[known_from, known_to)`, R20-N).
    pub known_from: DateTime<Utc>,
    /// End of the knowledge-time interval, when closed (R20-N).
    pub known_to: Option<DateTime<Utc>>,
}

/// One guideline entry to register.
#[derive(Clone, Debug)]
pub struct NewResearchGuideline {
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version of the project's protocol.
    pub protocol_version_id: Uuid,
    /// The immutable document the guideline is stored in, when named.
    pub document_id: Option<Uuid>,
    /// The bibliographic research source, when named.
    pub research_source_id: Option<Uuid>,
    /// The guideline's title.
    pub title: String,
    /// The issuing body.
    pub issuer: String,
    /// The jurisdiction.
    pub jurisdiction: String,
    /// The authority type (empty when not recorded).
    pub authority_type: String,
    /// The publication year, when known.
    pub published_year: Option<i32>,
    /// Free metadata (a JSON object).
    pub meta: Value,
    /// The registering actor.
    pub created_by: Option<Uuid>,
    /// The bitemporal interval the assertion is recorded under (`R20-N`).
    pub bitemporal: BitemporalInterval,
}

const GUIDELINE_COLUMNS: &str = "id, project_id, protocol_version_id, document_id, \
                                 research_source_id, title, issuer, jurisdiction, authority_type, \
                                 published_year, canonicity, meta, created_by, created_at, \
                                 valid_from, valid_to, known_from, known_to";

/// Register one ordinary guideline entry in the caller's tenant.
///
/// The protocol version must belong to the project's own protocol (a version of another
/// project is refused), the entry must anchor to at least one of a `document` or a
/// `research_source` that exists in this tenant, and the title, issuer and jurisdiction must
/// not be empty. The canonicity is always `ordinary`.
pub async fn guideline_register_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewResearchGuideline,
) -> Result<ResearchGuidelineRow, ResearchGuidelineStoreError> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(ResearchGuidelineStoreError::Invalid(
            "title must not be empty",
        ));
    }
    let issuer = input.issuer.trim();
    if issuer.is_empty() {
        return Err(ResearchGuidelineStoreError::Invalid(
            "issuer must not be empty",
        ));
    }
    let jurisdiction = input.jurisdiction.trim();
    if jurisdiction.is_empty() {
        return Err(ResearchGuidelineStoreError::Invalid(
            "jurisdiction must not be empty",
        ));
    }
    if input.document_id.is_none() && input.research_source_id.is_none() {
        return Err(ResearchGuidelineStoreError::Invalid(
            "a guideline anchors to a document_id or a research_source_id",
        ));
    }
    if let Some(year) = input.published_year
        && !(1000..=9999).contains(&year)
    {
        return Err(ResearchGuidelineStoreError::Invalid(
            "published_year must be a four-digit year",
        ));
    }
    if !input.meta.is_object() {
        return Err(ResearchGuidelineStoreError::Invalid(
            "meta must be a JSON object",
        ));
    }
    let project_exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(input.project_id)
            .fetch_optional(&mut *conn)
            .await?;
    if project_exists.is_none() {
        return Err(ResearchGuidelineStoreError::NotFound("project"));
    }
    let version_project: Option<Option<Uuid>> = sqlx::query_scalar(
        "SELECT p.project_id
           FROM research_protocol_version v
           JOIN research_protocol p
             ON p.tenant_id = v.tenant_id AND p.id = v.protocol_id
          WHERE v.tenant_id = $1 AND v.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(input.protocol_version_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(version_project) = version_project else {
        return Err(ResearchGuidelineStoreError::NotFound(
            "research protocol version",
        ));
    };
    if version_project != Some(input.project_id) {
        return Err(ResearchGuidelineStoreError::Invalid(
            "the protocol version does not belong to the project",
        ));
    }
    if let Some(document_id) = input.document_id {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM document WHERE tenant_id = $1 AND id = $2)",
        )
        .bind(tenant.as_uuid())
        .bind(document_id)
        .fetch_one(&mut *conn)
        .await?;
        if !exists {
            return Err(ResearchGuidelineStoreError::NotFound("document"));
        }
    }
    if let Some(research_source_id) = input.research_source_id {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM research_source WHERE tenant_id = $1 AND id = $2)",
        )
        .bind(tenant.as_uuid())
        .bind(research_source_id)
        .fetch_one(&mut *conn)
        .await?;
        if !exists {
            return Err(ResearchGuidelineStoreError::NotFound("research source"));
        }
    }
    let interval = input
        .bitemporal
        .resolve(Utc::now())
        .map_err(ResearchGuidelineStoreError::Invalid)?;
    let sql = format!(
        "INSERT INTO research_guideline
             (tenant_id, project_id, protocol_version_id, document_id, research_source_id,
              title, issuer, jurisdiction, authority_type, published_year, meta, created_by,
              valid_from, valid_to, known_from, known_to)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
         RETURNING {GUIDELINE_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.project_id)
        .bind(input.protocol_version_id)
        .bind(input.document_id)
        .bind(input.research_source_id)
        .bind(title)
        .bind(issuer)
        .bind(jurisdiction)
        .bind(input.authority_type.trim())
        .bind(input.published_year)
        .bind(&input.meta)
        .bind(input.created_by)
        .bind(interval.valid_from)
        .bind(interval.valid_to)
        .bind(interval.known_from)
        .bind(interval.known_to)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one guideline entry of this tenant.
pub async fn guideline_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    guideline_id: Uuid,
) -> Result<Option<ResearchGuidelineRow>, ResearchGuidelineStoreError> {
    let sql = format!(
        "SELECT {GUIDELINE_COLUMNS} FROM research_guideline
          WHERE tenant_id = $1 AND id = $2"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(guideline_id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// List the tenant's ordinary guideline entries, newest first, optionally narrowed to one
/// project.
pub async fn guideline_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<ResearchGuidelineRow>, ResearchGuidelineStoreError> {
    let limit = limit.clamp(1, 200);
    let sql = format!(
        "SELECT {GUIDELINE_COLUMNS} FROM research_guideline
          WHERE tenant_id = $1 AND ($2::uuid IS NULL OR project_id = $2)
          ORDER BY created_at DESC, id DESC
          LIMIT $3"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}

/// List ordinary guideline entries with an optional transaction-time `as_of` and valid-time
/// `valid_at` filter: both windows are half-open (`from <= t < to`), R20-N.
pub async fn guideline_list_as_of_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    as_of: Option<DateTime<Utc>>,
    valid_at: Option<DateTime<Utc>>,
    limit: i64,
) -> Result<Vec<ResearchGuidelineRow>, ResearchGuidelineStoreError> {
    let limit = limit.clamp(1, 200);
    let sql = format!(
        "SELECT {GUIDELINE_COLUMNS} FROM research_guideline
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR project_id = $2)
            AND ($3::timestamptz IS NULL
                 OR (known_from <= $3 AND (known_to IS NULL OR $3 < known_to)))
            AND ($4::timestamptz IS NULL
                 OR (valid_from <= $4 AND (valid_to IS NULL OR $4 < valid_to)))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(as_of)
        .bind(valid_at)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}
