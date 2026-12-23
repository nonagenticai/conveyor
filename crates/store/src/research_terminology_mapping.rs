//! R7 of the research capability (`docs/plans/research-capability/README.md` §2.3, §4.3 item 10;
//! tracking issue #3423): terminology mapping for the legal research profile.
//!
//! A mapping is one structured cross-vocabulary link — a `from` term to a `to` term with a
//! relation (`exact | broader | narrower | related | not_equivalent`), the method that produced
//! it and a confidence in [0, 1] — stored in `research_terminology_mapping` and anchored 1:1 to
//! a `research_claim(kind='mapping')`. The claim carries the statement, the evidence links and
//! the lifecycle (`proposed -> accepted | rejected`, `accepted -> superseded`); the reviewer is
//! the accepting human on the claim (`accepted_by`, `approval_id`), so the mapping table is
//! immutable and has no state column of its own.
//!
//! [`mapping_propose_tx`] writes the claim and the mapping in the caller's transaction;
//! acceptance reuses the existing human-only `research.claim.accept` gate and its effect in
//! `approvals.decide` — no mapping-specific gate. The database refuses any UPDATE or DELETE of
//! a mapping row (grants and the `research_terminology_mapping_immutable` trigger).

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::research_claim::{
    NewResearchClaim, ResearchClaimRow, ResearchClaimStoreError, claim_propose_tx,
};

/// The closed mapping-relation vocabulary — the migration's CHECK.
pub const MAPPING_RELATIONS: [&str; 5] =
    ["exact", "broader", "narrower", "related", "not_equivalent"];

/// The closed display-class vocabulary of a mapping — the migration's CHECK (0267).
pub const DISPLAY_CLASSES: [&str; 4] = ["public", "internal", "confidential", "restricted"];

/// Why a mapping read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchMappingStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the mapping model refuses (`mapping_invalid`).
    #[error("mapping_invalid: {0}")]
    Invalid(&'static str),
    /// The mapping claim write was refused by the claim store.
    #[error(transparent)]
    Claim(#[from] ResearchClaimStoreError),
}

/// One `research_terminology_mapping` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchMappingRow {
    /// Row id.
    pub id: Uuid,
    /// The project the mapping belongs to.
    pub project_id: Uuid,
    /// The mapping claim this link is anchored to.
    pub claim_id: Uuid,
    /// The vocabulary the `from` term belongs to.
    pub from_vocabulary: String,
    /// The `from` term's code in its vocabulary.
    pub from_code: String,
    /// The `from` term's display label.
    pub from_label: String,
    /// The vocabulary the `to` term belongs to.
    pub to_vocabulary: String,
    /// The `to` term's code in its vocabulary.
    pub to_code: String,
    /// The `to` term's display label.
    pub to_label: String,
    /// `exact | broader | narrower | related | not_equivalent`.
    pub relation: String,
    /// How the mapping was established.
    pub method: String,
    /// The mapping confidence in [0, 1].
    pub confidence: f64,
    /// Free notes.
    pub notes: String,
    /// When the mapping is effective from, when declared.
    pub effective_from: Option<DateTime<Utc>>,
    /// When the mapping stops being effective, when declared.
    pub effective_to: Option<DateTime<Utc>>,
    /// The mapped content's licence class, when declared.
    pub licence_class: Option<String>,
    /// The mapped content's display class (`public | internal | confidential | restricted`),
    /// when declared.
    pub display_class: Option<String>,
    /// Who proposed the mapping claim.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One mapping row read together with its claim's state and reviewer.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchMappingViewRow {
    /// Row id.
    pub id: Uuid,
    /// The project the mapping belongs to.
    pub project_id: Uuid,
    /// The mapping claim this link is anchored to.
    pub claim_id: Uuid,
    /// The vocabulary the `from` term belongs to.
    pub from_vocabulary: String,
    /// The `from` term's code in its vocabulary.
    pub from_code: String,
    /// The `from` term's display label.
    pub from_label: String,
    /// The vocabulary the `to` term belongs to.
    pub to_vocabulary: String,
    /// The `to` term's code in its vocabulary.
    pub to_code: String,
    /// The `to` term's display label.
    pub to_label: String,
    /// `exact | broader | narrower | related | not_equivalent`.
    pub relation: String,
    /// How the mapping was established.
    pub method: String,
    /// The mapping confidence in [0, 1].
    pub confidence: f64,
    /// Free notes.
    pub notes: String,
    /// When the mapping is effective from, when declared.
    pub effective_from: Option<DateTime<Utc>>,
    /// When the mapping stops being effective, when declared.
    pub effective_to: Option<DateTime<Utc>>,
    /// The mapped content's licence class, when declared.
    pub licence_class: Option<String>,
    /// The mapped content's display class (`public | internal | confidential | restricted`),
    /// when declared.
    pub display_class: Option<String>,
    /// Who proposed the mapping claim.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// The claim's state: `proposed | accepted | rejected | superseded`.
    pub claim_state: String,
    /// The claim's statement.
    pub claim_statement: String,
    /// The accepting human reviewer (the claim's `accepted_by`), when accepted.
    pub reviewer_user_id: Option<Uuid>,
    /// When the claim was accepted, when accepted.
    pub reviewed_at: Option<DateTime<Utc>>,
    /// The approval that accepted (or superseded) the claim, when accepted.
    pub approval_id: Option<Uuid>,
}

/// One mapping to propose, with its claim.
#[derive(Clone, Debug)]
pub struct NewResearchMapping {
    /// The project the mapping belongs to (resolved from the claim's protocol version).
    pub project_id: Uuid,
    /// The protocol version the mapping claim is anchored to.
    pub protocol_version_id: Uuid,
    /// The mapping claim's statement.
    pub statement: String,
    /// `evidence | expert_assertion`.
    pub assertion_basis: String,
    /// The expert basis when `assertion_basis = 'expert_assertion'`.
    pub basis_text: String,
    /// The prior claim this mapping claim corrects, if any.
    pub supersedes_id: Option<Uuid>,
    /// Free claim metadata (a JSON object).
    pub meta: Value,
    /// The proposing actor.
    pub proposed_by: Option<Uuid>,
    /// `user | agent | service`.
    pub proposed_by_kind: String,
    /// The vocabulary the `from` term belongs to.
    pub from_vocabulary: String,
    /// The `from` term's code in its vocabulary.
    pub from_code: String,
    /// The `from` term's display label.
    pub from_label: String,
    /// The vocabulary the `to` term belongs to.
    pub to_vocabulary: String,
    /// The `to` term's code in its vocabulary.
    pub to_code: String,
    /// The `to` term's display label.
    pub to_label: String,
    /// `exact | broader | narrower | related | not_equivalent`.
    pub relation: String,
    /// How the mapping was established.
    pub method: String,
    /// The mapping confidence in [0, 1].
    pub confidence: f64,
    /// Free notes.
    pub notes: String,
    /// When the mapping is effective from, when declared.
    pub effective_from: Option<DateTime<Utc>>,
    /// When the mapping stops being effective, when declared.
    pub effective_to: Option<DateTime<Utc>>,
    /// The mapped content's licence class, when declared.
    pub licence_class: Option<String>,
    /// The mapped content's display class (`public | internal | confidential | restricted`),
    /// when declared.
    pub display_class: Option<String>,
}

const MAPPING_COLUMNS: &str = "id, project_id, claim_id, from_vocabulary, from_code, from_label, \
                               to_vocabulary, to_code, to_label, relation, method, confidence, \
                               notes, effective_from, effective_to, licence_class, display_class, \
                               created_by, created_at";

const VIEW_COLUMNS: &str = "m.id, m.project_id, m.claim_id, m.from_vocabulary, m.from_code, \
                            m.from_label, m.to_vocabulary, m.to_code, m.to_label, m.relation, \
                            m.method, m.confidence, m.notes, m.effective_from, m.effective_to, \
                            m.licence_class, m.display_class, m.created_by, m.created_at, \
                            c.state AS claim_state, c.statement AS claim_statement, \
                            c.accepted_by AS reviewer_user_id, c.accepted_at AS reviewed_at, \
                            c.approval_id";

/// Validate the structured fields of one mapping before any write.
fn validate_mapping(input: &NewResearchMapping) -> Result<(), ResearchMappingStoreError> {
    for (label, value) in [
        ("from_vocabulary", input.from_vocabulary.as_str()),
        ("from_code", input.from_code.as_str()),
        ("to_vocabulary", input.to_vocabulary.as_str()),
        ("to_code", input.to_code.as_str()),
        ("method", input.method.as_str()),
    ] {
        if value.trim().is_empty() {
            return Err(ResearchMappingStoreError::Invalid(match label {
                "from_vocabulary" => "from_vocabulary must not be empty",
                "from_code" => "from_code must not be empty",
                "to_vocabulary" => "to_vocabulary must not be empty",
                "to_code" => "to_code must not be empty",
                _ => "method must not be empty",
            }));
        }
    }
    if !MAPPING_RELATIONS.contains(&input.relation.as_str()) {
        return Err(ResearchMappingStoreError::Invalid(
            "relation is exact, broader, narrower, related or not_equivalent",
        ));
    }
    if !input.confidence.is_finite() || !(0.0..=1.0).contains(&input.confidence) {
        return Err(ResearchMappingStoreError::Invalid(
            "confidence is a number between 0 and 1",
        ));
    }
    if let (Some(from), Some(to)) = (input.effective_from, input.effective_to)
        && to < from
    {
        return Err(ResearchMappingStoreError::Invalid(
            "effective_to must not precede effective_from",
        ));
    }
    if let Some(class) = input.display_class.as_deref().map(str::trim)
        && !DISPLAY_CLASSES.contains(&class)
    {
        return Err(ResearchMappingStoreError::Invalid(
            "display_class is public, internal, confidential or restricted",
        ));
    }
    Ok(())
}

/// Propose one terminology mapping: the `research_claim(kind='mapping')` and its
/// `research_terminology_mapping` row in the caller's transaction.
///
/// The project and the protocol version must exist in this tenant (`NotFound`, never a silent
/// link); the claim starts `proposed` and is accepted through the existing human-only
/// `research.claim.accept` gate.
pub async fn mapping_propose_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewResearchMapping,
) -> Result<(ResearchClaimRow, ResearchMappingRow), ResearchMappingStoreError> {
    validate_mapping(input)?;
    let project_exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(input.project_id)
            .fetch_optional(&mut *conn)
            .await?;
    if project_exists.is_none() {
        return Err(ResearchMappingStoreError::NotFound("project"));
    }
    // The protocol version must be the project's own: a version whose protocol is anchored to
    // another project (or to none) is not this project's protocol version.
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
        return Err(ResearchMappingStoreError::NotFound(
            "research protocol version of the project",
        ));
    }
    let claim = claim_propose_tx(
        &mut *conn,
        tenant,
        &NewResearchClaim {
            protocol_version_id: Some(input.protocol_version_id),
            kind: "mapping".to_owned(),
            statement: input.statement.clone(),
            assertion_basis: input.assertion_basis.clone(),
            basis_text: input.basis_text.clone(),
            interpretation_state: None,
            supersedes_id: input.supersedes_id,
            meta: input.meta.clone(),
            proposed_by: input.proposed_by,
            proposed_by_kind: input.proposed_by_kind.clone(),
        },
    )
    .await?;
    let sql = format!(
        "INSERT INTO research_terminology_mapping
             (tenant_id, project_id, claim_id, from_vocabulary, from_code, from_label,
              to_vocabulary, to_code, to_label, relation, method, confidence, notes,
              effective_from, effective_to, licence_class, display_class, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18)
         RETURNING {MAPPING_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.project_id)
        .bind(claim.id)
        .bind(input.from_vocabulary.trim())
        .bind(input.from_code.trim())
        .bind(input.from_label.trim())
        .bind(input.to_vocabulary.trim())
        .bind(input.to_code.trim())
        .bind(input.to_label.trim())
        .bind(&input.relation)
        .bind(input.method.trim())
        .bind(input.confidence)
        .bind(input.notes.trim())
        .bind(input.effective_from)
        .bind(input.effective_to)
        .bind(
            input
                .licence_class
                .as_deref()
                .map(str::trim)
                .filter(|class| !class.is_empty()),
        )
        .bind(input.display_class.as_deref().map(str::trim))
        .bind(input.proposed_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok((claim, row))
}

/// Read one mapping with its claim's state and reviewer, in the caller's tenant.
pub async fn mapping_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    mapping_id: Uuid,
) -> Result<ResearchMappingViewRow, ResearchMappingStoreError> {
    let sql = format!(
        "SELECT {VIEW_COLUMNS}
           FROM research_terminology_mapping m
           JOIN research_claim c ON c.tenant_id = m.tenant_id AND c.id = m.claim_id
          WHERE m.tenant_id = $1 AND m.id = $2"
    );
    let row: Option<ResearchMappingViewRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(mapping_id)
        .fetch_optional(&mut *conn)
        .await?;
    row.ok_or(ResearchMappingStoreError::NotFound(
        "research terminology mapping",
    ))
}

/// The claim id a mapping is anchored to, in the caller's tenant.
pub async fn mapping_claim_id_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    mapping_id: Uuid,
) -> Result<Uuid, ResearchMappingStoreError> {
    let claim_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT claim_id FROM research_terminology_mapping WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(mapping_id)
    .fetch_optional(&mut *conn)
    .await?;
    claim_id.ok_or(ResearchMappingStoreError::NotFound(
        "research terminology mapping",
    ))
}

/// List the tenant's mappings for one project, newest first, with optional state and relation
/// filters.
pub async fn mapping_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    claim_state: Option<&str>,
    relation: Option<&str>,
    limit: i64,
) -> Result<Vec<ResearchMappingViewRow>, ResearchMappingStoreError> {
    if let Some(state) = claim_state
        && !["proposed", "accepted", "rejected", "superseded"].contains(&state)
    {
        return Err(ResearchMappingStoreError::Invalid(
            "claim_state is proposed, accepted, rejected or superseded",
        ));
    }
    if let Some(relation) = relation
        && !MAPPING_RELATIONS.contains(&relation)
    {
        return Err(ResearchMappingStoreError::Invalid(
            "relation is exact, broader, narrower, related or not_equivalent",
        ));
    }
    let sql = format!(
        "SELECT {VIEW_COLUMNS}
           FROM research_terminology_mapping m
           JOIN research_claim c ON c.tenant_id = m.tenant_id AND c.id = m.claim_id
          WHERE m.tenant_id = $1
            AND m.project_id = $2
            AND ($3::text IS NULL OR c.state = $3)
            AND ($4::text IS NULL OR m.relation = $4)
          ORDER BY m.created_at DESC, m.id DESC
          LIMIT $5"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(claim_state)
        .bind(relation)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// The project's accepted terminology mappings in canonical manifest shape, ordered by mapping
/// id (`R17-C`): `[{mapping_id, claim_id, from_vocabulary, from_code, to_vocabulary, to_code,
/// relation, method, confidence, content_hash}]`.
///
/// One project-scoped query shared by the analysis and output manifests: only mappings whose
/// claim is `accepted` in this project are pinned. `content_hash` is the canonical sha256 of
/// the semantic fields (all but `content_hash` itself).
pub async fn accepted_mapping_manifest_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<Value>, sqlx::Error> {
    #[derive(sqlx::FromRow)]
    struct MappingManifestRow {
        id: Uuid,
        claim_id: Uuid,
        from_vocabulary: String,
        from_code: String,
        to_vocabulary: String,
        to_code: String,
        relation: String,
        method: String,
        confidence: f64,
    }
    let rows: Vec<MappingManifestRow> = sqlx::query_as(
        "SELECT m.id, m.claim_id, m.from_vocabulary, m.from_code, m.to_vocabulary,
                m.to_code, m.relation, m.method, m.confidence
           FROM research_terminology_mapping m
           JOIN research_claim c
             ON c.tenant_id = m.tenant_id AND c.id = m.claim_id
          WHERE m.tenant_id = $1
            AND m.project_id = $2
            AND c.state = 'accepted'
          ORDER BY m.id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let semantic = json!({
                "mapping_id": row.id,
                "claim_id": row.claim_id,
                "from_vocabulary": row.from_vocabulary,
                "from_code": row.from_code,
                "to_vocabulary": row.to_vocabulary,
                "to_code": row.to_code,
                "relation": row.relation,
                "method": row.method,
                "confidence": row.confidence,
            });
            let hash = content_hash(&semantic);
            let mut entry = semantic;
            if let Some(object) = entry.as_object_mut() {
                object.insert("content_hash".to_owned(), json!(hash));
            }
            entry
        })
        .collect())
}

/// Read one mapping by the mapping claim it is anchored to, in the caller's tenant (`R14-C`).
pub async fn mapping_get_by_claim_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    claim_id: Uuid,
) -> Result<ResearchMappingViewRow, ResearchMappingStoreError> {
    let sql = format!(
        "SELECT {VIEW_COLUMNS}
           FROM research_terminology_mapping m
           JOIN research_claim c ON c.tenant_id = m.tenant_id AND c.id = m.claim_id
          WHERE m.tenant_id = $1 AND m.claim_id = $2"
    );
    let row: Option<ResearchMappingViewRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(claim_id)
        .fetch_optional(&mut *conn)
        .await?;
    row.ok_or(ResearchMappingStoreError::NotFound(
        "research terminology mapping",
    ))
}

/// List the mappings for one term side in a project, newest first (`R14-C`). Exactly one
/// complete `(vocabulary, code)` pair is supplied: the `from` term or the `to` term.
#[allow(clippy::too_many_arguments)]
pub async fn mapping_for_term_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    from_vocabulary: Option<&str>,
    from_code: Option<&str>,
    to_vocabulary: Option<&str>,
    to_code: Option<&str>,
    claim_state: Option<&str>,
    limit: i64,
) -> Result<Vec<ResearchMappingViewRow>, ResearchMappingStoreError> {
    let has_from = match (from_vocabulary, from_code) {
        (Some(vocabulary), Some(code)) => {
            if vocabulary.trim().is_empty() || code.trim().is_empty() {
                return Err(ResearchMappingStoreError::Invalid(
                    "the mapping term vocabulary and code must not be empty",
                ));
            }
            true
        }
        (None, None) => false,
        _ => {
            return Err(ResearchMappingStoreError::Invalid(
                "supply both the from_vocabulary and the from_code, or neither",
            ));
        }
    };
    let has_to = match (to_vocabulary, to_code) {
        (Some(vocabulary), Some(code)) => {
            if vocabulary.trim().is_empty() || code.trim().is_empty() {
                return Err(ResearchMappingStoreError::Invalid(
                    "the mapping term vocabulary and code must not be empty",
                ));
            }
            true
        }
        (None, None) => false,
        _ => {
            return Err(ResearchMappingStoreError::Invalid(
                "supply both the to_vocabulary and the to_code, or neither",
            ));
        }
    };
    if has_from == has_to {
        return Err(ResearchMappingStoreError::Invalid(
            "supply exactly one term: the from pair or the to pair",
        ));
    }
    if let Some(state) = claim_state
        && !["proposed", "accepted", "rejected", "superseded"].contains(&state)
    {
        return Err(ResearchMappingStoreError::Invalid(
            "claim_state is proposed, accepted, rejected or superseded",
        ));
    }
    let from_vocabulary = from_vocabulary.unwrap_or("");
    let from_code = from_code.unwrap_or("");
    let to_vocabulary = to_vocabulary.unwrap_or("");
    let to_code = to_code.unwrap_or("");
    let sql = format!(
        "SELECT {VIEW_COLUMNS}
           FROM research_terminology_mapping m
           JOIN research_claim c ON c.tenant_id = m.tenant_id AND c.id = m.claim_id
          WHERE m.tenant_id = $1
            AND m.project_id = $2
            AND ($3 = '' OR (m.from_vocabulary = $3 AND m.from_code = $4))
            AND ($5 = '' OR (m.to_vocabulary = $5 AND m.to_code = $6))
            AND ($7::text IS NULL OR c.state = $7)
          ORDER BY m.created_at DESC, m.id DESC
          LIMIT $8"
    );
    let rows = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(from_vocabulary)
        .bind(from_code)
        .bind(to_vocabulary)
        .bind(to_code)
        .bind(claim_state)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}
