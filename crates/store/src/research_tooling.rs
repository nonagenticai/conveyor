//! R8 of the research capability (`docs/plans/research-capability/README.md` §4.4, PLAN.md § R8;
//! tracking issue #3423): the proposal-only stores of the research tools.
//!
//! Three append-only records:
//!
//! * `research_search_strategy` — one recorded search strategy (databases, queries, dates, hit
//!   counts) for the PRISMA identification stage.
//! * `research_extraction_proposal` — one schema-constrained extraction proposal with evidence
//!   spans, labelled `caller_supplied` or `inference` with the model and prompt version that
//!   drafted it.
//! * `research_appraisal_draft` — one appraisal draft judgement (RoB, GRADE, AGREE, applicability,
//!   evidence-to-decision, model structure) for an observation, a claim or a document.
//!
//! None of the three is an accepted research row and none carries a state or reviewer column
//! (R8.3): acceptance stays on the existing claim/observation paths and their human-only gates.
//! Every function here only inserts and reads; nothing writes `research_claim` or
//! `research_observation`. The rows are append-only at the database too (grants revoke UPDATE and
//! DELETE; the `*_immutable` triggers refuse them).

use chrono::{DateTime, NaiveDate, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// The closed method vocabulary for a drafting tool's proposal — the migration's CHECK.
pub const DRAFT_METHODS: [&str; 2] = ["caller_supplied", "inference"];

/// The closed actor-kind vocabulary — the migration's CHECK.
pub const ACTOR_KINDS: [&str; 3] = ["user", "agent", "service"];

/// The closed appraisal-framework vocabulary — the migration's CHECK.
pub const APPRAISAL_FRAMEWORKS: [&str; 6] = [
    "rob",
    "grade",
    "agree",
    "applicability",
    "etd",
    "model_structure",
];

/// The closed appraisal target-kind vocabulary — the migration's CHECK.
pub const APPRAISAL_TARGET_KINDS: [&str; 3] = ["observation", "claim", "document"];

/// Why a research tooling read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchToolingStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the tooling model refuses (`tooling_invalid`).
    #[error("tooling_invalid: {0}")]
    Invalid(&'static str),
}

/// One `research_search_strategy` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchSearchStrategyRow {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the strategy was run under.
    pub protocol_version_id: Uuid,
    /// Display name.
    pub name: String,
    /// The databases searched (a JSON array of strings).
    pub databases: Value,
    /// The queries run (a JSON array).
    pub queries: Value,
    /// Earliest publication date searched.
    pub date_from: Option<NaiveDate>,
    /// Latest publication date searched.
    pub date_to: Option<NaiveDate>,
    /// Per-database hit counts (a JSON object).
    pub hit_counts: Value,
    /// When the strategy was executed, when recorded.
    pub executed_at: Option<DateTime<Utc>>,
    /// Free notes.
    pub notes: String,
    /// Who recorded the strategy.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One search strategy to record.
#[derive(Clone, Debug)]
pub struct NewSearchStrategy {
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the strategy was run under.
    pub protocol_version_id: Uuid,
    /// Display name.
    pub name: String,
    /// The databases searched (a JSON array of non-empty strings).
    pub databases: Value,
    /// The queries run (a JSON array of non-empty values).
    pub queries: Value,
    /// Earliest publication date searched.
    pub date_from: Option<NaiveDate>,
    /// Latest publication date searched.
    pub date_to: Option<NaiveDate>,
    /// Per-database hit counts (a JSON object).
    pub hit_counts: Value,
    /// When the strategy was executed, when recorded.
    pub executed_at: Option<DateTime<Utc>>,
    /// Free notes.
    pub notes: String,
    /// The recording actor.
    pub created_by: Option<Uuid>,
}

const SEARCH_STRATEGY_COLUMNS: &str = "id, project_id, protocol_version_id, name, databases, \
                                       queries, date_from, date_to, hit_counts, executed_at, \
                                       notes, created_by, created_at";

/// The rich proposal bundle of an extraction proposal or appraisal draft (`R20-O`): the
/// classification the proposer assigned, a calibrated confidence in [0, 1], the alternatives the
/// proposer considered and the validation issues the proposer recorded.
#[derive(Clone, Debug, Default)]
pub struct ProposalBundle {
    /// The proposal classification (for example `primary`, `secondary`, `uncertain`).
    pub classification: Option<String>,
    /// The calibrated confidence in [0, 1].
    pub calibrated_confidence: Option<f64>,
    /// The alternatives considered (a JSON array, default `[]`).
    pub alternatives: Value,
    /// The validation issues recorded (a JSON array, default `[]`).
    pub validation_issues: Value,
}

/// The normalized alternatives array (a null/absent value is the empty array).
pub fn bundle_alternatives(bundle: &ProposalBundle) -> Value {
    if bundle.alternatives.is_null() {
        Value::Array(Vec::new())
    } else {
        bundle.alternatives.clone()
    }
}

/// The normalized validation-issues array (a null/absent value is the empty array).
pub fn bundle_validation_issues(bundle: &ProposalBundle) -> Value {
    if bundle.validation_issues.is_null() {
        Value::Array(Vec::new())
    } else {
        bundle.validation_issues.clone()
    }
}

/// Validate the structural shape of a proposal bundle: a non-empty classification of at most
/// 128 characters, a finite confidence in [0, 1], at most 50 object alternatives and at most
/// 200 validation issues (each a string or an object).
pub fn validate_proposal_bundle_shape(bundle: &ProposalBundle) -> Result<(), &'static str> {
    if let Some(classification) = bundle.classification.as_deref() {
        let trimmed = classification.trim();
        if trimmed.is_empty() {
            return Err("classification must not be empty");
        }
        if trimmed.chars().count() > 128 {
            return Err("classification is at most 128 characters");
        }
    }
    if let Some(confidence) = bundle.calibrated_confidence
        && (!confidence.is_finite() || !(0.0..=1.0).contains(&confidence))
    {
        return Err("calibrated_confidence is a number between 0 and 1");
    }
    let alternatives = bundle_alternatives(bundle);
    match alternatives.as_array() {
        Some(items) => {
            if items.len() > 50 {
                return Err("alternatives carries at most 50 items");
            }
            if items.iter().any(|item| !item.is_object()) {
                return Err("every alternative is a JSON object");
            }
        }
        None => return Err("alternatives must be a JSON array"),
    }
    let issues = bundle_validation_issues(bundle);
    match issues.as_array() {
        Some(items) => {
            if items.len() > 200 {
                return Err("validation_issues carries at most 200 items");
            }
            if items
                .iter()
                .any(|item| !item.is_string() && !item.is_object())
            {
                return Err("every validation issue is a string or a JSON object");
            }
        }
        None => return Err("validation_issues must be a JSON array"),
    }
    Ok(())
}

/// One `research_extraction_proposal` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchExtractionProposalRow {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the extraction ran under.
    pub protocol_version_id: Uuid,
    /// The document the fields were extracted from.
    pub document_id: Uuid,
    /// The evidence row the extraction is pinned to, when named.
    pub evidence_id: Option<Uuid>,
    /// The closed extraction schema key.
    pub schema_key: String,
    /// The extracted fields (a JSON object).
    pub fields: Value,
    /// The evidence spans (a JSON array).
    pub spans: Value,
    /// `caller_supplied | inference`.
    pub method: String,
    /// The model that drafted the proposal, when `inference`.
    pub model: String,
    /// The prompt version that drafted the proposal, when `inference`.
    pub prompt_version: String,
    /// SHA-256 of the canonical extraction input (the proposal is pinned to it).
    pub input_hash: String,
    /// The proposal classification, when given (`R20-O`).
    pub classification: Option<String>,
    /// The calibrated confidence in [0, 1], when given (`R20-O`).
    pub calibrated_confidence: Option<f64>,
    /// The alternatives considered (`R20-O`).
    pub alternatives: Value,
    /// The validation issues recorded (`R20-O`).
    pub validation_issues: Value,
    /// Who proposed it.
    pub created_by: Option<Uuid>,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One extraction proposal to record.
#[derive(Clone, Debug)]
pub struct NewExtractionProposal {
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the extraction ran under.
    pub protocol_version_id: Uuid,
    /// The document the fields were extracted from.
    pub document_id: Uuid,
    /// The evidence row the extraction is pinned to, when named.
    pub evidence_id: Option<Uuid>,
    /// The closed extraction schema key.
    pub schema_key: String,
    /// The extracted fields (a JSON object).
    pub fields: Value,
    /// The evidence spans (a JSON array).
    pub spans: Value,
    /// `caller_supplied | inference`.
    pub method: String,
    /// The model that drafted the proposal (empty for a caller-supplied draft).
    pub model: String,
    /// The prompt version that drafted the proposal (empty for a caller-supplied draft).
    pub prompt_version: String,
    /// SHA-256 of the canonical extraction input.
    pub input_hash: String,
    /// The rich proposal bundle (`R20-O`).
    pub bundle: ProposalBundle,
    /// The proposing actor.
    pub created_by: Option<Uuid>,
    /// `user | agent | service`.
    pub created_by_kind: String,
}

const EXTRACTION_PROPOSAL_COLUMNS: &str = "id, project_id, protocol_version_id, document_id, \
                                            evidence_id, schema_key, fields, spans, method, model, \
                                            prompt_version, input_hash, classification, \
                                            calibrated_confidence, alternatives, validation_issues, \
                                            created_by, created_by_kind, created_at";

/// One `research_appraisal_draft` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchAppraisalDraftRow {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the appraisal was drafted under.
    pub protocol_version_id: Uuid,
    /// `observation | claim | document`.
    pub target_kind: String,
    /// The target row id.
    pub target_id: Uuid,
    /// `rob | grade | agree | applicability | etd | model_structure`.
    pub framework: String,
    /// The draft judgements (a JSON object).
    pub judgements: Value,
    /// Free rationale.
    pub rationale: String,
    /// The proposal classification, when given (`R20-O`).
    pub classification: Option<String>,
    /// The calibrated confidence in [0, 1], when given (`R20-O`).
    pub calibrated_confidence: Option<f64>,
    /// The alternatives considered (`R20-O`).
    pub alternatives: Value,
    /// The validation issues recorded (`R20-O`).
    pub validation_issues: Value,
    /// `caller_supplied | inference`.
    pub method: String,
    /// The model that drafted the appraisal, when `inference`.
    pub model: String,
    /// The prompt version that drafted the appraisal, when `inference`.
    pub prompt_version: String,
    /// Who proposed it.
    pub created_by: Option<Uuid>,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One appraisal draft to record.
#[derive(Clone, Debug)]
pub struct NewAppraisalDraft {
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the appraisal was drafted under.
    pub protocol_version_id: Uuid,
    /// `observation | claim | document`.
    pub target_kind: String,
    /// The target row id.
    pub target_id: Uuid,
    /// `rob | grade | agree | applicability | etd | model_structure`.
    pub framework: String,
    /// The draft judgements (a JSON object).
    pub judgements: Value,
    /// Free rationale.
    pub rationale: String,
    /// The rich proposal bundle (`R20-O`).
    pub bundle: ProposalBundle,
    /// `caller_supplied | inference`.
    pub method: String,
    /// The model that drafted the appraisal (empty for a caller-supplied draft).
    pub model: String,
    /// The prompt version that drafted the appraisal (empty for a caller-supplied draft).
    pub prompt_version: String,
    /// The proposing actor.
    pub created_by: Option<Uuid>,
    /// `user | agent | service`.
    pub created_by_kind: String,
}

const APPRAISAL_DRAFT_COLUMNS: &str = "id, project_id, protocol_version_id, target_kind, \
                                        target_id, framework, judgements, rationale, \
                                        classification, calibrated_confidence, alternatives, \
                                        validation_issues, method, model, prompt_version, \
                                        created_by, created_by_kind, created_at";

fn valid_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// Validate the project exists in the tenant and the protocol version belongs to it.
async fn project_and_protocol_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    protocol_version_id: Uuid,
) -> Result<(), ResearchToolingStoreError> {
    let project_exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(project_id)
            .fetch_optional(&mut *conn)
            .await?;
    if project_exists.is_none() {
        return Err(ResearchToolingStoreError::NotFound("project"));
    }
    let version_belongs: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM research_protocol_version v
           JOIN research_protocol p
             ON p.tenant_id = v.tenant_id AND p.id = v.protocol_id
          WHERE v.tenant_id = $1 AND v.id = $2 AND p.project_id = $3",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .bind(project_id)
    .fetch_optional(&mut *conn)
    .await?;
    if version_belongs.is_none() {
        return Err(ResearchToolingStoreError::NotFound(
            "research protocol version of the project",
        ));
    }
    Ok(())
}

fn validate_draft_method(
    method: &str,
    model: &str,
    prompt_version: &str,
) -> Result<(), ResearchToolingStoreError> {
    if !DRAFT_METHODS.contains(&method) {
        return Err(ResearchToolingStoreError::Invalid(
            "method is caller_supplied or inference",
        ));
    }
    if method == "inference" && (model.trim().is_empty() || prompt_version.trim().is_empty()) {
        return Err(ResearchToolingStoreError::Invalid(
            "an inference draft records its model and prompt_version",
        ));
    }
    Ok(())
}

fn validate_actor_kind(kind: &str) -> Result<(), ResearchToolingStoreError> {
    if !ACTOR_KINDS.contains(&kind) {
        return Err(ResearchToolingStoreError::Invalid(
            "created_by_kind is user, agent or service",
        ));
    }
    Ok(())
}

/// Record one search strategy. Append-only; the row is the PRISMA identification record.
pub async fn search_strategy_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewSearchStrategy,
) -> Result<ResearchSearchStrategyRow, ResearchToolingStoreError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(ResearchToolingStoreError::Invalid("name must not be empty"));
    }
    let Some(databases) = input.databases.as_array() else {
        return Err(ResearchToolingStoreError::Invalid(
            "databases must be a JSON array",
        ));
    };
    if databases.is_empty() || databases.len() > 200 {
        return Err(ResearchToolingStoreError::Invalid(
            "databases names between 1 and 200 entries",
        ));
    }
    for item in databases {
        let non_empty = item.as_str().is_some_and(|text| !text.trim().is_empty());
        if !non_empty {
            return Err(ResearchToolingStoreError::Invalid(
                "a database entry must be a non-empty string",
            ));
        }
    }
    // The query vocabulary is the executable one (R13-B): 1–25 queries, each a non-empty
    // string or an object with a non-empty `query` string and optional non-empty `sources`
    // (at most 20 adapter names). A strategy outside this vocabulary could never be executed.
    let Some(queries) = input.queries.as_array() else {
        return Err(ResearchToolingStoreError::Invalid(
            "queries must be a JSON array",
        ));
    };
    if queries.is_empty() || queries.len() > 25 {
        return Err(ResearchToolingStoreError::Invalid(
            "queries names between 1 and 25 entries",
        ));
    }
    for item in queries {
        match item {
            Value::String(text) if !text.trim().is_empty() => {}
            Value::Object(map) => {
                let has_query = map
                    .get("query")
                    .and_then(Value::as_str)
                    .is_some_and(|text| !text.trim().is_empty());
                if !has_query {
                    return Err(ResearchToolingStoreError::Invalid(
                        "a query object names a non-empty query string",
                    ));
                }
                if let Some(sources) = map.get("sources") {
                    let Some(sources) = sources.as_array() else {
                        return Err(ResearchToolingStoreError::Invalid(
                            "a query sources field is a JSON array of adapter names",
                        ));
                    };
                    if sources.is_empty() || sources.len() > 20 {
                        return Err(ResearchToolingStoreError::Invalid(
                            "a query sources field names between 1 and 20 adapters",
                        ));
                    }
                    for source in sources {
                        if !source.as_str().is_some_and(|name| !name.trim().is_empty()) {
                            return Err(ResearchToolingStoreError::Invalid(
                                "a query source is a non-empty adapter name",
                            ));
                        }
                    }
                }
            }
            _ => {
                return Err(ResearchToolingStoreError::Invalid(
                    "a query is a non-empty string or an object with a query string",
                ));
            }
        }
    }
    if !input.hit_counts.is_object() {
        return Err(ResearchToolingStoreError::Invalid(
            "hit_counts must be a JSON object",
        ));
    }
    if let (Some(from), Some(to)) = (input.date_from, input.date_to)
        && from > to
    {
        return Err(ResearchToolingStoreError::Invalid(
            "date_from must not follow date_to",
        ));
    }
    project_and_protocol_tx(conn, tenant, input.project_id, input.protocol_version_id).await?;
    let sql = format!(
        "INSERT INTO research_search_strategy
             (tenant_id, project_id, protocol_version_id, name, databases, queries, date_from,
              date_to, hit_counts, executed_at, notes, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
         RETURNING {SEARCH_STRATEGY_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.project_id)
        .bind(input.protocol_version_id)
        .bind(name)
        .bind(&input.databases)
        .bind(&input.queries)
        .bind(input.date_from)
        .bind(input.date_to)
        .bind(&input.hit_counts)
        .bind(input.executed_at)
        .bind(input.notes.trim())
        .bind(input.created_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one search strategy of this tenant.
pub async fn search_strategy_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    strategy_id: Uuid,
) -> Result<ResearchSearchStrategyRow, ResearchToolingStoreError> {
    let sql = format!(
        "SELECT {SEARCH_STRATEGY_COLUMNS} FROM research_search_strategy
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(strategy_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchToolingStoreError::NotFound(
            "research search strategy",
        ))
}

/// List one project's search strategies, newest first.
pub async fn search_strategy_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    limit: i64,
) -> Result<Vec<ResearchSearchStrategyRow>, ResearchToolingStoreError> {
    let sql = format!(
        "SELECT {SEARCH_STRATEGY_COLUMNS} FROM research_search_strategy
          WHERE tenant_id = $1 AND project_id = $2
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

/// Record one schema-constrained extraction proposal (proposal only — never an accepted row).
pub async fn extraction_proposal_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewExtractionProposal,
) -> Result<ResearchExtractionProposalRow, ResearchToolingStoreError> {
    let schema_key = input.schema_key.trim();
    if schema_key.is_empty() {
        return Err(ResearchToolingStoreError::Invalid(
            "schema_key must not be empty",
        ));
    }
    if !input.fields.is_object() {
        return Err(ResearchToolingStoreError::Invalid(
            "fields must be a JSON object",
        ));
    }
    if input
        .fields
        .as_object()
        .is_some_and(serde_json::Map::is_empty)
    {
        return Err(ResearchToolingStoreError::Invalid(
            "fields must carry at least one extracted field",
        ));
    }
    if !input.spans.is_array() {
        return Err(ResearchToolingStoreError::Invalid(
            "spans must be a JSON array",
        ));
    }
    validate_draft_method(&input.method, &input.model, &input.prompt_version)?;
    validate_actor_kind(&input.created_by_kind)?;
    if !valid_hash(&input.input_hash) {
        return Err(ResearchToolingStoreError::Invalid(
            "input_hash must be a lowercase sha256 hex digest",
        ));
    }
    validate_proposal_bundle_shape(&input.bundle).map_err(ResearchToolingStoreError::Invalid)?;
    project_and_protocol_tx(conn, tenant, input.project_id, input.protocol_version_id).await?;
    let document_exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(input.document_id)
            .fetch_optional(&mut *conn)
            .await?;
    if document_exists.is_none() {
        return Err(ResearchToolingStoreError::NotFound("document"));
    }
    if let Some(evidence_id) = input.evidence_id {
        let evidence_exists: Option<i32> =
            sqlx::query_scalar("SELECT 1 FROM research_evidence WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(evidence_id)
                .fetch_optional(&mut *conn)
                .await?;
        if evidence_exists.is_none() {
            return Err(ResearchToolingStoreError::NotFound("research evidence"));
        }
    }
    let sql = format!(
        "INSERT INTO research_extraction_proposal
             (tenant_id, project_id, protocol_version_id, document_id, evidence_id, schema_key,
              fields, spans, method, model, prompt_version, input_hash, classification,
              calibrated_confidence, alternatives, validation_issues, created_by,
              created_by_kind)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17,
                 $18)
         RETURNING {EXTRACTION_PROPOSAL_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.project_id)
        .bind(input.protocol_version_id)
        .bind(input.document_id)
        .bind(input.evidence_id)
        .bind(schema_key)
        .bind(&input.fields)
        .bind(&input.spans)
        .bind(&input.method)
        .bind(input.model.trim())
        .bind(input.prompt_version.trim())
        .bind(&input.input_hash)
        .bind(
            input
                .bundle
                .classification
                .as_deref()
                .map(str::trim)
                .filter(|classification| !classification.is_empty()),
        )
        .bind(input.bundle.calibrated_confidence)
        .bind(bundle_alternatives(&input.bundle))
        .bind(bundle_validation_issues(&input.bundle))
        .bind(input.created_by)
        .bind(&input.created_by_kind)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// List one project's extraction proposals, newest first.
pub async fn extraction_proposal_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    limit: i64,
) -> Result<Vec<ResearchExtractionProposalRow>, ResearchToolingStoreError> {
    let sql = format!(
        "SELECT {EXTRACTION_PROPOSAL_COLUMNS} FROM research_extraction_proposal
          WHERE tenant_id = $1 AND project_id = $2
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

/// Record one appraisal draft (proposal only — never an accepted row).
pub async fn appraisal_draft_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewAppraisalDraft,
) -> Result<ResearchAppraisalDraftRow, ResearchToolingStoreError> {
    if !APPRAISAL_TARGET_KINDS.contains(&input.target_kind.as_str()) {
        return Err(ResearchToolingStoreError::Invalid(
            "target_kind is observation, claim or document",
        ));
    }
    if !APPRAISAL_FRAMEWORKS.contains(&input.framework.as_str()) {
        return Err(ResearchToolingStoreError::Invalid(
            "framework is rob, grade, agree, applicability, etd or model_structure",
        ));
    }
    if !input.judgements.is_object() {
        return Err(ResearchToolingStoreError::Invalid(
            "judgements must be a JSON object",
        ));
    }
    if input
        .judgements
        .as_object()
        .is_some_and(serde_json::Map::is_empty)
    {
        return Err(ResearchToolingStoreError::Invalid(
            "judgements must carry at least one judgement",
        ));
    }
    validate_proposal_bundle_shape(&input.bundle).map_err(ResearchToolingStoreError::Invalid)?;
    validate_draft_method(&input.method, &input.model, &input.prompt_version)?;
    validate_actor_kind(&input.created_by_kind)?;
    project_and_protocol_tx(conn, tenant, input.project_id, input.protocol_version_id).await?;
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
            sqlx::query_scalar("SELECT 1 FROM document WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(input.target_id)
                .fetch_optional(&mut *conn)
                .await?
        }
    };
    if target_exists.is_none() {
        return Err(ResearchToolingStoreError::NotFound(
            match input.target_kind.as_str() {
                "observation" => "research observation",
                "claim" => "research claim",
                _ => "document",
            },
        ));
    }
    let sql = format!(
        "INSERT INTO research_appraisal_draft
             (tenant_id, project_id, protocol_version_id, target_kind, target_id, framework,
              judgements, rationale, classification, calibrated_confidence, alternatives,
              validation_issues, method, model, prompt_version, created_by, created_by_kind)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
         RETURNING {APPRAISAL_DRAFT_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.project_id)
        .bind(input.protocol_version_id)
        .bind(&input.target_kind)
        .bind(input.target_id)
        .bind(&input.framework)
        .bind(&input.judgements)
        .bind(input.rationale.trim())
        .bind(
            input
                .bundle
                .classification
                .as_deref()
                .map(str::trim)
                .filter(|classification| !classification.is_empty()),
        )
        .bind(input.bundle.calibrated_confidence)
        .bind(bundle_alternatives(&input.bundle))
        .bind(bundle_validation_issues(&input.bundle))
        .bind(&input.method)
        .bind(input.model.trim())
        .bind(input.prompt_version.trim())
        .bind(input.created_by)
        .bind(&input.created_by_kind)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// List one project's appraisal drafts, newest first.
pub async fn appraisal_draft_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    limit: i64,
) -> Result<Vec<ResearchAppraisalDraftRow>, ResearchToolingStoreError> {
    let sql = format!(
        "SELECT {APPRAISAL_DRAFT_COLUMNS} FROM research_appraisal_draft
          WHERE tenant_id = $1 AND project_id = $2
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

// ── R20-P — extraction acceptance and appraisal judgement gates (acceptance rows) ───────────

/// The closed acceptance-decision vocabulary of an extraction acceptance or appraisal judgement
/// row (R20-P).
pub const ACCEPTANCE_DECISIONS: [&str; 2] = ["accepted", "rejected"];

/// One `research_extraction_acceptance` row (append-only): the approved gate's outcome on one
/// extraction proposal.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchExtractionAcceptanceRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// The extraction proposal accepted or rejected.
    pub proposal_id: Uuid,
    /// `accepted | rejected`.
    pub decision: String,
    /// The approved `research.extraction.accept` gate approval.
    pub approval_id: Uuid,
    /// Free-text note recorded with the decision.
    pub note: String,
    /// The person who decided.
    pub decided_by: Option<Uuid>,
    /// When it was recorded.
    pub created_at: DateTime<Utc>,
}

/// One `research_appraisal_judgement` row (append-only): the approved gate's outcome on one
/// appraisal draft.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchAppraisalJudgementRow {
    /// Row id.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// The appraisal draft judged.
    pub draft_id: Uuid,
    /// `accepted | rejected` (accepted = judged as proposed).
    pub decision: String,
    /// The approved `research.appraisal.judge` gate approval.
    pub approval_id: Uuid,
    /// Free-text note recorded with the decision.
    pub note: String,
    /// The person who decided.
    pub decided_by: Option<Uuid>,
    /// When it was recorded.
    pub created_at: DateTime<Utc>,
}

const EXTRACTION_ACCEPTANCE_COLUMNS: &str =
    "id, tenant_id, proposal_id, decision, approval_id, note, decided_by, created_at";
const APPRAISAL_JUDGEMENT_COLUMNS: &str =
    "id, tenant_id, draft_id, decision, approval_id, note, decided_by, created_at";

/// Read one extraction proposal of this tenant.
pub async fn extraction_proposal_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    proposal_id: Uuid,
) -> Result<ResearchExtractionProposalRow, ResearchToolingStoreError> {
    let sql = format!(
        "SELECT {EXTRACTION_PROPOSAL_COLUMNS} FROM research_extraction_proposal
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(proposal_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchToolingStoreError::NotFound(
            "research extraction proposal",
        ))
}

/// Read one appraisal draft of this tenant.
pub async fn appraisal_draft_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    draft_id: Uuid,
) -> Result<ResearchAppraisalDraftRow, ResearchToolingStoreError> {
    let sql = format!(
        "SELECT {APPRAISAL_DRAFT_COLUMNS} FROM research_appraisal_draft
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(draft_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchToolingStoreError::NotFound(
            "research appraisal draft",
        ))
}

/// Record the gate's acceptance decision on one extraction proposal (append-only; the latest
/// row wins). The approval must be a gate approval row in the same tenant.
pub async fn extraction_acceptance_record_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    proposal_id: Uuid,
    decision: &str,
    approval_id: Uuid,
    note: &str,
    decided_by: Option<Uuid>,
) -> Result<ResearchExtractionAcceptanceRow, ResearchToolingStoreError> {
    if !ACCEPTANCE_DECISIONS.contains(&decision) {
        return Err(ResearchToolingStoreError::Invalid(
            "decision is accepted or rejected",
        ));
    }
    extraction_proposal_get_tx(&mut *conn, tenant, proposal_id).await?;
    let sql = format!(
        "INSERT INTO research_extraction_acceptance
             (tenant_id, proposal_id, decision, approval_id, note, decided_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING {EXTRACTION_ACCEPTANCE_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(proposal_id)
        .bind(decision)
        .bind(approval_id)
        .bind(note.trim())
        .bind(decided_by)
        .fetch_one(&mut *conn)
        .await?)
}

/// Record the gate's judgement on one appraisal draft (append-only; the latest row wins).
pub async fn appraisal_judgement_record_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    draft_id: Uuid,
    decision: &str,
    approval_id: Uuid,
    note: &str,
    decided_by: Option<Uuid>,
) -> Result<ResearchAppraisalJudgementRow, ResearchToolingStoreError> {
    if !ACCEPTANCE_DECISIONS.contains(&decision) {
        return Err(ResearchToolingStoreError::Invalid(
            "decision is accepted or rejected",
        ));
    }
    appraisal_draft_get_tx(&mut *conn, tenant, draft_id).await?;
    let sql = format!(
        "INSERT INTO research_appraisal_judgement
             (tenant_id, draft_id, decision, approval_id, note, decided_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING {APPRAISAL_JUDGEMENT_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(draft_id)
        .bind(decision)
        .bind(approval_id)
        .bind(note.trim())
        .bind(decided_by)
        .fetch_one(&mut *conn)
        .await?)
}

/// The current acceptance outcome of one extraction proposal (latest row), when any.
pub async fn extraction_acceptance_current_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    proposal_id: Uuid,
) -> Result<Option<ResearchExtractionAcceptanceRow>, ResearchToolingStoreError> {
    let sql = format!(
        "SELECT {EXTRACTION_ACCEPTANCE_COLUMNS} FROM research_extraction_acceptance
          WHERE tenant_id = $1 AND proposal_id = $2
          ORDER BY created_at DESC, id DESC
          LIMIT 1"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(proposal_id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// The current judgement of one appraisal draft (latest row), when any.
pub async fn appraisal_judgement_current_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    draft_id: Uuid,
) -> Result<Option<ResearchAppraisalJudgementRow>, ResearchToolingStoreError> {
    let sql = format!(
        "SELECT {APPRAISAL_JUDGEMENT_COLUMNS} FROM research_appraisal_judgement
          WHERE tenant_id = $1 AND draft_id = $2
          ORDER BY created_at DESC, id DESC
          LIMIT 1"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(draft_id)
        .fetch_optional(&mut *conn)
        .await?)
}
