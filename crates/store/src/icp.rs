#![forbid(unsafe_code)]
//! WP-IGC — ICP profile, persona, segment and claim-link store (migration 0259).
//!
//! Every query binds `tenant_id` explicitly beside the FORCE-RLS policy on
//! `app_current_tenant()`. An ICP profile is evidence-backed (`source_document_id` cites an
//! active, published tenant document validated by the action layer), linked to one strategy set
//! and versioned; personas and segments hang off the profile and carry their own evidence
//! source and version. `icp_claim_link` links an ICP profile to approved strategy claims of the
//! same strategy set; the approval holds are checked by the action layer before a link is
//! written.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// Why an ICP write did not land.
#[derive(Debug, thiserror::Error)]
pub enum IcpStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// A profile with this name already exists on the strategy set
    /// (`icp_profile_tenant_set_name_key`).
    #[error("an ICP profile with this name already exists on the strategy set")]
    ProfileNameExists,
    /// A persona with this name already exists on the ICP profile
    /// (`icp_persona_tenant_profile_name_key`).
    #[error("an ICP persona with this name already exists on the ICP profile")]
    PersonaNameExists,
    /// A segment with this name already exists on the ICP profile
    /// (`icp_segment_tenant_profile_name_key`).
    #[error("an ICP segment with this name already exists on the ICP profile")]
    SegmentNameExists,
    /// The claim is already linked to the ICP profile
    /// (`icp_claim_link_tenant_profile_claim_key`).
    #[error("this claim is already linked to the ICP profile")]
    ClaimLinkExists,
}

fn constraint_is(error: &sqlx::Error, constraint: &str) -> bool {
    error
        .as_database_error()
        .and_then(|database| database.constraint())
        .is_some_and(|name| name == constraint)
}

// ── icp_profile ───────────────────────────────────────────────────────────────────────────

/// One `icp_profile` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct IcpProfileRecord {
    /// Row id.
    pub id: Uuid,
    /// The owning strategy set.
    pub strategy_set_id: Uuid,
    /// Display name (unique per strategy set).
    pub name: String,
    /// Short summary.
    pub summary: String,
    /// Structured firmographics (JSON object).
    pub firmographics: Value,
    /// Structured qualification criteria (JSON object).
    pub criteria: Value,
    /// The cited active, published source document.
    pub source_document_id: Uuid,
    /// Optional source locator.
    pub source_ref: Option<String>,
    /// Monotonic version, incremented on every update.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A profile to insert.
#[derive(Clone, Debug)]
pub struct NewIcpProfile<'a> {
    /// The owning strategy set.
    pub strategy_set_id: Uuid,
    /// Display name.
    pub name: &'a str,
    /// Short summary.
    pub summary: &'a str,
    /// Structured firmographics.
    pub firmographics: &'a Value,
    /// Structured criteria.
    pub criteria: &'a Value,
    /// The cited source document.
    pub source_document_id: Uuid,
    /// Optional source locator.
    pub source_ref: Option<&'a str>,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const PROFILE_COLUMNS: &str = "id, strategy_set_id, name, summary, firmographics, criteria, \
                               source_document_id, source_ref, version, created_at, updated_at";

/// Insert one ICP profile; a duplicate name on the strategy set refuses.
pub async fn insert_profile_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewIcpProfile<'_>,
) -> Result<IcpProfileRecord, IcpStoreError> {
    let sql = format!(
        "INSERT INTO icp_profile
             (tenant_id, strategy_set_id, name, summary, firmographics, criteria,
              source_document_id, source_ref, created_by, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $9)
         RETURNING {PROFILE_COLUMNS}"
    );
    sqlx::query_as::<_, IcpProfileRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.strategy_set_id)
        .bind(new.name)
        .bind(new.summary)
        .bind(new.firmographics)
        .bind(new.criteria)
        .bind(new.source_document_id)
        .bind(new.source_ref)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "icp_profile_tenant_set_name_key") {
                IcpStoreError::ProfileNameExists
            } else {
                IcpStoreError::Database(error)
            }
        })
}

/// Read one ICP profile in the caller's tenant.
pub async fn get_profile_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<IcpProfileRecord>, sqlx::Error> {
    let sql = format!("SELECT {PROFILE_COLUMNS} FROM icp_profile WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as::<_, IcpProfileRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of ICP profiles in the caller's tenant, newest first, optionally filtered by
/// strategy set.
pub async fn list_profiles_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    strategy_set_id: Option<Uuid>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<IcpProfileRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {PROFILE_COLUMNS} FROM icp_profile
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR strategy_set_id = $2)
            AND ($3::timestamptz IS NULL
                 OR (created_at, id) < ($3::timestamptz, $4::uuid))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    let (cursor_at, cursor_id) = match cursor {
        Some((at, id)) => (Some(at), Some(id)),
        None => (None, None),
    };
    sqlx::query_as::<_, IcpProfileRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(strategy_set_id)
        .bind(cursor_at)
        .bind(cursor_id)
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await
}

/// Update one ICP profile in the caller's tenant and bump its version.
pub async fn update_profile_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    new: &NewIcpProfile<'_>,
    updated_by: Option<Uuid>,
) -> Result<Option<IcpProfileRecord>, IcpStoreError> {
    let sql = format!(
        "UPDATE icp_profile
            SET name = $3, summary = $4, firmographics = $5, criteria = $6,
                source_document_id = $7, source_ref = $8, updated_by = $9,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {PROFILE_COLUMNS}"
    );
    sqlx::query_as::<_, IcpProfileRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(new.name)
        .bind(new.summary)
        .bind(new.firmographics)
        .bind(new.criteria)
        .bind(new.source_document_id)
        .bind(new.source_ref)
        .bind(updated_by)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "icp_profile_tenant_set_name_key") {
                IcpStoreError::ProfileNameExists
            } else {
                IcpStoreError::Database(error)
            }
        })
}

// ── icp_persona ───────────────────────────────────────────────────────────────────────────

/// One `icp_persona` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct IcpPersonaRecord {
    /// Row id.
    pub id: Uuid,
    /// The owning ICP profile.
    pub icp_profile_id: Uuid,
    /// Display name (unique per profile).
    pub name: String,
    /// Role title, when recorded.
    pub role_title: Option<String>,
    /// What the persona needs (JSON array).
    pub needs: Value,
    /// What the persona struggles with (JSON array).
    pub pains: Value,
    /// What triggers engagement (JSON array).
    pub triggers: Value,
    /// The cited active, published source document.
    pub source_document_id: Uuid,
    /// Optional source locator.
    pub source_ref: Option<String>,
    /// Monotonic version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A persona to insert.
#[derive(Clone, Debug)]
pub struct NewIcpPersona<'a> {
    /// The owning ICP profile.
    pub icp_profile_id: Uuid,
    /// Display name.
    pub name: &'a str,
    /// Role title.
    pub role_title: Option<&'a str>,
    /// Needs.
    pub needs: &'a Value,
    /// Pains.
    pub pains: &'a Value,
    /// Triggers.
    pub triggers: &'a Value,
    /// The cited source document.
    pub source_document_id: Uuid,
    /// Optional source locator.
    pub source_ref: Option<&'a str>,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const PERSONA_COLUMNS: &str = "id, icp_profile_id, name, role_title, needs, pains, triggers, \
                               source_document_id, source_ref, version, created_at, updated_at";

/// Insert one ICP persona; a duplicate name on the profile refuses.
pub async fn insert_persona_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewIcpPersona<'_>,
) -> Result<IcpPersonaRecord, IcpStoreError> {
    let sql = format!(
        "INSERT INTO icp_persona
             (tenant_id, icp_profile_id, name, role_title, needs, pains, triggers,
              source_document_id, source_ref, created_by, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $10)
         RETURNING {PERSONA_COLUMNS}"
    );
    sqlx::query_as::<_, IcpPersonaRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.icp_profile_id)
        .bind(new.name)
        .bind(new.role_title)
        .bind(new.needs)
        .bind(new.pains)
        .bind(new.triggers)
        .bind(new.source_document_id)
        .bind(new.source_ref)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "icp_persona_tenant_profile_name_key") {
                IcpStoreError::PersonaNameExists
            } else {
                IcpStoreError::Database(error)
            }
        })
}

/// Read one ICP persona in the caller's tenant.
pub async fn get_persona_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<IcpPersonaRecord>, sqlx::Error> {
    let sql = format!("SELECT {PERSONA_COLUMNS} FROM icp_persona WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as::<_, IcpPersonaRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// Every persona of one ICP profile in the caller's tenant, oldest first.
pub async fn list_personas_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    icp_profile_id: Uuid,
) -> Result<Vec<IcpPersonaRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {PERSONA_COLUMNS} FROM icp_persona
          WHERE tenant_id = $1 AND icp_profile_id = $2
          ORDER BY created_at, id"
    );
    sqlx::query_as::<_, IcpPersonaRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(icp_profile_id)
        .fetch_all(&mut *conn)
        .await
}

/// Update one ICP persona in the caller's tenant and bump its version.
pub async fn update_persona_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    new: &NewIcpPersona<'_>,
    updated_by: Option<Uuid>,
) -> Result<Option<IcpPersonaRecord>, IcpStoreError> {
    let sql = format!(
        "UPDATE icp_persona
            SET name = $3, role_title = $4, needs = $5, pains = $6, triggers = $7,
                source_document_id = $8, source_ref = $9, updated_by = $10,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {PERSONA_COLUMNS}"
    );
    sqlx::query_as::<_, IcpPersonaRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(new.name)
        .bind(new.role_title)
        .bind(new.needs)
        .bind(new.pains)
        .bind(new.triggers)
        .bind(new.source_document_id)
        .bind(new.source_ref)
        .bind(updated_by)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "icp_persona_tenant_profile_name_key") {
                IcpStoreError::PersonaNameExists
            } else {
                IcpStoreError::Database(error)
            }
        })
}

// ── icp_segment ───────────────────────────────────────────────────────────────────────────

/// One `icp_segment` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct IcpSegmentRecord {
    /// Row id.
    pub id: Uuid,
    /// The owning ICP profile.
    pub icp_profile_id: Uuid,
    /// Display name (unique per profile).
    pub name: String,
    /// Description.
    pub description: String,
    /// Structured segment criteria (JSON object).
    pub criteria: Value,
    /// The cited active, published source document.
    pub source_document_id: Uuid,
    /// Optional source locator.
    pub source_ref: Option<String>,
    /// Monotonic version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A segment to insert.
#[derive(Clone, Debug)]
pub struct NewIcpSegment<'a> {
    /// The owning ICP profile.
    pub icp_profile_id: Uuid,
    /// Display name.
    pub name: &'a str,
    /// Description.
    pub description: &'a str,
    /// Structured criteria.
    pub criteria: &'a Value,
    /// The cited source document.
    pub source_document_id: Uuid,
    /// Optional source locator.
    pub source_ref: Option<&'a str>,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
}

const SEGMENT_COLUMNS: &str = "id, icp_profile_id, name, description, criteria, \
                               source_document_id, source_ref, version, created_at, updated_at";

/// Insert one ICP segment; a duplicate name on the profile refuses.
pub async fn insert_segment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewIcpSegment<'_>,
) -> Result<IcpSegmentRecord, IcpStoreError> {
    let sql = format!(
        "INSERT INTO icp_segment
             (tenant_id, icp_profile_id, name, description, criteria,
              source_document_id, source_ref, created_by, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $8)
         RETURNING {SEGMENT_COLUMNS}"
    );
    sqlx::query_as::<_, IcpSegmentRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.icp_profile_id)
        .bind(new.name)
        .bind(new.description)
        .bind(new.criteria)
        .bind(new.source_document_id)
        .bind(new.source_ref)
        .bind(new.created_by)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "icp_segment_tenant_profile_name_key") {
                IcpStoreError::SegmentNameExists
            } else {
                IcpStoreError::Database(error)
            }
        })
}

/// Read one ICP segment in the caller's tenant.
pub async fn get_segment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<IcpSegmentRecord>, sqlx::Error> {
    let sql = format!("SELECT {SEGMENT_COLUMNS} FROM icp_segment WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as::<_, IcpSegmentRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// Every segment of one ICP profile in the caller's tenant, oldest first.
pub async fn list_segments_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    icp_profile_id: Uuid,
) -> Result<Vec<IcpSegmentRecord>, sqlx::Error> {
    let sql = format!(
        "SELECT {SEGMENT_COLUMNS} FROM icp_segment
          WHERE tenant_id = $1 AND icp_profile_id = $2
          ORDER BY created_at, id"
    );
    sqlx::query_as::<_, IcpSegmentRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(icp_profile_id)
        .fetch_all(&mut *conn)
        .await
}

/// Update one ICP segment in the caller's tenant and bump its version.
pub async fn update_segment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    new: &NewIcpSegment<'_>,
    updated_by: Option<Uuid>,
) -> Result<Option<IcpSegmentRecord>, IcpStoreError> {
    let sql = format!(
        "UPDATE icp_segment
            SET name = $3, description = $4, criteria = $5, source_document_id = $6,
                source_ref = $7, updated_by = $8, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {SEGMENT_COLUMNS}"
    );
    sqlx::query_as::<_, IcpSegmentRecord>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(new.name)
        .bind(new.description)
        .bind(new.criteria)
        .bind(new.source_document_id)
        .bind(new.source_ref)
        .bind(updated_by)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|error| {
            if constraint_is(&error, "icp_segment_tenant_profile_name_key") {
                IcpStoreError::SegmentNameExists
            } else {
                IcpStoreError::Database(error)
            }
        })
}

// ── icp_claim_link ────────────────────────────────────────────────────────────────────────

/// Link one strategy claim to an ICP profile.
pub async fn insert_claim_link_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    icp_profile_id: Uuid,
    claim_id: Uuid,
    created_by: Option<Uuid>,
) -> Result<(), IcpStoreError> {
    sqlx::query(
        "INSERT INTO icp_claim_link
             (tenant_id, icp_profile_id, claim_id, created_by)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(tenant.as_uuid())
    .bind(icp_profile_id)
    .bind(claim_id)
    .bind(created_by)
    .execute(&mut *conn)
    .await
    .map_err(|error| {
        if constraint_is(&error, "icp_claim_link_tenant_profile_claim_key") {
            IcpStoreError::ClaimLinkExists
        } else {
            IcpStoreError::Database(error)
        }
    })?;
    Ok(())
}

/// Remove every claim link of one ICP profile (the action layer replaces the set on update).
pub async fn delete_claim_links_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    icp_profile_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM icp_claim_link WHERE tenant_id = $1 AND icp_profile_id = $2")
        .bind(tenant.as_uuid())
        .bind(icp_profile_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// The claim ids linked to one ICP profile in the caller's tenant, in link order.
pub async fn list_claim_ids_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    icp_profile_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT claim_id FROM icp_claim_link
          WHERE tenant_id = $1 AND icp_profile_id = $2
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(icp_profile_id)
    .fetch_all(&mut *conn)
    .await
}

// ── analyse.icp evidence ──────────────────────────────────────────────────────────────────
//
// `analyse.icp` stores its JSON profile as a tenant document whose `meta.kind` is `icp`
// (`body` for a text document, `object_key` for the stored bytes). The profiling read resolves
// this evidence in the caller's tenant and never invents a figure when none exists.

/// One `analyse.icp` evidence document in the caller's tenant.
#[derive(Clone, Debug)]
pub struct IcpEvidenceRecord {
    /// The evidence document id.
    pub document_id: Uuid,
    /// The evidence document title.
    pub title: String,
    /// The stored text body, when the document is text-backed.
    pub body: Option<String>,
    /// The stored object key, when the document is byte-backed.
    pub object_key: Option<String>,
    /// The content hash recorded on the document.
    pub content_hash: Option<String>,
    /// The document metadata.
    pub meta: Value,
}

/// The row tuple `latest_icp_evidence_tx` reads from `document`.
type IcpEvidenceRow = (
    Uuid,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Value,
);

/// The tenant's latest active `analyse.icp` evidence document (`meta.kind = 'icp'`), if any.
pub async fn latest_icp_evidence_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Option<IcpEvidenceRecord>, sqlx::Error> {
    let row: Option<IcpEvidenceRow> = sqlx::query_as(
        "SELECT id, title, body, object_key, content_hash, meta
               FROM document
              WHERE tenant_id = $1
                AND status = 'active'
                AND meta->>'kind' = 'icp'
              ORDER BY created_at DESC, id DESC
              LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(
        |(document_id, title, body, object_key, content_hash, meta)| IcpEvidenceRecord {
            document_id,
            title,
            body,
            object_key,
            content_hash,
            meta,
        },
    ))
}
