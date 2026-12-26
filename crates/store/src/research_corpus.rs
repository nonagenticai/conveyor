//! R2 of the research capability (`docs/plans/research-capability/README.md` §4.3 item 2;
//! tracking issue #3423): the versioned, sealable research corpus.
//!
//! A corpus is a tenant-scoped identity (`research_corpus`) whose members live on versions
//! (`research_corpus_version`, `research_corpus_member`). A version is `open` while members
//! are added and `sealed` once [`corpus_seal_tx`] pins every member's content hash into
//! `member_hashes` and the version's canonical `content_hash`. A sealed version refuses member
//! changes — the store refuses an explicit add and the database trigger
//! (`research_corpus_member_sealed_immutable`, 0248) refuses any write — so an amendment is a
//! new version: adding to a corpus whose latest version is sealed opens the next version from
//! the sealed member set and adds to it.
//!
//! A member names at least one of the reused records: a `research_source` (bibliographic
//! record), a `document` (immutable bytes with a content hash) and a `source` (the conveyor
//! knowledge source). Its pinned hash is the most specific content it names: the document's
//! `content_hash`, else the research source's `content_hash`, else the canonical hash of the
//! `source` row's identity (key, title, kind, origin, meta).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

/// Why a research corpus read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchCorpusStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the corpus model refuses (`corpus_invalid`).
    #[error("corpus_invalid: {0}")]
    Invalid(&'static str),
    /// A sealed corpus version refuses member changes; an amendment is a new version.
    #[error("corpus_version_sealed: a sealed corpus version refuses member changes")]
    VersionSealed,
    /// A member names a document that has no content hash yet; the seal cannot pin it.
    #[error("corpus_document_without_hash: the member's document has no content hash")]
    DocumentWithoutHash,
}

/// One `research_corpus` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchCorpusRow {
    /// Row id.
    pub id: Uuid,
    /// The tenant-scoped corpus key.
    pub key: String,
    /// Display title.
    pub title: String,
    /// One-line description.
    pub description: String,
    /// The project the corpus belongs to, when anchored to one.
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

/// One `research_corpus_version` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchCorpusVersionRow {
    /// Row id.
    pub id: Uuid,
    /// The owning corpus.
    pub corpus_id: Uuid,
    /// 1-based version number within the corpus.
    pub version_no: i32,
    /// `open | sealed`.
    pub status: String,
    /// The pinned member hash list, set at seal.
    pub member_hashes: Value,
    /// SHA-256 of the canonical `member_hashes` list, set at seal.
    pub content_hash: Option<String>,
    /// Who sealed the version.
    pub sealed_by: Option<Uuid>,
    /// When the version was sealed.
    pub sealed_at: Option<DateTime<Utc>>,
    /// Who created the version.
    pub created_by: Option<Uuid>,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// The list view of a corpus version — no `member_hashes` body.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchCorpusVersionSummary {
    /// Row id.
    pub id: Uuid,
    /// The owning corpus.
    pub corpus_id: Uuid,
    /// 1-based version number within the corpus.
    pub version_no: i32,
    /// `open | sealed`.
    pub status: String,
    /// SHA-256 of the canonical member hash list, set at seal.
    pub content_hash: Option<String>,
    /// Who sealed the version.
    pub sealed_by: Option<Uuid>,
    /// When the version was sealed.
    pub sealed_at: Option<DateTime<Utc>>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One `research_corpus_member` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchCorpusMemberRow {
    /// Row id.
    pub id: Uuid,
    /// The corpus version the member belongs to.
    pub corpus_version_id: Uuid,
    /// The member's position in the version (0-based, dense).
    pub ordinal: i32,
    /// The bibliographic research source it names, if any.
    pub research_source_id: Option<Uuid>,
    /// The document it names, if any.
    pub document_id: Option<Uuid>,
    /// The conveyor knowledge source it names, if any.
    pub source_id: Option<Uuid>,
    /// The pinned content hash, set at seal.
    pub content_hash: Option<String>,
    /// Free note.
    pub note: String,
    /// Free metadata.
    pub meta: Value,
    /// Who added the member.
    pub created_by: Option<Uuid>,
    /// When the member was added.
    pub created_at: DateTime<Utc>,
}

/// One corpus to create.
#[derive(Clone, Debug)]
pub struct NewResearchCorpus {
    /// The tenant-scoped corpus key.
    pub key: String,
    /// Display title.
    pub title: String,
    /// One-line description.
    pub description: String,
    /// The project the corpus belongs to, when anchored to one.
    pub project_id: Option<Uuid>,
    /// Free metadata (a JSON object).
    pub meta: Value,
    /// The creating actor.
    pub created_by: Option<Uuid>,
}

/// One member to add to a corpus version.
#[derive(Clone, Debug)]
pub struct NewCorpusMember {
    /// The corpus the member is added to.
    pub corpus_id: Uuid,
    /// The version to add to; `None` targets the open version (opening the next one when the
    /// latest version is sealed). A named sealed version is refused.
    pub version_id: Option<Uuid>,
    /// The bibliographic research source it names, if any.
    pub research_source_id: Option<Uuid>,
    /// The document it names, if any.
    pub document_id: Option<Uuid>,
    /// The conveyor knowledge source it names, if any.
    pub source_id: Option<Uuid>,
    /// Free note.
    pub note: String,
    /// Free metadata (a JSON object).
    pub meta: Value,
    /// The adding actor.
    pub created_by: Option<Uuid>,
}

/// A sealed corpus version with its members.
#[derive(Clone, Debug)]
pub struct SealedCorpus {
    /// The sealed version row.
    pub version: ResearchCorpusVersionRow,
    /// Its members, in ordinal order.
    pub members: Vec<ResearchCorpusMemberRow>,
}

const CORPUS_COLUMNS: &str = "id, key, title, description, project_id, status, meta, version, \
                              created_at, updated_at";

const VERSION_COLUMNS: &str = "id, corpus_id, version_no, status, member_hashes, content_hash, \
                               sealed_by, sealed_at, created_by, version, created_at, updated_at";

const SUMMARY_COLUMNS: &str = "id, corpus_id, version_no, status, content_hash, sealed_by, \
                               sealed_at, created_at";

const MEMBER_COLUMNS: &str = "id, corpus_version_id, ordinal, research_source_id, document_id, \
                              source_id, content_hash, note, meta, created_by, created_at";

/// Create one corpus identity and its first open version in the caller's tenant.
///
/// The unique `(tenant_id, key)` constraint is the duplicate guard; a project id that does
/// not exist in this tenant is refused as `NotFound("project")`.
pub async fn corpus_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewResearchCorpus,
) -> Result<(ResearchCorpusRow, ResearchCorpusVersionRow), ResearchCorpusStoreError> {
    if let Some(project_id) = input.project_id
        && crate::project::get_project_tx(&mut *conn, tenant, project_id)
            .await?
            .is_none()
    {
        return Err(ResearchCorpusStoreError::NotFound("project"));
    }
    let sql = format!(
        "INSERT INTO research_corpus
             (tenant_id, key, title, description, project_id, meta, created_by, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7)
         RETURNING {CORPUS_COLUMNS}"
    );
    let corpus: ResearchCorpusRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.key)
        .bind(&input.title)
        .bind(&input.description)
        .bind(input.project_id)
        .bind(&input.meta)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await?;
    let version_sql = format!(
        "INSERT INTO research_corpus_version (tenant_id, corpus_id, version_no, created_by)
         VALUES ($1, $2, 1, $3)
         RETURNING {VERSION_COLUMNS}"
    );
    let version = sqlx::query_as(sqlx::AssertSqlSafe(version_sql))
        .bind(tenant.as_uuid())
        .bind(corpus.id)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok((corpus, version))
}

/// Read one corpus by id, in the caller's tenant.
pub async fn corpus_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    corpus_id: Uuid,
) -> Result<ResearchCorpusRow, ResearchCorpusStoreError> {
    let sql = format!(
        "SELECT {CORPUS_COLUMNS} FROM research_corpus
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(corpus_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchCorpusStoreError::NotFound("research corpus"))
}

/// Read one corpus by its tenant-scoped key.
pub async fn corpus_get_by_key_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<ResearchCorpusRow, ResearchCorpusStoreError> {
    let sql = format!(
        "SELECT {CORPUS_COLUMNS} FROM research_corpus
          WHERE tenant_id = $1 AND key = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(key)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchCorpusStoreError::NotFound("research corpus"))
}

/// Read one corpus version by id, in the caller's tenant.
pub async fn corpus_version_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    version_id: Uuid,
) -> Result<ResearchCorpusVersionRow, ResearchCorpusStoreError> {
    let sql = format!(
        "SELECT {VERSION_COLUMNS} FROM research_corpus_version
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(version_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchCorpusStoreError::NotFound(
            "research corpus version",
        ))
}

/// Every version of one corpus, newest first, without the `member_hashes` body.
pub async fn corpus_version_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    corpus_id: Uuid,
) -> Result<Vec<ResearchCorpusVersionSummary>, ResearchCorpusStoreError> {
    let sql = format!(
        "SELECT {SUMMARY_COLUMNS} FROM research_corpus_version
          WHERE tenant_id = $1 AND corpus_id = $2
          ORDER BY version_no DESC, id DESC"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(corpus_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// The corpus's open version, when one exists.
pub async fn corpus_open_version_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    corpus_id: Uuid,
) -> Result<Option<ResearchCorpusVersionRow>, ResearchCorpusStoreError> {
    let sql = format!(
        "SELECT {VERSION_COLUMNS} FROM research_corpus_version
          WHERE tenant_id = $1 AND corpus_id = $2 AND status = 'open'"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(corpus_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// The corpus's newest version, when one exists.
pub async fn corpus_latest_version_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    corpus_id: Uuid,
) -> Result<Option<ResearchCorpusVersionRow>, ResearchCorpusStoreError> {
    let sql = format!(
        "SELECT {VERSION_COLUMNS} FROM research_corpus_version
          WHERE tenant_id = $1 AND corpus_id = $2
          ORDER BY version_no DESC, id DESC
          LIMIT 1"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(corpus_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Every member of one corpus version, in ordinal order.
pub async fn corpus_members_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    version_id: Uuid,
) -> Result<Vec<ResearchCorpusMemberRow>, ResearchCorpusStoreError> {
    let sql = format!(
        "SELECT {MEMBER_COLUMNS} FROM research_corpus_member
          WHERE tenant_id = $1 AND corpus_version_id = $2
          ORDER BY ordinal, id"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(version_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Add one member to a corpus version.
///
/// * An explicit `version_id` must belong to the corpus; a sealed version is refused with
///   [`ResearchCorpusStoreError::VersionSealed`].
/// * Without a `version_id` the corpus's open version is used; when none is open (the latest
///   version is sealed) the next version is opened from the latest version's member set and
///   the new member joins it — an amendment is a new version.
/// * A member names at least one of `research_source_id`, `document_id` and `source_id`, and
///   every named row must exist in this tenant.
pub async fn corpus_add_member_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewCorpusMember,
) -> Result<(ResearchCorpusVersionRow, ResearchCorpusMemberRow), ResearchCorpusStoreError> {
    if input.research_source_id.is_none()
        && input.document_id.is_none()
        && input.source_id.is_none()
    {
        return Err(ResearchCorpusStoreError::Invalid(
            "a corpus member names at least one of research_source_id, document_id or source_id",
        ));
    }
    let corpus = corpus_get_tx(&mut *conn, tenant, input.corpus_id).await?;
    // Serialise member additions per corpus on the corpus row, so two concurrent adds cannot
    // open two versions or take the same ordinal.
    sqlx::query("SELECT id FROM research_corpus WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
        .bind(tenant.as_uuid())
        .bind(corpus.id)
        .fetch_one(&mut *conn)
        .await?;
    let version = match input.version_id {
        Some(version_id) => {
            let version = corpus_version_get_tx(&mut *conn, tenant, version_id).await?;
            if version.corpus_id != corpus.id {
                return Err(ResearchCorpusStoreError::NotFound(
                    "research corpus version",
                ));
            }
            if version.status == "sealed" {
                return Err(ResearchCorpusStoreError::VersionSealed);
            }
            version
        }
        None => match corpus_open_version_tx(&mut *conn, tenant, corpus.id).await? {
            Some(version) => version,
            None => open_next_version_tx(&mut *conn, tenant, corpus.id, input.created_by).await?,
        },
    };
    if let Some(research_source_id) = input.research_source_id {
        let exists: Option<i32> =
            sqlx::query_scalar("SELECT 1 FROM research_source WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(research_source_id)
                .fetch_optional(&mut *conn)
                .await?;
        if exists.is_none() {
            return Err(ResearchCorpusStoreError::NotFound("research source"));
        }
    }
    if let Some(document_id) = input.document_id {
        let exists: Option<i32> =
            sqlx::query_scalar("SELECT 1 FROM document WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(document_id)
                .fetch_optional(&mut *conn)
                .await?;
        if exists.is_none() {
            return Err(ResearchCorpusStoreError::NotFound("document"));
        }
    }
    if let Some(source_id) = input.source_id {
        let exists: Option<i32> =
            sqlx::query_scalar("SELECT 1 FROM source WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(source_id)
                .fetch_optional(&mut *conn)
                .await?;
        if exists.is_none() {
            return Err(ResearchCorpusStoreError::NotFound("source"));
        }
    }
    // One corpus version carries each member once (R20 adversarial audit fix): adding the
    // same target twice is refused rather than pinned twice into the seal.
    let duplicate: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM research_corpus_member
          WHERE tenant_id = $1 AND corpus_version_id = $2
            AND research_source_id IS NOT DISTINCT FROM $3
            AND document_id IS NOT DISTINCT FROM $4
            AND source_id IS NOT DISTINCT FROM $5
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(version.id)
    .bind(input.research_source_id)
    .bind(input.document_id)
    .bind(input.source_id)
    .fetch_optional(&mut *conn)
    .await?;
    if duplicate.is_some() {
        return Err(ResearchCorpusStoreError::Invalid(
            "the corpus version already carries this member",
        ));
    }
    let ordinal: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(ordinal), -1) + 1 FROM research_corpus_member
          WHERE tenant_id = $1 AND corpus_version_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(version.id)
    .fetch_one(&mut *conn)
    .await?;
    let sql = format!(
        "INSERT INTO research_corpus_member
             (tenant_id, corpus_version_id, ordinal, research_source_id, document_id, source_id,
              note, meta, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING {MEMBER_COLUMNS}"
    );
    let member = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(version.id)
        .bind(ordinal)
        .bind(input.research_source_id)
        .bind(input.document_id)
        .bind(input.source_id)
        .bind(&input.note)
        .bind(&input.meta)
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok((version, member))
}

/// Open the corpus's next version, copying the latest version's members (without their pinned
/// hashes — a new version is re-sealed, never inheriting a seal).
async fn open_next_version_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    corpus_id: Uuid,
    created_by: Option<Uuid>,
) -> Result<ResearchCorpusVersionRow, ResearchCorpusStoreError> {
    let next_no: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version_no), 0) + 1 FROM research_corpus_version
          WHERE tenant_id = $1 AND corpus_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(corpus_id)
    .fetch_one(&mut *conn)
    .await?;
    let latest = corpus_latest_version_tx(&mut *conn, tenant, corpus_id).await?;
    let sql = format!(
        "INSERT INTO research_corpus_version (tenant_id, corpus_id, version_no, created_by)
         VALUES ($1, $2, $3, $4)
         RETURNING {VERSION_COLUMNS}"
    );
    let version: ResearchCorpusVersionRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(corpus_id)
        .bind(next_no)
        .bind(created_by)
        .fetch_one(&mut *conn)
        .await?;
    if let Some(latest) = latest {
        sqlx::query(
            "INSERT INTO research_corpus_member
                 (tenant_id, corpus_version_id, ordinal, research_source_id, document_id,
                  source_id, note, meta, created_by)
             SELECT tenant_id, $2, ordinal, research_source_id, document_id, source_id, note,
                    meta, $3
               FROM research_corpus_member
              WHERE tenant_id = $1 AND corpus_version_id = $4
              ORDER BY ordinal",
        )
        .bind(tenant.as_uuid())
        .bind(version.id)
        .bind(created_by)
        .bind(latest.id)
        .execute(&mut *conn)
        .await?;
    }
    Ok(version)
}

/// The content hash a member pins at seal: the document's hash, else the research source's
/// hash, else the canonical hash of the source row's identity.
async fn member_pin_hash_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    member: &ResearchCorpusMemberRow,
) -> Result<String, ResearchCorpusStoreError> {
    if let Some(document_id) = member.document_id {
        let hash: Option<Option<String>> = sqlx::query_scalar(
            "SELECT content_hash FROM document WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(document_id)
        .fetch_optional(&mut *conn)
        .await?;
        return match hash {
            None => Err(ResearchCorpusStoreError::NotFound("document")),
            Some(None) => Err(ResearchCorpusStoreError::DocumentWithoutHash),
            Some(Some(hash)) => Ok(hash),
        };
    }
    if let Some(research_source_id) = member.research_source_id {
        let hash: Option<String> = sqlx::query_scalar(
            "SELECT content_hash FROM research_source WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(research_source_id)
        .fetch_optional(&mut *conn)
        .await?;
        return hash.ok_or(ResearchCorpusStoreError::NotFound("research source"));
    }
    let Some(source_id) = member.source_id else {
        return Err(ResearchCorpusStoreError::Invalid(
            "a corpus member names at least one of research_source_id, document_id or source_id",
        ));
    };
    let row: Option<(String, String, String, Value, Option<String>, Value)> = sqlx::query_as(
        "SELECT key, title, kind, origin, licence, meta FROM source
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(source_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((key, title, kind, origin, licence, meta)) = row else {
        return Err(ResearchCorpusStoreError::NotFound("source"));
    };
    Ok(crate::research_source::source_identity_hash(
        &key,
        &title,
        &kind,
        &origin,
        licence.as_deref(),
        &meta,
    ))
}

/// Seal a corpus version: pin every member's content hash, record the member hash list and
/// its canonical hash, and freeze the version.
///
/// The version is the named `version_id`, or else the corpus's open version. Sealing an
/// already-sealed version is a no-op that returns it with its members. The member hashes are
/// written before the version flips to `sealed`, because the 0248 trigger refuses any member
/// write once the version is sealed.
pub async fn corpus_seal_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    corpus_id: Uuid,
    version_id: Option<Uuid>,
    sealed_by: Option<Uuid>,
) -> Result<SealedCorpus, ResearchCorpusStoreError> {
    let corpus = corpus_get_tx(&mut *conn, tenant, corpus_id).await?;
    sqlx::query("SELECT id FROM research_corpus WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
        .bind(tenant.as_uuid())
        .bind(corpus.id)
        .fetch_one(&mut *conn)
        .await?;
    let version = match version_id {
        Some(version_id) => {
            let version = corpus_version_get_tx(&mut *conn, tenant, version_id).await?;
            if version.corpus_id != corpus.id {
                return Err(ResearchCorpusStoreError::NotFound(
                    "research corpus version",
                ));
            }
            version
        }
        None => match corpus_open_version_tx(&mut *conn, tenant, corpus.id).await? {
            Some(version) => version,
            None => match corpus_latest_version_tx(&mut *conn, tenant, corpus.id).await? {
                Some(version) => version,
                None => {
                    return Err(ResearchCorpusStoreError::NotFound(
                        "research corpus version",
                    ));
                }
            },
        },
    };
    let members = corpus_members_list_tx(&mut *conn, tenant, version.id).await?;
    if version.status == "sealed" {
        return Ok(SealedCorpus { version, members });
    }
    if sealed_by.is_none() {
        return Err(ResearchCorpusStoreError::Invalid(
            "a corpus seal names the sealing member",
        ));
    }
    let mut hashes = Vec::with_capacity(members.len());
    for member in &members {
        let hash = member_pin_hash_tx(&mut *conn, tenant, member).await?;
        sqlx::query(
            "UPDATE research_corpus_member
                SET content_hash = $3
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(member.id)
        .bind(&hash)
        .execute(&mut *conn)
        .await?;
        hashes.push(json!({
            "member_id": member.id,
            "ordinal": member.ordinal,
            "research_source_id": member.research_source_id,
            "document_id": member.document_id,
            "source_id": member.source_id,
            "content_hash": hash,
        }));
    }
    let member_hashes = Value::Array(hashes);
    let hash = content_hash(&member_hashes);
    let sql = format!(
        "UPDATE research_corpus_version
            SET status = 'sealed',
                member_hashes = $3,
                content_hash = $4,
                sealed_by = $5,
                sealed_at = now(),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {VERSION_COLUMNS}"
    );
    let sealed: ResearchCorpusVersionRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(version.id)
        .bind(&member_hashes)
        .bind(&hash)
        .bind(sealed_by)
        .fetch_one(&mut *conn)
        .await?;
    let members = corpus_members_list_tx(&mut *conn, tenant, sealed.id).await?;
    Ok(SealedCorpus {
        version: sealed,
        members,
    })
}
