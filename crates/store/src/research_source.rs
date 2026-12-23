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
}

const SOURCE_COLUMNS: &str = "id, kind, title, authors, year, meta, rights, origin, source_id, \
                              document_id, content_hash, created_by, created_at";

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
              document_id, content_hash, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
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
