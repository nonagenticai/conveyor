#![forbid(unsafe_code)]
//! The typed blog evidence ledger (R09, conveyor#1979).
//!
//! The five tables `migrations/0167_blog_evidence.sql` creates are the authoritative dossier
//! record: [`insert_merged_dossier_tx`] writes a merged dossier's claims, artefacts and open
//! questions in the caller's one transaction, [`read_dossier_tx`] reads it back by
//! `(tenant, dossier_id)`, the three `claims_by_*_tx` reads serve cross-article queries, and
//! [`insert_review_tx`] / [`insert_article_evidence_tx`] write the review and beat-to-claim rows
//! idempotently.
//!
//! Every function is `_tx`: the caller has opened the tenant-scoped transaction with
//! [`begin_scoped`](crate::begin_scoped) (CONTRACT §7), so the rows share the handler's
//! transaction — a merge cannot leave the document without its rows, or the rows without their
//! document. A repeated merge inserts the same `(tenant, dossier, stable id)` and every insert is
//! `ON CONFLICT DO NOTHING`; idempotency is the unique key, never the row id.
//!
//! Every table is ENABLE/FORCE ROW LEVEL SECURITY on `app_current_tenant()` (0156's pattern).
//! The reads and writes also bind `tenant_id` explicitly: RLS is the backstop, not the only
//! filter — an unscoped read returns zero rows and an unscoped write is refused.

use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, Utc};
use conveyor_domain::TenantId;
use serde::Serialize;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// The claim's columns, in [`ClaimRow`] order.
const CLAIM_COLUMNS: &str = "id, tenant_id, dossier_id, dossier_slug, dossier_sha256, \
                             document_id, stable_id, ordinal, claim_text, source_id, chapters, \
                             pages, quote, quote_page, created_at";

/// The artefact's columns, in [`ArtefactRow`] order.
const ARTEFACT_COLUMNS: &str =
    "id, tenant_id, claim_id, kind, ref, observed_date, note, created_at";

/// The open question's columns, in [`OpenQuestionRow`] order.
const OPEN_QUESTION_COLUMNS: &str = "id, tenant_id, dossier_id, dossier_slug, dossier_sha256, \
                                     document_id, stable_id, question_text, status, created_at";

/// The review's columns, in [`ReviewRow`] order.
const REVIEW_COLUMNS: &str = "id, tenant_id, dossier_id, dossier_slug, article_slug, \
                              checklist_version, dossier_sha256, document_id, reviewer, verdict, \
                              findings, created_at";

/// One `blog_claim` row.
#[derive(Clone, Debug, sqlx::FromRow, Serialize)]
pub struct ClaimRow {
    /// Row id.
    pub id: Uuid,
    /// The tenant.
    pub tenant_id: Uuid,
    /// The content-addressed dossier id (UUIDv5 over tenant + sha256), never the slug.
    pub dossier_id: String,
    /// The human article slug, for lookup.
    pub dossier_slug: String,
    /// The dossier bytes that first wrote the row.
    pub dossier_sha256: String,
    /// The stored export document the rows were merged with, when one was written.
    pub document_id: Option<Uuid>,
    /// The deterministic content id merge assigned (`c07`).
    pub stable_id: String,
    /// The claim's position in the merged dossier.
    pub ordinal: i32,
    /// The claim text.
    pub claim_text: String,
    /// The resolved source id; `None` is a conveyor claim.
    pub source_id: Option<String>,
    /// The source's chapter(s), required for a source claim.
    pub chapters: Option<Vec<String>>,
    /// The cited span, required for a source claim.
    pub pages: Option<String>,
    /// The quote, when the claim carries one.
    pub quote: Option<String>,
    /// The quote's page, required when `quote` is present.
    pub quote_page: Option<i32>,
    /// When the row was written.
    pub created_at: DateTime<Utc>,
}

/// One `blog_artefact` row.
#[derive(Clone, Debug, sqlx::FromRow, Serialize)]
pub struct ArtefactRow {
    /// Row id.
    pub id: Uuid,
    /// The tenant.
    pub tenant_id: Uuid,
    /// The claim the artefact evidences.
    pub claim_id: Uuid,
    /// `repo_path` | `pull_request` | `migration` | `metric` | `deployment`.
    pub kind: String,
    /// The dated reference.
    #[sqlx(rename = "ref")]
    #[serde(rename = "ref")]
    pub reference: String,
    /// When the artefact was observed.
    pub observed_date: NaiveDate,
    /// An optional note.
    pub note: Option<String>,
    /// When the row was written.
    pub created_at: DateTime<Utc>,
}

/// One `blog_open_question` row.
#[derive(Clone, Debug, sqlx::FromRow, Serialize)]
pub struct OpenQuestionRow {
    /// Row id.
    pub id: Uuid,
    /// The tenant.
    pub tenant_id: Uuid,
    /// The content-addressed dossier id (UUIDv5 over tenant + sha256), never the slug.
    pub dossier_id: String,
    /// The human article slug, for lookup.
    pub dossier_slug: String,
    /// The dossier bytes that first wrote the row.
    pub dossier_sha256: String,
    /// The stored export document the rows were merged with, when one was written.
    pub document_id: Option<Uuid>,
    /// The question's deterministic id.
    pub stable_id: String,
    /// The question.
    pub question_text: String,
    /// `open` | `resolved` | `waived`.
    pub status: String,
    /// When the row was written.
    pub created_at: DateTime<Utc>,
}

/// One `blog_article_evidence` row.
#[derive(Clone, Debug, sqlx::FromRow, Serialize)]
pub struct ArticleEvidenceRow {
    /// Row id.
    pub id: Uuid,
    /// The tenant.
    pub tenant_id: Uuid,
    /// The article the beat belongs to.
    pub article_slug: String,
    /// The claim placed in the beat.
    pub claim_id: Uuid,
    /// `claim` | `classical` | `transfer` | `mechanism` | `evidence` | `frontier` | `action` |
    /// `questions`.
    pub beat: String,
    /// When the row was written.
    pub created_at: DateTime<Utc>,
}

/// One `blog_review` row.
#[derive(Clone, Debug, sqlx::FromRow, Serialize)]
pub struct ReviewRow {
    /// Row id.
    pub id: Uuid,
    /// The tenant.
    pub tenant_id: Uuid,
    /// The content-addressed dossier id (UUIDv5 over tenant + sha256), never the slug.
    pub dossier_id: String,
    /// The human article slug, for lookup.
    pub dossier_slug: String,
    /// The article reviewed.
    pub article_slug: String,
    /// The checklist version applied.
    pub checklist_version: String,
    /// The exact dossier bytes reviewed.
    pub dossier_sha256: String,
    /// The stored export document the review was merged with, when one was written.
    pub document_id: Option<Uuid>,
    /// Who reviewed.
    pub reviewer: String,
    /// `pass` | `fail` | `waived`.
    pub verdict: String,
    /// Per §13 row: check, verdict, evidence.
    pub findings: Value,
    /// When the row was written.
    pub created_at: DateTime<Utc>,
}

/// A claim about to be merged.
#[derive(Clone, Debug)]
pub struct NewClaim {
    /// The deterministic content id merge assigned.
    pub stable_id: String,
    /// The claim's position in the merged dossier.
    pub ordinal: i32,
    /// The claim text.
    pub claim_text: String,
    /// The resolved source id; `None` is a conveyor claim.
    pub source_id: Option<String>,
    /// The source's chapter(s).
    pub chapters: Option<Vec<String>>,
    /// The cited span.
    pub pages: Option<String>,
    /// The quote, when the claim carries one.
    pub quote: Option<String>,
    /// The quote's page.
    pub quote_page: Option<i32>,
}

/// An artefact about to be merged; `claim_stable_id` names the claim it evidences.
#[derive(Clone, Debug)]
pub struct NewArtefact {
    /// The stable id of the claim this artefact belongs to.
    pub claim_stable_id: String,
    /// `repo_path` | `pull_request` | `migration` | `metric` | `deployment`.
    pub kind: String,
    /// The dated reference.
    pub reference: String,
    /// When the artefact was observed.
    pub observed_date: NaiveDate,
    /// An optional note.
    pub note: Option<String>,
}

/// An open question about to be merged.
#[derive(Clone, Debug)]
pub struct NewOpenQuestion {
    /// The question's deterministic id.
    pub stable_id: String,
    /// The question.
    pub question_text: String,
}

/// A review verdict about to be recorded.
#[derive(Clone, Debug)]
pub struct NewReview {
    /// The article reviewed.
    pub article_slug: String,
    /// The checklist version applied.
    pub checklist_version: String,
    /// The exact dossier bytes reviewed.
    pub dossier_sha256: String,
    /// Who reviewed.
    pub reviewer: String,
    /// `pass` | `fail` | `waived`.
    pub verdict: String,
    /// Per §13 row: check, verdict, evidence.
    pub findings: Value,
}

/// One beat-to-claim placement about to be recorded.
#[derive(Clone, Debug)]
pub struct NewArticleEvidence {
    /// The claim placed in the beat.
    pub claim_id: Uuid,
    /// The beat.
    pub beat: String,
}

/// One article's claim together with the beat it was placed in.
#[derive(Clone, Debug, sqlx::FromRow, Serialize)]
pub struct ArticleClaim {
    /// The beat the claim was placed in.
    pub beat: String,
    /// The claim, flattened into the same row.
    #[sqlx(flatten)]
    #[serde(flatten)]
    pub claim: ClaimRow,
}

/// A dossier read back from the rows.
#[derive(Clone, Debug, Serialize)]
pub struct DossierRows {
    /// The dossier's claims, in ordinal order.
    pub claims: Vec<ClaimRow>,
    /// Their artefacts.
    pub artefacts: Vec<ArtefactRow>,
    /// The dossier's open questions.
    pub open_questions: Vec<OpenQuestionRow>,
}

/// What the evidence store refuses.
#[derive(Debug, thiserror::Error)]
pub enum BlogEvidenceError {
    /// An artefact named a stable id the merged dossier does not carry.
    #[error("artefact names stable id {0}, which is not in the merged dossier")]
    UnresolvedClaim(String),
    /// An article-evidence row named a claim that is not in this tenant.
    #[error("claim {0} does not exist in this tenant")]
    UnknownClaim(Uuid),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// The content-addressed identity a merged dossier's rows carry.
///
/// `id` is the UUIDv5 over the tenant and the canonical bytes' sha256 (the one derivation every
/// consumer shares), never the article slug; `slug` is the human article slug; `document_id` is the
/// export document written in the same transaction, when there is one.
#[derive(Clone, Copy, Debug)]
pub struct DossierIdentity<'a> {
    /// The content-addressed dossier id (UUIDv5 over tenant + sha256).
    pub id: &'a str,
    /// The human article slug, for lookup.
    pub slug: &'a str,
    /// The stored export document the rows were merged with.
    pub document_id: Option<Uuid>,
}

/// Insert one merged dossier's claims, artefacts and open questions, idempotently.
///
/// `identity.id` is the content-addressed dossier id (UUIDv5 over the tenant and the canonical
/// bytes' sha256); `identity.slug` is the human article slug; `identity.document_id` is the export
/// document written in the same transaction, when there is one. The first row with a
/// `(tenant_id, dossier_id, stable_id)` key wins: a repeat merge inserts nothing and returns the
/// rows already stored. The artefacts resolve their claim by stable id in the same dossier; an
/// artefact naming a stable id the dossier does not carry is
/// [`BlogEvidenceError::UnresolvedClaim`], never a silent drop. The caller's transaction is the
/// atomicity boundary: the dossier document and these rows must share it.
pub async fn insert_merged_dossier_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    identity: DossierIdentity<'_>,
    dossier_sha256: &str,
    claims: &[NewClaim],
    artefacts: &[NewArtefact],
    open_questions: &[NewOpenQuestion],
) -> Result<DossierRows, BlogEvidenceError> {
    let mut claim_ids: HashMap<&str, Uuid> = HashMap::with_capacity(claims.len());
    for claim in claims {
        let inserted: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO blog_claim (tenant_id, dossier_id, dossier_slug, dossier_sha256, \
                                     document_id, stable_id, ordinal, claim_text, source_id, \
                                     chapters, pages, quote, quote_page) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13) \
             ON CONFLICT (tenant_id, dossier_id, stable_id) DO NOTHING \
             RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(identity.id)
        .bind(identity.slug)
        .bind(dossier_sha256)
        .bind(identity.document_id)
        .bind(&claim.stable_id)
        .bind(claim.ordinal)
        .bind(&claim.claim_text)
        .bind(claim.source_id.as_deref())
        .bind(claim.chapters.as_deref())
        .bind(claim.pages.as_deref())
        .bind(claim.quote.as_deref())
        .bind(claim.quote_page)
        .fetch_optional(&mut *conn)
        .await?;
        let id = match inserted {
            Some(id) => id,
            // The row already existed (a repeat merge); the unique key resolved it.
            None => {
                sqlx::query_scalar(
                    "SELECT id FROM blog_claim \
                  WHERE tenant_id = $1 AND dossier_id = $2 AND stable_id = $3",
                )
                .bind(tenant.as_uuid())
                .bind(identity.id)
                .bind(&claim.stable_id)
                .fetch_one(&mut *conn)
                .await?
            }
        };
        claim_ids.insert(claim.stable_id.as_str(), id);
    }

    for artefact in artefacts {
        let claim_id = claim_ids
            .get(artefact.claim_stable_id.as_str())
            .copied()
            .ok_or_else(|| BlogEvidenceError::UnresolvedClaim(artefact.claim_stable_id.clone()))?;
        sqlx::query(
            "INSERT INTO blog_artefact (tenant_id, claim_id, kind, ref, observed_date, note) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             ON CONFLICT (tenant_id, claim_id, kind, ref) DO NOTHING",
        )
        .bind(tenant.as_uuid())
        .bind(claim_id)
        .bind(&artefact.kind)
        .bind(&artefact.reference)
        .bind(artefact.observed_date)
        .bind(artefact.note.as_deref())
        .execute(&mut *conn)
        .await?;
    }

    for question in open_questions {
        sqlx::query(
            "INSERT INTO blog_open_question \
                 (tenant_id, dossier_id, dossier_slug, dossier_sha256, document_id, stable_id, \
                  question_text) \
             VALUES ($1, $2, $3, $4, $5, $6, $7) \
             ON CONFLICT (tenant_id, dossier_id, stable_id) DO NOTHING",
        )
        .bind(tenant.as_uuid())
        .bind(identity.id)
        .bind(identity.slug)
        .bind(dossier_sha256)
        .bind(identity.document_id)
        .bind(&question.stable_id)
        .bind(&question.question_text)
        .execute(&mut *conn)
        .await?;
    }

    read_dossier_tx(conn, tenant, identity.id).await
}

/// Read one dossier's rows by `(tenant, dossier_id)`.
///
/// An unknown dossier reads as empty rather than as an error: the caller distinguishes "no rows"
/// from "not yet merged". The artefacts are the dossier's claims' artefacts, resolved in the same
/// tenant scope (a claim id from another tenant is invisible).
pub async fn read_dossier_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    dossier_id: &str,
) -> Result<DossierRows, BlogEvidenceError> {
    let claims = sqlx::query_as::<_, ClaimRow>(AssertSqlSafe(format!(
        "SELECT {CLAIM_COLUMNS} FROM blog_claim \
          WHERE tenant_id = $1 AND dossier_id = $2 \
          ORDER BY ordinal ASC, stable_id ASC"
    )))
    .bind(tenant.as_uuid())
    .bind(dossier_id)
    .fetch_all(&mut *conn)
    .await?;

    let artefacts = sqlx::query_as::<_, ArtefactRow>(AssertSqlSafe(format!(
        "SELECT {ARTEFACT_COLUMNS} FROM blog_artefact \
          WHERE tenant_id = $1 \
            AND claim_id IN (SELECT id FROM blog_claim \
                              WHERE tenant_id = $1 AND dossier_id = $2) \
          ORDER BY kind ASC, ref ASC"
    )))
    .bind(tenant.as_uuid())
    .bind(dossier_id)
    .fetch_all(&mut *conn)
    .await?;

    let open_questions = sqlx::query_as::<_, OpenQuestionRow>(AssertSqlSafe(format!(
        "SELECT {OPEN_QUESTION_COLUMNS} FROM blog_open_question \
          WHERE tenant_id = $1 AND dossier_id = $2 \
          ORDER BY stable_id ASC"
    )))
    .bind(tenant.as_uuid())
    .bind(dossier_id)
    .fetch_all(&mut *conn)
    .await?;

    Ok(DossierRows {
        claims,
        artefacts,
        open_questions,
    })
}

/// This tenant's claims citing one source, across every dossier.
pub async fn claims_by_source_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    source_id: &str,
) -> Result<Vec<ClaimRow>, BlogEvidenceError> {
    let rows = sqlx::query_as::<_, ClaimRow>(AssertSqlSafe(format!(
        "SELECT {CLAIM_COLUMNS} FROM blog_claim \
          WHERE tenant_id = $1 AND source_id = $2 \
          ORDER BY dossier_id ASC, ordinal ASC, stable_id ASC"
    )))
    .bind(tenant.as_uuid())
    .bind(source_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

/// This tenant's claims carrying one stable id, across every dossier.
pub async fn claims_by_stable_id_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    stable_id: &str,
) -> Result<Vec<ClaimRow>, BlogEvidenceError> {
    let rows = sqlx::query_as::<_, ClaimRow>(AssertSqlSafe(format!(
        "SELECT {CLAIM_COLUMNS} FROM blog_claim \
          WHERE tenant_id = $1 AND stable_id = $2 \
          ORDER BY dossier_id ASC"
    )))
    .bind(tenant.as_uuid())
    .bind(stable_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

/// One article's claims with the beat each was placed in, in beat order.
pub async fn claims_by_article_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    article_slug: &str,
) -> Result<Vec<ArticleClaim>, BlogEvidenceError> {
    let rows = sqlx::query_as::<_, ArticleClaim>(
        "SELECT e.beat, c.id, c.tenant_id, c.dossier_id, c.dossier_slug, c.dossier_sha256, \
                c.document_id, c.stable_id, c.ordinal, c.claim_text, c.source_id, c.chapters, \
                c.pages, c.quote, c.quote_page, c.created_at \
           FROM blog_article_evidence e \
           JOIN blog_claim c ON c.id = e.claim_id \
          WHERE e.tenant_id = $1 AND e.article_slug = $2 \
          ORDER BY e.beat ASC, c.ordinal ASC, c.stable_id ASC",
    )
    .bind(tenant.as_uuid())
    .bind(article_slug)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

/// Filters for [`claims_query_tx`]. Every field is optional; an absent field is no constraint.
#[derive(Clone, Debug, Default)]
pub struct ClaimsQueryFilter {
    /// One claim's deterministic stable id.
    pub stable_id: Option<String>,
    /// The source the claim cites, across every dossier.
    pub source_id: Option<String>,
    /// An article the claim is placed in, through `blog_article_evidence`.
    pub article_slug: Option<String>,
    /// A `blog_artefact.kind` one of the claim's artefacts carries.
    pub kind: Option<String>,
    /// Only claims written at or after this instant.
    pub since: Option<DateTime<Utc>>,
    /// Join each claim's artefacts into the returned row.
    pub include_artefacts: bool,
    /// Join the latest review of the claim's dossier into the returned row.
    pub include_review: bool,
}

/// One claim with the joined rows, as [`claims_query_tx`] returns it.
#[derive(Clone, Debug, Serialize)]
pub struct ClaimQueryRow {
    /// The claim.
    pub claim: ClaimRow,
    /// The claim's artefacts, when `include_artefacts` was set (empty otherwise).
    pub artefacts: Vec<ArtefactRow>,
    /// The latest review of the claim's dossier, when `include_review` was set.
    pub review: Option<ReviewRow>,
}

/// Query this tenant's claims with the optional filters, in a deterministic order.
///
/// The filters compose (every present one narrows the set); `article_slug` and `kind` are `EXISTS`
/// predicates so a claim is returned once however many matching rows it has. The order is
/// `(dossier_id, ordinal, stable_id)`. Artefacts and the dossier's latest review are joined only
/// when asked, so a filter-only read stays one statement.
pub async fn claims_query_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    filter: &ClaimsQueryFilter,
) -> Result<Vec<ClaimQueryRow>, BlogEvidenceError> {
    let mut sql = format!("SELECT {CLAIM_COLUMNS} FROM blog_claim c WHERE c.tenant_id = $1");
    let mut next = 1u32;
    if filter.stable_id.is_some() {
        next += 1;
        sql.push_str(&format!(" AND c.stable_id = ${next}"));
    }
    if filter.source_id.is_some() {
        next += 1;
        sql.push_str(&format!(" AND c.source_id = ${next}"));
    }
    if filter.article_slug.is_some() {
        next += 1;
        sql.push_str(&format!(
            " AND EXISTS (SELECT 1 FROM blog_article_evidence e \
              WHERE e.tenant_id = $1 AND e.claim_id = c.id AND e.article_slug = ${next})"
        ));
    }
    if filter.kind.is_some() {
        next += 1;
        sql.push_str(&format!(
            " AND EXISTS (SELECT 1 FROM blog_artefact a \
              WHERE a.tenant_id = $1 AND a.claim_id = c.id AND a.kind = ${next})"
        ));
    }
    if filter.since.is_some() {
        next += 1;
        sql.push_str(&format!(" AND c.created_at >= ${next}"));
    }
    sql.push_str(" ORDER BY c.dossier_id ASC, c.ordinal ASC, c.stable_id ASC");

    let mut query = sqlx::query_as::<_, ClaimRow>(AssertSqlSafe(sql)).bind(tenant.as_uuid());
    if let Some(value) = filter.stable_id.as_deref() {
        query = query.bind(value);
    }
    if let Some(value) = filter.source_id.as_deref() {
        query = query.bind(value);
    }
    if let Some(value) = filter.article_slug.as_deref() {
        query = query.bind(value);
    }
    if let Some(value) = filter.kind.as_deref() {
        query = query.bind(value);
    }
    if let Some(value) = filter.since {
        query = query.bind(value);
    }
    let claims = query.fetch_all(&mut *conn).await?;
    if claims.is_empty() {
        return Ok(Vec::new());
    }

    let claim_ids: Vec<Uuid> = claims.iter().map(|claim| claim.id).collect();
    let mut artefacts_by_claim: HashMap<Uuid, Vec<ArtefactRow>> = HashMap::new();
    if filter.include_artefacts {
        let rows = sqlx::query_as::<_, ArtefactRow>(AssertSqlSafe(format!(
            "SELECT {ARTEFACT_COLUMNS} FROM blog_artefact \
              WHERE tenant_id = $1 AND claim_id = ANY($2) \
              ORDER BY claim_id ASC, kind ASC, ref ASC"
        )))
        .bind(tenant.as_uuid())
        .bind(claim_ids.as_slice())
        .fetch_all(&mut *conn)
        .await?;
        for row in rows {
            artefacts_by_claim
                .entry(row.claim_id)
                .or_default()
                .push(row);
        }
    }

    let mut review_by_dossier: HashMap<String, ReviewRow> = HashMap::new();
    if filter.include_review {
        let mut dossiers: Vec<String> = claims
            .iter()
            .map(|claim| claim.dossier_id.clone())
            .collect();
        dossiers.sort();
        dossiers.dedup();
        let rows = sqlx::query_as::<_, ReviewRow>(AssertSqlSafe(format!(
            "SELECT DISTINCT ON (dossier_id) {REVIEW_COLUMNS} FROM blog_review \
              WHERE tenant_id = $1 AND dossier_id = ANY($2) \
              ORDER BY dossier_id ASC, created_at DESC, id ASC"
        )))
        .bind(tenant.as_uuid())
        .bind(dossiers.as_slice())
        .fetch_all(&mut *conn)
        .await?;
        for row in rows {
            review_by_dossier.insert(row.dossier_id.clone(), row);
        }
    }

    Ok(claims
        .into_iter()
        .map(|claim| {
            let artefacts = artefacts_by_claim.remove(&claim.id).unwrap_or_default();
            let review = review_by_dossier.get(&claim.dossier_id).cloned();
            ClaimQueryRow {
                claim,
                artefacts,
                review,
            }
        })
        .collect())
}

/// Record one review verdict, idempotently.
///
/// The unique key `(tenant, article, checklist version, dossier sha256)` is the idempotency: a
/// second identical certify inserts nothing and returns the row already stored. A re-review of
/// different dossier bytes is a new row, which is how the ledger keeps the reviewed evidence.
pub async fn insert_review_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    identity: DossierIdentity<'_>,
    review: &NewReview,
) -> Result<ReviewRow, BlogEvidenceError> {
    let inserted = sqlx::query_as::<_, ReviewRow>(AssertSqlSafe(format!(
        "INSERT INTO blog_review \
             (tenant_id, dossier_id, dossier_slug, article_slug, checklist_version, \
              dossier_sha256, document_id, reviewer, verdict, findings) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
         ON CONFLICT (tenant_id, article_slug, checklist_version, dossier_sha256) DO NOTHING \
         RETURNING {REVIEW_COLUMNS}"
    )))
    .bind(tenant.as_uuid())
    .bind(identity.id)
    .bind(identity.slug)
    .bind(&review.article_slug)
    .bind(&review.checklist_version)
    .bind(&review.dossier_sha256)
    .bind(identity.document_id)
    .bind(&review.reviewer)
    .bind(&review.verdict)
    .bind(&review.findings)
    .fetch_optional(&mut *conn)
    .await?;
    match inserted {
        Some(row) => Ok(row),
        None => {
            let row = sqlx::query_as::<_, ReviewRow>(AssertSqlSafe(format!(
                "SELECT {REVIEW_COLUMNS} FROM blog_review \
                  WHERE tenant_id = $1 AND article_slug = $2 \
                    AND checklist_version = $3 AND dossier_sha256 = $4"
            )))
            .bind(tenant.as_uuid())
            .bind(&review.article_slug)
            .bind(&review.checklist_version)
            .bind(&review.dossier_sha256)
            .fetch_one(&mut *conn)
            .await?;
            Ok(row)
        }
    }
}

/// Whether this tenant holds a passing review of exactly these dossier bytes for this article.
///
/// The key is `(tenant, article, dossier sha256)` with `verdict = 'pass'`; the checklist version
/// is deliberately not part of the lookup — a pass under any version is still a pass over the same
/// bytes. A `fail` or `waived` verdict is not a pass.
pub async fn review_passed_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    article_slug: &str,
    dossier_sha256: &str,
) -> Result<bool, BlogEvidenceError> {
    let passed: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM blog_review \
          WHERE tenant_id = $1 AND article_slug = $2 AND dossier_sha256 = $3 AND verdict = 'pass')",
    )
    .bind(tenant.as_uuid())
    .bind(article_slug)
    .bind(dossier_sha256)
    .fetch_one(&mut *conn)
    .await?;
    Ok(passed)
}

/// Record an article's beat-to-claim rows, idempotently; returns how many rows were new.
///
/// The claim is resolved in the caller's tenant scope first (a single-column FK does not enforce
/// tenancy): a claim id from another tenant is [`BlogEvidenceError::UnknownClaim`], never a row
/// this tenant could never read back.
pub async fn insert_article_evidence_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    article_slug: &str,
    rows: &[NewArticleEvidence],
) -> Result<usize, BlogEvidenceError> {
    let mut inserted = 0;
    for row in rows {
        let exists: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM blog_claim WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(row.claim_id)
                .fetch_optional(&mut *conn)
                .await?;
        if exists.is_none() {
            return Err(BlogEvidenceError::UnknownClaim(row.claim_id));
        }
        let affected = sqlx::query(
            "INSERT INTO blog_article_evidence (tenant_id, article_slug, claim_id, beat) \
             VALUES ($1, $2, $3, $4) \
             ON CONFLICT (tenant_id, article_slug, claim_id, beat) DO NOTHING",
        )
        .bind(tenant.as_uuid())
        .bind(article_slug)
        .bind(row.claim_id)
        .bind(&row.beat)
        .execute(&mut *conn)
        .await?
        .rows_affected();
        inserted += affected as usize;
    }
    Ok(inserted)
}
