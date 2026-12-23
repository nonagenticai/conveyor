//! R3 of the research capability (`docs/plans/research-capability/README.md` §4.3 item 3;
//! tracking issue #3423): the exact, hash-pinned evidence location.
//!
//! A `research_evidence` row names one target — a bibliographic `research_source`, an
//! immutable `document`, a knowledge `source` or a `source_passage` — its locator (text and/or
//! a typed selector object), the quote it points at, and the canonical `content_hash` the
//! target resolved to at capture. The hash is resolved by the store, never supplied by the
//! caller, in a fixed priority: the document bytes (`document.content_hash`) win, then the
//! bibliographic record (`research_source.content_hash`), then the passage content, then the
//! source identity. A document without a content hash is refused — an evidence location must
//! pin bytes.
//!
//! The row is append-only (`scripts/grants-runtime.sql`): a correction is a new evidence row.
//! `rights` is the rights snapshot in force at capture: the linked research source's rights
//! when there is one, the caller's object otherwise. The table is tenant-scoped with forced
//! RLS; every query also binds `tenant_id` explicitly.

use crate::research_source::source_identity_hash;
use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

/// The closed translation-status vocabulary of the bilingual review fields recorded on
/// `research_evidence.meta` and `research_claim.meta` under `translation_status` (`language`
/// carries the language tag).
pub const TRANSLATION_STATUSES: [&str; 4] = [
    "original",
    "machine_translated",
    "human_translated",
    "reviewed",
];

/// Why a research evidence read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchEvidenceStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the evidence model refuses (`evidence_invalid`).
    #[error("evidence_invalid: {0}")]
    Invalid(&'static str),
    /// The named document has no content hash to pin.
    #[error("evidence_document_without_hash: the document has no content hash to pin")]
    DocumentWithoutHash,
}

/// One `research_evidence` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchEvidenceRow {
    /// Row id.
    pub id: Uuid,
    /// The bibliographic record the evidence names, when it names one.
    pub research_source_id: Option<Uuid>,
    /// The immutable document the evidence names, when it names one.
    pub document_id: Option<Uuid>,
    /// The knowledge `source` row the evidence names, when it names one.
    pub source_id: Option<Uuid>,
    /// The `source_passage` the evidence names, when it names one.
    pub passage_id: Option<Uuid>,
    /// The human-readable locator (page, section, line, ...).
    pub locator: String,
    /// The typed selector (char range, page, section, ...).
    pub selector: Value,
    /// The quoted text the location points at.
    pub quote: String,
    /// The SHA-256 the target resolved to at capture.
    pub content_hash: String,
    /// The rights snapshot in force at capture.
    pub rights: Value,
    /// Free metadata.
    pub meta: Value,
    /// Who captured the evidence.
    pub captured_by: Option<Uuid>,
    /// Capture instant.
    pub created_at: DateTime<Utc>,
}

/// One evidence location to capture.
#[derive(Clone, Debug)]
pub struct NewResearchEvidence {
    /// The bibliographic record to name, if any.
    pub research_source_id: Option<Uuid>,
    /// The immutable document to name, if any.
    pub document_id: Option<Uuid>,
    /// The knowledge `source` to name, if any.
    pub source_id: Option<Uuid>,
    /// The `source_passage` to name, if any.
    pub passage_id: Option<Uuid>,
    /// The human-readable locator text.
    pub locator: String,
    /// The typed selector object (may be empty when the locator text is present).
    pub selector: Value,
    /// The quoted text.
    pub quote: String,
    /// The caller's rights object; the linked research source's rights win when there is one.
    pub rights: Option<Value>,
    /// Free metadata (a JSON object).
    pub meta: Value,
    /// The capturing actor.
    pub captured_by: Option<Uuid>,
}

/// How one evidence row resolves against its target today.
#[derive(Clone, Debug)]
pub struct EvidenceResolution {
    /// The document's content hash, when the evidence names a document.
    pub document_hash: Option<String>,
    /// The research source record's canonical hash, when it names one.
    pub research_source_hash: Option<String>,
    /// The hash the target resolves to now (same priority as capture).
    pub resolved_hash: Option<String>,
    /// True when the resolved hash still equals the hash pinned at capture.
    pub resolves: bool,
}

const EVIDENCE_COLUMNS: &str = "id, research_source_id, document_id, source_id, passage_id, \
                                locator, selector, quote, content_hash, rights, meta, \
                                captured_by, created_at";

/// The canonical hash of a `source_passage` row's content.
fn passage_content_hash(source_id: Uuid, ordinal: i32, locator: &str, content: &str) -> String {
    content_hash(&json!({
        "source_id": source_id,
        "ordinal": ordinal,
        "locator": locator,
        "content": content,
    }))
}

/// Capture one evidence location in the caller's tenant.
///
/// The target must exist in this tenant (a cross-tenant id is `NotFound`, never a silent
/// link), at least one target must be named, and the evidence must carry a locator (locator
/// text or a non-empty selector object). The content hash is resolved from the immutable
/// target — document bytes first, then the bibliographic record, then the passage content,
/// then the source identity — and the rights snapshot is the linked research source's rights
/// when there is one.
pub async fn evidence_capture_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewResearchEvidence,
) -> Result<ResearchEvidenceRow, ResearchEvidenceStoreError> {
    if input.research_source_id.is_none()
        && input.document_id.is_none()
        && input.source_id.is_none()
        && input.passage_id.is_none()
    {
        return Err(ResearchEvidenceStoreError::Invalid(
            "evidence names at least one of research_source_id, document_id, source_id or passage_id",
        ));
    }
    let locator = input.locator.trim().to_owned();
    let selector_is_empty = match &input.selector {
        Value::Object(map) => map.is_empty(),
        _ => {
            return Err(ResearchEvidenceStoreError::Invalid(
                "selector is a JSON object",
            ));
        }
    };
    if locator.is_empty() && selector_is_empty {
        return Err(ResearchEvidenceStoreError::Invalid(
            "evidence carries a locator: locator text or a non-empty selector object",
        ));
    }

    let mut document_hash: Option<String> = None;
    if let Some(document_id) = input.document_id {
        let row: Option<Option<String>> = sqlx::query_scalar(
            "SELECT content_hash FROM document WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(document_id)
        .fetch_optional(&mut *conn)
        .await?;
        match row {
            None => return Err(ResearchEvidenceStoreError::NotFound("document")),
            Some(None) => return Err(ResearchEvidenceStoreError::DocumentWithoutHash),
            Some(Some(hash)) => document_hash = Some(hash),
        }
    }

    let mut source_record_hash: Option<String> = None;
    let mut source_rights: Option<Value> = None;
    if let Some(research_source_id) = input.research_source_id {
        let row: Option<(String, Value)> = sqlx::query_as(
            "SELECT content_hash, rights FROM research_source
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(research_source_id)
        .fetch_optional(&mut *conn)
        .await?;
        match row {
            None => return Err(ResearchEvidenceStoreError::NotFound("research source")),
            Some((hash, rights)) => {
                source_record_hash = Some(hash);
                source_rights = Some(rights);
            }
        }
    }

    let mut passage_hash: Option<String> = None;
    if let Some(passage_id) = input.passage_id {
        let row: Option<(Uuid, i32, String, String)> = sqlx::query_as(
            "SELECT source_id, ordinal, locator, content FROM source_passage
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(passage_id)
        .fetch_optional(&mut *conn)
        .await?;
        match row {
            None => return Err(ResearchEvidenceStoreError::NotFound("source passage")),
            Some((source_id, ordinal, passage_locator, content)) => {
                passage_hash = Some(passage_content_hash(
                    source_id,
                    ordinal,
                    &passage_locator,
                    &content,
                ));
            }
        }
    }

    let mut identity_hash: Option<String> = None;
    if let Some(source_id) = input.source_id {
        let row: Option<(String, String, String, Value, Option<String>, Value)> = sqlx::query_as(
            "SELECT key, title, kind, origin, licence, meta FROM source
                  WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(source_id)
        .fetch_optional(&mut *conn)
        .await?;
        match row {
            None => return Err(ResearchEvidenceStoreError::NotFound("source")),
            Some((key, title, kind, origin, licence, meta)) => {
                identity_hash = Some(source_identity_hash(
                    &key,
                    &title,
                    &kind,
                    &origin,
                    licence.as_deref(),
                    &meta,
                ));
            }
        }
    }

    let hash = document_hash
        .or(source_record_hash)
        .or(passage_hash)
        .or(identity_hash)
        .ok_or(ResearchEvidenceStoreError::Invalid(
            "evidence resolves to no content hash",
        ))?;
    let rights = source_rights
        .or_else(|| input.rights.clone())
        .unwrap_or_else(|| json!({}));
    let sql = format!(
        "INSERT INTO research_evidence
             (tenant_id, research_source_id, document_id, source_id, passage_id, locator,
              selector, quote, content_hash, rights, meta, captured_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
         RETURNING {EVIDENCE_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.research_source_id)
        .bind(input.document_id)
        .bind(input.source_id)
        .bind(input.passage_id)
        .bind(&locator)
        .bind(&input.selector)
        .bind(input.quote.trim())
        .bind(&hash)
        .bind(&rights)
        .bind(&input.meta)
        .bind(input.captured_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one evidence row by id, in the caller's tenant.
pub async fn evidence_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    evidence_id: Uuid,
) -> Result<ResearchEvidenceRow, ResearchEvidenceStoreError> {
    let sql = format!(
        "SELECT {EVIDENCE_COLUMNS} FROM research_evidence
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(evidence_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchEvidenceStoreError::NotFound("research evidence"))
}

/// List the tenant's evidence, newest first, optionally narrowed to one source or document.
pub async fn evidence_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    research_source_id: Option<Uuid>,
    document_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<ResearchEvidenceRow>, ResearchEvidenceStoreError> {
    let sql = format!(
        "SELECT {EVIDENCE_COLUMNS} FROM research_evidence
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR research_source_id = $2)
            AND ($3::uuid IS NULL OR document_id = $3)
          ORDER BY created_at DESC, id DESC
          LIMIT $4"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(research_source_id)
        .bind(document_id)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Resolve one evidence row against its target today.
///
/// The hash is recomputed in the capture priority order and compared with the hash pinned on
/// the row; `resolves` is true when the target still resolves to exactly the pinned bytes.
pub async fn evidence_resolution_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    evidence: &ResearchEvidenceRow,
) -> Result<EvidenceResolution, ResearchEvidenceStoreError> {
    let mut document_hash: Option<String> = None;
    if let Some(document_id) = evidence.document_id {
        document_hash = sqlx::query_scalar(
            "SELECT content_hash FROM document WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(document_id)
        .fetch_optional(&mut *conn)
        .await?
        .flatten();
    }
    let mut research_source_hash: Option<String> = None;
    if let Some(research_source_id) = evidence.research_source_id {
        research_source_hash = sqlx::query_scalar(
            "SELECT content_hash FROM research_source WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(research_source_id)
        .fetch_optional(&mut *conn)
        .await?;
    }
    let mut passage_hash: Option<String> = None;
    if let Some(passage_id) = evidence.passage_id {
        let row: Option<(Uuid, i32, String, String)> = sqlx::query_as(
            "SELECT source_id, ordinal, locator, content FROM source_passage
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(passage_id)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some((source_id, ordinal, locator, content)) = row {
            passage_hash = Some(passage_content_hash(source_id, ordinal, &locator, &content));
        }
    }
    let mut identity_hash: Option<String> = None;
    if let Some(source_id) = evidence.source_id {
        let row: Option<(String, String, String, Value, Option<String>, Value)> = sqlx::query_as(
            "SELECT key, title, kind, origin, licence, meta FROM source
                  WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(source_id)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some((key, title, kind, origin, licence, meta)) = row {
            identity_hash = Some(source_identity_hash(
                &key,
                &title,
                &kind,
                &origin,
                licence.as_deref(),
                &meta,
            ));
        }
    }
    let resolved_hash = document_hash
        .clone()
        .or_else(|| research_source_hash.clone())
        .or(passage_hash)
        .or(identity_hash);
    let resolves = resolved_hash.as_deref() == Some(evidence.content_hash.as_str());
    Ok(EvidenceResolution {
        document_hash,
        research_source_hash,
        resolved_hash,
        resolves,
    })
}
