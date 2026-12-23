#![forbid(unsafe_code)]
//! M8 — the strategy + brand capability (#2779 P3).
//!
//! A strategy set carries a subject's positioning, ICP, personas, messaging and its governed
//! conveyor document; claims cite an active, published tenant document and are immutable in M8;
//! a brand identity is grounded in an append-only `strategy_brand_fact` row and its own governed
//! document. Every claim and the brand identity are approved by a person through the existing
//! `approvals.request` / `approvals.decide` gates (`strategy.claim.approve` with target
//! `strategy_claim/<id>`, `strategy.brand_identity.approve` with target
//! `strategy_brand_identity/<id>`), and the publish transitions of the governed documents refuse
//! while any claim or the identity is unapproved.
//!
//! `apply_strategy_gate_effect_tx` runs inside `approvals.decide`'s transaction and records the
//! approval on the claim or identity without touching its `version` or `updated_at` (the
//! freshness read `approved_for_target_tx` keys on that timestamp). `require_publishable_tx`
//! runs in `documents.publish` and `documents.update(publishable=true)` before the generic
//! `documents.publish` gate.

use chrono::{DateTime, Utc};
use conveyor_analysis::brand::BrandFacts;
use conveyor_domain::{ApprovalStatus, TenantId};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::documents::{DOCUMENT_CREATED, DOCUMENT_UPDATED, document_error, emit_document_event};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

const ACTION_SET_CREATE: &str = "strategy.set_create";
const ACTION_SET_GET: &str = "strategy.set_get";
const ACTION_CLAIM_ADD: &str = "strategy.claim_add";
const ACTION_CLAIM_USE: &str = "strategy.claim_use";
const ACTION_CLAIM_RESEARCH: &str = "strategy.claim_research";
const ACTION_CLAIM_BY_RESEARCH: &str = "strategy.claim_by_research";
const ACTION_CLAIM_CITE_RESEARCH: &str = "strategy.claim_cite_research";
const ACTION_BRAND_IDENTITY_SET: &str = "strategy.brand_identity_set";
const ACTION_BRAND_FACT_RESEARCH: &str = "strategy.brand_fact_research";
const ACTION_BRAND_FACT_BY_RESEARCH: &str = "strategy.brand_fact_by_research";
const ACTION_BRAND_FACT_CITE_RESEARCH: &str = "strategy.brand_fact_cite_research";

/// The approval gate for one claim.
pub(crate) const GATE_CLAIM_APPROVE: &str = "strategy.claim.approve";
/// The approval gate for one brand identity.
pub(crate) const GATE_BRAND_IDENTITY_APPROVE: &str = "strategy.brand_identity.approve";
/// The `meta.target` prefix for a claim gate.
const CLAIM_TARGET_PREFIX: &str = "strategy_claim/";
/// The `meta.target` prefix for a brand identity gate.
const IDENTITY_TARGET_PREFIX: &str = "strategy_brand_identity/";

// ── inputs and outputs ───────────────────────────────────────────────────────────────────

/// `strategy.set_create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StrategySetCreateIn {
    /// The subject the set is authored for (e.g. `conveyor`).
    pub subject: String,
    /// The display title.
    pub title: String,
    /// Positioning.
    #[serde(default)]
    pub positioning: Option<Value>,
    /// Ideal customer profile.
    #[serde(default)]
    pub icp: Option<Value>,
    /// Personas.
    #[serde(default)]
    pub personas: Vec<Value>,
    /// Messaging.
    #[serde(default)]
    pub messaging: Option<Value>,
    /// Optional Markdown body; when absent a deterministic body is rendered from the elements.
    #[serde(default)]
    pub body: Option<String>,
}

/// `strategy.set_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StrategySetGetIn {
    /// The strategy set id.
    pub strategy_set_id: Uuid,
}

/// The resolved source document a claim cites.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimSourceOut {
    /// The cited document id.
    pub document_id: Uuid,
    /// The cited document title.
    pub title: String,
    /// The cited document content hash.
    pub content_hash: Option<String>,
    /// When the cited document was published.
    pub published_at: Option<DateTime<Utc>>,
}

/// One strategy claim as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimOut {
    /// The claim id.
    pub id: Uuid,
    /// The owning strategy set.
    pub strategy_set_id: Uuid,
    /// The claim text.
    pub text: String,
    /// The resolved source document.
    pub source: ClaimSourceOut,
    /// The source locator (page, section), when supplied.
    pub source_ref: Option<String>,
    /// `draft | approved`.
    pub status: String,
    /// The approving decision, when approved.
    pub approval_id: Option<Uuid>,
    /// The approving person, when approved.
    pub approved_by: Option<Uuid>,
    /// The claim version the approval judged.
    pub approved_version: Option<i64>,
    /// When the approval was recorded.
    pub approved_at: Option<DateTime<Utc>>,
    /// The claim version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last write instant.
    pub updated_at: DateTime<Utc>,
    /// The accepted research claims (and evidence rows) this claim cites.
    pub research: Vec<ResearchCiteOut>,
}

/// One accepted research claim a strategy claim cites (`R9.3`).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ResearchCiteIn {
    /// The accepted research claim id.
    pub claim_id: Uuid,
    /// An optional evidence row of that research claim to cite specifically.
    #[serde(default)]
    pub evidence_id: Option<Uuid>,
    /// `supports | refutes | context`; omitted means `supports`.
    #[serde(default)]
    pub relation: Option<String>,
}

/// One cited research claim as reads return it, joined to its current state.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ResearchCiteOut {
    /// The citing strategy claim.
    pub strategy_claim_id: Uuid,
    /// The cited research claim.
    pub research_claim_id: Uuid,
    /// The cited research claim's kind.
    pub kind: String,
    /// The cited research claim's statement.
    pub statement: String,
    /// The cited research claim's current state (`accepted | superseded | ...`).
    pub state: String,
    /// The cited evidence row, when one was named.
    pub evidence_id: Option<Uuid>,
    /// `supports | refutes | context`.
    pub relation: String,
    /// When the citation was recorded.
    pub created_at: DateTime<Utc>,
}

/// `strategy.claim_by_research` input (`R14-A`): the research claim (and optional evidence row)
/// whose citing strategy claims to list.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimByResearchIn {
    /// The research claim id.
    pub claim_id: Uuid,
    /// Optional evidence-row filter within that research claim.
    #[serde(default)]
    pub evidence_id: Option<Uuid>,
}

/// One strategy claim citing a research claim.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StrategyClaimByResearchOut {
    /// The strategy claim id.
    pub id: Uuid,
    /// The owning strategy set.
    pub strategy_set_id: Uuid,
    /// The strategy set's subject.
    pub subject: String,
    /// The strategy set's title.
    pub set_title: String,
    /// The strategy claim's text.
    pub text: String,
    /// `draft | approved`.
    pub status: String,
    /// The approval that approved the claim, when approved.
    pub approval_id: Option<Uuid>,
    /// The approving human, when approved.
    pub approved_by: Option<Uuid>,
    /// The approved claim version, when approved.
    pub approved_version: Option<i64>,
    /// When the claim was approved, when approved.
    pub approved_at: Option<DateTime<Utc>>,
    /// The cited research claim.
    pub research_claim_id: Uuid,
    /// The research claim's current state.
    pub research_claim_state: String,
    /// The cited evidence row, when one was named.
    pub evidence_id: Option<Uuid>,
    /// `supports | refutes | context`.
    pub relation: String,
    /// When the citation was recorded.
    pub created_at: DateTime<Utc>,
}

/// `strategy.claim_by_research` output: every strategy claim citing the research claim.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimByResearchOut {
    /// The citing strategy claims, newest citation first.
    pub claims: Vec<StrategyClaimByResearchOut>,
}

/// `strategy.claim_research` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimResearchIn {
    /// The strategy claim whose research citations to list.
    pub claim_id: Uuid,
}

/// `strategy.claim_cite_research` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimCiteResearchIn {
    /// The draft strategy claim to cite research from.
    pub claim_id: Uuid,
    /// The accepted research claims (and optional evidence rows) to cite.
    pub research_claims: Vec<ResearchCiteIn>,
}

/// `strategy.brand_fact_research` input (`R15-D`): the recorded brand-fact row whose research
/// citations to list.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BrandFactResearchIn {
    /// The recorded brand-fact row id.
    pub brand_fact_id: Uuid,
}

/// One research citation of a recorded brand fact, joined to the research claim's current
/// state.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BrandFactResearchCiteOut {
    /// The citing brand-fact row.
    pub strategy_brand_fact_id: Uuid,
    /// The cited research claim.
    pub research_claim_id: Uuid,
    /// The cited research claim's kind.
    pub kind: String,
    /// The cited research claim's statement.
    pub statement: String,
    /// The cited research claim's current state (`accepted | superseded | ...`).
    pub state: String,
    /// The cited evidence row, when one was named.
    pub evidence_id: Option<Uuid>,
    /// `supports | refutes | context`.
    pub relation: String,
    /// When the citation was recorded.
    pub created_at: DateTime<Utc>,
}

/// `strategy.brand_fact_research` output: every research citation the brand fact holds.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BrandFactResearchOut {
    /// The citations, oldest first.
    pub cites: Vec<BrandFactResearchCiteOut>,
}

/// `strategy.brand_fact_by_research` input (`R16-B`): the research claim (and optional evidence
/// row) whose citing brand facts to list — the reverse read of `strategy.brand_fact_research`
/// and the mirror of `strategy.claim_by_research`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BrandFactByResearchIn {
    /// The research claim id.
    pub claim_id: Uuid,
    /// Optional evidence-row filter within that research claim.
    #[serde(default)]
    pub evidence_id: Option<Uuid>,
}

/// One brand fact citing a research claim, with its set/provenance columns and the owning
/// brand identity's approval context.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StrategyBrandFactByResearchOut {
    /// The citation row.
    pub citation_id: Uuid,
    /// The citing brand-fact row.
    pub id: Uuid,
    /// The owning strategy set.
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
    pub recorded_at: DateTime<Utc>,
    /// The owning brand identity, when one exists.
    pub identity_id: Option<Uuid>,
    /// The owning brand identity's status (`draft | approved`), when one exists.
    pub status: Option<String>,
    /// The approval that approved the brand identity, when approved.
    pub approval_id: Option<Uuid>,
    /// The approving human, when the brand identity was approved.
    pub approved_by: Option<Uuid>,
    /// The approved identity version, when approved.
    pub approved_version: Option<i64>,
    /// When the brand identity was approved, when approved.
    pub approved_at: Option<DateTime<Utc>>,
    /// The cited research claim.
    pub research_claim_id: Uuid,
    /// The research claim's current state.
    pub research_claim_state: String,
    /// The cited evidence row, when one was named.
    pub evidence_id: Option<Uuid>,
    /// `supports | refutes | context`.
    pub relation: String,
    /// When the citation was recorded.
    pub created_at: DateTime<Utc>,
}

/// `strategy.brand_fact_by_research` output: every brand fact citing the research claim.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BrandFactByResearchOut {
    /// The citing brand facts, newest citation first.
    pub brand_facts: Vec<StrategyBrandFactByResearchOut>,
}

/// `strategy.brand_fact_cite_research` input (`R15-D`): cite accepted research claims (and
/// optional evidence rows) from one recorded brand-fact row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BrandFactCiteResearchIn {
    /// The recorded brand-fact row to cite research from.
    pub brand_fact_id: Uuid,
    /// The accepted research claims (and optional evidence rows) to cite.
    pub research_claims: Vec<ResearchCiteIn>,
}

/// Where a brand identity's facts came from.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BrandFactsProvenanceIn {
    /// `analyse.brand` or `caller`.
    pub source: String,
    /// The analysed document, when the facts came from `analyse.brand`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// A free-text note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// The recorded provenance of a brand identity's facts.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BrandFactsProvenanceOut {
    /// `analyse.brand` or `caller`.
    pub source: String,
    /// The analysed document, when named.
    pub document_id: Option<Uuid>,
    /// The caller's note, when supplied.
    pub note: Option<String>,
    /// The person who recorded the facts.
    pub recorded_by: Option<Uuid>,
    /// When the facts were recorded.
    pub recorded_at: Option<DateTime<Utc>>,
}

/// `strategy.brand_identity_set` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StrategyBrandIdentitySetIn {
    /// The owning strategy set.
    pub strategy_set_id: Uuid,
    /// The brand name.
    pub name: String,
    /// The brand voice.
    #[serde(default = "default_object")]
    pub voice: Value,
    /// The visual identity.
    #[serde(default = "default_object")]
    pub visuals: Value,
    /// The brand narrative.
    #[serde(default)]
    pub narrative: String,
    /// The Perceived Value Index candidate identity.
    #[serde(default = "default_object")]
    pub perceived_value_index: Value,
    /// The brand facts, in `analyse.brand`'s type.
    pub brand_facts: BrandFacts,
    /// Where the brand facts came from.
    pub brand_facts_provenance: BrandFactsProvenanceIn,
}

/// A brand identity as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BrandIdentityOut {
    /// The identity id.
    pub id: Uuid,
    /// The owning strategy set.
    pub strategy_set_id: Uuid,
    /// The governed identity document.
    pub document_id: Uuid,
    /// The brand fact row the facts came from.
    pub brand_fact_id: Uuid,
    /// The brand name.
    pub name: String,
    /// The brand voice.
    pub voice: Value,
    /// The visual identity.
    pub visuals: Value,
    /// The brand narrative.
    pub narrative: String,
    /// The Perceived Value Index candidate identity.
    pub perceived_value_index: Value,
    /// The grounded brand facts.
    pub brand_facts: BrandFacts,
    /// The recorded provenance of those facts.
    pub provenance: BrandFactsProvenanceOut,
    /// `draft | approved`.
    pub status: String,
    /// The approving decision, when approved.
    pub approval_id: Option<Uuid>,
    /// The approving person, when approved.
    pub approved_by: Option<Uuid>,
    /// The identity version the approval judged.
    pub approved_version: Option<i64>,
    /// When the approval was recorded.
    pub approved_at: Option<DateTime<Utc>>,
    /// The identity version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last write instant.
    pub updated_at: DateTime<Utc>,
}

/// `strategy.claim_add` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimAddIn {
    /// The owning strategy set.
    pub strategy_set_id: Uuid,
    /// The claim text.
    pub text: String,
    /// The cited source document id.
    #[serde(default)]
    pub source_id: Option<Uuid>,
    /// Optional source locator (page, section).
    #[serde(default)]
    pub source_ref: Option<String>,
    /// Accepted research claims (and optional evidence rows) this claim cites (R9-A).
    #[serde(default)]
    pub research_claims: Vec<ResearchCiteIn>,
}

/// `strategy.claim_use` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimUseIn {
    /// The claim id.
    pub claim_id: Uuid,
}

/// One strategy set with its resolved claims and brand identity.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StrategySetOut {
    /// The strategy set id.
    pub id: Uuid,
    /// The subject.
    pub subject: String,
    /// The display title.
    pub title: String,
    /// The governed document.
    pub document_id: Uuid,
    /// The governed document's current version.
    pub document_version: i64,
    /// Positioning.
    pub positioning: Option<Value>,
    /// Ideal customer profile.
    pub icp: Option<Value>,
    /// Personas.
    pub personas: Vec<Value>,
    /// Messaging.
    pub messaging: Option<Value>,
    /// The set's claims.
    pub claims: Vec<ClaimOut>,
    /// The set's brand identity, when one is recorded.
    pub brand_identity: Option<BrandIdentityOut>,
    /// The set version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last write instant.
    pub updated_at: DateTime<Utc>,
}

fn default_object() -> Value {
    json!({})
}

fn recorded_actor(actor_id: Uuid) -> Option<Uuid> {
    (!actor_id.is_nil()).then_some(actor_id)
}

fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn object_or_empty(value: Value) -> Value {
    match value {
        Value::Null => json!({}),
        other => other,
    }
}

fn json_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => serde_json::to_string_pretty(other).unwrap_or_default(),
    }
}

fn render_set_body(input: &StrategySetCreateIn, subject: &str, title: &str) -> String {
    if let Some(body) = input.body.as_deref()
        && !body.trim().is_empty()
    {
        return body.to_owned();
    }
    let mut out = String::new();
    out.push_str(&format!("# {title}\n\n"));
    out.push_str(&format!("Subject: {subject}\n"));
    if let Some(positioning) = &input.positioning {
        out.push_str("\n## Positioning\n\n");
        out.push_str(&json_text(positioning));
        out.push('\n');
    }
    if let Some(icp) = &input.icp {
        out.push_str("\n## ICP\n\n");
        out.push_str(&json_text(icp));
        out.push('\n');
    }
    if !input.personas.is_empty() {
        out.push_str("\n## Personas\n\n");
        for persona in &input.personas {
            out.push_str("- ");
            out.push_str(&json_text(persona));
            out.push('\n');
        }
    }
    if let Some(messaging) = &input.messaging {
        out.push_str("\n## Messaging\n\n");
        out.push_str(&json_text(messaging));
        out.push('\n');
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn render_identity_body(
    set_title: &str,
    name: &str,
    voice: &Value,
    visuals: &Value,
    narrative: &str,
    perceived_value_index: &Value,
    brand_facts: &Value,
) -> String {
    let mut out = String::new();
    out.push_str(&format!("# Brand identity — {set_title}\n\n"));
    out.push_str(&format!("Name: {name}\n"));
    out.push_str("\n## Narrative\n\n");
    if narrative.trim().is_empty() {
        out.push_str("(none)\n");
    } else {
        out.push_str(narrative);
        out.push('\n');
    }
    out.push_str("\n## Voice\n\n");
    out.push_str(&json_text(voice));
    out.push('\n');
    out.push_str("\n## Visuals\n\n");
    out.push_str(&json_text(visuals));
    out.push('\n');
    out.push_str("\n## Perceived value index\n\n");
    out.push_str(&json_text(perceived_value_index));
    out.push('\n');
    out.push_str("\n## Brand facts\n\n");
    out.push_str(&json_text(brand_facts));
    out.push('\n');
    out
}

fn brand_facts_present(facts: &BrandFacts) -> bool {
    !facts.palette.is_empty()
        || !facts.typography.is_empty()
        || !facts.voice.required_terms.is_empty()
        || !facts.voice.forbidden_terms.is_empty()
}

fn provenance_out(
    stored: Option<&Value>,
    recorded_by: Option<Uuid>,
    recorded_at: Option<DateTime<Utc>>,
) -> BrandFactsProvenanceOut {
    let source = stored
        .and_then(|value| value.get("source"))
        .and_then(Value::as_str)
        .unwrap_or("caller")
        .to_owned();
    let document_id = stored
        .and_then(|value| value.get("document_id"))
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok());
    let note = stored
        .and_then(|value| value.get("note"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    BrandFactsProvenanceOut {
        source,
        document_id,
        note,
        recorded_by,
        recorded_at,
    }
}

// ── rows ─────────────────────────────────────────────────────────────────────────────────

#[derive(sqlx::FromRow)]
struct StrategySetRow {
    id: Uuid,
    subject: String,
    title: String,
    document_id: Uuid,
    positioning: Option<Value>,
    icp: Option<Value>,
    personas: Value,
    messaging: Option<Value>,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct ClaimRow {
    id: Uuid,
    strategy_set_id: Uuid,
    text: String,
    source_document_id: Uuid,
    source_ref: Option<String>,
    status: String,
    approval_id: Option<Uuid>,
    approved_by: Option<Uuid>,
    approved_version: Option<i64>,
    approved_at: Option<DateTime<Utc>>,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct IdentityReadRow {
    id: Uuid,
    strategy_set_id: Uuid,
    document_id: Uuid,
    brand_fact_id: Uuid,
    name: String,
    voice: Value,
    visuals: Value,
    narrative: String,
    perceived_value_index: Value,
    status: String,
    approval_id: Option<Uuid>,
    approved_by: Option<Uuid>,
    approved_version: Option<i64>,
    approved_at: Option<DateTime<Utc>>,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    brand_facts: Option<Value>,
    brand_fact_provenance: Option<Value>,
    brand_fact_recorded_by: Option<Uuid>,
    brand_fact_recorded_at: Option<DateTime<Utc>>,
}

#[derive(sqlx::FromRow)]
struct IdentityStateRow {
    id: Uuid,
    status: String,
    approval_id: Option<Uuid>,
    approved_by: Option<Uuid>,
    approved_version: Option<i64>,
    approved_at: Option<DateTime<Utc>>,
    version: i64,
    updated_at: DateTime<Utc>,
}

const SET_COLUMNS: &str = "id, subject, title, document_id, positioning, icp, personas, \
                           messaging, version, created_at, updated_at";

const CLAIM_COLUMNS: &str = "id, strategy_set_id, text, source_document_id, source_ref, status, \
                             approval_id, approved_by, approved_version, approved_at, version, \
                             created_at, updated_at";

fn set_out_from_row(
    row: StrategySetRow,
    document_version: i64,
    claims: Vec<ClaimOut>,
    brand_identity: Option<BrandIdentityOut>,
) -> Result<StrategySetOut, ActionError> {
    let personas: Vec<Value> = serde_json::from_value(row.personas).map_err(|error| {
        tracing::error!(%error, "strategy: stored personas is not an array");
        ActionError::internal()
    })?;
    Ok(StrategySetOut {
        id: row.id,
        subject: row.subject,
        title: row.title,
        document_id: row.document_id,
        document_version,
        positioning: row.positioning,
        icp: row.icp,
        personas,
        messaging: row.messaging,
        claims,
        brand_identity,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

fn identity_out(row: IdentityReadRow) -> Result<BrandIdentityOut, ActionError> {
    let facts_value = row.brand_facts.ok_or_else(ActionError::internal)?;
    let brand_facts: BrandFacts = serde_json::from_value(facts_value).map_err(|error| {
        tracing::error!(%error, "strategy: stored brand_facts does not parse");
        ActionError::internal()
    })?;
    let provenance = provenance_out(
        row.brand_fact_provenance.as_ref(),
        row.brand_fact_recorded_by,
        row.brand_fact_recorded_at,
    );
    Ok(BrandIdentityOut {
        id: row.id,
        strategy_set_id: row.strategy_set_id,
        document_id: row.document_id,
        brand_fact_id: row.brand_fact_id,
        name: row.name,
        voice: row.voice,
        visuals: row.visuals,
        narrative: row.narrative,
        perceived_value_index: row.perceived_value_index,
        brand_facts,
        provenance,
        status: row.status,
        approval_id: row.approval_id,
        approved_by: row.approved_by,
        approved_version: row.approved_version,
        approved_at: row.approved_at,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

async fn load_set_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    action: &str,
) -> Result<Option<StrategySetRow>, ActionError> {
    let sql = format!("SELECT {SET_COLUMNS} FROM strategy_set WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as::<_, StrategySetRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|error| store_error(error, action))
}

async fn load_claim_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    action: &str,
) -> Result<Option<ClaimRow>, ActionError> {
    let sql =
        format!("SELECT {CLAIM_COLUMNS} FROM strategy_claim WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as::<_, ClaimRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|error| store_error(error, action))
}

async fn load_claims_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    set_id: Uuid,
    action: &str,
) -> Result<Vec<ClaimRow>, ActionError> {
    let sql = format!(
        "SELECT {CLAIM_COLUMNS} FROM strategy_claim
          WHERE tenant_id = $1 AND strategy_set_id = $2
          ORDER BY created_at, id"
    );
    sqlx::query_as::<_, ClaimRow>(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(set_id)
        .fetch_all(&mut *conn)
        .await
        .map_err(|error| store_error(error, action))
}

async fn load_identity_read_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    set_id: Uuid,
    action: &str,
) -> Result<Option<IdentityReadRow>, ActionError> {
    sqlx::query_as::<_, IdentityReadRow>(
        "SELECT i.id, i.strategy_set_id, i.document_id, i.brand_fact_id, i.name, i.voice,
                i.visuals, i.narrative, i.perceived_value_index, i.status, i.approval_id,
                i.approved_by, i.approved_version, i.approved_at, i.version, i.created_at,
                i.updated_at, f.brand_facts, f.provenance AS brand_fact_provenance,
                f.recorded_by AS brand_fact_recorded_by,
                f.created_at AS brand_fact_recorded_at
           FROM strategy_brand_identity i
           LEFT JOIN strategy_brand_fact f
             ON f.tenant_id = i.tenant_id AND f.id = i.brand_fact_id
          WHERE i.tenant_id = $1 AND i.strategy_set_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(set_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))
}

/// The source document when it is active and published in this tenant.
async fn approved_source_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    document_id: Uuid,
    action: &str,
) -> Result<Option<(String, Option<String>, Option<DateTime<Utc>>)>, ActionError> {
    sqlx::query_as::<_, (String, Option<String>, Option<DateTime<Utc>>)>(
        "SELECT title, content_hash, published_at
           FROM document
          WHERE tenant_id = $1 AND id = $2
            AND status = 'active' AND published_at IS NOT NULL",
    )
    .bind(tenant.as_uuid())
    .bind(document_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))
}

/// Map a research-citation store error to the action's typed refusal (`R9.3`).
fn research_cite_error(
    error: store::strategy_research::StrategyResearchStoreError,
    action: &str,
) -> ActionError {
    use store::strategy_research::StrategyResearchStoreError as CiteError;
    match error {
        CiteError::Database(error) => store_error(error, action),
        CiteError::NotFound(what) => ActionError::resource_not_found(what),
        CiteError::ClaimNotAccepted { claim_id, state } => ActionError::new(
            409,
            "research_claim_not_accepted",
            format!(
                "research claim {claim_id} is {state}; only an accepted research claim can be cited"
            ),
        ),
        CiteError::EvidenceNotLinked {
            claim_id,
            evidence_id,
        } => invalid(
            "research_claims",
            "evidence_not_linked",
            format!("evidence {evidence_id} is not linked to research claim {claim_id}"),
        ),
        CiteError::Invalid(message) => invalid("research_claims", "invalid_value", message),
    }
}

fn research_cite_out(row: store::strategy_research::StrategyResearchCiteRow) -> ResearchCiteOut {
    ResearchCiteOut {
        strategy_claim_id: row.strategy_claim_id,
        research_claim_id: row.research_claim_id,
        kind: row.research_claim_kind,
        statement: row.research_claim_statement,
        state: row.research_claim_state,
        evidence_id: row.research_evidence_id,
        relation: row.relation,
        created_at: row.created_at,
    }
}

/// The research citations one strategy claim holds, as reads return them.
async fn research_cites_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    strategy_claim_id: Uuid,
    action: &str,
) -> Result<Vec<ResearchCiteOut>, ActionError> {
    let rows =
        store::strategy_research::list_by_strategy_claim_tx(&mut *conn, tenant, strategy_claim_id)
            .await
            .map_err(|error| research_cite_error(error, action))?;
    Ok(rows.into_iter().map(research_cite_out).collect())
}

/// Convert the action input's research citations to the store's input shape.
fn new_research_cites(
    cites: &[ResearchCiteIn],
) -> Vec<store::strategy_research::NewStrategyResearchCite> {
    cites
        .iter()
        .map(|cite| store::strategy_research::NewStrategyResearchCite {
            research_claim_id: cite.claim_id,
            research_evidence_id: cite.evidence_id,
            relation: cite.relation.clone(),
        })
        .collect()
}

async fn claim_out_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    row: &ClaimRow,
    action: &str,
) -> Result<ClaimOut, ActionError> {
    let source: Option<(String, Option<String>, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT title, content_hash, published_at
           FROM document
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(row.source_document_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    let Some((title, content_hash, published_at)) = source else {
        tracing::error!(
            claim = %row.id,
            document = %row.source_document_id,
            "strategy: the claim's source document is missing"
        );
        return Err(ActionError::internal());
    };
    let research = research_cites_tx(&mut *conn, tenant, row.id, action).await?;
    Ok(ClaimOut {
        id: row.id,
        strategy_set_id: row.strategy_set_id,
        text: row.text.clone(),
        source: ClaimSourceOut {
            document_id: row.source_document_id,
            title,
            content_hash,
            published_at,
        },
        source_ref: row.source_ref.clone(),
        status: row.status.clone(),
        approval_id: row.approval_id,
        approved_by: row.approved_by,
        approved_version: row.approved_version,
        approved_at: row.approved_at,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
        research,
    })
}

async fn claim_approval_holds_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    claim: &ClaimRow,
    action: &str,
) -> Result<bool, ActionError> {
    if claim.status != "approved" {
        return Ok(false);
    }
    if claim.approved_by.is_none() || claim.approved_at.is_none() {
        return Ok(false);
    }
    let Some(approval_id) = claim.approval_id else {
        return Ok(false);
    };
    if claim.approved_version != Some(claim.version) {
        return Ok(false);
    }
    let target = format!("{CLAIM_TARGET_PREFIX}{}", claim.id);
    let found = store::approval::approved_for_target_tx(
        &mut *conn,
        tenant,
        GATE_CLAIM_APPROVE,
        &target,
        claim.updated_at,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    if found != Some(approval_id) {
        return Ok(false);
    }
    let source = approved_source_tx(&mut *conn, tenant, claim.source_document_id, action).await?;
    Ok(source.is_some())
}

async fn identity_approval_holds_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    identity: &IdentityStateRow,
    action: &str,
) -> Result<bool, ActionError> {
    if identity.status != "approved" {
        return Ok(false);
    }
    if identity.approved_by.is_none() || identity.approved_at.is_none() {
        return Ok(false);
    }
    let Some(approval_id) = identity.approval_id else {
        return Ok(false);
    };
    if identity.approved_version != Some(identity.version) {
        return Ok(false);
    }
    let target = format!("{IDENTITY_TARGET_PREFIX}{}", identity.id);
    let found = store::approval::approved_for_target_tx(
        &mut *conn,
        tenant,
        GATE_BRAND_IDENTITY_APPROVE,
        &target,
        identity.updated_at,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(found == Some(approval_id))
}

// ── strategy.set_create ──────────────────────────────────────────────────────────────────

/// Create one strategy set and its governed document.
#[crate::action(
    name = "strategy.set_create",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn strategy_set_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StrategySetCreateIn,
) -> Result<HandlerOutput<StrategySetOut>, ActionError> {
    let action = ACTION_SET_CREATE;
    let subject = input.subject.trim();
    if subject.is_empty() {
        return Err(invalid("subject", "required", "must not be empty"));
    }
    let title = input.title.trim();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    let body = render_set_body(&input, subject, title);
    if body.len() > crate::documents::MAX_OUTPUT_BYTES {
        return Err(ActionError::new(
            413,
            "payload_too_large",
            format!(
                "the strategy body is {} bytes; the cap is {}",
                body.len(),
                crate::documents::MAX_OUTPUT_BYTES
            ),
        ));
    }
    let content_hash = sha256_hex(&body);
    let set_id = Uuid::now_v7();
    let document_id = Uuid::now_v7();
    let meta = json!({
        "content_type": "text/markdown",
        "size_bytes": body.len() as i64,
        "sha256": content_hash.clone(),
        "strategy_set_id": set_id,
        "subject": subject,
    });
    let created_doc = store::document::create_document_tx(
        &mut *tx,
        ctx.tenant,
        &store::document::NewDocument {
            id: document_id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: title.to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(content_hash),
            body: Some(body),
            external_ref: None,
            meta,
            publishable: false,
            category: None,
            unit: None,
            created_by: recorded_actor(ctx.actor_id),
            updated_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| document_error(error, action))?;
    store::document::write_document_revision_tx(
        &mut *tx,
        ctx.tenant,
        &created_doc,
        "created",
        recorded_actor(ctx.actor_id),
    )
    .await
    .map_err(|error| document_error(error, action))?;
    emit_document_event(
        &mut *tx,
        &ctx,
        DOCUMENT_CREATED,
        document_id,
        json!({"id": document_id, "version": created_doc.version.get(), "text": true}),
    )
    .await?;
    let row: StrategySetRow = sqlx::query_as(
        "INSERT INTO strategy_set
             (id, tenant_id, subject, title, document_id, positioning, icp, personas, messaging,
              created_by, updated_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         RETURNING id, subject, title, document_id, positioning, icp, personas, messaging,
                   version, created_at, updated_at",
    )
    .bind(set_id)
    .bind(ctx.tenant.as_uuid())
    .bind(subject)
    .bind(title)
    .bind(document_id)
    .bind(input.positioning.clone())
    .bind(input.icp.clone())
    .bind(Value::Array(input.personas.clone()))
    .bind(input.messaging.clone())
    .bind(recorded_actor(ctx.actor_id))
    .bind(recorded_actor(ctx.actor_id))
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let document_version = i64::try_from(created_doc.version.get()).unwrap_or(i64::MAX);
    let out = set_out_from_row(row, document_version, Vec::new(), None)?;
    Ok(HandlerOutput::created(out))
}

// ── strategy.set_get ─────────────────────────────────────────────────────────────────────

/// Read one strategy set with its resolved claims and brand identity.
#[crate::action(
    name = "strategy.set_get",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn strategy_set_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StrategySetGetIn,
) -> Result<HandlerOutput<StrategySetOut>, ActionError> {
    let action = ACTION_SET_GET;
    let row = load_set_tx(&mut *tx, ctx.tenant, input.strategy_set_id, action)
        .await?
        .ok_or_else(|| ActionError::resource_not_found("such strategy set"))?;
    let document_version: Option<i64> =
        sqlx::query_scalar("SELECT version FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(ctx.tenant.as_uuid())
            .bind(row.document_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|error| store_error(error, action))?;
    let document_version = document_version.ok_or_else(ActionError::internal)?;
    let claim_rows = load_claims_tx(&mut *tx, ctx.tenant, row.id, action).await?;
    let mut claims = Vec::with_capacity(claim_rows.len());
    for claim in &claim_rows {
        claims.push(claim_out_tx(&mut *tx, ctx.tenant, claim, action).await?);
    }
    let brand_identity = match load_identity_read_tx(&mut *tx, ctx.tenant, row.id, action).await? {
        Some(identity) => Some(identity_out(identity)?),
        None => None,
    };
    let out = set_out_from_row(row, document_version, claims, brand_identity)?;
    Ok(HandlerOutput::ok(out))
}

// ── strategy.claim_add ───────────────────────────────────────────────────────────────────

/// Add one immutable claim citing an active, published tenant document.
#[crate::action(
    name = "strategy.claim_add",
    version = 1,
    kind = "internal",
    scopes = ["documents:write", "research:read", "research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn strategy_claim_add(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClaimAddIn,
) -> Result<HandlerOutput<ClaimOut>, ActionError> {
    let action = ACTION_CLAIM_ADD;
    let text = input.text.trim();
    if text.is_empty() {
        return Err(invalid("text", "required", "must not be empty"));
    }
    let _set = load_set_tx(&mut *tx, ctx.tenant, input.strategy_set_id, action)
        .await?
        .ok_or_else(|| ActionError::resource_not_found("such strategy set"))?;
    let source_id = input.source_id.ok_or_else(|| {
        invalid(
            "source_id",
            "source_missing",
            "a claim must cite a source document; source_id is required",
        )
    })?;
    let (title, content_hash, published_at) = approved_source_tx(
        &mut *tx, ctx.tenant, source_id, action,
    )
    .await?
    .ok_or_else(|| {
        invalid(
            "source_id",
            "source_unapproved",
            format!(
                "source document {source_id} is not an active, published document in this tenant"
            ),
        )
    })?;
    let source_ref = input.source_ref.and_then(|value| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    });
    // Validate every research citation BEFORE the claim row is written: an unaccepted
    // research claim refuses the whole call (`R9.3`) and no strategy claim row is inserted.
    let cites = new_research_cites(&input.research_claims);
    let validated_cites =
        store::strategy_research::validate_research_cites_tx(&mut *tx, ctx.tenant, &cites)
            .await
            .map_err(|error| research_cite_error(error, action))?;
    let row: ClaimRow = sqlx::query_as(
        "INSERT INTO strategy_claim
             (tenant_id, strategy_set_id, text, source_document_id, source_ref, created_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, strategy_set_id, text, source_document_id, source_ref, status,
                   approval_id, approved_by, approved_version, approved_at, version,
                   created_at, updated_at",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(input.strategy_set_id)
    .bind(text)
    .bind(source_id)
    .bind(source_ref)
    .bind(recorded_actor(ctx.actor_id))
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    if !validated_cites.is_empty() {
        store::strategy_research::insert_research_cites_tx(
            &mut *tx,
            ctx.tenant,
            row.id,
            recorded_actor(ctx.actor_id),
            &validated_cites,
        )
        .await
        .map_err(|error| research_cite_error(error, action))?;
    }
    let research = research_cites_tx(&mut *tx, ctx.tenant, row.id, action).await?;
    let out = ClaimOut {
        id: row.id,
        strategy_set_id: row.strategy_set_id,
        text: row.text,
        source: ClaimSourceOut {
            document_id: source_id,
            title,
            content_hash,
            published_at,
        },
        source_ref: row.source_ref,
        status: row.status,
        approval_id: row.approval_id,
        approved_by: row.approved_by,
        approved_version: row.approved_version,
        approved_at: row.approved_at,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
        research,
    };
    Ok(HandlerOutput::created(out))
}

// ── strategy.claim_use ───────────────────────────────────────────────────────────────────

/// Consume one approved claim whose source is still active and published.
#[crate::action(
    name = "strategy.claim_use",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 15000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn strategy_claim_use(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClaimUseIn,
) -> Result<HandlerOutput<ClaimOut>, ActionError> {
    let action = ACTION_CLAIM_USE;
    let row = load_claim_tx(&mut *tx, ctx.tenant, input.claim_id, action)
        .await?
        .ok_or_else(|| ActionError::resource_not_found("such strategy claim"))?;
    if !claim_approval_holds_tx(&mut *tx, ctx.tenant, &row, action).await? {
        return Err(ActionError::new(
            409,
            "claim_unapproved",
            format!("claim {} is not approved for use", row.id),
        ));
    }
    // A claim whose cited research basis was later superseded or rejected cannot be used.
    store::strategy_research::ensure_accepted_tx(&mut *tx, ctx.tenant, row.id)
        .await
        .map_err(|error| research_cite_error(error, action))?;
    let out = claim_out_tx(&mut *tx, ctx.tenant, &row, action).await?;
    Ok(HandlerOutput::ok(out))
}

// ── strategy.claim_research / strategy.claim_cite_research (R9-A) ────────────────────────

/// List the accepted research claims (and evidence rows) one strategy claim cites.
#[crate::action(
    name = "strategy.claim_research",
    version = 1,
    kind = "internal",
    scopes = ["documents:read", "research:read"],
    idempotent = true,
    timeout_ms = 15000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn strategy_claim_research(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClaimResearchIn,
) -> Result<HandlerOutput<ClaimOut>, ActionError> {
    let action = ACTION_CLAIM_RESEARCH;
    let row = load_claim_tx(&mut *tx, ctx.tenant, input.claim_id, action)
        .await?
        .ok_or_else(|| ActionError::resource_not_found("such strategy claim"))?;
    let out = claim_out_tx(&mut *tx, ctx.tenant, &row, action).await?;
    Ok(HandlerOutput::ok(out))
}

/// List the strategy claims citing one research claim, with their approval state (`R14-A`).
#[crate::action(
    name = "strategy.claim_by_research",
    version = 1,
    kind = "internal",
    scopes = ["documents:read", "research:read"],
    idempotent = true,
    timeout_ms = 15000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn strategy_claim_by_research(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClaimByResearchIn,
) -> Result<HandlerOutput<ClaimByResearchOut>, ActionError> {
    let action = ACTION_CLAIM_BY_RESEARCH;
    let rows = store::strategy_research::list_strategy_claims_by_research_claim_tx(
        &mut *tx,
        ctx.tenant,
        input.claim_id,
        input.evidence_id,
    )
    .await
    .map_err(|error| research_cite_error(error, action))?;
    Ok(HandlerOutput::ok(ClaimByResearchOut {
        claims: rows
            .into_iter()
            .map(|row| StrategyClaimByResearchOut {
                id: row.strategy_claim_id,
                strategy_set_id: row.strategy_set_id,
                subject: row.subject,
                set_title: row.set_title,
                text: row.text,
                status: row.status,
                approval_id: row.approval_id,
                approved_by: row.approved_by,
                approved_version: row.approved_version,
                approved_at: row.approved_at,
                research_claim_id: row.research_claim_id,
                research_claim_state: row.research_claim_state,
                evidence_id: row.research_evidence_id,
                relation: row.relation,
                created_at: row.cited_at,
            })
            .collect(),
    }))
}

/// Cite accepted research claims (and optional evidence rows) from a draft strategy claim.
///
/// Only an accepted research claim may be cited; an unaccepted one is refused with
/// `409 research_claim_not_accepted` (`R9.3`) and nothing is written.
#[crate::action(
    name = "strategy.claim_cite_research",
    version = 1,
    kind = "internal",
    scopes = ["documents:write", "research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn strategy_claim_cite_research(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClaimCiteResearchIn,
) -> Result<HandlerOutput<ClaimOut>, ActionError> {
    let action = ACTION_CLAIM_CITE_RESEARCH;
    if input.research_claims.is_empty() {
        return Err(invalid(
            "research_claims",
            "required",
            "at least one research claim is required",
        ));
    }
    let row = load_claim_tx(&mut *tx, ctx.tenant, input.claim_id, action)
        .await?
        .ok_or_else(|| ActionError::resource_not_found("such strategy claim"))?;
    if row.status != "draft" {
        return Err(ActionError::new(
            409,
            "claim_not_draft",
            format!(
                "strategy claim {} is {}; research citations are added while it is a draft",
                row.id, row.status
            ),
        ));
    }
    let cites = new_research_cites(&input.research_claims);
    store::strategy_research::cite_research_tx(
        &mut *tx,
        ctx.tenant,
        row.id,
        recorded_actor(ctx.actor_id),
        &cites,
    )
    .await
    .map_err(|error| research_cite_error(error, action))?;
    let out = claim_out_tx(&mut *tx, ctx.tenant, &row, action).await?;
    Ok(HandlerOutput::created(out))
}

// ── strategy.brand_fact_research / strategy.brand_fact_cite_research (R15-D) ─────────────

fn brand_fact_research_cite_out(
    row: store::strategy_research::BrandFactResearchCiteRow,
) -> BrandFactResearchCiteOut {
    BrandFactResearchCiteOut {
        strategy_brand_fact_id: row.strategy_brand_fact_id,
        research_claim_id: row.research_claim_id,
        kind: row.research_claim_kind,
        statement: row.research_claim_statement,
        state: row.research_claim_state,
        evidence_id: row.research_evidence_id,
        relation: row.relation,
        created_at: row.created_at,
    }
}

async fn brand_fact_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    brand_fact_id: Uuid,
) -> Result<bool, ActionError> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM strategy_brand_fact WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(brand_fact_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|error| store_error(error, "strategy.brand_fact_research"))
}

/// List the accepted research claims (and evidence rows) one recorded brand fact cites.
#[crate::action(
    name = "strategy.brand_fact_research",
    version = 1,
    kind = "internal",
    scopes = ["documents:read", "research:read"],
    idempotent = true,
    timeout_ms = 15000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn strategy_brand_fact_research(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BrandFactResearchIn,
) -> Result<HandlerOutput<BrandFactResearchOut>, ActionError> {
    let action = ACTION_BRAND_FACT_RESEARCH;
    if !brand_fact_exists_tx(&mut *tx, ctx.tenant, input.brand_fact_id).await? {
        return Err(ActionError::resource_not_found("such strategy brand fact"));
    }
    let rows =
        store::strategy_research::list_by_brand_fact_tx(&mut *tx, ctx.tenant, input.brand_fact_id)
            .await
            .map_err(|error| research_cite_error(error, action))?;
    Ok(HandlerOutput::ok(BrandFactResearchOut {
        cites: rows.into_iter().map(brand_fact_research_cite_out).collect(),
    }))
}

/// List the brand facts citing one research claim, with their set/provenance columns and the
/// owning brand identity's approval context (`R16-B`, the reverse read of
/// `strategy.brand_fact_research`).
#[crate::action(
    name = "strategy.brand_fact_by_research",
    version = 1,
    kind = "internal",
    scopes = ["documents:read", "research:read"],
    idempotent = true,
    timeout_ms = 15000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn strategy_brand_fact_by_research(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BrandFactByResearchIn,
) -> Result<HandlerOutput<BrandFactByResearchOut>, ActionError> {
    let action = ACTION_BRAND_FACT_BY_RESEARCH;
    let rows = store::strategy_research::list_brand_facts_by_research_claim_tx(
        &mut *tx,
        ctx.tenant,
        input.claim_id,
        input.evidence_id,
    )
    .await
    .map_err(|error| research_cite_error(error, action))?;
    Ok(HandlerOutput::ok(BrandFactByResearchOut {
        brand_facts: rows
            .into_iter()
            .map(|row| StrategyBrandFactByResearchOut {
                citation_id: row.citation_id,
                id: row.strategy_brand_fact_id,
                strategy_set_id: row.strategy_set_id,
                subject: row.subject,
                set_title: row.set_title,
                brand_facts: row.brand_facts,
                provenance: row.provenance,
                recorded_by: row.recorded_by,
                recorded_at: row.brand_fact_recorded_at,
                identity_id: row.identity_id,
                status: row.identity_status,
                approval_id: row.identity_approval_id,
                approved_by: row.identity_approved_by,
                approved_version: row.identity_approved_version,
                approved_at: row.identity_approved_at,
                research_claim_id: row.research_claim_id,
                research_claim_state: row.research_claim_state,
                evidence_id: row.research_evidence_id,
                relation: row.relation,
                created_at: row.cited_at,
            })
            .collect(),
    }))
}

/// Cite accepted research claims (and optional evidence rows) from one recorded brand fact.
///
/// Only an accepted research claim may be cited; an unaccepted one is refused with
/// `409 research_claim_not_accepted` and nothing is written.
#[crate::action(
    name = "strategy.brand_fact_cite_research",
    version = 1,
    kind = "internal",
    scopes = ["documents:write", "research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn strategy_brand_fact_cite_research(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BrandFactCiteResearchIn,
) -> Result<HandlerOutput<BrandFactResearchOut>, ActionError> {
    let action = ACTION_BRAND_FACT_CITE_RESEARCH;
    if input.research_claims.is_empty() {
        return Err(invalid(
            "research_claims",
            "required",
            "at least one research claim is required",
        ));
    }
    if !brand_fact_exists_tx(&mut *tx, ctx.tenant, input.brand_fact_id).await? {
        return Err(ActionError::resource_not_found("such strategy brand fact"));
    }
    let cites = new_research_cites(&input.research_claims);
    store::strategy_research::cite_brand_fact_research_tx(
        &mut *tx,
        ctx.tenant,
        input.brand_fact_id,
        recorded_actor(ctx.actor_id),
        &cites,
    )
    .await
    .map_err(|error| research_cite_error(error, action))?;
    let rows =
        store::strategy_research::list_by_brand_fact_tx(&mut *tx, ctx.tenant, input.brand_fact_id)
            .await
            .map_err(|error| research_cite_error(error, action))?;
    Ok(HandlerOutput::created(BrandFactResearchOut {
        cites: rows.into_iter().map(brand_fact_research_cite_out).collect(),
    }))
}

// ── strategy.brand_identity_set ──────────────────────────────────────────────────────────

/// Create or update the brand identity of one strategy set.
#[crate::action(
    name = "strategy.brand_identity_set",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn strategy_brand_identity_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: StrategyBrandIdentitySetIn,
) -> Result<HandlerOutput<BrandIdentityOut>, ActionError> {
    let action = ACTION_BRAND_IDENTITY_SET;
    let set = load_set_tx(&mut *tx, ctx.tenant, input.strategy_set_id, action)
        .await?
        .ok_or_else(|| ActionError::resource_not_found("such strategy set"))?;
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    if !brand_facts_present(&input.brand_facts) {
        return Err(invalid(
            "brand_facts",
            "invalid_value",
            "brand_facts must declare at least one palette colour, typography family or voice term",
        ));
    }
    let source = input.brand_facts_provenance.source.trim().to_owned();
    let provenance_document_id = input.brand_facts_provenance.document_id;
    let provenance_note = input.brand_facts_provenance.note.clone();
    if source != "analyse.brand" && source != "caller" {
        return Err(invalid(
            "brand_facts_provenance.source",
            "invalid_value",
            "brand_facts_provenance.source must be \"analyse.brand\" or \"caller\"",
        ));
    }
    if source == "analyse.brand"
        && let Some(document_id) = provenance_document_id
    {
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM document WHERE tenant_id = $1 AND id = $2)",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(document_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
        if !exists {
            return Err(invalid(
                "brand_facts_provenance.document_id",
                "document_missing",
                format!("document {document_id} does not exist in this tenant"),
            ));
        }
    }
    let voice = object_or_empty(input.voice);
    let visuals = object_or_empty(input.visuals);
    let perceived_value_index = object_or_empty(input.perceived_value_index);
    let narrative = input.narrative;
    let brand_facts_value = serde_json::to_value(&input.brand_facts).map_err(|error| {
        tracing::error!(%error, "strategy: brand_facts serialisation failed");
        ActionError::internal()
    })?;
    let provenance_stored = json!({
        "source": source.clone(),
        "document_id": provenance_document_id,
        "note": provenance_note.clone(),
    });
    let recorded_by = recorded_actor(ctx.actor_id);
    let (brand_fact_id, fact_recorded_by, fact_recorded_at) =
        sqlx::query_as::<_, (Uuid, Option<Uuid>, DateTime<Utc>)>(
            "INSERT INTO strategy_brand_fact
                 (tenant_id, strategy_set_id, brand_facts, provenance, recorded_by)
             VALUES ($1, $2, $3, $4, $5)
             RETURNING id, recorded_by, created_at",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(set.id)
        .bind(&brand_facts_value)
        .bind(&provenance_stored)
        .bind(recorded_by)
        .fetch_one(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
    let provenance_out = BrandFactsProvenanceOut {
        source,
        document_id: provenance_document_id,
        note: provenance_note,
        recorded_by: fact_recorded_by,
        recorded_at: Some(fact_recorded_at),
    };
    let body = render_identity_body(
        &set.title,
        name,
        &voice,
        &visuals,
        &narrative,
        &perceived_value_index,
        &brand_facts_value,
    );
    if body.len() > crate::documents::MAX_OUTPUT_BYTES {
        return Err(ActionError::new(
            413,
            "payload_too_large",
            format!(
                "the brand identity body is {} bytes; the cap is {}",
                body.len(),
                crate::documents::MAX_OUTPUT_BYTES
            ),
        ));
    }
    let content_hash = sha256_hex(&body);
    let existing: Option<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT id, document_id
           FROM strategy_brand_identity
          WHERE tenant_id = $1 AND strategy_set_id = $2
          FOR UPDATE",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(set.id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let created = existing.is_none();
    let identity_id = existing.map(|(id, _)| id).unwrap_or_else(Uuid::now_v7);
    let title = format!("Brand identity — {}", set.title);
    let meta = json!({
        "content_type": "text/markdown",
        "size_bytes": body.len() as i64,
        "sha256": content_hash.clone(),
        "strategy_set_id": set.id,
        "strategy_brand_identity_id": identity_id,
        "brand_facts": brand_facts_value.clone(),
        "brand_facts_provenance": provenance_out.clone(),
    });
    if let Some((_, document_id)) = existing {
        let doc = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
            .await
            .map_err(|error| document_error(error, action))?
            .ok_or_else(ActionError::internal)?;
        let updated = store::document::update_document_revisioned_tx(
            &mut *tx,
            ctx.tenant,
            document_id,
            doc.version,
            &store::document::DocumentPatch {
                title: Some(title),
                meta: Some(meta),
                body: Some(body),
                content_hash: Some(content_hash),
                card_id: None,
                publishable: None,
                category: None,
                unit: None,
                status: None,
                updated_by: recorded_by,
            },
            "updated",
            recorded_by,
        )
        .await
        .map_err(|error| document_error(error, action))?;
        emit_document_event(
            &mut *tx,
            &ctx,
            DOCUMENT_UPDATED,
            document_id,
            json!({"id": document_id, "version": updated.version.get()}),
        )
        .await?;
        sqlx::query(
            "UPDATE strategy_brand_identity
                SET brand_fact_id = $3, name = $4, voice = $5, visuals = $6, narrative = $7,
                    perceived_value_index = $8, status = 'draft', approval_id = NULL,
                    approved_by = NULL, approved_version = NULL, approved_at = NULL,
                    version = version + 1, updated_by = $9, updated_at = now()
              WHERE tenant_id = $1 AND strategy_set_id = $2",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(set.id)
        .bind(brand_fact_id)
        .bind(name)
        .bind(&voice)
        .bind(&visuals)
        .bind(&narrative)
        .bind(&perceived_value_index)
        .bind(recorded_by)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
    } else {
        let document_id = Uuid::now_v7();
        let created_doc = store::document::create_document_tx(
            &mut *tx,
            ctx.tenant,
            &store::document::NewDocument {
                id: document_id,
                project_id: None,
                card_id: None,
                parent_document_id: None,
                kind: "document".to_owned(),
                title: title.clone(),
                status: "active".to_owned(),
                object_key: None,
                content_hash: Some(content_hash),
                body: Some(body),
                external_ref: None,
                meta,
                publishable: false,
                category: None,
                unit: None,
                created_by: recorded_by,
                updated_by: recorded_by,
            },
        )
        .await
        .map_err(|error| document_error(error, action))?;
        store::document::write_document_revision_tx(
            &mut *tx,
            ctx.tenant,
            &created_doc,
            "created",
            recorded_by,
        )
        .await
        .map_err(|error| document_error(error, action))?;
        emit_document_event(
            &mut *tx,
            &ctx,
            DOCUMENT_CREATED,
            document_id,
            json!({"id": document_id, "version": created_doc.version.get(), "text": true}),
        )
        .await?;
        sqlx::query(
            "INSERT INTO strategy_brand_identity
                 (id, tenant_id, strategy_set_id, document_id, brand_fact_id, name, voice,
                  visuals, narrative, perceived_value_index, status, version, created_by,
                  updated_by)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'draft', 1, $11, $11)",
        )
        .bind(identity_id)
        .bind(ctx.tenant.as_uuid())
        .bind(set.id)
        .bind(document_id)
        .bind(brand_fact_id)
        .bind(name)
        .bind(&voice)
        .bind(&visuals)
        .bind(&narrative)
        .bind(&perceived_value_index)
        .bind(recorded_by)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
    }
    let out_row = load_identity_read_tx(&mut *tx, ctx.tenant, set.id, action)
        .await?
        .ok_or_else(ActionError::internal)?;
    let out = identity_out(out_row)?;
    if created {
        Ok(HandlerOutput::created(out))
    } else {
        Ok(HandlerOutput::ok(out))
    }
}

// ── approval effect and publish gate ─────────────────────────────────────────────────────

/// Apply an approved `strategy.claim.approve` or `strategy.brand_identity.approve` decision to
/// the row it names. Called inside `approvals.decide`'s transaction.
pub(crate) async fn apply_strategy_gate_effect_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    record: &store::approval::ApprovalRecord,
    approver: Uuid,
) -> Result<(), ActionError> {
    if record.approval.status != ApprovalStatus::Approved {
        return Ok(());
    }
    let gate = record.approval.gate.as_str();
    let target = record
        .meta
        .get("target")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let is_claim = gate == GATE_CLAIM_APPROVE && target.starts_with(CLAIM_TARGET_PREFIX);
    let is_identity =
        gate == GATE_BRAND_IDENTITY_APPROVE && target.starts_with(IDENTITY_TARGET_PREFIX);
    if !is_claim && !is_identity {
        return Ok(());
    }
    let raw = if is_claim {
        &target[CLAIM_TARGET_PREFIX.len()..]
    } else {
        &target[IDENTITY_TARGET_PREFIX.len()..]
    };
    let Ok(id) = Uuid::parse_str(raw) else {
        return Ok(());
    };
    // Defence in depth: the deciding approver must be a recorded human approve decision.
    let kind: Option<String> = sqlx::query_scalar(
        "SELECT decided_by_kind
           FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2 AND approver_id = $3
            AND decision = 'approve'",
    )
    .bind(tenant.as_uuid())
    .bind(record.approval.id)
    .bind(approver)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, "approvals.decide"))?;
    if kind.as_deref() != Some("human") {
        return Err(ActionError::new(
            403,
            "human_only_gate",
            format!("approvals.decide: gate {gate:?} must be decided by a human, not a machine"),
        ));
    }
    if is_claim {
        let row: Option<ClaimRow> = sqlx::query_as(
            "SELECT id, strategy_set_id, text, source_document_id, source_ref, status,
                    approval_id, approved_by, approved_version, approved_at, version,
                    created_at, updated_at
               FROM strategy_claim
              WHERE tenant_id = $1 AND id = $2
              FOR UPDATE",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, "approvals.decide"))?;
        let Some(row) = row else {
            return Err(ActionError::resource_not_found("such strategy claim"));
        };
        if row.updated_at > record.created_at {
            return Err(ActionError::new(
                409,
                "approval_stale",
                format!(
                    "approvals.decide: strategy claim {id} changed after the approval was requested"
                ),
            ));
        }
        sqlx::query(
            "UPDATE strategy_claim
                SET status = 'approved', approval_id = $3, approved_by = $4,
                    approved_version = $5, approved_at = now()
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(record.approval.id)
        .bind(approver)
        .bind(row.version)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, "approvals.decide"))?;
    } else {
        let row: Option<IdentityStateRow> = sqlx::query_as(
            "SELECT id, status, approval_id, approved_by, approved_version, approved_at,
                    version, updated_at
               FROM strategy_brand_identity
              WHERE tenant_id = $1 AND id = $2
              FOR UPDATE",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| store_error(error, "approvals.decide"))?;
        let Some(row) = row else {
            return Err(ActionError::resource_not_found(
                "such strategy brand identity",
            ));
        };
        if row.updated_at > record.created_at {
            return Err(ActionError::new(
                409,
                "approval_stale",
                format!(
                    "approvals.decide: strategy brand identity {id} changed after the approval was requested"
                ),
            ));
        }
        sqlx::query(
            "UPDATE strategy_brand_identity
                SET status = 'approved', approval_id = $3, approved_by = $4,
                    approved_version = $5, approved_at = now()
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(record.approval.id)
        .bind(approver)
        .bind(row.version)
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, "approvals.decide"))?;
    }
    Ok(())
}

/// Refuse publication of a strategy set or brand identity document while any claim or the
/// identity is unapproved. Called by `documents.publish` and `documents.update(publishable=true)`
/// before the generic `documents.publish` approval gate.
pub(crate) async fn require_publishable_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    document_id: Uuid,
    action: &str,
) -> Result<(), ActionError> {
    let set_id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM strategy_set WHERE tenant_id = $1 AND document_id = $2")
            .bind(tenant.as_uuid())
            .bind(document_id)
            .fetch_optional(&mut *conn)
            .await
            .map_err(|error| store_error(error, action))?;
    if let Some(set_id) = set_id {
        let claims = load_claims_tx(&mut *conn, tenant, set_id, action).await?;
        for claim in &claims {
            if !claim_approval_holds_tx(&mut *conn, tenant, claim, action).await? {
                return Err(ActionError::new(
                    409,
                    "claim_unapproved",
                    format!(
                        "{action}: claim {} is not approved for use; the strategy set cannot be published",
                        claim.id
                    ),
                ));
            }
        }
        let state: Option<IdentityStateRow> = sqlx::query_as(
            "SELECT id, status, approval_id, approved_by, approved_version, approved_at,
                    version, updated_at
               FROM strategy_brand_identity
              WHERE tenant_id = $1 AND strategy_set_id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(set_id)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|error| store_error(error, action))?;
        if let Some(identity) = state
            && !identity_approval_holds_tx(&mut *conn, tenant, &identity, action).await?
        {
            return Err(ActionError::new(
                409,
                "brand_identity_unapproved",
                format!(
                    "{action}: brand identity {} is not approved; the strategy set cannot be published",
                    identity.id
                ),
            ));
        }
        return Ok(());
    }
    let identity: Option<IdentityStateRow> = sqlx::query_as(
        "SELECT id, status, approval_id, approved_by, approved_version, approved_at,
                version, updated_at
           FROM strategy_brand_identity
          WHERE tenant_id = $1 AND document_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(document_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    if let Some(identity) = identity
        && !identity_approval_holds_tx(&mut *conn, tenant, &identity, action).await?
    {
        return Err(ActionError::new(
            409,
            "brand_identity_unapproved",
            format!("{action}: brand identity {} is not approved", identity.id),
        ));
    }
    Ok(())
}
