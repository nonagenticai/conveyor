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
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

/// The closed typed selector-kind vocabulary (R20-E, S5 of the source-delta register):
/// `page` (page, optional end_page), `char_range` (start, end), `section`, `paragraph`,
/// `quote`, `figure`, `table`, `xpath`, `time` (start, optional end) and `doi`. A selector
/// object with no `kind` member is a legacy free-form selector and stays accepted (the typed
/// union is additive); a selector with `kind` is validated against its kind's fields.
pub const EVIDENCE_SELECTOR_KINDS: [&str; 10] = [
    "page",
    "char_range",
    "section",
    "paragraph",
    "quote",
    "figure",
    "table",
    "xpath",
    "time",
    "doi",
];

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

/// The SHA-256 hex digest of the trimmed quoted text (R20-E).
pub fn quoted_text_digest(text: &str) -> String {
    let digest = Sha256::digest(text.trim().as_bytes());
    let mut hash = String::with_capacity(64);
    for byte in digest.iter() {
        use std::fmt::Write as _;
        let _ = write!(hash, "{byte:02x}");
    }
    hash
}

fn is_hex64(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn non_empty_str(map: &serde_json::Map<String, Value>, key: &str) -> bool {
    map.get(key)
        .and_then(Value::as_str)
        .is_some_and(|text| !text.trim().is_empty())
}

/// Validate an evidence selector: an empty object is accepted (the locator text carries the
/// location); a selector carrying `kind` must be one of [`EVIDENCE_SELECTOR_KINDS`] with that
/// kind's required fields; a selector with no `kind` is a legacy free-form selector; a
/// `quoted_text_digest`, when present, is 64 lowercase hex.
pub fn validate_selector(selector: &Value) -> Result<(), &'static str> {
    let Some(map) = selector.as_object() else {
        return Err("selector is a JSON object");
    };
    if map.is_empty() {
        return Ok(());
    }
    if let Some(kind_value) = map.get("kind") {
        let Some(kind) = kind_value.as_str() else {
            return Err("selector kind is a string");
        };
        if !EVIDENCE_SELECTOR_KINDS.contains(&kind) {
            return Err(
                "selector kind is page, char_range, section, paragraph, quote, figure, table, xpath, time or doi",
            );
        }
        match kind {
            "page" => {
                let page = map
                    .get("page")
                    .and_then(Value::as_u64)
                    .filter(|page| *page >= 1)
                    .ok_or("page selector carries page (>= 1)")?;
                if let Some(end_page) = map.get("end_page").and_then(Value::as_u64)
                    && end_page < page
                {
                    return Err("page selector end_page is not before page");
                }
            }
            "char_range" => {
                let start = map
                    .get("start")
                    .and_then(Value::as_u64)
                    .ok_or("char_range selector carries start (>= 0)")?;
                let end = map
                    .get("end")
                    .and_then(Value::as_u64)
                    .ok_or("char_range selector carries end")?;
                if end <= start {
                    return Err("char_range selector end is after start");
                }
            }
            "section" => {
                if !non_empty_str(map, "section") {
                    return Err("section selector carries a non-empty section");
                }
            }
            "paragraph" => {
                if map
                    .get("paragraph")
                    .and_then(Value::as_u64)
                    .filter(|paragraph| *paragraph >= 1)
                    .is_none()
                {
                    return Err("paragraph selector carries paragraph (>= 1)");
                }
            }
            "quote" => {
                if !non_empty_str(map, "quote") {
                    return Err("quote selector carries a non-empty quote");
                }
            }
            "figure" => {
                if !non_empty_str(map, "figure") {
                    return Err("figure selector carries a non-empty figure");
                }
            }
            "table" => {
                if !non_empty_str(map, "table") {
                    return Err("table selector carries a non-empty table");
                }
            }
            "xpath" => {
                if !non_empty_str(map, "xpath") {
                    return Err("xpath selector carries a non-empty xpath");
                }
            }
            "time" => {
                if !non_empty_str(map, "start") {
                    return Err("time selector carries a non-empty start");
                }
                if let Some(end) = map.get("end")
                    && !end.as_str().is_some_and(|text| !text.trim().is_empty())
                {
                    return Err("time selector end is non-empty text");
                }
            }
            "doi" => {
                if !non_empty_str(map, "doi") {
                    return Err("doi selector carries a non-empty doi");
                }
            }
            _ => return Err("unknown selector kind"),
        }
    }
    if let Some(digest) = map.get("quoted_text_digest")
        && !digest.as_str().is_some_and(is_hex64)
    {
        return Err("quoted_text_digest is 64 lowercase hex");
    }
    Ok(())
}

/// The quoted text a selector names: its `quoted_text`, its `quote`, or the capture quote.
fn selector_quoted_text<'a>(selector: &'a Value, quote: &'a str) -> Option<&'a str> {
    let map = selector.as_object()?;
    map.get("quoted_text")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .or_else(|| {
            map.get("quote")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty())
        })
        .or_else(|| {
            let quote = quote.trim();
            (!quote.is_empty()).then_some(quote)
        })
}

/// Pin `quoted_text_digest` into the selector: an explicit digest must be 64 lowercase hex and
/// match the quoted text when one is known; otherwise the digest of the quoted text is
/// recorded (R20-E).
pub fn sealed_selector(selector: &Value, quote: &str) -> Result<Value, &'static str> {
    let Some(map) = selector.as_object() else {
        return Err("selector is a JSON object");
    };
    let quoted = selector_quoted_text(selector, quote);
    let mut out = map.clone();
    if let Some(existing) = map.get("quoted_text_digest") {
        let Some(existing) = existing.as_str() else {
            return Err("quoted_text_digest is 64 lowercase hex");
        };
        if !is_hex64(existing) {
            return Err("quoted_text_digest is 64 lowercase hex");
        }
        if let Some(quoted) = quoted
            && existing != quoted_text_digest(quoted)
        {
            return Err("quoted_text_digest does not match the quoted text");
        }
    } else if let Some(quoted) = quoted {
        out.insert(
            "quoted_text_digest".to_owned(),
            Value::String(quoted_text_digest(quoted)),
        );
    }
    Ok(Value::Object(out))
}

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
    validate_selector(&input.selector).map_err(ResearchEvidenceStoreError::Invalid)?;
    let selector = sealed_selector(&input.selector, &input.quote)
        .map_err(ResearchEvidenceStoreError::Invalid)?;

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
        .bind(&selector)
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

/// The typed locator resolution of one evidence row (R20-E, S5).
#[derive(Clone, Debug)]
pub struct EvidenceLocatorResolution {
    /// The evidence row.
    pub evidence: ResearchEvidenceRow,
    /// The selector's `kind`, when the selector is typed.
    pub selector_kind: Option<String>,
    /// The recorded quoted-text digest, when present.
    pub quoted_text_digest: Option<String>,
    /// Whether the recorded digest matches the quoted text; `None` when no digest is recorded.
    pub quoted_text_digest_matches: Option<bool>,
    /// Whether the stored selector is well-formed under [`validate_selector`].
    pub selector_valid: bool,
    /// How the row resolves against its target today.
    pub resolution: EvidenceResolution,
}

/// Resolve one evidence row's locator (R20-E): re-validate the stored selector against the
/// typed union, compare the recorded quoted-text digest with the quoted text it names, and
/// recompute the target hash against the pinned one — the locator resolve round-trip.
pub async fn evidence_locator_resolve_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    evidence_id: Uuid,
) -> Result<EvidenceLocatorResolution, ResearchEvidenceStoreError> {
    let evidence = evidence_get_tx(&mut *conn, tenant, evidence_id).await?;
    let selector_valid = validate_selector(&evidence.selector).is_ok();
    let selector_kind = evidence
        .selector
        .get("kind")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let digest = evidence
        .selector
        .get("quoted_text_digest")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let matches = digest.as_ref().map(|digest| {
        selector_quoted_text(&evidence.selector, &evidence.quote)
            .map(quoted_text_digest)
            .is_some_and(|computed| &computed == digest)
    });
    let resolution = evidence_resolution_tx(&mut *conn, tenant, &evidence).await?;
    Ok(EvidenceLocatorResolution {
        evidence,
        selector_kind,
        quoted_text_digest: digest,
        quoted_text_digest_matches: matches,
        selector_valid,
        resolution,
    })
}

/// Find an existing evidence row for the same document, sealed selector, quote and pinned
/// hash — the idempotency lookup `research.source_capture` uses on retry.
pub async fn evidence_find_matching_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    document_id: Uuid,
    selector: &Value,
    quote: &str,
    content_hash: &str,
) -> Result<Option<ResearchEvidenceRow>, ResearchEvidenceStoreError> {
    let sql = format!(
        "SELECT {EVIDENCE_COLUMNS} FROM research_evidence
          WHERE tenant_id = $1 AND document_id = $2 AND selector = $3::jsonb
            AND quote = $4 AND content_hash = $5
          ORDER BY created_at, id LIMIT 1"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(document_id)
        .bind(selector)
        .bind(quote.trim())
        .bind(content_hash)
        .fetch_optional(&mut *conn)
        .await?)
}

// ── R20-M — field-level provenance and typed absence/completeness claims ──────────────────

/// The closed presence vocabulary of a field-provenance row (`R20-M`).
pub const FIELD_PRESENCE: [&str; 2] = ["present", "absent"];

/// The closed typed-absence vocabulary of a field-provenance row (`R20-M`).
pub const ABSENCE_REASONS: [&str; 5] = [
    "not_reported",
    "not_applicable",
    "withheld",
    "unavailable",
    "not_searched",
];

/// The closed completeness-claim vocabulary of a field-provenance row (`R20-M`).
pub const COMPLETENESS_CLAIMS: [&str; 3] = ["complete", "partial", "unknown"];

/// The closed target-kind vocabulary of a field-provenance row (`R20-M`).
pub const PROVENANCE_TARGET_KINDS: [&str; 3] = ["observation", "claim", "evidence"];

/// One `research_field_provenance` row: where one field of a research record came from.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchFieldProvenanceRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the provenance was recorded under.
    pub protocol_version_id: Uuid,
    /// `observation | claim | evidence`.
    pub target_kind: String,
    /// The target row id.
    pub target_id: Uuid,
    /// The JSON pointer of the field (RFC 6901; empty for the whole record).
    pub field_path: String,
    /// `present | absent`.
    pub presence: String,
    /// The typed absence reason (`not_reported | not_applicable | withheld | unavailable |
    /// not_searched`), present iff `presence = 'absent'`.
    pub absence_reason: Option<String>,
    /// `complete | partial | unknown`.
    pub completeness: String,
    /// The evidence row supporting the field or its absence, when named.
    pub evidence_id: Option<Uuid>,
    /// The locator inside the evidence (a JSON object).
    pub locator: Value,
    /// Free note.
    pub note: String,
    /// Who recorded it.
    pub created_by: Option<Uuid>,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// When it was recorded.
    pub created_at: DateTime<Utc>,
}

/// One field-provenance row to record (`R20-M`).
#[derive(Clone, Debug)]
pub struct NewFieldProvenance {
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the provenance is recorded under.
    pub protocol_version_id: Uuid,
    /// `observation | claim | evidence`.
    pub target_kind: String,
    /// The target row id.
    pub target_id: Uuid,
    /// The JSON pointer of the field (RFC 6901; empty for the whole record).
    pub field_path: String,
    /// `present | absent`.
    pub presence: String,
    /// The typed absence reason, required iff `presence = 'absent'`.
    pub absence_reason: Option<String>,
    /// `complete | partial | unknown`.
    pub completeness: String,
    /// The evidence row supporting the field or its absence, when named.
    pub evidence_id: Option<Uuid>,
    /// The locator inside the evidence (a JSON object, default `{}`).
    pub locator: Value,
    /// Free note.
    pub note: String,
    /// The recording actor.
    pub created_by: Option<Uuid>,
    /// `user | agent | service`.
    pub created_by_kind: String,
}

const FIELD_PROVENANCE_COLUMNS: &str = "id, tenant_id, project_id, protocol_version_id, \
                                         target_kind, target_id, field_path, presence, \
                                         absence_reason, completeness, evidence_id, locator, \
                                         note, created_by, created_by_kind, created_at";

/// Validate an RFC 6901 JSON pointer (empty, or `/`-prefixed with only `~0`/`~1` escapes).
fn valid_json_pointer(path: &str) -> bool {
    if path.is_empty() {
        return true;
    }
    if !path.starts_with('/') {
        return false;
    }
    let bytes = path.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'~' {
            if index + 1 >= bytes.len() || !matches!(bytes[index + 1], b'0' | b'1') {
                return false;
            }
            index += 2;
        } else {
            index += 1;
        }
    }
    true
}

/// Validate the provenance input before any write (`R20-M`).
fn validate_field_provenance(input: &NewFieldProvenance) -> Result<(), &'static str> {
    if !PROVENANCE_TARGET_KINDS.contains(&input.target_kind.as_str()) {
        return Err("target_kind is observation, claim or evidence");
    }
    if !valid_json_pointer(&input.field_path) {
        return Err("field_path is an RFC 6901 JSON pointer (empty, or starting with /)");
    }
    if !FIELD_PRESENCE.contains(&input.presence.as_str()) {
        return Err("presence is present or absent");
    }
    match (input.presence.as_str(), input.absence_reason.as_deref()) {
        ("absent", Some(reason)) if ABSENCE_REASONS.contains(&reason) => {}
        ("absent", Some(_)) => {
            return Err(
                "absence_reason is not_reported, not_applicable, withheld, unavailable or not_searched",
            );
        }
        ("absent", None) => {
            return Err("an absent field carries its typed absence_reason");
        }
        ("present", Some(_)) => {
            return Err("a present field carries no absence_reason");
        }
        _ => {}
    }
    if !COMPLETENESS_CLAIMS.contains(&input.completeness.as_str()) {
        return Err("completeness is complete, partial or unknown");
    }
    if !input.locator.is_object() {
        return Err("locator must be a JSON object");
    }
    if !["user", "agent", "service"].contains(&input.created_by_kind.as_str()) {
        return Err("created_by_kind is user, agent or service");
    }
    Ok(())
}

/// Record one field-provenance row: the JSON pointer, its presence or typed absence, the
/// completeness claim and the supporting evidence/locator (`R20-M`).
pub async fn field_provenance_set_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewFieldProvenance,
) -> Result<ResearchFieldProvenanceRow, ResearchEvidenceStoreError> {
    validate_field_provenance(input).map_err(ResearchEvidenceStoreError::Invalid)?;
    let version_exists: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM research_protocol_version v
           JOIN research_protocol p ON p.tenant_id = v.tenant_id AND p.id = v.protocol_id
          WHERE v.tenant_id = $1 AND v.id = $2 AND p.project_id = $3",
    )
    .bind(tenant.as_uuid())
    .bind(input.protocol_version_id)
    .bind(input.project_id)
    .fetch_optional(&mut *conn)
    .await?;
    if version_exists.is_none() {
        return Err(ResearchEvidenceStoreError::NotFound(
            "research protocol version",
        ));
    }
    let target_exists: Option<i32> = match input.target_kind.as_str() {
        "observation" => {
            sqlx::query_scalar(
                "SELECT 1 FROM research_observation WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(input.target_id)
            .fetch_optional(&mut *conn)
            .await?
        }
        "claim" => {
            sqlx::query_scalar("SELECT 1 FROM research_claim WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(input.target_id)
                .fetch_optional(&mut *conn)
                .await?
        }
        _ => {
            sqlx::query_scalar("SELECT 1 FROM research_evidence WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(input.target_id)
                .fetch_optional(&mut *conn)
                .await?
        }
    };
    if target_exists.is_none() {
        return Err(ResearchEvidenceStoreError::NotFound(
            match input.target_kind.as_str() {
                "observation" => "research observation",
                "claim" => "research claim",
                _ => "research evidence",
            },
        ));
    }
    if let Some(evidence_id) = input.evidence_id {
        let evidence_exists: Option<i32> =
            sqlx::query_scalar("SELECT 1 FROM research_evidence WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(evidence_id)
                .fetch_optional(&mut *conn)
                .await?;
        if evidence_exists.is_none() {
            return Err(ResearchEvidenceStoreError::NotFound("research evidence"));
        }
    }
    let sql = format!(
        "INSERT INTO research_field_provenance
             (tenant_id, project_id, protocol_version_id, target_kind, target_id, field_path,
              presence, absence_reason, completeness, evidence_id, locator, note, created_by,
              created_by_kind)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
         RETURNING {FIELD_PROVENANCE_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.project_id)
        .bind(input.protocol_version_id)
        .bind(&input.target_kind)
        .bind(input.target_id)
        .bind(&input.field_path)
        .bind(&input.presence)
        .bind(input.absence_reason.as_deref())
        .bind(&input.completeness)
        .bind(input.evidence_id)
        .bind(&input.locator)
        .bind(input.note.trim())
        .bind(input.created_by)
        .bind(&input.created_by_kind)
        .fetch_one(&mut *conn)
        .await?)
}

/// Read one field-provenance row of this tenant.
pub async fn field_provenance_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    provenance_id: Uuid,
) -> Result<Option<ResearchFieldProvenanceRow>, ResearchEvidenceStoreError> {
    let sql = format!(
        "SELECT {FIELD_PROVENANCE_COLUMNS} FROM research_field_provenance
          WHERE tenant_id = $1 AND id = $2"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(provenance_id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// List the field-provenance rows of one target, newest first, optionally narrowed to one
/// JSON pointer (`R20-M`).
pub async fn field_provenance_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    target_kind: &str,
    target_id: Uuid,
    field_path: Option<&str>,
    limit: i64,
) -> Result<Vec<ResearchFieldProvenanceRow>, ResearchEvidenceStoreError> {
    if !PROVENANCE_TARGET_KINDS.contains(&target_kind) {
        return Err(ResearchEvidenceStoreError::Invalid(
            "target_kind is observation, claim or evidence",
        ));
    }
    if let Some(path) = field_path
        && !valid_json_pointer(path)
    {
        return Err(ResearchEvidenceStoreError::Invalid(
            "field_path is an RFC 6901 JSON pointer (empty, or starting with /)",
        ));
    }
    let limit = limit.clamp(1, 200);
    let sql = format!(
        "SELECT {FIELD_PROVENANCE_COLUMNS} FROM research_field_provenance
          WHERE tenant_id = $1 AND target_kind = $2 AND target_id = $3
            AND ($4::text IS NULL OR field_path = $4)
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(target_kind)
        .bind(target_id)
        .bind(field_path)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}
