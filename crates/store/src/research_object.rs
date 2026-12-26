//! R20-G of the research capability (`docs/plans/research-capability/PLAN.md` § R20-G;
//! tracking issue #3423): the `ResearchObject` study grouping.
//!
//! A research object groups the reports of one study: exactly one primary report and zero or
//! more included reports. Membership is included-only (`role` is `primary | included`), a
//! report joins only after it is cited by at least one `research_evidence` row (the citation
//! precondition, also enforced by the `research_object_member_citation` trigger), and both
//! tables are append-only.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// The closed membership-role vocabulary — the migration's CHECK (included-only).
pub const OBJECT_MEMBER_ROLES: [&str; 2] = ["primary", "included"];

/// Why a research object read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchObjectStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the object model refuses (`object_invalid`).
    #[error("object_invalid: {0}")]
    Invalid(&'static str),
    /// The object already carries its one primary report (`409 object_primary_exists`).
    #[error("object_primary_exists: the research object already has its primary report")]
    PrimaryExists,
    /// The member is already part of the object (`409 object_member_exists`).
    #[error("object_member_exists: the report is already a member of the research object")]
    MemberExists,
}

/// One `research_object` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchObjectRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the grouping is anchored to.
    pub protocol_version_id: Uuid,
    /// The study title.
    pub title: String,
    /// Free description.
    pub description: String,
    /// Free metadata (a JSON object).
    pub meta: Value,
    /// Who created it.
    pub created_by: Option<Uuid>,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One `research_object_member` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchObjectMemberRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// The object the member belongs to.
    pub object_id: Uuid,
    /// `primary | included` (included-only membership).
    pub role: String,
    /// The member document, when the member is a document.
    pub document_id: Option<Uuid>,
    /// The member bibliographic source, when the member is a source.
    pub research_source_id: Option<Uuid>,
    /// The member evidence row, when the member is an evidence row.
    pub evidence_id: Option<Uuid>,
    /// Free note.
    pub note: String,
    /// Who added the member.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One research object to create.
#[derive(Clone, Debug)]
pub struct NewResearchObject {
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version of the project's protocol.
    pub protocol_version_id: Uuid,
    /// The study title.
    pub title: String,
    /// Free description.
    pub description: String,
    /// Free metadata (a JSON object).
    pub meta: Value,
    /// The creating actor.
    pub created_by: Option<Uuid>,
    /// `user | agent | service`.
    pub created_by_kind: String,
}

/// One member to add to a research object.
#[derive(Clone, Debug)]
pub struct NewObjectMember {
    /// The object the member joins.
    pub object_id: Uuid,
    /// `primary | included`.
    pub role: String,
    /// The member document, when the member is a document.
    pub document_id: Option<Uuid>,
    /// The member bibliographic source, when the member is a source.
    pub research_source_id: Option<Uuid>,
    /// The member evidence row, when the member is an evidence row.
    pub evidence_id: Option<Uuid>,
    /// Free note.
    pub note: String,
    /// The adding actor.
    pub created_by: Option<Uuid>,
}

const OBJECT_COLUMNS: &str = "id, tenant_id, project_id, protocol_version_id, title, \
                              description, meta, created_by, created_by_kind, created_at";
const MEMBER_COLUMNS: &str = "id, tenant_id, object_id, role, document_id, research_source_id, \
                              evidence_id, note, created_by, created_at";
const MEMBER_ARRAY_SQL: &str = "COALESCE((SELECT jsonb_agg(to_jsonb(m) ORDER BY \
                                 CASE WHEN m.role = 'primary' THEN 0 ELSE 1 END, m.created_at, m.id) \
                                 FROM research_object_member m \
                                 WHERE m.tenant_id = o.tenant_id AND m.object_id = o.id), '[]'::jsonb) \
                                 AS members";

/// One research object as the read returns it: the object row and its members.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchObjectViewRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the grouping is anchored to.
    pub protocol_version_id: Uuid,
    /// The study title.
    pub title: String,
    /// Free description.
    pub description: String,
    /// Free metadata (a JSON object).
    pub meta: Value,
    /// Who created it.
    pub created_by: Option<Uuid>,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// The members (primary first, then by creation).
    pub members: Value,
}

/// Create one research object: the protocol version must belong to the project's protocol and
/// the title must not be empty (`R20-G`).
pub async fn object_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewResearchObject,
) -> Result<ResearchObjectRow, ResearchObjectStoreError> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(ResearchObjectStoreError::Invalid("title must not be empty"));
    }
    if !input.meta.is_object() {
        return Err(ResearchObjectStoreError::Invalid(
            "meta must be a JSON object",
        ));
    }
    if !["user", "agent", "service"].contains(&input.created_by_kind.as_str()) {
        return Err(ResearchObjectStoreError::Invalid(
            "created_by_kind is user, agent or service",
        ));
    }
    let version_of_project: Option<i32> = sqlx::query_scalar(
        "SELECT 1
           FROM research_protocol_version v
           JOIN research_protocol p
             ON p.tenant_id = v.tenant_id AND p.id = v.protocol_id
          WHERE v.tenant_id = $1 AND v.id = $2 AND p.project_id = $3",
    )
    .bind(tenant.as_uuid())
    .bind(input.protocol_version_id)
    .bind(input.project_id)
    .fetch_optional(&mut *conn)
    .await?;
    if version_of_project.is_none() {
        return Err(ResearchObjectStoreError::NotFound(
            "research protocol version of the project",
        ));
    }
    let sql = format!(
        "INSERT INTO research_object
             (tenant_id, project_id, protocol_version_id, title, description, meta, created_by,
              created_by_kind)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {OBJECT_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.project_id)
        .bind(input.protocol_version_id)
        .bind(title)
        .bind(input.description.trim())
        .bind(&input.meta)
        .bind(input.created_by)
        .bind(&input.created_by_kind)
        .fetch_one(&mut *conn)
        .await?)
}

/// Add one member (exactly one of a document, a source or an evidence row) to a research
/// object: the object and target must exist, at most one primary report exists per object, the
/// same report joins once, and the report must be cited by at least one research_evidence row
/// (`R20-G`).
pub async fn object_add_member_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewObjectMember,
) -> Result<ResearchObjectMemberRow, ResearchObjectStoreError> {
    if !OBJECT_MEMBER_ROLES.contains(&input.role.as_str()) {
        return Err(ResearchObjectStoreError::Invalid(
            "role is primary or included",
        ));
    }
    let target_count = usize::from(input.document_id.is_some())
        + usize::from(input.research_source_id.is_some())
        + usize::from(input.evidence_id.is_some());
    if target_count != 1 {
        return Err(ResearchObjectStoreError::Invalid(
            "exactly one of document_id, research_source_id or evidence_id is supplied",
        ));
    }
    let object_exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM research_object WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(input.object_id)
            .fetch_optional(&mut *conn)
            .await?;
    if object_exists.is_none() {
        return Err(ResearchObjectStoreError::NotFound("research object"));
    }
    let cited: bool = if let Some(document_id) = input.document_id {
        let exists: Option<i32> =
            sqlx::query_scalar("SELECT 1 FROM document WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(document_id)
                .fetch_optional(&mut *conn)
                .await?;
        if exists.is_none() {
            return Err(ResearchObjectStoreError::NotFound("document"));
        }
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM research_evidence
                             WHERE tenant_id = $1 AND document_id = $2)",
        )
        .bind(tenant.as_uuid())
        .bind(document_id)
        .fetch_one(&mut *conn)
        .await?
    } else if let Some(source_id) = input.research_source_id {
        let exists: Option<i32> =
            sqlx::query_scalar("SELECT 1 FROM research_source WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(source_id)
                .fetch_optional(&mut *conn)
                .await?;
        if exists.is_none() {
            return Err(ResearchObjectStoreError::NotFound("research source"));
        }
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM research_evidence
                             WHERE tenant_id = $1 AND research_source_id = $2)",
        )
        .bind(tenant.as_uuid())
        .bind(source_id)
        .fetch_one(&mut *conn)
        .await?
    } else {
        let evidence_id = input.evidence_id.expect("exactly one target");
        let exists: Option<i32> =
            sqlx::query_scalar("SELECT 1 FROM research_evidence WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(evidence_id)
                .fetch_optional(&mut *conn)
                .await?;
        exists.is_some()
    };
    if !cited {
        return Err(ResearchObjectStoreError::Invalid(
            "the report is not cited by any research evidence row",
        ));
    }
    if input.role == "primary" {
        let has_primary: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM research_object_member
                             WHERE tenant_id = $1 AND object_id = $2 AND role = 'primary')",
        )
        .bind(tenant.as_uuid())
        .bind(input.object_id)
        .fetch_one(&mut *conn)
        .await?;
        if has_primary {
            return Err(ResearchObjectStoreError::PrimaryExists);
        }
    }
    let duplicate: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM research_object_member
             WHERE tenant_id = $1 AND object_id = $2
               AND ((document_id IS NOT NULL AND document_id = $3)
                 OR (research_source_id IS NOT NULL AND research_source_id = $4)
                 OR (evidence_id IS NOT NULL AND evidence_id = $5)))",
    )
    .bind(tenant.as_uuid())
    .bind(input.object_id)
    .bind(input.document_id)
    .bind(input.research_source_id)
    .bind(input.evidence_id)
    .fetch_one(&mut *conn)
    .await?;
    if duplicate {
        return Err(ResearchObjectStoreError::MemberExists);
    }
    let sql = format!(
        "INSERT INTO research_object_member
             (tenant_id, object_id, role, document_id, research_source_id, evidence_id, note,
              created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {MEMBER_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.object_id)
        .bind(&input.role)
        .bind(input.document_id)
        .bind(input.research_source_id)
        .bind(input.evidence_id)
        .bind(input.note.trim())
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await?)
}

/// Read one research object with its members, in the caller's tenant (`R20-G`).
pub async fn object_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    object_id: Uuid,
) -> Result<Option<ResearchObjectViewRow>, ResearchObjectStoreError> {
    let sql = format!(
        "SELECT o.id, o.tenant_id, o.project_id, o.protocol_version_id, o.title, o.description, \
                o.meta, o.created_by, o.created_by_kind, o.created_at, {MEMBER_ARRAY_SQL} \
           FROM research_object o \
          WHERE o.tenant_id = $1 AND o.id = $2"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(object_id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// List the tenant's research objects, newest first, optionally narrowed to one project
/// (`R20-G`).
pub async fn object_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<ResearchObjectViewRow>, ResearchObjectStoreError> {
    let limit = limit.clamp(1, 200);
    let sql = format!(
        "SELECT o.id, o.tenant_id, o.project_id, o.protocol_version_id, o.title, o.description, \
                o.meta, o.created_by, o.created_by_kind, o.created_at, {MEMBER_ARRAY_SQL} \
           FROM research_object o \
          WHERE o.tenant_id = $1 AND ($2::uuid IS NULL OR o.project_id = $2) \
          ORDER BY o.created_at DESC, o.id DESC \
          LIMIT $3"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}
