//! R13-A of the research capability (`docs/plans/research-capability/README.md` §2.1, §4.3;
//! PLAN.md § R13-A; tracking issue #3423): the capability-pack primitive.
//!
//! The research kernel is the always-installed middle: protocols, corpora, the evidence spine,
//! screening, analysis and outputs. A **capability pack** is the independently entitled layer
//! between the kernel and a tenant solution profile — a named bundle of methods, frameworks,
//! schemas and primitives a tenant installs by key (`research.pack_install`). A solution
//! profile's `enabled_packs` names the packs it enables (R13-D).
//!
//! Eight built-in packs ship in this catalogue:
//!
//! * `systematic-review` — PRISMA identification, screening and duplicate handling;
//! * `evidence-synthesis` — the evidence spine, observations/claims and the meta-analysis
//!   engines;
//! * `appraisal` — RoB, GRADE, AGREE and applicability appraisal drafts;
//! * `decision-modelling` — decision-tree and Markov-cohort cost-effectiveness models;
//! * `health-economics` — economic-model inputs and cost-effectiveness analysis;
//! * `guideline-intelligence` — guideline extraction and appraisal (ordinary guideline
//!   sources; no canonical regulatory entity);
//! * `terminology-mapping` — cross-vocabulary mapping claims and their relation vocabulary;
//! * `market-research` — business market/customer evidence, experiment outcomes and the
//!   applicability appraisal (R14-A);
//! * `country-packs` — country-scoped official source packs with authority-verification
//!   levels and the surveillance check (R20-K);
//! * `field-packs` — field-scoped source packs (health, legal, business, computer science)
//!   and the surveillance check (R20-K).
//!
//! An installed pack is one append-only tenant row (`research_pack`): installing is an insert
//! (idempotent by key), and there is no edit or uninstall. The definitions name no canonical
//! regulatory identifier (`crate::research_denylist`).

use conveyor_domain::TenantId;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

/// The closed built-in capability-pack key vocabulary (the order of the catalogue).
pub const RESEARCH_PACK_KEYS: [&str; 10] = [
    "systematic-review",
    "evidence-synthesis",
    "appraisal",
    "decision-modelling",
    "health-economics",
    "guideline-intelligence",
    "terminology-mapping",
    "market-research",
    "country-packs",
    "field-packs",
];

/// One built-in capability pack: its identity, description and definition.
#[derive(Clone, Debug)]
pub struct ResearchPackSpec {
    /// The tenant-scoped pack key.
    pub key: &'static str,
    /// Display name.
    pub name: &'static str,
    /// One-line description.
    pub description: &'static str,
    /// The definition copied onto an installed row.
    pub definition: Value,
}

/// One installed capability pack row (`research_pack`).
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchPackRow {
    /// Row id.
    pub id: Uuid,
    /// The tenant-scoped pack key.
    pub key: String,
    /// Display name.
    pub name: String,
    /// One-line description.
    pub description: String,
    /// The definition the pack was installed from (a JSON object).
    pub definition: Value,
    /// Who installed it.
    pub installed_by: Option<Uuid>,
    /// Installation instant.
    pub installed_at: chrono::DateTime<chrono::Utc>,
}

impl ResearchPackRow {
    /// The pack key the row was installed under.
    pub fn key(&self) -> &str {
        &self.key
    }
}

/// Why a capability-pack read or install failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchPackStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the pack model refuses (`pack_invalid`).
    #[error("pack_invalid: {0}")]
    Invalid(&'static str),
}

const PACK_COLUMNS: &str = "id, key, name, description, definition, installed_by, installed_at";

/// The built-in catalogue definition of one pack, or `None` for a key outside the catalogue.
pub fn research_pack_spec(key: &str) -> Option<ResearchPackSpec> {
    match key {
        "systematic-review" => Some(ResearchPackSpec {
            key: "systematic-review",
            name: "Systematic review",
            description: "PRISMA identification, screening and duplicate handling: search \
                          strategies, blinded stage decisions, conflicts and flow.",
            definition: json!({
                "layer": "capability_pack",
                "version": 1,
                "provides": {
                    "methods": [
                        "search_strategy", "search_run", "screen_score",
                        "dedupe_cluster", "dedupe_resolve", "flow"
                    ],
                    "frameworks": ["prisma"],
                    "schemas": ["search_strategy", "screening_decision"],
                    "primitives": [
                        "research_protocol_version", "research_corpus_version",
                        "research_search_strategy", "research_search_run",
                        "research_screening_decision", "research_screening_conflict",
                        "research_dedupe_run"
                    ]
                }
            }),
        }),
        "evidence-synthesis" => Some(ResearchPackSpec {
            key: "evidence-synthesis",
            name: "Evidence synthesis",
            description: "The hash-pinned evidence spine, typed observations and claims, \
                          evidence snapshots and the synthesis analysis engines.",
            definition: json!({
                "layer": "capability_pack",
                "version": 1,
                "provides": {
                    "methods": [
                        "meta_analysis", "confidence_interval", "trend", "experiment",
                        "evidence_snapshot", "formal_translate", "formal_verify", "lean4_check",
                        "lean4_prove", "meta_regression", "raw_arm_meta"
                    ],
                    "frameworks": ["grade"],
                    "schemas": ["evidence_extraction", "outcome_measure"],
                    "primitives": [
                        "research_evidence", "research_observation", "research_claim",
                        "research_claim_evidence", "research_analysis_spec",
                        "research_analysis_run", "research_evidence_snapshot"
                    ]
                }
            }),
        }),
        "appraisal" => Some(ResearchPackSpec {
            key: "appraisal",
            name: "Critical appraisal",
            description: "Draft appraisal judgements for risk of bias, GRADE, AGREE and \
                          applicability; proposals a person accepts through the gates.",
            definition: json!({
                "layer": "capability_pack",
                "version": 1,
                "provides": {
                    "methods": ["extract_propose", "appraise_draft", "diagnostic_accuracy"],
                    "frameworks": [
                        "rob", "grade", "agree", "applicability", "etd", "model_structure"
                    ],
                    "schemas": [
                        "rob", "grade", "agree", "applicability", "etd", "model_structure"
                    ],
                    "primitives": ["research_appraisal_draft"]
                }
            }),
        }),
        "decision-modelling" => Some(ResearchPackSpec {
            key: "decision-modelling",
            name: "Decision modelling",
            description: "Deterministic decision-tree and Markov-cohort cost-effectiveness \
                          models producing expected cost, expected QALY and the ICER.",
            definition: json!({
                "layer": "capability_pack",
                "version": 1,
                "provides": {
                    "methods": ["decision_tree", "markov_cohort"],
                    "frameworks": ["cost_effectiveness", "icer"],
                    "schemas": ["decision_tree", "markov_cohort"],
                    "primitives": ["research_analysis_spec", "research_analysis_run"]
                }
            }),
        }),
        "health-economics" => Some(ResearchPackSpec {
            key: "health-economics",
            name: "Health economics",
            description: "Economic-model inputs (perspective, time horizon, discount rate, \
                          cycle length), cost-effectiveness, budget-impact, rate meta-analysis \
                          and probabilistic sensitivity analysis.",
            definition: json!({
                "layer": "capability_pack",
                "version": 1,
                "provides": {
                    "methods": [
                        "cost_effectiveness", "budget_impact", "rate_meta",
                        "probabilistic_analysis", "decision_tree", "markov_cohort",
                        "survival_fit", "partitioned_survival", "evpi", "ceac", "ceaf"
                    ],
                    "frameworks": ["perspective", "discounting", "budget_impact"],
                    "schemas": ["economic_model_inputs"],
                    "primitives": ["research_analysis_spec", "research_analysis_run"]
                }
            }),
        }),
        "guideline-intelligence" => Some(ResearchPackSpec {
            key: "guideline-intelligence",
            name: "Guideline intelligence",
            description: "Ordinary guideline sources with AGREE appraisal and structured \
                          extraction; the gated regulatory model stays design-only.",
            definition: json!({
                "layer": "capability_pack",
                "version": 1,
                "provides": {
                    "methods": ["extract_propose", "appraise_draft"],
                    "frameworks": ["agree", "applicability"],
                    "schemas": ["guideline_extraction", "agree"],
                    "primitives": [
                        "research_source", "research_evidence", "research_appraisal_draft",
                        "research_claim"
                    ]
                }
            }),
        }),
        "terminology-mapping" => Some(ResearchPackSpec {
            key: "terminology-mapping",
            name: "Terminology mapping",
            description: "Cross-vocabulary mapping claims: exact, broader, narrower, related \
                          and not-equivalent relations with a confidence range.",
            definition: json!({
                "layer": "capability_pack",
                "version": 1,
                "provides": {
                    "methods": ["mapping_propose", "mapping_accept"],
                    "frameworks": ["exact", "broader", "narrower", "related", "not_equivalent"],
                    "schemas": ["terminology_mapping"],
                    "primitives": ["research_claim", "research_terminology_mapping"]
                }
            }),
        }),
        "market-research" => Some(ResearchPackSpec {
            key: "market-research",
            name: "Market research",
            description: "Market, customer and competitor research: evidence extraction, \
                          experiment outcomes and the applicability appraisal for strategy, \
                          marketing and sales.",
            definition: json!({
                "layer": "capability_pack",
                "version": 1,
                "provides": {
                    "methods": ["experiment", "trend", "confidence_interval"],
                    "frameworks": ["applicability"],
                    "schemas": ["market_evidence", "customer_evidence", "experiment_outcome"],
                    "primitives": [
                        "research_source", "research_evidence", "research_observation",
                        "research_claim", "research_analysis_spec", "research_analysis_run"
                    ]
                }
            }),
        }),
        "country-packs" => Some(ResearchPackSpec {
            key: "country-packs",
            name: "Country source packs",
            description: "Country-scoped official source packs: national authorities, \
                          official registers and gazettes with authority-verification levels \
                          (unverified, declared, verified, primary) and the surveillance check.",
            definition: json!({
                "layer": "capability_pack",
                "version": 1,
                "provides": {
                    "methods": ["surveillance_check"],
                    "frameworks": ["authority_level"],
                    "schemas": ["country_source_pack"],
                    "primitives": [
                        "research_source", "research_surveillance_check"
                    ],
                    "country_packs": [
                        {"country": "PL", "authority": "national_authority", "level": "primary"},
                        {"country": "EU", "authority": "eu_agency", "level": "primary"},
                        {"country": "GB", "authority": "national_authority", "level": "primary"},
                        {"country": "US", "authority": "federal_agency", "level": "primary"}
                    ]
                }
            }),
        }),
        "field-packs" => Some(ResearchPackSpec {
            key: "field-packs",
            name: "Field source packs",
            description: "Field-scoped source packs for healthcare, legal, business and \
                          computer-science research with authority-verification levels and \
                          the surveillance check.",
            definition: json!({
                "layer": "capability_pack",
                "version": 1,
                "provides": {
                    "methods": ["surveillance_check"],
                    "frameworks": ["authority_level"],
                    "schemas": ["field_source_pack"],
                    "primitives": [
                        "research_source", "research_surveillance_check"
                    ],
                    "field_packs": [
                        {"field": "healthcare", "level": "primary"},
                        {"field": "legal", "level": "primary"},
                        {"field": "business", "level": "verified"},
                        {"field": "computer-science", "level": "verified"}
                    ]
                }
            }),
        }),
        _ => None,
    }
}

/// The whole built-in pack catalogue, in [`RESEARCH_PACK_KEYS`] order.
pub fn research_pack_catalogue() -> Vec<ResearchPackSpec> {
    RESEARCH_PACK_KEYS
        .iter()
        .filter_map(|key| research_pack_spec(key))
        .collect()
}

/// Install one built-in capability pack into the tenant, idempotently.
///
/// Returns `(row, created)`: an already-installed key returns the existing row unchanged with
/// `created = false`. An unknown key is a typed [`ResearchPackStoreError::Invalid`].
pub async fn pack_install_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
    installed_by: Option<Uuid>,
) -> Result<(ResearchPackRow, bool), ResearchPackStoreError> {
    let key = key.trim();
    let Some(spec) = research_pack_spec(key) else {
        return Err(ResearchPackStoreError::Invalid(
            "key is not a known capability pack",
        ));
    };
    if let Some(existing) = pack_get_optional_tx(&mut *conn, tenant, key).await? {
        return Ok((existing, false));
    }
    let sql = format!(
        "INSERT INTO research_pack
             (tenant_id, key, name, description, definition, installed_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (tenant_id, key) DO NOTHING
         RETURNING {PACK_COLUMNS}"
    );
    let inserted: Option<ResearchPackRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(spec.key)
        .bind(spec.name)
        .bind(spec.description)
        .bind(&spec.definition)
        .bind(installed_by)
        .fetch_optional(&mut *conn)
        .await?;
    match inserted {
        Some(row) => Ok((row, true)),
        None => Ok((pack_get_tx(&mut *conn, tenant, key).await?, false)),
    }
}

/// Read one installed pack by key, in the caller's tenant.
pub async fn pack_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<ResearchPackRow, ResearchPackStoreError> {
    pack_get_optional_tx(&mut *conn, tenant, key)
        .await?
        .ok_or(ResearchPackStoreError::NotFound("research pack"))
}

async fn pack_get_optional_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<Option<ResearchPackRow>, ResearchPackStoreError> {
    let sql = format!(
        "SELECT {PACK_COLUMNS} FROM research_pack
          WHERE tenant_id = $1 AND key = $2"
    );
    let row: Option<ResearchPackRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(key)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// List the tenant's installed capability packs, newest first.
pub async fn pack_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<ResearchPackRow>, ResearchPackStoreError> {
    let sql = format!(
        "SELECT {PACK_COLUMNS} FROM research_pack
          WHERE tenant_id = $1
          ORDER BY installed_at DESC, id DESC"
    );
    let rows: Vec<ResearchPackRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// The pack keys a profile definition enables (`enabled_packs`), in declaration order.
///
/// A definition without the field enables no pack; a value that is not an array of strings is
/// ignored rather than trusted (the profile validator refuses a malformed definition).
pub fn enabled_pack_keys(definition: &Value) -> Vec<String> {
    definition
        .get("enabled_packs")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::trim).filter(|key| !key.is_empty()))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// Every built-in capability pack whose `provides.methods` names `method`, in
/// [`RESEARCH_PACK_KEYS`] order.
///
/// Derived from the pack catalogue so a method's providers are never a second hand-kept map. An
/// unknown method returns an empty vector.
pub fn packs_for_method(method: &str) -> Vec<&'static str> {
    research_pack_catalogue()
        .into_iter()
        .filter(|spec| {
            spec.definition
                .get("provides")
                .and_then(|provides| provides.get("methods"))
                .and_then(Value::as_array)
                .is_some_and(|methods| methods.iter().any(|item| item.as_str() == Some(method)))
        })
        .map(|spec| spec.key)
        .collect()
}

/// The capability pack that provides one supported analysis method
/// ([`crate::research_analysis::ANALYSIS_METHODS`]), for the actions entitlement check.
///
/// Every analysis method of [`crate::research_analysis::ANALYSIS_METHODS`] resolves to the first
/// pack whose `provides.methods` names it (see [`packs_for_method`]); an unknown method or a
/// non-analysis method returns `None`.
pub fn pack_for_method(method: &str) -> Option<&'static str> {
    if !crate::research_analysis::ANALYSIS_METHODS.contains(&method) {
        return None;
    }
    packs_for_method(method).first().copied()
}
