//! R2 of the research capability (`docs/plans/research-capability/README.md` §4.3 item 3;
//! tracking issue #3423): the bibliographic research source record.
//!
//! A `research_source` is the bibliographic identity of a work — DOI/PMID/arXiv/ISBN in
//! `meta`, title, authors, year, kind, rights class and origin — optionally linked to the
//! conveyor `source` row and the immutable `document` whose bytes it names. Its `content_hash`
//! is the canonical SHA-256 of the bibliographic record as registered
//! ([`conveyor_domain::compare::content_hash`]); the row is append-only
//! (`scripts/grants-runtime.sql`), so a correction is a new record and a corpus that sealed
//! the old record keeps resolving the exact content it pinned.
//!
//! The table is tenant-scoped with forced RLS; every query also binds `tenant_id` explicitly.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

/// Why a research source read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchSourceStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the source model refuses (`source_invalid`).
    #[error("source_invalid: {0}")]
    Invalid(&'static str),
}

/// One `research_source` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchSourceRow {
    /// Row id.
    pub id: Uuid,
    /// One of the closed source kinds (core, business, computer-science, legal, HTA).
    pub kind: String,
    /// The work's title.
    pub title: String,
    /// The author list (a JSON array of names or author objects).
    pub authors: Value,
    /// Publication year, when known.
    pub year: Option<i32>,
    /// External identifiers and other free metadata (DOI, PMID, arXiv, ISBN, ...).
    pub meta: Value,
    /// The rights class: store / process / display / export / redistribute and licence.
    pub rights: Value,
    /// Where the record came from: URL, retrieved_at, edition, ETag/Last-Modified, ...
    pub origin: Value,
    /// The conveyor `source` row this record may be linked to.
    pub source_id: Option<Uuid>,
    /// The immutable `document` whose bytes this record names.
    pub document_id: Option<Uuid>,
    /// SHA-256 of the canonical bibliographic record as registered.
    pub content_hash: String,
    /// Who registered the record.
    pub created_by: Option<Uuid>,
    /// Registration instant.
    pub created_at: DateTime<Utc>,
    /// How far the issuing authority was verified: `unverified | declared | verified | primary`
    /// (R20-K).
    pub authority_level: String,
}

/// One research source to register.
#[derive(Clone, Debug)]
pub struct NewResearchSource {
    /// One of the closed source kinds (core, business, computer-science, legal, HTA).
    pub kind: String,
    /// The work's title.
    pub title: String,
    /// The author list (a JSON array).
    pub authors: Value,
    /// Publication year, when known.
    pub year: Option<i32>,
    /// External identifiers and other free metadata (a JSON object).
    pub meta: Value,
    /// The rights class (a JSON object).
    pub rights: Value,
    /// Where the record came from (a JSON object).
    pub origin: Value,
    /// The conveyor `source` row to link, if any.
    pub source_id: Option<Uuid>,
    /// The immutable `document` to link, if any.
    pub document_id: Option<Uuid>,
    /// The registering actor.
    pub created_by: Option<Uuid>,
    /// How far the issuing authority was verified (`unverified | declared | verified | primary`,
    /// default `unverified`) (`R20-K`).
    pub authority_level: Option<String>,
}

const SOURCE_COLUMNS: &str = "id, kind, title, authors, year, meta, rights, origin, source_id, \
                              document_id, content_hash, created_by, created_at, authority_level";

/// The closed authority-verification vocabulary of a research source (`R20-K`).
pub const SOURCE_AUTHORITY_LEVELS: [&str; 4] = ["unverified", "declared", "verified", "primary"];

/// The canonical content hash of a bibliographic record as registered.
///
/// The hash covers exactly the fields the migration stores: the record's identity, not its
/// row id or timestamps. A corpus seal pins this hash, so a later edit of the record (which
/// the append-only grant forbids anyway) could never pass for the sealed content.
pub fn source_content_hash(input: &NewResearchSource) -> String {
    content_hash(&json!({
        "kind": input.kind,
        "title": input.title,
        "authors": input.authors,
        "year": input.year,
        "meta": input.meta,
        "rights": input.rights,
        "origin": input.origin,
    }))
}

/// The canonical identity hash of a knowledge `source` row, shared by the evidence spine and
/// the corpus seal so one `source` row has one identity hash everywhere.
pub fn source_identity_hash(
    key: &str,
    title: &str,
    kind: &str,
    origin: &Value,
    licence: Option<&str>,
    meta: &Value,
) -> String {
    content_hash(&json!({
        "key": key,
        "title": title,
        "kind": kind,
        "origin": origin,
        "licence": licence,
        "meta": meta,
    }))
}

/// Register one bibliographic source record in the caller's tenant.
///
/// The linked `source` and `document` rows must exist in the same tenant — a cross-tenant id
/// is a `404`, never a silent link. The record is append-only: there is no update.
pub async fn source_register_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewResearchSource,
) -> Result<ResearchSourceRow, ResearchSourceStoreError> {
    const KINDS: [&str; 28] = [
        // Core kinds.
        "journal_article",
        "book",
        "book_chapter",
        "report",
        "guideline",
        "regulation",
        "statute",
        "standard",
        "preprint",
        "dataset",
        "web_page",
        "other",
        // Business kinds.
        "market_report",
        "customer_data",
        "competitor_source",
        "survey",
        "internal_document",
        "web_capture",
        // Computer-science kinds.
        "paper",
        "repo",
        "benchmark",
        // Legal kinds.
        "case_law",
        "secondary",
        // Health-technology-assessment kinds.
        "clinical_trial",
        "systematic_review",
        "hta_report",
        "registry",
        "economic_model",
    ];
    if !KINDS.contains(&input.kind.as_str()) {
        return Err(ResearchSourceStoreError::Invalid(
            "kind is not a supported source kind",
        ));
    }
    if input.title.trim().is_empty() {
        return Err(ResearchSourceStoreError::Invalid("title must not be empty"));
    }
    if input
        .year
        .is_some_and(|year| !(1000..=9999).contains(&year))
    {
        return Err(ResearchSourceStoreError::Invalid(
            "year is between 1000 and 9999 when present",
        ));
    }
    if !input.authors.is_array() {
        return Err(ResearchSourceStoreError::Invalid(
            "authors must be a JSON array",
        ));
    }
    let authority_level = input
        .authority_level
        .as_deref()
        .map(str::trim)
        .filter(|level| !level.is_empty())
        .unwrap_or("unverified");
    if !SOURCE_AUTHORITY_LEVELS.contains(&authority_level) {
        return Err(ResearchSourceStoreError::Invalid(
            "authority_level is unverified, declared, verified or primary",
        ));
    }
    if !input.meta.is_object() || !input.rights.is_object() || !input.origin.is_object() {
        return Err(ResearchSourceStoreError::Invalid(
            "meta, rights and origin must be JSON objects",
        ));
    }
    if let Some(source_id) = input.source_id {
        let exists: Option<i32> =
            sqlx::query_scalar("SELECT 1 FROM source WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(source_id)
                .fetch_optional(&mut *conn)
                .await?;
        if exists.is_none() {
            return Err(ResearchSourceStoreError::NotFound("source"));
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
            return Err(ResearchSourceStoreError::NotFound("document"));
        }
    }
    let hash = source_content_hash(input);
    let sql = format!(
        "INSERT INTO research_source
             (tenant_id, kind, title, authors, year, meta, rights, origin, source_id,
              document_id, content_hash, created_by, authority_level)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
         RETURNING {SOURCE_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.kind)
        .bind(&input.title)
        .bind(&input.authors)
        .bind(input.year)
        .bind(&input.meta)
        .bind(&input.rights)
        .bind(&input.origin)
        .bind(input.source_id)
        .bind(input.document_id)
        .bind(&hash)
        .bind(input.created_by)
        .bind(authority_level)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one research source by id, in the caller's tenant.
pub async fn source_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    source_id: Uuid,
) -> Result<ResearchSourceRow, ResearchSourceStoreError> {
    let sql = format!(
        "SELECT {SOURCE_COLUMNS} FROM research_source
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(source_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchSourceStoreError::NotFound("research source"))
}

/// Find an existing research source by one external identifier (`doi`, `pmid`, `arxiv` or `url`).
///
/// The identifier may sit at the top level of `meta` (`meta->>'doi'`), under `meta.identifiers`
/// (`meta->'identifiers'->>'doi'`), as the generic `meta->>'identifier'`, or — for a URL — as the
/// source's `origin->>'url'`. The comparison is case-insensitive on the stored text; the match is
/// a dedupe lookup, never an edit (the row is append-only).
pub async fn source_find_by_identifier_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    identifier_key: &str,
    identifier_value: &str,
) -> Result<Option<ResearchSourceRow>, ResearchSourceStoreError> {
    if !matches!(
        identifier_key,
        "doi" | "pmid" | "arxiv" | "url" | "openalex" | "s2"
    ) {
        return Err(ResearchSourceStoreError::Invalid(
            "identifier_key is doi, pmid, arxiv, url, openalex or s2",
        ));
    }
    let value = identifier_value.trim();
    if value.is_empty() {
        return Err(ResearchSourceStoreError::Invalid(
            "identifier_value must not be empty",
        ));
    }
    let sql = format!(
        "SELECT {SOURCE_COLUMNS} FROM research_source
          WHERE tenant_id = $1
            AND (lower(meta ->> $2) = lower($3)
                 OR lower(meta -> 'identifiers' ->> $2) = lower($3)
                 OR lower(meta ->> 'identifier') = lower($3)
                 OR ($2 = 'url' AND lower(origin ->> 'url') = lower($3)))
          ORDER BY created_at ASC, id ASC
          LIMIT 1"
    );
    let row: Option<ResearchSourceRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(identifier_key)
        .bind(value)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

// ── R20-K — surveillance check record ──────────────────────────────────────────────────────

/// The closed surveillance-outcome vocabulary (`R20-K`).
pub const SURVEILLANCE_OUTCOMES: [&str; 4] = ["unchanged", "changed", "gone", "unreachable"];

/// One `research_surveillance_check` row: one surveillance observation of a registered source.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchSurveillanceCheckRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// The surveillance-checked research source.
    pub research_source_id: Uuid,
    /// `unchanged | changed | gone | unreachable`.
    pub outcome: String,
    /// Whether the check detected a change.
    pub change_detected: bool,
    /// The HTTP status seen, when a request was made.
    pub http_status: Option<i32>,
    /// The ETag seen, when any.
    pub etag: Option<String>,
    /// The Last-Modified value seen, when any.
    pub last_modified: Option<String>,
    /// The content hash seen, when computed.
    pub content_hash: Option<String>,
    /// The latest content hash of the same source recorded before this check, when any.
    pub previous_hash: Option<String>,
    /// Free detail.
    pub detail: String,
    /// Who ran the check.
    pub checked_by: Option<Uuid>,
    /// `user | agent | service`.
    pub checked_by_kind: String,
    /// When the check ran.
    pub checked_at: DateTime<Utc>,
    /// When the row was recorded.
    pub created_at: DateTime<Utc>,
}

/// One surveillance check to record (`R20-K`).
#[derive(Clone, Debug)]
pub struct NewSurveillanceCheck {
    /// The surveillance-checked research source.
    pub research_source_id: Uuid,
    /// `unchanged | changed | gone | unreachable`.
    pub outcome: String,
    /// The HTTP status seen, when a request was made.
    pub http_status: Option<i32>,
    /// The ETag seen, when any.
    pub etag: Option<String>,
    /// The Last-Modified value seen, when any.
    pub last_modified: Option<String>,
    /// The content hash seen, when computed.
    pub content_hash: Option<String>,
    /// Free detail.
    pub detail: String,
    /// The checking actor.
    pub checked_by: Option<Uuid>,
    /// `user | agent | service`.
    pub checked_by_kind: String,
}

const SURVEILLANCE_COLUMNS: &str = "id, tenant_id, research_source_id, outcome, change_detected, \
                                    http_status, etag, last_modified, content_hash, \
                                    previous_hash, detail, checked_by, checked_by_kind, \
                                    checked_at, created_at";

/// Record one surveillance check on a registered source (`R20-K`).
///
/// The outcome is reported and stored as an append-only fact: a `gone` (404) or `unreachable`
/// outcome sets `change_detected` when the source had a previous recorded hash, but the source
/// and its evidence are never modified or withdrawn — a withdrawal stays a separate human act.
/// `change_detected` is true when the outcome is `changed`/`gone`/`unreachable`, or when the
/// computed `content_hash` differs from the source's latest previously recorded hash.
pub async fn surveillance_check_record_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewSurveillanceCheck,
) -> Result<ResearchSurveillanceCheckRow, ResearchSourceStoreError> {
    if !SURVEILLANCE_OUTCOMES.contains(&input.outcome.as_str()) {
        return Err(ResearchSourceStoreError::Invalid(
            "outcome is unchanged, changed, gone or unreachable",
        ));
    }
    if let Some(status) = input.http_status
        && !(100..=599).contains(&status)
    {
        return Err(ResearchSourceStoreError::Invalid(
            "http_status is a three-digit HTTP status",
        ));
    }
    for hash in [input.content_hash.as_deref()].into_iter().flatten() {
        if hash.len() != 64
            || !hash
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        {
            return Err(ResearchSourceStoreError::Invalid(
                "content_hash must be a lowercase sha256 hex digest",
            ));
        }
    }
    if !["user", "agent", "service"].contains(&input.checked_by_kind.as_str()) {
        return Err(ResearchSourceStoreError::Invalid(
            "checked_by_kind is user, agent or service",
        ));
    }
    let source_exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM research_source WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(input.research_source_id)
            .fetch_optional(&mut *conn)
            .await?;
    if source_exists.is_none() {
        return Err(ResearchSourceStoreError::NotFound("research source"));
    }
    let previous_hash: Option<String> = sqlx::query_scalar(
        "SELECT content_hash FROM research_surveillance_check
          WHERE tenant_id = $1 AND research_source_id = $2 AND content_hash IS NOT NULL
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(input.research_source_id)
    .fetch_optional(&mut *conn)
    .await?;
    let change_detected = input.outcome != "unchanged"
        || match (&input.content_hash, &previous_hash) {
            (Some(current), Some(previous)) => current != previous,
            _ => false,
        };
    let sql = format!(
        "INSERT INTO research_surveillance_check
             (tenant_id, research_source_id, outcome, change_detected, http_status, etag,
              last_modified, content_hash, previous_hash, detail, checked_by, checked_by_kind)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
         RETURNING {SURVEILLANCE_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.research_source_id)
        .bind(&input.outcome)
        .bind(change_detected)
        .bind(input.http_status)
        .bind(
            input
                .etag
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty()),
        )
        .bind(
            input
                .last_modified
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty()),
        )
        .bind(input.content_hash.as_deref())
        .bind(previous_hash)
        .bind(input.detail.trim())
        .bind(input.checked_by)
        .bind(&input.checked_by_kind)
        .fetch_one(&mut *conn)
        .await?)
}

/// List the surveillance checks of one source, newest first (`R20-K`).
pub async fn surveillance_check_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    research_source_id: Uuid,
    limit: i64,
) -> Result<Vec<ResearchSurveillanceCheckRow>, ResearchSourceStoreError> {
    let limit = limit.clamp(1, 200);
    let sql = format!(
        "SELECT {SURVEILLANCE_COLUMNS} FROM research_surveillance_check
          WHERE tenant_id = $1 AND research_source_id = $2
          ORDER BY created_at DESC, id DESC
          LIMIT $3"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(research_source_id)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}
