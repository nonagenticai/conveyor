//! R2 of the research capability (`docs/plans/research-capability/README.md` §4.3 item 1;
//! tracking issue #3423): the versioned, lockable research protocol.
//!
//! A protocol is a tenant-scoped identity (`research_protocol`) whose content is its versions
//! (`research_protocol_version`). A version is written once: its `definition` — question
//! (PICOTS-like fields), eligibility criteria, outcomes, methods and automation policy — and
//! its canonical `content_hash` never change; `scripts/grants-runtime.sql` withdraws UPDATE on
//! the content columns from the runtime role. The only in-place transitions are the lifecycle:
//! `draft -> locked -> superseded`.
//!
//! The lock is a gate: `research.protocol_lock` opens the `research.protocol.lock` approval on
//! the target `research_protocol_version/<id>`, and [`apply_protocol_lock_tx`] runs inside
//! `approvals.decide`'s transaction when a person approves it. Locking a version supersedes
//! the protocol's prior locked version in the same transaction (the partial unique index admits
//! exactly one locked version per protocol), so a pinned locked version stays readable and an
//! amendment is a new version. A superseded version is immutable history and is never locked
//! again.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// Why a research protocol read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchProtocolStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the protocol model refuses (`protocol_invalid`).
    #[error("protocol_invalid: {0}")]
    Invalid(&'static str),
    /// A superseded version is immutable history; a change is a new version.
    #[error("protocol_version_superseded: a superseded version cannot be locked")]
    VersionSuperseded,
    /// Only a draft version is lockable.
    #[error("protocol_version_not_draft: only a draft version can be locked (it is {0})")]
    VersionNotDraft(String),
}

/// One `research_protocol` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchProtocolRow {
    /// Row id.
    pub id: Uuid,
    /// The tenant-scoped protocol key.
    pub key: String,
    /// Display title.
    pub title: String,
    /// One-line description.
    pub description: String,
    /// The project the protocol belongs to, when anchored to one.
    pub project_id: Option<Uuid>,
    /// `active | retired`.
    pub status: String,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One `research_protocol_version` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchProtocolVersionRow {
    /// Row id.
    pub id: Uuid,
    /// The owning protocol.
    pub protocol_id: Uuid,
    /// 1-based version number within the protocol.
    pub version_no: i32,
    /// The protocol statement: question, eligibility, outcomes, methods, automation policy.
    pub definition: Value,
    /// SHA-256 of the canonical `definition` JSON.
    pub content_hash: String,
    /// `draft | locked | superseded`.
    pub status: String,
    /// Who approved the lock.
    pub locked_by: Option<Uuid>,
    /// When the lock was approved.
    pub locked_at: Option<DateTime<Utc>>,
    /// The approval row that approved the lock.
    pub approval_id: Option<Uuid>,
    /// Who created the version.
    pub created_by: Option<Uuid>,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// The list view of a protocol version — no `definition` body.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchProtocolVersionSummary {
    /// Row id.
    pub id: Uuid,
    /// The owning protocol.
    pub protocol_id: Uuid,
    /// 1-based version number within the protocol.
    pub version_no: i32,
    /// `draft | locked | superseded`.
    pub status: String,
    /// SHA-256 of the canonical `definition` JSON.
    pub content_hash: String,
    /// Who approved the lock.
    pub locked_by: Option<Uuid>,
    /// When the lock was approved.
    pub locked_at: Option<DateTime<Utc>>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One protocol to create.
#[derive(Clone, Debug)]
pub struct NewResearchProtocol {
    /// The tenant-scoped protocol key.
    pub key: String,
    /// Display title.
    pub title: String,
    /// One-line description.
    pub description: String,
    /// The project the protocol belongs to, when anchored to one.
    pub project_id: Option<Uuid>,
    /// Free metadata (a JSON object).
    pub meta: Value,
    /// The creating actor.
    pub created_by: Option<Uuid>,
}

/// One protocol version to create.
#[derive(Clone, Debug)]
pub struct NewResearchProtocolVersion {
    /// The owning protocol.
    pub protocol_id: Uuid,
    /// The protocol statement (a JSON object).
    pub definition: Value,
    /// The creating actor.
    pub created_by: Option<Uuid>,
}

const PROTOCOL_COLUMNS: &str = "id, key, title, description, project_id, status, meta, version, \
                                created_at, updated_at";

const VERSION_COLUMNS: &str = "id, protocol_id, version_no, definition, content_hash, status, \
                               locked_by, locked_at, approval_id, created_by, version, \
                               created_at, updated_at";

const SUMMARY_COLUMNS: &str = "id, protocol_id, version_no, status, content_hash, locked_by, \
                               locked_at, created_at";

/// Create one protocol identity in the caller's tenant.
///
/// The unique `(tenant_id, key)` constraint is the duplicate guard; a second create with the
/// same key is a unique violation the action layer maps to `409 conflict`. A project id that
/// does not exist in this tenant is refused as `NotFound("project")`.
pub async fn protocol_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewResearchProtocol,
) -> Result<ResearchProtocolRow, ResearchProtocolStoreError> {
    if let Some(project_id) = input.project_id
        && crate::project::get_project_tx(&mut *conn, tenant, project_id)
            .await?
            .is_none()
    {
        return Err(ResearchProtocolStoreError::NotFound("project"));
    }
    let sql = format!(
        "INSERT INTO research_protocol
             (tenant_id, key, title, description, project_id, meta, created_by, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7)
         RETURNING {PROTOCOL_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.key)
        .bind(&input.title)
        .bind(&input.description)
        .bind(input.project_id)
        .bind(&input.meta)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one protocol by id, in the caller's tenant.
pub async fn protocol_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_id: Uuid,
) -> Result<ResearchProtocolRow, ResearchProtocolStoreError> {
    let sql = format!(
        "SELECT {PROTOCOL_COLUMNS} FROM research_protocol
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchProtocolStoreError::NotFound("research protocol"))
}

/// Read one protocol by its tenant-scoped key.
pub async fn protocol_get_by_key_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<ResearchProtocolRow, ResearchProtocolStoreError> {
    let sql = format!(
        "SELECT {PROTOCOL_COLUMNS} FROM research_protocol
          WHERE tenant_id = $1 AND key = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(key)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchProtocolStoreError::NotFound("research protocol"))
}

/// List the tenant's protocols, newest first, optionally narrowed to one project.
pub async fn protocol_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<ResearchProtocolRow>, ResearchProtocolStoreError> {
    let sql = format!(
        "SELECT {PROTOCOL_COLUMNS} FROM research_protocol
          WHERE tenant_id = $1 AND ($2::uuid IS NULL OR project_id = $2)
          ORDER BY created_at DESC, id DESC
          LIMIT $3"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Read one version by id, in the caller's tenant.
pub async fn protocol_version_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    version_id: Uuid,
) -> Result<ResearchProtocolVersionRow, ResearchProtocolStoreError> {
    let sql = format!(
        "SELECT {VERSION_COLUMNS} FROM research_protocol_version
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(version_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchProtocolStoreError::NotFound(
            "research protocol version",
        ))
}

/// Every version of one protocol, newest first, without the `definition` body.
pub async fn protocol_version_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_id: Uuid,
) -> Result<Vec<ResearchProtocolVersionSummary>, ResearchProtocolStoreError> {
    let sql = format!(
        "SELECT {SUMMARY_COLUMNS} FROM research_protocol_version
          WHERE tenant_id = $1 AND protocol_id = $2
          ORDER BY version_no DESC, id DESC"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// The protocol's locked version, when one is locked.
pub async fn protocol_locked_version_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_id: Uuid,
) -> Result<Option<ResearchProtocolVersionRow>, ResearchProtocolStoreError> {
    let sql = format!(
        "SELECT {VERSION_COLUMNS} FROM research_protocol_version
          WHERE tenant_id = $1 AND protocol_id = $2 AND status = 'locked'"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Write one new draft version of a protocol.
///
/// The version number is the protocol's next integer and the content hash is the canonical
/// SHA-256 of the definition. A concurrent create on the same number is a unique violation on
/// `research_protocol_version_number` (`409 conflict` at the action layer).
pub async fn protocol_version_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewResearchProtocolVersion,
) -> Result<ResearchProtocolVersionRow, ResearchProtocolStoreError> {
    let protocol = protocol_get_tx(&mut *conn, tenant, input.protocol_id).await?;
    if protocol.status != "active" {
        return Err(ResearchProtocolStoreError::Invalid(
            "a retired protocol takes no new version",
        ));
    }
    let next: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version_no), 0) + 1 FROM research_protocol_version
          WHERE tenant_id = $1 AND protocol_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(input.protocol_id)
    .fetch_one(&mut *conn)
    .await?;
    let hash = content_hash(&input.definition);
    let sql = format!(
        "INSERT INTO research_protocol_version
             (tenant_id, protocol_id, version_no, definition, content_hash, created_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING {VERSION_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.protocol_id)
        .bind(next)
        .bind(&input.definition)
        .bind(&hash)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Whether one draft version is lockable: the version exists and is a draft.
///
/// Read before opening the lock gate, so a request for a locked or superseded version is
/// refused with its own code instead of opening a gate whose approval would fail.
pub async fn protocol_lock_check_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    version_id: Uuid,
) -> Result<ResearchProtocolVersionRow, ResearchProtocolStoreError> {
    let version = protocol_version_get_tx(&mut *conn, tenant, version_id).await?;
    match version.status.as_str() {
        "draft" => Ok(version),
        "superseded" => Err(ResearchProtocolStoreError::VersionSuperseded),
        other => Err(ResearchProtocolStoreError::VersionNotDraft(
            other.to_owned(),
        )),
    }
}

/// Apply an approved lock to one protocol version. Called inside `approvals.decide`'s
/// transaction: the protocol row is locked first (so two concurrent locks cannot both
/// supersede the same prior locked version), then the prior locked version — if any — becomes
/// `superseded` and the target becomes `locked`, naming the approval and the approver.
///
/// A target that is already locked is returned unchanged (a no-op); a superseded target is
/// refused — it is immutable history and a change is a new version.
pub async fn apply_protocol_lock_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    version_id: Uuid,
    approval_id: Uuid,
    approver: Option<Uuid>,
) -> Result<ResearchProtocolVersionRow, ResearchProtocolStoreError> {
    let target = protocol_version_get_tx(&mut *conn, tenant, version_id).await?;
    sqlx::query("SELECT id FROM research_protocol WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
        .bind(tenant.as_uuid())
        .bind(target.protocol_id)
        .fetch_one(&mut *conn)
        .await?;
    let target = protocol_version_get_tx(&mut *conn, tenant, version_id).await?;
    match target.status.as_str() {
        "locked" => return Ok(target),
        "superseded" => return Err(ResearchProtocolStoreError::VersionSuperseded),
        _ => {}
    }
    if approver.is_none() {
        return Err(ResearchProtocolStoreError::Invalid(
            "a protocol lock names the approving member",
        ));
    }
    // A stale lock approval cannot roll the protocol back to an older version: once a newer
    // version is locked, an approval still pending for an older draft is refused (R20
    // adversarial audit fix).
    let current_locked: Option<i32> = sqlx::query_scalar(
        "SELECT version_no FROM research_protocol_version
          WHERE tenant_id = $1 AND protocol_id = $2 AND status = 'locked' AND id <> $3
          ORDER BY locked_at DESC NULLS LAST, version_no DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(target.protocol_id)
    .bind(target.id)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(locked_version_no) = current_locked
        && locked_version_no > target.version_no
    {
        return Err(ResearchProtocolStoreError::Invalid(
            "a newer protocol version is already locked; this lock approval is stale",
        ));
    }
    sqlx::query(
        "UPDATE research_protocol_version
            SET status = 'superseded',
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND protocol_id = $2 AND status = 'locked'",
    )
    .bind(tenant.as_uuid())
    .bind(target.protocol_id)
    .execute(&mut *conn)
    .await?;
    let sql = format!(
        "UPDATE research_protocol_version
            SET status = 'locked',
                locked_by = $3,
                locked_at = now(),
                approval_id = $4,
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {VERSION_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(version_id)
        .bind(approver)
        .bind(approval_id)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Who is accountable (RACI `A`) for the project a protocol belongs to — the seat a protocol
/// lock needs (design §4.2: RACI assigns exactly one `A` per protocol/project; the requester
/// never approves their own protocol).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProtocolAccountable {
    /// The protocol is not anchored to a project, so there is no subject to carry an `A`.
    NotAnchored,
    /// The project has no RACI `A` row.
    Missing,
    /// The `A` seat is closed or vacant.
    Vacant,
    /// The `A` seat is open or active with a holder.
    Held(Uuid),
}

/// Resolve the RACI `A` seat of a protocol's project and its holder.
///
/// The row is read through [`crate::raci::raci_accountable_tx`] (the D72 sole-accountable
/// index is the writer's rule); the seat through [`crate::positions::position_get_tx`], where
/// a closed seat holds no authority and `holder_user_id` is NULL for a vacancy.
pub async fn accountable_holder_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
) -> Result<ProtocolAccountable, ResearchProtocolStoreError> {
    let Some(project_id) = project_id else {
        return Ok(ProtocolAccountable::NotAnchored);
    };
    let row = crate::raci::raci_accountable_tx(&mut *conn, tenant, "project", project_id)
        .await
        .map_err(|error| match error {
            crate::raci::RaciStoreError::Database(error) => {
                ResearchProtocolStoreError::Database(error)
            }
            _ => ResearchProtocolStoreError::Invalid(
                "the project's RACI accountable seat could not be read",
            ),
        })?;
    let Some(row) = row else {
        return Ok(ProtocolAccountable::Missing);
    };
    let seat = match crate::positions::position_get_tx(&mut *conn, tenant, row.position_id).await {
        Ok(seat) => seat,
        Err(crate::positions::PositionStoreError::Database(error)) => {
            return Err(ResearchProtocolStoreError::Database(error));
        }
        // The seat row cannot be read (deleted or outside the tenant): it holds no accountable.
        Err(_) => return Ok(ProtocolAccountable::Vacant),
    };
    if seat.status == "closed" {
        return Ok(ProtocolAccountable::Vacant);
    }
    match seat.holder_user_id {
        Some(holder) => Ok(ProtocolAccountable::Held(holder)),
        None => Ok(ProtocolAccountable::Vacant),
    }
}
