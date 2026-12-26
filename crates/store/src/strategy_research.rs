//! R9-A of the research capability (`docs/plans/research-capability/README.md` §4.7;
//! PLAN.md § R9; tracking issue #3423): the `strategy_claim` consumer link to accepted research
//! claims and evidence.
//!
//! A strategy claim cites accepted research claims through the append-only
//! `strategy_claim_research` table (migrations/0255_research_consumers.sql). Only a research
//! claim in `state = 'accepted'` may be cited (`R9.3`), and a named evidence row must belong to
//! that claim in `research_claim_evidence`. Both rules are validated here for a typed refusal
//! and re-checked by the table's insert guard as the database backstop.
//!
//! The link table is a ledger of citations, never a copy of the research claim: reads join the
//! claim's current `kind`, `statement` and `state`, so a later supersession is visible on every
//! consumer (`ensure_accepted_tx` refuses `strategy.claim_use` once a cited claim is no longer
//! accepted).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// The closed citation vocabulary: how a strategy claim relates to the research claim it cites.
pub const RESEARCH_CITE_RELATIONS: [&str; 3] = ["supports", "refutes", "context"];

/// The default relation when the caller names none.
pub const DEFAULT_RESEARCH_CITE_RELATION: &str = "supports";

/// Why a research citation read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum StrategyResearchStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// Only an accepted research claim may be cited (`R9.3`).
    #[error("research_claim_not_accepted: research claim {claim_id} is {state}")]
    ClaimNotAccepted {
        /// The research claim that is not accepted.
        claim_id: Uuid,
        /// Its current state (`proposed | rejected | superseded`).
        state: String,
    },
    /// A named evidence row is not linked to the named research claim.
    #[error(
        "evidence_not_linked: evidence {evidence_id} is not linked to research claim {claim_id}"
    )]
    EvidenceNotLinked {
        /// The research claim named by the cite.
        claim_id: Uuid,
        /// The evidence row the caller named.
        evidence_id: Uuid,
    },
    /// The caller named a value the citation model refuses.
    #[error("citation_invalid: {0}")]
    Invalid(&'static str),
}

/// One citation as the caller supplies it.
#[derive(Clone, Debug)]
pub struct NewStrategyResearchCite {
    /// The accepted research claim to cite.
    pub research_claim_id: Uuid,
    /// An optional evidence row of that claim to cite specifically.
    pub research_evidence_id: Option<Uuid>,
    /// `supports | refutes | context`; `None` means `supports`.
    pub relation: Option<String>,
}

/// One citation after validation — what the insert writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedStrategyResearchCite {
    /// The accepted research claim.
    pub research_claim_id: Uuid,
    /// The optional evidence row of that claim.
    pub research_evidence_id: Option<Uuid>,
    /// The normalised relation.
    pub relation: String,
}

/// One citation as reads return it, joined to the research claim's current state.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct StrategyResearchCiteRow {
    /// Row id.
    pub id: Uuid,
    /// The strategy claim citing.
    pub strategy_claim_id: Uuid,
    /// The cited research claim.
    pub research_claim_id: Uuid,
    /// The cited evidence row, when one was named.
    pub research_evidence_id: Option<Uuid>,
    /// `supports | refutes | context`.
    pub relation: String,
    /// The research claim's current kind.
    pub research_claim_kind: String,
    /// The research claim's current statement.
    pub research_claim_statement: String,
    /// The research claim's current state (`accepted | superseded | ...`).
    pub research_claim_state: String,
    /// Who recorded the citation.
    pub created_by: Option<Uuid>,
    /// When the citation was recorded.
    pub created_at: DateTime<Utc>,
}

const CITE_COLUMNS: &str = "r.id, r.strategy_claim_id, r.research_claim_id, \
                            r.research_evidence_id, r.relation, c.kind AS research_claim_kind, \
                            c.statement AS research_claim_statement, \
                            c.state AS research_claim_state, r.created_by, r.created_at";

/// Validate the citations a strategy claim adds, in the caller's tenant.
///
/// Refuses a relation outside the vocabulary, a research claim that does not exist or is not
/// accepted, an evidence row not linked to the named claim, and the same
/// `(research claim, evidence)` named twice in one call. Returns the normalised citations in
/// input order.
pub async fn validate_research_cites_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cites: &[NewStrategyResearchCite],
) -> Result<Vec<ValidatedStrategyResearchCite>, StrategyResearchStoreError> {
    let mut out: Vec<ValidatedStrategyResearchCite> = Vec::with_capacity(cites.len());
    for cite in cites {
        let relation = match cite.relation.as_deref() {
            None => DEFAULT_RESEARCH_CITE_RELATION.to_owned(),
            Some(raw) => {
                let trimmed = raw.trim();
                if !RESEARCH_CITE_RELATIONS.contains(&trimmed) {
                    return Err(StrategyResearchStoreError::Invalid(
                        "relation must be supports, refutes or context",
                    ));
                }
                trimmed.to_owned()
            }
        };
        let state: Option<String> =
            sqlx::query_scalar("SELECT state FROM research_claim WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(cite.research_claim_id)
                .fetch_optional(&mut *conn)
                .await?;
        let Some(state) = state else {
            return Err(StrategyResearchStoreError::NotFound("research claim"));
        };
        if state != "accepted" {
            return Err(StrategyResearchStoreError::ClaimNotAccepted {
                claim_id: cite.research_claim_id,
                state,
            });
        }
        if let Some(evidence_id) = cite.research_evidence_id {
            let linked: bool = sqlx::query_scalar(
                "SELECT EXISTS (
                     SELECT 1 FROM research_claim_evidence
                      WHERE tenant_id = $1 AND claim_id = $2 AND evidence_id = $3
                 )",
            )
            .bind(tenant.as_uuid())
            .bind(cite.research_claim_id)
            .bind(evidence_id)
            .fetch_one(&mut *conn)
            .await?;
            if !linked {
                return Err(StrategyResearchStoreError::EvidenceNotLinked {
                    claim_id: cite.research_claim_id,
                    evidence_id,
                });
            }
        }
        let validated = ValidatedStrategyResearchCite {
            research_claim_id: cite.research_claim_id,
            research_evidence_id: cite.research_evidence_id,
            relation,
        };
        if out.iter().any(|existing| {
            existing.research_claim_id == validated.research_claim_id
                && existing.research_evidence_id == validated.research_evidence_id
        }) {
            return Err(StrategyResearchStoreError::Invalid(
                "the same research claim and evidence are cited twice",
            ));
        }
        out.push(validated);
    }
    Ok(out)
}

/// Insert validated citations for one strategy claim. A citation already recorded is a no-op
/// (`ON CONFLICT DO NOTHING` on the two partial unique indexes).
pub async fn insert_research_cites_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    strategy_claim_id: Uuid,
    created_by: Option<Uuid>,
    cites: &[ValidatedStrategyResearchCite],
) -> Result<(), StrategyResearchStoreError> {
    for cite in cites {
        sqlx::query(
            "INSERT INTO strategy_claim_research
                 (tenant_id, strategy_claim_id, research_claim_id, research_evidence_id,
                  relation, created_by)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT DO NOTHING",
        )
        .bind(tenant.as_uuid())
        .bind(strategy_claim_id)
        .bind(cite.research_claim_id)
        .bind(cite.research_evidence_id)
        .bind(&cite.relation)
        .bind(created_by)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Validate and insert citations for an existing strategy claim, in one place.
pub async fn cite_research_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    strategy_claim_id: Uuid,
    created_by: Option<Uuid>,
    cites: &[NewStrategyResearchCite],
) -> Result<(), StrategyResearchStoreError> {
    let claim_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM strategy_claim WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(strategy_claim_id)
    .fetch_one(&mut *conn)
    .await?;
    if !claim_exists {
        return Err(StrategyResearchStoreError::NotFound("strategy claim"));
    }
    let validated = validate_research_cites_tx(&mut *conn, tenant, cites).await?;
    insert_research_cites_tx(
        &mut *conn,
        tenant,
        strategy_claim_id,
        created_by,
        &validated,
    )
    .await
}

/// Every citation one strategy claim holds, joined to the research claim's current state.
pub async fn list_by_strategy_claim_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    strategy_claim_id: Uuid,
) -> Result<Vec<StrategyResearchCiteRow>, StrategyResearchStoreError> {
    let sql = format!(
        "SELECT {CITE_COLUMNS}
           FROM strategy_claim_research r
           JOIN research_claim c
             ON c.tenant_id = r.tenant_id AND c.id = r.research_claim_id
          WHERE r.tenant_id = $1 AND r.strategy_claim_id = $2
          ORDER BY r.created_at, r.id"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(strategy_claim_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Every strategy claim citing one research claim (reverse lookup).
pub async fn list_by_research_claim_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    research_claim_id: Uuid,
) -> Result<Vec<StrategyResearchCiteRow>, StrategyResearchStoreError> {
    let sql = format!(
        "SELECT {CITE_COLUMNS}
           FROM strategy_claim_research r
           JOIN research_claim c
             ON c.tenant_id = r.tenant_id AND c.id = r.research_claim_id
          WHERE r.tenant_id = $1 AND r.research_claim_id = $2
          ORDER BY r.created_at DESC, r.id DESC"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(research_claim_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// One strategy claim citing a research claim, with the strategy claim's own approval columns
/// (`R14-A`).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct StrategyResearchUseRow {
    /// The citing strategy claim.
    pub strategy_claim_id: Uuid,
    /// The strategy set the claim belongs to.
    pub strategy_set_id: Uuid,
    /// The strategy set's subject.
    pub subject: String,
    /// The strategy set's title.
    pub set_title: String,
    /// The strategy claim's text.
    pub text: String,
    /// `draft | approved`.
    pub status: String,
    /// The approval that approved the strategy claim, when approved.
    pub approval_id: Option<Uuid>,
    /// The approving human, when approved.
    pub approved_by: Option<Uuid>,
    /// The claim version that was approved, when approved.
    pub approved_version: Option<i64>,
    /// When the claim was approved, when approved.
    pub approved_at: Option<DateTime<Utc>>,
    /// The cited research claim.
    pub research_claim_id: Uuid,
    /// The research claim's current state (`accepted | superseded | ...`).
    pub research_claim_state: String,
    /// The cited evidence row, when one was named.
    pub research_evidence_id: Option<Uuid>,
    /// `supports | refutes | context`.
    pub relation: String,
    /// When the citation was recorded.
    pub cited_at: DateTime<Utc>,
}

/// Every strategy claim citing one research claim, newest citation first, with the strategy
/// claim's approval state (`R14-A` reverse lookup). An optional evidence id narrows the result
/// to citations of that evidence row.
pub async fn list_strategy_claims_by_research_claim_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    research_claim_id: Uuid,
    evidence_id: Option<Uuid>,
) -> Result<Vec<StrategyResearchUseRow>, StrategyResearchStoreError> {
    let rows = sqlx::query_as(
        "SELECT s.id AS strategy_claim_id, s.strategy_set_id, ss.subject,
                ss.title AS set_title, s.text, s.status, s.approval_id, s.approved_by,
                s.approved_version, s.approved_at, r.research_claim_id,
                c.state AS research_claim_state, r.research_evidence_id, r.relation,
                r.created_at AS cited_at
           FROM strategy_claim_research r
           JOIN strategy_claim s
             ON s.tenant_id = r.tenant_id AND s.id = r.strategy_claim_id
           JOIN strategy_set ss
             ON ss.tenant_id = s.tenant_id AND ss.id = s.strategy_set_id
           JOIN research_claim c
             ON c.tenant_id = r.tenant_id AND c.id = r.research_claim_id
          WHERE r.tenant_id = $1 AND r.research_claim_id = $2
            AND ($3::uuid IS NULL OR r.research_evidence_id = $3)
          ORDER BY r.created_at DESC, r.id DESC",
    )
    .bind(tenant.as_uuid())
    .bind(research_claim_id)
    .bind(evidence_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

/// Refuse when any research claim one strategy claim cites is no longer accepted (a superseded
/// or rejected basis cannot be used).
pub async fn ensure_accepted_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    strategy_claim_id: Uuid,
) -> Result<(), StrategyResearchStoreError> {
    let stale: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT r.research_claim_id, c.state
           FROM strategy_claim_research r
           JOIN research_claim c
             ON c.tenant_id = r.tenant_id AND c.id = r.research_claim_id
          WHERE r.tenant_id = $1 AND r.strategy_claim_id = $2 AND c.state <> 'accepted'
          ORDER BY r.created_at, r.id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(strategy_claim_id)
    .fetch_optional(&mut *conn)
    .await?;
    match stale {
        Some((claim_id, state)) => {
            Err(StrategyResearchStoreError::ClaimNotAccepted { claim_id, state })
        }
        None => Ok(()),
    }
}

// ── R15-D: brand-fact citations ──────────────────────────────────────────────────────────

/// One brand-fact citation as reads return it, joined to the research claim's current state.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct BrandFactResearchCiteRow {
    /// Row id.
    pub id: Uuid,
    /// The citing brand-fact record.
    pub strategy_brand_fact_id: Uuid,
    /// The cited research claim.
    pub research_claim_id: Uuid,
    /// The cited evidence row, when one was named.
    pub research_evidence_id: Option<Uuid>,
    /// `supports | refutes | context`.
    pub relation: String,
    /// The research claim's current kind.
    pub research_claim_kind: String,
    /// The research claim's current statement.
    pub research_claim_statement: String,
    /// The research claim's current state (`accepted | superseded | ...`).
    pub research_claim_state: String,
    /// Who recorded the citation.
    pub created_by: Option<Uuid>,
    /// When the citation was recorded.
    pub created_at: DateTime<Utc>,
}

const BRAND_CITE_COLUMNS: &str = "r.id, r.strategy_brand_fact_id, r.research_claim_id, \
                                  r.research_evidence_id, r.relation, c.kind AS research_claim_kind, \
                                  c.statement AS research_claim_statement, \
                                  c.state AS research_claim_state, r.created_by, r.created_at";

/// Validate and record citations of accepted research claims by one recorded brand fact.
///
/// The brand fact must exist in this tenant; the citations are validated like a strategy claim
/// citation (only an accepted research claim, and a named evidence row linked to it), and a
/// repeated citation is a no-op.
pub async fn cite_brand_fact_research_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    strategy_brand_fact_id: Uuid,
    created_by: Option<Uuid>,
    cites: &[NewStrategyResearchCite],
) -> Result<(), StrategyResearchStoreError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM strategy_brand_fact WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(strategy_brand_fact_id)
    .fetch_one(&mut *conn)
    .await?;
    if !exists {
        return Err(StrategyResearchStoreError::NotFound("strategy brand fact"));
    }
    let validated = validate_research_cites_tx(&mut *conn, tenant, cites).await?;
    for cite in &validated {
        sqlx::query(
            "INSERT INTO strategy_brand_fact_research
                 (tenant_id, strategy_brand_fact_id, research_claim_id, research_evidence_id,
                  relation, created_by)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT DO NOTHING",
        )
        .bind(tenant.as_uuid())
        .bind(strategy_brand_fact_id)
        .bind(cite.research_claim_id)
        .bind(cite.research_evidence_id)
        .bind(&cite.relation)
        .bind(created_by)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Every research citation one brand fact holds, joined to the research claim's current state.
pub async fn list_by_brand_fact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    strategy_brand_fact_id: Uuid,
) -> Result<Vec<BrandFactResearchCiteRow>, StrategyResearchStoreError> {
    let sql = format!(
        "SELECT {BRAND_CITE_COLUMNS}
           FROM strategy_brand_fact_research r
           JOIN research_claim c
             ON c.tenant_id = r.tenant_id AND c.id = r.research_claim_id
          WHERE r.tenant_id = $1 AND r.strategy_brand_fact_id = $2
          ORDER BY r.created_at, r.id"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(strategy_brand_fact_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Every brand fact citing one research claim (reverse lookup).
pub async fn list_by_research_claim_brand_facts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    research_claim_id: Uuid,
) -> Result<Vec<BrandFactResearchCiteRow>, StrategyResearchStoreError> {
    let sql = format!(
        "SELECT {BRAND_CITE_COLUMNS}
           FROM strategy_brand_fact_research r
           JOIN research_claim c
             ON c.tenant_id = r.tenant_id AND c.id = r.research_claim_id
          WHERE r.tenant_id = $1 AND r.research_claim_id = $2
          ORDER BY r.created_at DESC, r.id DESC"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(research_claim_id)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

// ── R16-B: reverse read with the brand fact and its approval context ─────────────────────

/// One brand fact citing a research claim, joined to the brand fact's set and provenance and
/// to the owning brand identity's approval columns (`R16-B`).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct BrandFactResearchUseRow {
    /// The citation row.
    pub citation_id: Uuid,
    /// The citing brand-fact row.
    pub strategy_brand_fact_id: Uuid,
    /// The strategy set the brand fact belongs to.
    pub strategy_set_id: Uuid,
    /// The strategy set's subject.
    pub subject: String,
    /// The strategy set's title.
    pub set_title: String,
    /// The recorded brand facts document.
    pub brand_facts: Value,
    /// The recorded provenance document.
    pub provenance: Value,
    /// The person who recorded the brand facts.
    pub recorded_by: Option<Uuid>,
    /// When the brand facts were recorded.
    pub brand_fact_recorded_at: DateTime<Utc>,
    /// The owning brand identity, when one exists.
    pub identity_id: Option<Uuid>,
    /// The owning brand identity's status (`draft | approved`), when one exists.
    pub identity_status: Option<String>,
    /// The approval that approved the brand identity, when approved.
    pub identity_approval_id: Option<Uuid>,
    /// The approving human, when the brand identity was approved.
    pub identity_approved_by: Option<Uuid>,
    /// The approved identity version, when approved.
    pub identity_approved_version: Option<i64>,
    /// When the brand identity was approved, when approved.
    pub identity_approved_at: Option<DateTime<Utc>>,
    /// The cited research claim.
    pub research_claim_id: Uuid,
    /// The research claim's current state (`accepted | superseded | ...`).
    pub research_claim_state: String,
    /// The cited evidence row, when one was named.
    pub research_evidence_id: Option<Uuid>,
    /// `supports | refutes | context`.
    pub relation: String,
    /// When the citation was recorded.
    pub cited_at: DateTime<Utc>,
}

/// Every brand fact citing one research claim, newest citation first, with the brand fact's
/// set/provenance columns and the owning brand identity's approval context (`R16-B`). An
/// optional evidence id narrows the result to citations of that evidence row.
pub async fn list_brand_facts_by_research_claim_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    research_claim_id: Uuid,
    evidence_id: Option<Uuid>,
) -> Result<Vec<BrandFactResearchUseRow>, StrategyResearchStoreError> {
    let rows = sqlx::query_as(
        "SELECT r.id AS citation_id, f.id AS strategy_brand_fact_id, f.strategy_set_id,
                ss.subject, ss.title AS set_title, f.brand_facts, f.provenance,
                f.recorded_by, f.created_at AS brand_fact_recorded_at,
                i.id AS identity_id, i.status AS identity_status,
                i.approval_id AS identity_approval_id,
                i.approved_by AS identity_approved_by,
                i.approved_version AS identity_approved_version,
                i.approved_at AS identity_approved_at,
                r.research_claim_id, c.state AS research_claim_state,
                r.research_evidence_id, r.relation, r.created_at AS cited_at
           FROM strategy_brand_fact_research r
           JOIN strategy_brand_fact f
             ON f.tenant_id = r.tenant_id AND f.id = r.strategy_brand_fact_id
           JOIN strategy_set ss
             ON ss.tenant_id = f.tenant_id AND ss.id = f.strategy_set_id
           LEFT JOIN strategy_brand_identity i
             ON i.tenant_id = f.tenant_id AND i.brand_fact_id = f.id
           JOIN research_claim c
             ON c.tenant_id = r.tenant_id AND c.id = r.research_claim_id
          WHERE r.tenant_id = $1 AND r.research_claim_id = $2
            AND ($3::uuid IS NULL OR r.research_evidence_id = $3)
          ORDER BY r.created_at DESC, r.id DESC",
    )
    .bind(tenant.as_uuid())
    .bind(research_claim_id)
    .bind(evidence_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}
