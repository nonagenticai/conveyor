#![forbid(unsafe_code)]
//! The research capability's kernel actions (`docs/plans/research-capability/README.md` §4.3
//! items 1–3 and 9; tracking issue #3423). R1 is the tenant research profile; R2 adds the
//! bibliographic source, the versioned lockable protocol and the versioned sealable corpus.
//!
//! R1 — five actions over `store::research_profile`:
//!
//! * `research.profile_create` — one tenant-scoped profile identity (key, name, meta);
//! * `research.profile_version` — one new draft version carrying the solution-profile
//!   document; the store pins its canonical content hash;
//! * `research.profile_activate` — make a draft version the profile's one active version
//!   (the prior active version is superseded; a superseded version is never re-activated);
//! * `research.profile_get` — the profile, its active version, the version the caller named
//!   and the version list;
//! * `research.profile_pin` — pin one project to one activated version (a project pins a
//!   version, never a draft), so a newer activation leaves the project reproducible.
//!
//! R2 — eleven actions over `store::research_source`, `store::research_protocol` and
//! `store::research_corpus`:
//!
//! * `research.source_register`, `research.source_get` — the append-only bibliographic record;
//! * `research.protocol_create`, `research.protocol_version`, `research.protocol_lock`,
//!   `research.protocol_get`, `research.protocol_list` — the versioned protocol. `lock` opens
//!   the `research.protocol.lock` approval gate on the target `research_protocol_version/<id>`;
//!   [`apply_research_gate_effect_tx`] freezes the version inside `approvals.decide`'s
//!   transaction when a person approves it (the gate is human-only, like the strategy gates);
//! * `research.corpus_create`, `research.corpus_add`, `research.corpus_seal`,
//!   `research.corpus_get` — the versioned corpus. A sealed version refuses member changes
//!   (`409 corpus_version_sealed`; the 0248 trigger refuses the write at the database too) and
//!   returns its pinned member hash list; adding to a sealed corpus opens the next version.
//!
//! R3 — fifteen actions over `store::research_evidence`, `store::research_observation` and
//! `store::research_claim` (the evidence spine):
//!
//! * `research.evidence_capture`, `research.evidence_get`, `research.evidence_list` — the
//!   append-only evidence location; the store resolves the pinned content hash from the
//!   immutable target (document bytes first, then the bibliographic record, then the passage,
//!   then the source identity) and snapshots the rights;
//! * `research.observation_propose`, `research.observation_accept`, `research.observation_reject`,
//!   `research.observation_supersede`, `research.observation_list` — the typed observation.
//!   Acceptance opens the human-only `research.observation.accept` gate on the target
//!   `research_observation/<id>`; supersession opens `research.observation.supersede` on the
//!   accepted row with the accepted successor in its meta;
//! * `research.claim_propose`, `research.claim_link_evidence`, `research.claim_accept`,
//!   `research.claim_reject`, `research.claim_supersede`, `research.claim_list`,
//!   `research.claim_trace` — the typed claim. Acceptance opens the human-only
//!   `research.claim.accept` gate on the target `research_claim/<id>` and enforces the
//!   interpretation ceiling (the project's pinned profile ceiling, capped at `machine_proposed`
//!   while the legal-governance authority seat is vacant; above `machine_proposed`, only a
//!   seated holder of `research.interpretation_accept` may decide the gate). `claim_trace`
//!   walks claim -> evidence -> target -> hash and back (the claims citing the same evidence)
//!   and refuses a non-expert claim with no resolvable evidence (`422
//!   claim_unresolved_evidence`).
//!
//! R4 — fourteen actions over `store::research_screening` and `store::research_dedupe` (the
//! PRISMA screening kernel): `research.screen_assign`, `research.screen_decide`,
//! `research.screen_decisions` (blinded read), `research.screen_conflicts` (blinded),
//! `research.screen_unblind`, `research.screen_adjudicate`, `research.flow`,
//! `research.screen_policy_set`, `research.screen_policy_get`, `research.screen_complete` (opens
//! the human-only `research.screening.complete` gate on `research_protocol_version/<id>`),
//! `research.screen_score` (proposal only) and `research.dedupe_cluster`,
//! `research.dedupe_resolve`, `research.dedupe_list`.
//!
//! R5 — five actions over `store::research_analysis` (the analysis spec, run and manifest):
//! `research.analysis_spec` (create or resolve a content-addressed spec), `research.analysis_run`
//! (execute it: the stats methods in-process through `conveyor_scientific::stats`, the formal /
//! Lean 4 methods through the engine; store a hash-pinned result document and the canonical
//! manifest), `research.analysis_get`, `research.manifest_build` (read-only recompute from the
//! rows) and `research.snapshot_verify` (full hash/ledger verification plus external re-fetch;
//! `409 snapshot_hash_mismatch` on any issue).
//!
//! The gate effects ride `approvals.decide`'s transaction through
//! [`apply_research_gate_effect_tx`]; all six research gates are human-only.
//!
//! Every input is closed (`#[serde(deny_unknown_fields)]`). A profile version's and a protocol
//! version's content is immutable once written: the database refuses an UPDATE of
//! `definition`/`content_hash` from the runtime role (`scripts/grants-runtime.sql`), so no
//! action here edits a version — a change is a new version.
//!
//! R2 moved the scopes to the dedicated pair `research:read` / `research:write` (R1 reused
//! `governance:*` while the pair was deferred): a read is open and a write is a member's work
//! on the tenant's own research record.

use chrono::{DateTime, NaiveDate, Utc};
use conveyor_domain::{ApprovalStatus, TenantId};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{approval_error, invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use store::research_claim::{
    CLAIM_EVIDENCE_RELATIONS, CLAIM_KINDS, DEFAULT_INTERPRETATION_CEILING, INTERPRETATION_STATES,
    NewClaimEvidenceLink, NewResearchClaim, ResearchClaimEvidenceRow, ResearchClaimRef,
    ResearchClaimRow, ResearchClaimStoreError, interpretation_rank,
};
use store::research_corpus::{
    NewCorpusMember, NewResearchCorpus, ResearchCorpusMemberRow, ResearchCorpusRow,
    ResearchCorpusStoreError, ResearchCorpusVersionRow, ResearchCorpusVersionSummary,
};
use store::research_evidence::{
    EvidenceResolution, NewResearchEvidence, ResearchEvidenceRow, ResearchEvidenceStoreError,
};
use store::research_observation::{
    NewResearchObservation, ResearchObservationRow, ResearchObservationStoreError,
};
use store::research_profile::{
    NewResearchProfile, NewResearchProfilePin, NewResearchProfileVersion, ResearchProfilePinRow,
    ResearchProfileRow, ResearchProfileStoreError, ResearchProfileVersionRow,
    ResearchProfileVersionSummary,
};
use store::research_protocol::{
    NewResearchProtocol, NewResearchProtocolVersion, ProtocolAccountable, ResearchProtocolRow,
    ResearchProtocolStoreError, ResearchProtocolVersionRow, ResearchProtocolVersionSummary,
};
use store::research_source::{NewResearchSource, ResearchSourceRow, ResearchSourceStoreError};

/// The approval gate that freezes one protocol version.
pub(crate) const GATE_PROTOCOL_LOCK: &str = "research.protocol.lock";
/// The `meta.target` prefix for a protocol-lock gate.
const PROTOCOL_VERSION_TARGET_PREFIX: &str = "research_protocol_version/";
/// The approval gate that accepts one observation.
pub(crate) const GATE_OBSERVATION_ACCEPT: &str = "research.observation.accept";
/// The approval gate that supersedes one accepted observation.
pub(crate) const GATE_OBSERVATION_SUPERSEDE: &str = "research.observation.supersede";
/// The approval gate that accepts one claim (enforcing the interpretation ceiling).
pub(crate) const GATE_CLAIM_ACCEPT: &str = "research.claim.accept";
/// The approval gate that supersedes one accepted claim.
pub(crate) const GATE_CLAIM_SUPERSEDE: &str = "research.claim.supersede";
/// The approval gate that freezes one protocol version's screening with its flow snapshot.
pub(crate) const GATE_SCREENING_COMPLETE: &str = "research.screening.complete";
/// The approval gate that publishes one compiled research output.
pub(crate) const GATE_OUTPUT_PUBLISH: &str = "research.output.publish";
/// The approval gate that records one declared role's sign-off over a compiled output
/// (`publication.signoff` in the pinned profile; human-only).
pub(crate) const GATE_OUTPUT_SIGNOFF: &str = "research.output.signoff";
/// The approval gate that accepts or rejects one extraction proposal (R20-P; human-only).
pub(crate) const GATE_EXTRACTION_ACCEPT: &str = "research.extraction.accept";
/// The approval gate that judges one appraisal draft (R20-P; human-only).
pub(crate) const GATE_APPRAISAL_JUDGE: &str = "research.appraisal.judge";
/// The `meta.target` prefix for an extraction-acceptance gate.
const EXTRACTION_TARGET_PREFIX: &str = "research_extraction_proposal/";
/// The `meta.target` prefix for an appraisal-judgement gate.
const APPRAISAL_TARGET_PREFIX: &str = "research_appraisal_draft/";
/// The seated position-authority action the approver of an extraction-acceptance gate holds.
const EXTRACTION_ACCEPT_AUTHORITY: &str = "research.extraction_accept";
/// The seated position-authority action the approver of an appraisal-judgement gate holds.
const APPRAISAL_JUDGE_AUTHORITY: &str = "research.appraisal_judge";
/// The closed extraction/appraisal acceptance decision vocabulary (R20-P).
const ACCEPTANCE_DECISIONS: [&str; 2] = ["accepted", "rejected"];
/// The role whose sign-off belongs to the legal-governance seat (vacant by default).
const LEGAL_GOVERNANCE_SIGNOFF_ROLE: &str = "legal_governance";
/// The `meta.target` prefix for an output publication gate.
const OUTPUT_TARGET_PREFIX: &str = "research_output/";
/// The `meta.target` prefix for an observation gate.
const OBSERVATION_TARGET_PREFIX: &str = "research_observation/";
/// The `meta.target` prefix for a claim gate.
const CLAIM_TARGET_PREFIX: &str = "research_claim/";
/// The closed observation-state vocabulary.
const OBSERVATION_STATES: [&str; 4] = ["proposed", "accepted", "rejected", "superseded"];
/// The closed claim-state vocabulary.
const CLAIM_STATES: [&str; 4] = ["proposed", "accepted", "rejected", "superseded"];
/// The closed assertion-basis vocabulary.
const ASSERTION_BASES: [&str; 2] = ["evidence", "expert_assertion"];

/// The closed source-kind vocabulary — the union of every consumer profile's kinds (migration
/// 0265's CHECK), mirroring `crates/store/src/research_source.rs`.
const SOURCE_KINDS: [&str; 28] = [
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
    "market_report",
    "customer_data",
    "competitor_source",
    "survey",
    "internal_document",
    "web_capture",
    "paper",
    "repo",
    "benchmark",
    "case_law",
    "secondary",
    "clinical_trial",
    "systematic_review",
    "hta_report",
    "registry",
    "economic_model",
];

/// The analysis methods that model economic outcomes and therefore carry the pinned profile's
/// `economic_model` input requirement (R16-B).
const ECONOMIC_MODEL_METHODS: [&str; 11] = [
    "decision_tree",
    "markov_cohort",
    "cost_effectiveness",
    "budget_impact",
    "rate_meta",
    "probabilistic_analysis",
    "survival_fit",
    "partitioned_survival",
    "evpi",
    "ceac",
    "ceaf",
];

// ── views ────────────────────────────────────────────────────────────────────────────────

/// One research profile as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProfileOut {
    /// Row id.
    pub id: Uuid,
    /// The tenant-scoped profile key.
    pub key: String,
    /// Display name.
    pub name: String,
    /// One-line description.
    pub description: String,
    /// `active | retired`.
    pub status: String,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One research profile version with its definition document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProfileVersionOut {
    /// Row id.
    pub id: Uuid,
    /// The owning profile.
    pub profile_id: Uuid,
    /// 1-based version number within the profile.
    pub version_no: i32,
    /// The solution profile document.
    pub definition: Value,
    /// SHA-256 of the canonical definition JSON.
    pub content_hash: String,
    /// `draft | active | superseded`.
    pub status: String,
    /// Who activated the version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activated_by: Option<Uuid>,
    /// When the version was activated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activated_at: Option<DateTime<Utc>>,
    /// Who created the version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Uuid>,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One version's list entry — no definition body.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProfileVersionSummaryOut {
    /// Row id.
    pub id: Uuid,
    /// 1-based version number within the profile.
    pub version_no: i32,
    /// `draft | active | superseded`.
    pub status: String,
    /// SHA-256 of the canonical definition JSON.
    pub content_hash: String,
    /// Who activated the version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activated_by: Option<Uuid>,
    /// When the version was activated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activated_at: Option<DateTime<Utc>>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// `research.profile_get` — the profile with its active, selected and listed versions.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProfileDetailOut {
    /// The profile identity.
    pub profile: ProfileOut,
    /// The profile's active version, when one is activated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_version: Option<ProfileVersionOut>,
    /// The version the caller named (or the active one when none was named).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<ProfileVersionOut>,
    /// Every version, newest first, without the definition body.
    pub versions: Vec<ProfileVersionSummaryOut>,
}

/// The project's pinned profile version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProfilePinOut {
    /// Pin row id.
    pub id: Uuid,
    /// The project the pin belongs to.
    pub project_id: Uuid,
    /// The profile of the pinned version.
    pub profile_id: Uuid,
    /// The pinned version.
    pub profile_version_id: Uuid,
    /// The pinned version's number.
    pub version_no: i32,
    /// The pinned version's lifecycle state (`active | superseded`).
    pub version_status: String,
    /// The pinned version's content hash.
    pub content_hash: String,
    /// Who pinned it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_by: Option<Uuid>,
    /// When it was pinned.
    pub pinned_at: DateTime<Utc>,
    /// Optimistic-concurrency version.
    pub version: i64,
}

// ── inputs ───────────────────────────────────────────────────────────────────────────────

/// `research.profile_create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileCreateIn {
    /// The tenant-scoped profile key (`^[a-z][a-z0-9_-]{1,63}$`).
    pub key: String,
    /// Display name.
    pub name: String,
    /// One-line description.
    #[serde(default)]
    pub description: Option<String>,
    /// Free metadata (a JSON object).
    #[serde(default)]
    pub meta: Option<Value>,
}

/// `research.profile_version` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileVersionIn {
    /// The owning profile.
    pub profile_id: Uuid,
    /// The solution profile document: vocabulary, schemas, transitions and gates, role
    /// mappings, templates, enabled methods, terminology bindings, interpretation ceiling and
    /// retention/rights policy.
    pub definition: Value,
}

/// `research.profile_activate` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileActivateIn {
    /// The version to activate.
    pub version_id: Uuid,
}

/// `research.profile_get` input — name exactly one of `profile_id` or `key`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfileGetIn {
    /// The profile id.
    #[serde(default)]
    pub profile_id: Option<Uuid>,
    /// The tenant-scoped profile key.
    #[serde(default)]
    pub key: Option<String>,
    /// A specific version to return; absent returns the active version.
    #[serde(default)]
    pub version_id: Option<Uuid>,
}

/// `research.profile_pin` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfilePinIn {
    /// The project to pin.
    pub project_id: Uuid,
    /// The activated profile version to pin it to.
    pub version_id: Uuid,
}

// ── mapping ──────────────────────────────────────────────────────────────────────────────

/// R7 (#3423): refuse a research action request or profile definition that names one of the
/// pre-ADR canonical regulatory identifiers (`crates/store/src/research_denylist.rs`).
///
/// Emitted for every `research.*` action by `crates/actions-derive` before deserialisation and
/// called by the legal profile seed for its definition.
pub fn research_deny_guard(input: &Value) -> Result<(), ActionError> {
    match store::research_denylist::find_denied_identifier(input) {
        Some(denied) => Err(ActionError::new(
            422,
            "regulatory_model_denied",
            denied.to_string(),
        )),
        None => Ok(()),
    }
}

fn recorded_actor(actor_id: Uuid) -> Option<Uuid> {
    (!actor_id.is_nil()).then_some(actor_id)
}

/// A profile key: lowercase letter, then 1–63 of `[a-z0-9_-]` — the migration's CHECK.
fn valid_key(key: &str) -> bool {
    let mut chars = key.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_lowercase() {
        return false;
    }
    let rest: Vec<char> = chars.collect();
    (1..=63).contains(&rest.len())
        && rest
            .iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_' || *c == '-')
}

fn profile_view(row: &ResearchProfileRow) -> ProfileOut {
    ProfileOut {
        id: row.id,
        key: row.key.clone(),
        name: row.name.clone(),
        description: row.description.clone(),
        status: row.status.clone(),
        meta: row.meta.clone(),
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn version_view(row: &ResearchProfileVersionRow) -> ProfileVersionOut {
    ProfileVersionOut {
        id: row.id,
        profile_id: row.profile_id,
        version_no: row.version_no,
        definition: row.definition.clone(),
        content_hash: row.content_hash.clone(),
        status: row.status.clone(),
        activated_by: row.activated_by,
        activated_at: row.activated_at,
        created_by: row.created_by,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn summary_view(row: &ResearchProfileVersionSummary) -> ProfileVersionSummaryOut {
    ProfileVersionSummaryOut {
        id: row.id,
        version_no: row.version_no,
        status: row.status.clone(),
        content_hash: row.content_hash.clone(),
        activated_by: row.activated_by,
        activated_at: row.activated_at,
        created_at: row.created_at,
    }
}

fn pin_view(row: &ResearchProfilePinRow) -> ProfilePinOut {
    ProfilePinOut {
        id: row.id,
        project_id: row.project_id,
        profile_id: row.profile_id,
        profile_version_id: row.profile_version_id,
        version_no: row.version_no,
        version_status: row.version_status.clone(),
        content_hash: row.content_hash.clone(),
        pinned_by: row.pinned_by,
        pinned_at: row.pinned_at,
        version: row.version,
    }
}

/// The definition of the profile version a project is pinned to (`None` when unpinned).
///
/// R13-D: `research.extract_propose` and `research.appraise_draft` check a pinned profile's
/// declared extraction schemas and appraisal frameworks through this lookup. An unpinned project
/// runs with the kernel's closed vocabularies only.
async fn pinned_profile_definition_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    action: &str,
) -> Result<Option<Value>, ActionError> {
    let Some(pin) = store::research_profile::profile_pin_get_tx(&mut *conn, tenant, project_id)
        .await
        .map_err(|error| profile_error(error, action))?
    else {
        return Ok(None);
    };
    let version =
        store::research_profile::profile_version_get_tx(&mut *conn, tenant, pin.profile_version_id)
            .await
            .map_err(|error| profile_error(error, action))?;
    Ok(Some(version.definition))
}

/// The `publication.role_authorities[role]` action of a pinned profile definition, failing
/// closed: a `publication` block or `role_authorities` object that is present but malformed, or
/// an entry for this role that is not a non-empty action name, is refused rather than read as
/// "no authority required".
fn publication_role_authority(
    definition: &Value,
    role: &str,
    action: &str,
) -> Result<Option<String>, ActionError> {
    let Some(publication) = definition.get("publication") else {
        return Ok(None);
    };
    let Some(publication) = publication.as_object() else {
        return Err(ActionError::new(
            422,
            "invalid_value",
            format!("{action}: the pinned profile's publication block must be a JSON object"),
        ));
    };
    let Some(authorities) = publication.get("role_authorities") else {
        return Ok(None);
    };
    let Some(authorities) = authorities.as_object() else {
        return Err(ActionError::new(
            422,
            "invalid_value",
            format!(
                "{action}: the pinned profile's publication.role_authorities must be a JSON object"
            ),
        ));
    };
    let Some(value) = authorities.get(role) else {
        return Ok(None);
    };
    let Some(required) = value
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Err(ActionError::new(
            422,
            "invalid_value",
            format!(
                "{action}: the pinned profile's publication.role_authorities.{role} must be a \
                 non-empty action name"
            ),
        ));
    };
    Ok(Some(required.to_owned()))
}

/// The pinned profile definition of the project a protocol version belongs to (`None` when the
/// protocol is unanchored, its project unpinned, or the version names no protocol).
async fn pinned_definition_for_protocol_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Option<Uuid>,
    action: &str,
) -> Result<Option<Value>, ActionError> {
    match protocol_project_id_tx(&mut *conn, tenant, protocol_version_id, action).await? {
        Some(project_id) => pinned_profile_definition_tx(conn, tenant, project_id, action).await,
        None => Ok(None),
    }
}

/// The language vocabulary a pinned profile declares (`definition.languages`), empty when none.
fn pinned_language_list(definition: Option<&Value>) -> Vec<String> {
    definition
        .and_then(|definition| definition.get("languages").cloned())
        .and_then(|value| value.as_array().cloned())
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// Whether an approver is a seated holder of one `position_authority.action` at decision class
/// `approve` (`R16-B` sign-off role authorities): an open or active (not closed) position held by
/// the approver with an allowed row for the action, or — when the held position has no row for
/// the action — a live delegation of the `approve` class to the approver.
async fn approver_holds_action_authority_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approver: Uuid,
    action_name: &str,
) -> Result<bool, ActionError> {
    let holds: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM position p
              WHERE p.tenant_id = $1
                AND p.status <> 'closed'
                AND p.holder_user_id = $2
                AND ( EXISTS (SELECT 1 FROM position_authority a
                               WHERE a.tenant_id = p.tenant_id
                                 AND a.position_id = p.id
                                 AND a.action = $3
                                 AND a.decision_class = 'approve'
                                 AND a.allowed)
                   OR ( NOT EXISTS (SELECT 1 FROM position_authority a
                                     WHERE a.tenant_id = p.tenant_id
                                       AND a.position_id = p.id
                                       AND a.action = $3
                                       AND a.decision_class = 'approve')
                        AND EXISTS (SELECT 1 FROM position_delegation d
                                     WHERE d.tenant_id = p.tenant_id
                                       AND d.position_id = p.id
                                       AND d.to_user_id = $2
                                       AND d.authority_class = 'approve'
                                       AND d.revoked_at IS NULL
                                       AND d.starts_at <= now()
                                       AND d.ends_at > now())))
         )",
    )
    .bind(tenant.as_uuid())
    .bind(approver)
    .bind(action_name)
    .fetch_one(&mut *conn)
    .await
    .map_err(|error| store_error(error, "approvals.decide"))?;
    Ok(holds)
}

/// Map every store refusal to its code.
fn profile_error(error: ResearchProfileStoreError, action: &str) -> ActionError {
    match error {
        ResearchProfileStoreError::Database(error) => store_error(error, action),
        ResearchProfileStoreError::NotFound(what) => {
            ActionError::resource_not_found(&format!("such {what}"))
        }
        ResearchProfileStoreError::Invalid(detail) => invalid("profile", "invalid_value", detail),
        ResearchProfileStoreError::VersionSuperseded => ActionError::new(
            409,
            "profile_version_superseded",
            "a superseded profile version is immutable history; create a new version",
        ),
        ResearchProfileStoreError::VersionNotActivated => ActionError::new(
            422,
            "profile_version_not_activated",
            "a project pins an activated profile version, never a draft",
        ),
    }
}

// ── actions ──────────────────────────────────────────────────────────────────────────────

/// Create one tenant research profile identity.
#[crate::action(
    name = "research.profile_create",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_profile_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProfileCreateIn,
) -> Result<HandlerOutput<ProfileOut>, ActionError> {
    let action = "research.profile_create";
    let key = input.key.trim();
    if !valid_key(key) {
        return Err(invalid(
            "key",
            "invalid_value",
            "a profile key matches ^[a-z][a-z0-9_-]{1,63}$",
        ));
    }
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    let meta = input.meta.unwrap_or_else(|| json!({}));
    if !meta.is_object() {
        return Err(invalid("meta", "invalid_value", "must be a JSON object"));
    }
    let row = store::research_profile::profile_create_tx(
        &mut *tx,
        ctx.tenant,
        &NewResearchProfile {
            key: key.to_owned(),
            name: name.to_owned(),
            description: input.description.unwrap_or_default().trim().to_owned(),
            meta,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| profile_error(error, action))?;
    Ok(HandlerOutput::created(profile_view(&row)))
}

/// Write one new draft version of a research profile.
#[crate::action(
    name = "research.profile_version",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_profile_version(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProfileVersionIn,
) -> Result<HandlerOutput<ProfileVersionOut>, ActionError> {
    let action = "research.profile_version";
    if !input.definition.is_object() {
        return Err(invalid(
            "definition",
            "invalid_value",
            "the profile definition is a JSON object",
        ));
    }
    let row = store::research_profile::profile_version_create_tx(
        &mut *tx,
        ctx.tenant,
        &NewResearchProfileVersion {
            profile_id: input.profile_id,
            definition: input.definition,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| profile_error(error, action))?;
    Ok(HandlerOutput::created(version_view(&row)))
}

/// Activate one profile version (superseding the profile's prior active version).
#[crate::action(
    name = "research.profile_activate",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_profile_activate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProfileActivateIn,
) -> Result<ProfileVersionOut, ActionError> {
    let action = "research.profile_activate";
    let row = store::research_profile::profile_activate_tx(
        &mut *tx,
        ctx.tenant,
        input.version_id,
        recorded_actor(ctx.actor_id),
    )
    .await
    .map_err(|error| profile_error(error, action))?;
    Ok(version_view(&row))
}

/// Read one profile with its active version, a named version and the version list.
#[crate::action(
    name = "research.profile_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_profile_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProfileGetIn,
) -> Result<ProfileDetailOut, ActionError> {
    let action = "research.profile_get";
    let profile = match (input.profile_id, input.key.as_deref()) {
        (Some(profile_id), None) => {
            store::research_profile::profile_get_tx(&mut *tx, ctx.tenant, profile_id)
                .await
                .map_err(|error| profile_error(error, action))?
        }
        (None, Some(key)) => {
            let key = key.trim();
            store::research_profile::profile_get_by_key_tx(&mut *tx, ctx.tenant, key)
                .await
                .map_err(|error| profile_error(error, action))?
        }
        _ => {
            return Err(invalid(
                "profile_id",
                "required",
                "name exactly one of profile_id or key",
            ));
        }
    };
    let active_version =
        store::research_profile::profile_active_version_tx(&mut *tx, ctx.tenant, profile.id)
            .await
            .map_err(|error| profile_error(error, action))?;
    let version = match input.version_id {
        Some(version_id) => {
            let row =
                store::research_profile::profile_version_get_tx(&mut *tx, ctx.tenant, version_id)
                    .await
                    .map_err(|error| profile_error(error, action))?;
            if row.profile_id != profile.id {
                return Err(ActionError::resource_not_found(
                    "such research profile version",
                ));
            }
            Some(row)
        }
        None => active_version.clone(),
    };
    let versions =
        store::research_profile::profile_version_list_tx(&mut *tx, ctx.tenant, profile.id)
            .await
            .map_err(|error| profile_error(error, action))?;
    Ok(ProfileDetailOut {
        profile: profile_view(&profile),
        active_version: active_version.as_ref().map(version_view),
        version: version.as_ref().map(version_view),
        versions: versions.iter().map(summary_view).collect(),
    })
}

/// Pin one project to one activated profile version.
#[crate::action(
    name = "research.profile_pin",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_profile_pin(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProfilePinIn,
) -> Result<ProfilePinOut, ActionError> {
    let action = "research.profile_pin";
    let row = store::research_profile::profile_pin_tx(
        &mut *tx,
        ctx.tenant,
        &NewResearchProfilePin {
            project_id: input.project_id,
            profile_version_id: input.version_id,
            pinned_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| profile_error(error, action))?;
    Ok(pin_view(&row))
}

// ═════════════════════════════════════════════════════════════════════════════════════════
// R2 — research source, protocol and corpus
// ═════════════════════════════════════════════════════════════════════════════════════════

// ── R2 views ─────────────────────────────────────────────────────────────────────────────

/// One registered bibliographic research source.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SourceOut {
    /// Row id.
    pub id: Uuid,
    /// `journal_article | book | ... | other`.
    pub kind: String,
    /// The work's title.
    pub title: String,
    /// The author list (a JSON array).
    pub authors: Value,
    /// Publication year, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
    /// External identifiers and other free metadata.
    pub meta: Value,
    /// The rights class: store / process / display / export / redistribute and licence.
    pub rights: Value,
    /// Where the record came from.
    pub origin: Value,
    /// The linked conveyor source row, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<Uuid>,
    /// The linked document, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// SHA-256 of the canonical bibliographic record as registered.
    pub content_hash: String,
    /// Who registered the record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Uuid>,
    /// Registration instant.
    pub created_at: DateTime<Utc>,
    /// How far the issuing authority was verified (`unverified | declared | verified |
    /// primary`) (`R20-K`).
    pub authority_level: String,
}

/// One research protocol identity.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProtocolOut {
    /// Row id.
    pub id: Uuid,
    /// The tenant-scoped protocol key.
    pub key: String,
    /// Display title.
    pub title: String,
    /// One-line description.
    pub description: String,
    /// The project the protocol belongs to, when anchored to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// `active | retired`.
    pub status: String,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One research protocol version with its definition document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProtocolVersionOut {
    /// Row id.
    pub id: Uuid,
    /// The owning protocol.
    pub protocol_id: Uuid,
    /// 1-based version number within the protocol.
    pub version_no: i32,
    /// The protocol statement: question, eligibility, outcomes, methods, automation policy.
    pub definition: Value,
    /// SHA-256 of the canonical definition JSON.
    pub content_hash: String,
    /// `draft | locked | superseded`.
    pub status: String,
    /// Who approved the lock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked_by: Option<Uuid>,
    /// When the lock was approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked_at: Option<DateTime<Utc>>,
    /// The approval row that approved the lock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_id: Option<Uuid>,
    /// Who created the version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Uuid>,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One protocol version's list entry — no definition body.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProtocolVersionSummaryOut {
    /// Row id.
    pub id: Uuid,
    /// 1-based version number within the protocol.
    pub version_no: i32,
    /// `draft | locked | superseded`.
    pub status: String,
    /// SHA-256 of the canonical definition JSON.
    pub content_hash: String,
    /// Who approved the lock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked_by: Option<Uuid>,
    /// When the lock was approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked_at: Option<DateTime<Utc>>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// `research.protocol_get` — the protocol with its locked, selected and listed versions.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProtocolDetailOut {
    /// The protocol identity.
    pub protocol: ProtocolOut,
    /// The protocol's locked version, when one is locked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked_version: Option<ProtocolVersionOut>,
    /// The version the caller named (or the locked one when none was named).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<ProtocolVersionOut>,
    /// Every version, newest first, without the definition body.
    pub versions: Vec<ProtocolVersionSummaryOut>,
}

/// `research.protocol_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProtocolListOut {
    /// The tenant's protocols, newest first.
    pub protocols: Vec<ProtocolOut>,
}

/// `research.protocol_lock` output: the pending (or already pending) lock gate.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProtocolLockOut {
    /// The approval row that decides the lock.
    pub approval_id: Uuid,
    /// The gate name (`research.protocol.lock`).
    pub gate: String,
    /// What the gate authorises (`research_protocol_version/<id>`).
    pub target: String,
    /// The gate's status (`pending`).
    pub status: String,
}

/// One research corpus identity.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CorpusOut {
    /// Row id.
    pub id: Uuid,
    /// The tenant-scoped corpus key.
    pub key: String,
    /// Display title.
    pub title: String,
    /// One-line description.
    pub description: String,
    /// The project the corpus belongs to, when anchored to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// `active | retired`.
    pub status: String,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One research corpus version with its sealed member hash list.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CorpusVersionOut {
    /// Row id.
    pub id: Uuid,
    /// The owning corpus.
    pub corpus_id: Uuid,
    /// 1-based version number within the corpus.
    pub version_no: i32,
    /// `open | sealed`.
    pub status: String,
    /// The pinned member hash list, set at seal.
    pub member_hashes: Value,
    /// SHA-256 of the canonical member hash list, set at seal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_hash: Option<String>,
    /// Who sealed the version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed_by: Option<Uuid>,
    /// When the version was sealed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed_at: Option<DateTime<Utc>>,
    /// Who created the version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Uuid>,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One corpus version's list entry — no member hash list.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CorpusVersionSummaryOut {
    /// Row id.
    pub id: Uuid,
    /// 1-based version number within the corpus.
    pub version_no: i32,
    /// `open | sealed`.
    pub status: String,
    /// SHA-256 of the canonical member hash list, set at seal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_hash: Option<String>,
    /// Who sealed the version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed_by: Option<Uuid>,
    /// When the version was sealed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed_at: Option<DateTime<Utc>>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One member of a corpus version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CorpusMemberOut {
    /// Row id.
    pub id: Uuid,
    /// The corpus version the member belongs to.
    pub corpus_version_id: Uuid,
    /// The member's position in the version (0-based, dense).
    pub ordinal: i32,
    /// The bibliographic research source it names, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub research_source_id: Option<Uuid>,
    /// The document it names, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// The conveyor knowledge source it names, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<Uuid>,
    /// The pinned content hash, set at seal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_hash: Option<String>,
    /// Free note.
    pub note: String,
    /// Free metadata.
    pub meta: Value,
    /// Who added the member.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Uuid>,
    /// When the member was added.
    pub created_at: DateTime<Utc>,
}

/// `research.corpus_get` (and `research.corpus_create`) — the corpus with its versions and
/// the members of the selected version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CorpusDetailOut {
    /// The corpus identity.
    pub corpus: CorpusOut,
    /// The version the caller named (or the newest one when none was named).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<CorpusVersionOut>,
    /// Every version, newest first, without the member hash list.
    pub versions: Vec<CorpusVersionSummaryOut>,
    /// The selected version's members, in ordinal order.
    pub members: Vec<CorpusMemberOut>,
}

/// `research.corpus_seal` output: the sealed version and its pinned members.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SealedCorpusOut {
    /// The sealed version, carrying the pinned member hash list and its hash.
    pub version: CorpusVersionOut,
    /// Its members, in ordinal order, each with its pinned content hash.
    pub members: Vec<CorpusMemberOut>,
}

// ── R2 inputs ────────────────────────────────────────────────────────────────────────────

/// `research.source_register` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SourceRegisterIn {
    /// One of the 28 source kinds (`journal_article | book | book_chapter | report | guideline
    /// | regulation | statute | standard | preprint | dataset | web_page | other |
    /// market_report | customer_data | competitor_source | survey | internal_document |
    /// web_capture | paper | repo | benchmark | case_law | secondary | clinical_trial |
    /// systematic_review | hta_report | registry | economic_model`).
    pub kind: String,
    /// The work's title.
    pub title: String,
    /// The author list (a JSON array of names or author objects).
    #[serde(default)]
    pub authors: Option<Value>,
    /// Publication year, when known.
    #[serde(default)]
    pub year: Option<i32>,
    /// External identifiers and other free metadata (DOI, PMID, arXiv, ISBN, ...).
    #[serde(default)]
    pub meta: Option<Value>,
    /// The rights class: store / process / display / export / redistribute and licence.
    #[serde(default)]
    pub rights: Option<Value>,
    /// Where the record came from: URL, retrieved_at, edition, ETag/Last-Modified, ...
    #[serde(default)]
    pub origin: Option<Value>,
    /// The conveyor `source` row to link, if any.
    #[serde(default)]
    pub source_id: Option<Uuid>,
    /// The immutable `document` to link, if any.
    #[serde(default)]
    pub document_id: Option<Uuid>,
    /// How far the issuing authority was verified (`unverified | declared | verified |
    /// primary`, default `unverified`) (`R20-K`).
    #[serde(default)]
    pub authority_level: Option<String>,
}

/// `research.source_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SourceGetIn {
    /// The research source id.
    pub source_id: Uuid,
}

/// `research.protocol_create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProtocolCreateIn {
    /// The tenant-scoped protocol key (`^[a-z][a-z0-9_-]{1,63}$`).
    pub key: String,
    /// Display title.
    pub title: String,
    /// One-line description.
    #[serde(default)]
    pub description: Option<String>,
    /// The project the protocol belongs to, if anchored to one.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// Free metadata (a JSON object).
    #[serde(default)]
    pub meta: Option<Value>,
}

/// `research.protocol_version` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProtocolVersionIn {
    /// The owning protocol.
    pub protocol_id: Uuid,
    /// The protocol statement: question (PICOTS-like fields), eligibility criteria, outcomes,
    /// methods and automation policy.
    pub definition: Value,
}

/// `research.protocol_lock` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProtocolLockIn {
    /// The draft version to lock (through the `research.protocol.lock` approval gate).
    pub version_id: Uuid,
}

/// `research.protocol_get` input — name exactly one of `protocol_id` or `key`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProtocolGetIn {
    /// The protocol id.
    #[serde(default)]
    pub protocol_id: Option<Uuid>,
    /// The tenant-scoped protocol key.
    #[serde(default)]
    pub key: Option<String>,
    /// A specific version to return; absent returns the locked version.
    #[serde(default)]
    pub version_id: Option<Uuid>,
}

/// `research.protocol_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProtocolListIn {
    /// Narrow to one project.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// Maximum rows (1–200, default 50).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.corpus_create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CorpusCreateIn {
    /// The tenant-scoped corpus key (`^[a-z][a-z0-9_-]{1,63}$`).
    pub key: String,
    /// Display title.
    pub title: String,
    /// One-line description.
    #[serde(default)]
    pub description: Option<String>,
    /// The project the corpus belongs to, if anchored to one.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// Free metadata (a JSON object).
    #[serde(default)]
    pub meta: Option<Value>,
}

/// `research.corpus_add` input — name at least one of the three member references.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CorpusAddIn {
    /// The corpus to add to.
    pub corpus_id: Uuid,
    /// The version to add to; absent targets the open version (opening the next version when
    /// the latest is sealed). A named sealed version is refused (`409 corpus_version_sealed`).
    #[serde(default)]
    pub version_id: Option<Uuid>,
    /// The bibliographic research source the member names, if any.
    #[serde(default)]
    pub research_source_id: Option<Uuid>,
    /// The document the member names, if any.
    #[serde(default)]
    pub document_id: Option<Uuid>,
    /// The conveyor knowledge source the member names, if any.
    #[serde(default)]
    pub source_id: Option<Uuid>,
    /// Free note.
    #[serde(default)]
    pub note: Option<String>,
    /// Free metadata (a JSON object).
    #[serde(default)]
    pub meta: Option<Value>,
}

/// `research.corpus_seal` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CorpusSealIn {
    /// The corpus whose open version is sealed.
    pub corpus_id: Uuid,
    /// A specific open version to seal; absent seals the corpus's open version.
    #[serde(default)]
    pub version_id: Option<Uuid>,
}

/// `research.corpus_get` input — name exactly one of `corpus_id` or `key`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CorpusGetIn {
    /// The corpus id.
    #[serde(default)]
    pub corpus_id: Option<Uuid>,
    /// The tenant-scoped corpus key.
    #[serde(default)]
    pub key: Option<String>,
    /// A specific version to return; absent returns the newest version.
    #[serde(default)]
    pub version_id: Option<Uuid>,
}

// ── R2 mapping ───────────────────────────────────────────────────────────────────────────

fn source_error(error: ResearchSourceStoreError, action: &str) -> ActionError {
    match error {
        ResearchSourceStoreError::Database(error) => store_error(error, action),
        ResearchSourceStoreError::NotFound(what) => {
            ActionError::resource_not_found(&format!("such {what}"))
        }
        ResearchSourceStoreError::Invalid(detail) => invalid("source", "invalid_value", detail),
    }
}

/// The RACI accountable holder of a protocol's project, or the typed refusal (design §4.2).
///
/// `409 research_accountable_missing` — the protocol has no project or the project has no RACI
/// `A` row; `409 position_vacant` — the `A` seat is closed or vacant.
async fn protocol_accountable_holder_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
) -> Result<Uuid, ActionError> {
    match store::research_protocol::accountable_holder_tx(conn, tenant, project_id)
        .await
        .map_err(|error| protocol_error(error, "research.protocol_lock"))?
    {
        ProtocolAccountable::NotAnchored => Err(ActionError::new(
            409,
            "research_accountable_missing",
            "the protocol is not anchored to a project, so it has no RACI accountable seat",
        )),
        ProtocolAccountable::Missing => Err(ActionError::new(
            409,
            "research_accountable_missing",
            "the protocol's project has no RACI accountable (A) seat",
        )),
        ProtocolAccountable::Vacant => Err(ActionError::new(
            409,
            "position_vacant",
            "the RACI accountable seat is closed or has no holder",
        )),
        ProtocolAccountable::Held(holder) => Ok(holder),
    }
}

fn protocol_error(error: ResearchProtocolStoreError, action: &str) -> ActionError {
    match error {
        ResearchProtocolStoreError::Database(error) => store_error(error, action),
        ResearchProtocolStoreError::NotFound(what) => {
            ActionError::resource_not_found(&format!("such {what}"))
        }
        ResearchProtocolStoreError::Invalid(detail) => invalid("protocol", "invalid_value", detail),
        ResearchProtocolStoreError::VersionSuperseded => ActionError::new(
            409,
            "protocol_version_superseded",
            "a superseded protocol version is immutable history; create a new version",
        ),
        ResearchProtocolStoreError::VersionNotDraft(status) => ActionError::new(
            409,
            "protocol_version_not_draft",
            format!("only a draft protocol version can be locked (it is {status})"),
        ),
    }
}

fn corpus_error(error: ResearchCorpusStoreError, action: &str) -> ActionError {
    match error {
        ResearchCorpusStoreError::Database(error) => store_error(error, action),
        ResearchCorpusStoreError::NotFound(what) => {
            ActionError::resource_not_found(&format!("such {what}"))
        }
        ResearchCorpusStoreError::Invalid(detail) => invalid("corpus", "invalid_value", detail),
        ResearchCorpusStoreError::VersionSealed => ActionError::new(
            409,
            "corpus_version_sealed",
            "a sealed corpus version refuses member changes; an amendment is a new version",
        ),
        ResearchCorpusStoreError::DocumentWithoutHash => ActionError::new(
            422,
            "corpus_document_without_hash",
            "the member's document has no content hash to pin at seal",
        ),
    }
}

fn source_view(row: &ResearchSourceRow) -> SourceOut {
    SourceOut {
        id: row.id,
        kind: row.kind.clone(),
        title: row.title.clone(),
        authors: row.authors.clone(),
        year: row.year,
        meta: row.meta.clone(),
        rights: row.rights.clone(),
        origin: row.origin.clone(),
        source_id: row.source_id,
        document_id: row.document_id,
        content_hash: row.content_hash.clone(),
        created_by: row.created_by,
        created_at: row.created_at,
        authority_level: row.authority_level.clone(),
    }
}

fn protocol_view(row: &ResearchProtocolRow) -> ProtocolOut {
    ProtocolOut {
        id: row.id,
        key: row.key.clone(),
        title: row.title.clone(),
        description: row.description.clone(),
        project_id: row.project_id,
        status: row.status.clone(),
        meta: row.meta.clone(),
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn protocol_version_view(row: &ResearchProtocolVersionRow) -> ProtocolVersionOut {
    ProtocolVersionOut {
        id: row.id,
        protocol_id: row.protocol_id,
        version_no: row.version_no,
        definition: row.definition.clone(),
        content_hash: row.content_hash.clone(),
        status: row.status.clone(),
        locked_by: row.locked_by,
        locked_at: row.locked_at,
        approval_id: row.approval_id,
        created_by: row.created_by,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn protocol_summary_view(row: &ResearchProtocolVersionSummary) -> ProtocolVersionSummaryOut {
    ProtocolVersionSummaryOut {
        id: row.id,
        version_no: row.version_no,
        status: row.status.clone(),
        content_hash: row.content_hash.clone(),
        locked_by: row.locked_by,
        locked_at: row.locked_at,
        created_at: row.created_at,
    }
}

fn corpus_view(row: &ResearchCorpusRow) -> CorpusOut {
    CorpusOut {
        id: row.id,
        key: row.key.clone(),
        title: row.title.clone(),
        description: row.description.clone(),
        project_id: row.project_id,
        status: row.status.clone(),
        meta: row.meta.clone(),
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn corpus_version_view(row: &ResearchCorpusVersionRow) -> CorpusVersionOut {
    CorpusVersionOut {
        id: row.id,
        corpus_id: row.corpus_id,
        version_no: row.version_no,
        status: row.status.clone(),
        member_hashes: row.member_hashes.clone(),
        content_hash: row.content_hash.clone(),
        sealed_by: row.sealed_by,
        sealed_at: row.sealed_at,
        created_by: row.created_by,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn corpus_version_summary_view(row: &ResearchCorpusVersionSummary) -> CorpusVersionSummaryOut {
    CorpusVersionSummaryOut {
        id: row.id,
        version_no: row.version_no,
        status: row.status.clone(),
        content_hash: row.content_hash.clone(),
        sealed_by: row.sealed_by,
        sealed_at: row.sealed_at,
        created_at: row.created_at,
    }
}

fn corpus_version_summary_from_row(row: &ResearchCorpusVersionRow) -> CorpusVersionSummaryOut {
    CorpusVersionSummaryOut {
        id: row.id,
        version_no: row.version_no,
        status: row.status.clone(),
        content_hash: row.content_hash.clone(),
        sealed_by: row.sealed_by,
        sealed_at: row.sealed_at,
        created_at: row.created_at,
    }
}

fn corpus_member_view(row: &ResearchCorpusMemberRow) -> CorpusMemberOut {
    CorpusMemberOut {
        id: row.id,
        corpus_version_id: row.corpus_version_id,
        ordinal: row.ordinal,
        research_source_id: row.research_source_id,
        document_id: row.document_id,
        source_id: row.source_id,
        content_hash: row.content_hash.clone(),
        note: row.note.clone(),
        meta: row.meta.clone(),
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

fn json_object_or_empty(value: Option<Value>, field: &str) -> Result<Value, ActionError> {
    let value = value.unwrap_or_else(|| json!({}));
    if !value.is_object() {
        return Err(invalid(field, "invalid_value", "must be a JSON object"));
    }
    Ok(value)
}

// ── research.source_register / research.source_get ───────────────────────────────────────

/// Register one bibliographic research source record.
#[crate::action(
    name = "research.source_register",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_source_register(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SourceRegisterIn,
) -> Result<HandlerOutput<SourceOut>, ActionError> {
    let action = "research.source_register";
    let kind = input.kind.trim();
    if !SOURCE_KINDS.contains(&kind) {
        return Err(invalid(
            "kind",
            "invalid_value",
            format!("{kind:?} is not one of {}", SOURCE_KINDS.join(", ")),
        ));
    }
    let title = input.title.trim();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    let authors = input.authors.unwrap_or_else(|| json!([]));
    if !authors.is_array() {
        return Err(invalid(
            "authors",
            "invalid_value",
            "must be a JSON array of names or author objects",
        ));
    }
    if let Some(year) = input.year
        && !(1000..=9999).contains(&year)
    {
        return Err(invalid(
            "year",
            "invalid_value",
            "must be a four-digit year",
        ));
    }
    let meta = json_object_or_empty(input.meta, "meta")?;
    let rights = json_object_or_empty(input.rights, "rights")?;
    // R16-B: a linked document resolves the pinned profile, whose rights policy fills the keys
    // the caller omitted (the caller's explicit keys always win).
    let pinned_definition = match input.document_id {
        Some(document_id) => {
            let project_id = sqlx::query_scalar::<_, Option<Uuid>>(
                "SELECT project_id FROM document WHERE tenant_id = $1 AND id = $2",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(document_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|error| store_error(error, action))?
            .flatten();
            match project_id {
                Some(project_id) => {
                    pinned_profile_definition_tx(&mut *tx, ctx.tenant, project_id, action).await?
                }
                None => None,
            }
        }
        None => None,
    };
    let rights = match pinned_definition.as_ref() {
        Some(definition) => {
            let defaults = store::research_profile::profile_rights_snapshot(definition);
            store::research_rights::merge_rights_snapshot(&rights, &defaults)
        }
        None => rights,
    };
    if !store::research_rights::store_allowed(&rights) {
        return Err(rights_denied(format!(
            "{action}: the rights snapshot forbids storing this research source (store: false)"
        )));
    }
    let origin = json_object_or_empty(input.origin, "origin")?;
    let row = store::research_source::source_register_tx(
        &mut *tx,
        ctx.tenant,
        &NewResearchSource {
            kind: kind.to_owned(),
            title: title.to_owned(),
            authors,
            year: input.year,
            meta,
            rights,
            origin,
            source_id: input.source_id,
            document_id: input.document_id,
            created_by: recorded_actor(ctx.actor_id),
            authority_level: input.authority_level,
        },
    )
    .await
    .map_err(|error| source_error(error, action))?;
    Ok(HandlerOutput::created(source_view(&row)))
}

/// Read one registered research source.
#[crate::action(
    name = "research.source_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_source_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SourceGetIn,
) -> Result<SourceOut, ActionError> {
    let action = "research.source_get";
    let row = store::research_source::source_get_tx(&mut *tx, ctx.tenant, input.source_id)
        .await
        .map_err(|error| source_error(error, action))?;
    if !store::research_rights::display_allowed(&row.rights) {
        return Err(rights_denied(format!(
            "{action}: the rights snapshot of research source {} forbids display",
            row.id
        )));
    }
    Ok(source_view(&row))
}

// ── research.protocol_* ──────────────────────────────────────────────────────────────────

/// Create one research protocol identity.
#[crate::action(
    name = "research.protocol_create",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_protocol_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProtocolCreateIn,
) -> Result<HandlerOutput<ProtocolOut>, ActionError> {
    let action = "research.protocol_create";
    let key = input.key.trim();
    if !valid_key(key) {
        return Err(invalid(
            "key",
            "invalid_value",
            "a protocol key matches ^[a-z][a-z0-9_-]{1,63}$",
        ));
    }
    let title = input.title.trim();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    let meta = json_object_or_empty(input.meta, "meta")?;
    let row = store::research_protocol::protocol_create_tx(
        &mut *tx,
        ctx.tenant,
        &NewResearchProtocol {
            key: key.to_owned(),
            title: title.to_owned(),
            description: input.description.unwrap_or_default().trim().to_owned(),
            project_id: input.project_id,
            meta,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| protocol_error(error, action))?;
    Ok(HandlerOutput::created(protocol_view(&row)))
}

/// Write one new draft version of a research protocol.
#[crate::action(
    name = "research.protocol_version",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_protocol_version(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProtocolVersionIn,
) -> Result<HandlerOutput<ProtocolVersionOut>, ActionError> {
    let action = "research.protocol_version";
    if !input.definition.is_object() {
        return Err(invalid(
            "definition",
            "invalid_value",
            "the protocol statement is a JSON object",
        ));
    }
    // R16-B: a protocol anchored to a project pinned to a profile is held to the profile's
    // declared `question` (and `eligibility`, when present) schemas.
    let protocol =
        store::research_protocol::protocol_get_tx(&mut *tx, ctx.tenant, input.protocol_id)
            .await
            .map_err(|error| protocol_error(error, action))?;
    if let Some(project_id) = protocol.project_id
        && let Some(definition) =
            pinned_profile_definition_tx(&mut *tx, ctx.tenant, project_id, action).await?
    {
        let question = input
            .definition
            .get("question")
            .cloned()
            .unwrap_or(Value::Null);
        if let Err(detail) =
            store::research_profile::validate_question_fields(&definition, &question)
        {
            return Err(invalid("definition.question", "invalid_value", detail));
        }
        if let Some(eligibility) = input.definition.get("eligibility")
            && let Err(detail) =
                store::research_profile::validate_eligibility_fields(&definition, eligibility)
        {
            return Err(invalid("definition.eligibility", "invalid_value", detail));
        }
        // R17-B: a protocol version that declares its `outcome` object is held to the pinned
        // profile's declared `outcome` schema.
        if let Some(outcome) = input.definition.get("outcome")
            && !outcome.is_null()
            && let Err(detail) =
                store::research_profile::validate_outcome_fields(&definition, outcome)
        {
            return Err(invalid("definition.outcome", "invalid_value", detail));
        }
    }
    let row = store::research_protocol::protocol_version_create_tx(
        &mut *tx,
        ctx.tenant,
        &NewResearchProtocolVersion {
            protocol_id: input.protocol_id,
            definition: input.definition,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| protocol_error(error, action))?;
    Ok(HandlerOutput::created(protocol_version_view(&row)))
}

/// Open the `research.protocol.lock` approval gate for one draft protocol version.
///
/// The lock itself is applied by `approvals.decide` (through
/// [`apply_research_gate_effect_tx`]) when a person approves the gate. A gate already pending
/// on the same version is returned rather than duplicated.
#[crate::action(
    name = "research.protocol_lock",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_protocol_lock(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProtocolLockIn,
) -> Result<ProtocolLockOut, ActionError> {
    let action = "research.protocol_lock";
    let version =
        store::research_protocol::protocol_lock_check_tx(&mut *tx, ctx.tenant, input.version_id)
            .await
            .map_err(|error| protocol_error(error, action))?;
    let protocol =
        store::research_protocol::protocol_get_tx(&mut *tx, ctx.tenant, version.protocol_id)
            .await
            .map_err(|error| protocol_error(error, action))?;
    // The project's RACI accountable seat must exist and be seated, and the accountable holder
    // cannot be the requester: the accountable is the decider of the lock.
    let accountable =
        protocol_accountable_holder_tx(&mut *tx, ctx.tenant, protocol.project_id).await?;
    if accountable == ctx.actor_id {
        return Err(ActionError::new(
            409,
            "research_accountable_is_requester",
            "the accountable holder cannot request the lock of their own protocol; \
             another accountable holder must",
        ));
    }
    let target = format!("{PROTOCOL_VERSION_TARGET_PREFIX}{}", version.id);
    // One pending lock gate per version: a repeated request returns the gate already open.
    let pending: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM approval
          WHERE tenant_id = $1 AND gate = $2 AND status = 'pending'
            AND meta->>'target' = $3
          ORDER BY created_at
          LIMIT 1",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(GATE_PROTOCOL_LOCK)
    .bind(&target)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    if let Some(approval_id) = pending {
        return Ok(ProtocolLockOut {
            approval_id,
            gate: GATE_PROTOCOL_LOCK.to_owned(),
            target,
            status: "pending".to_owned(),
        });
    }
    // The tenant's gate-policy row is the quorum floor, as it is for `approvals.request`.
    let required_decisions =
        match store::approval_policy::get(&mut *tx, ctx.tenant, GATE_PROTOCOL_LOCK).await {
            Ok(Some(policy)) => policy.required_decisions,
            Ok(None) => 1,
            Err(error) => {
                tracing::error!(%error, "research: read the protocol-lock gate policy");
                return Err(ActionError::internal());
            }
        };
    let meta = json!({
        "target": target,
        "description": format!(
            "Lock research protocol {} version {} (content {})",
            protocol.key, version.version_no, version.content_hash
        ),
        "protocol_id": version.protocol_id,
        "protocol_version_id": version.id,
        "content_hash": version.content_hash,
    });
    let new = store::approval::NewApproval {
        project_id: protocol.project_id,
        gate: GATE_PROTOCOL_LOCK.to_owned(),
        kind: "gate".to_owned(),
        required_decisions,
        requested_by: Some(ctx.actor_id),
        meta,
        ..store::approval::NewApproval::new(GATE_PROTOCOL_LOCK, "gate")
    };
    let approval = store::approval::insert_approval_tx(&mut *tx, ctx.tenant, &new)
        .await
        .map_err(|error| approval_error(error, action))?;
    Ok(ProtocolLockOut {
        approval_id: approval.id,
        gate: GATE_PROTOCOL_LOCK.to_owned(),
        target,
        status: approval.status.as_str().to_owned(),
    })
}

/// Read one protocol with its locked version, a named version and the version list.
#[crate::action(
    name = "research.protocol_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_protocol_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProtocolGetIn,
) -> Result<ProtocolDetailOut, ActionError> {
    let action = "research.protocol_get";
    let protocol = match (input.protocol_id, input.key.as_deref()) {
        (Some(protocol_id), None) => {
            store::research_protocol::protocol_get_tx(&mut *tx, ctx.tenant, protocol_id)
                .await
                .map_err(|error| protocol_error(error, action))?
        }
        (None, Some(key)) => {
            let key = key.trim();
            store::research_protocol::protocol_get_by_key_tx(&mut *tx, ctx.tenant, key)
                .await
                .map_err(|error| protocol_error(error, action))?
        }
        _ => {
            return Err(invalid(
                "protocol_id",
                "required",
                "name exactly one of protocol_id or key",
            ));
        }
    };
    let locked_version =
        store::research_protocol::protocol_locked_version_tx(&mut *tx, ctx.tenant, protocol.id)
            .await
            .map_err(|error| protocol_error(error, action))?;
    let version = match input.version_id {
        Some(version_id) => {
            let row =
                store::research_protocol::protocol_version_get_tx(&mut *tx, ctx.tenant, version_id)
                    .await
                    .map_err(|error| protocol_error(error, action))?;
            if row.protocol_id != protocol.id {
                return Err(ActionError::resource_not_found(
                    "such research protocol version",
                ));
            }
            Some(row)
        }
        None => locked_version.clone(),
    };
    let versions =
        store::research_protocol::protocol_version_list_tx(&mut *tx, ctx.tenant, protocol.id)
            .await
            .map_err(|error| protocol_error(error, action))?;
    Ok(ProtocolDetailOut {
        protocol: protocol_view(&protocol),
        locked_version: locked_version.as_ref().map(protocol_version_view),
        version: version.as_ref().map(protocol_version_view),
        versions: versions.iter().map(protocol_summary_view).collect(),
    })
}

/// List the tenant's research protocols, newest first.
#[crate::action(
    name = "research.protocol_list",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_protocol_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProtocolListIn,
) -> Result<ProtocolListOut, ActionError> {
    let action = "research.protocol_list";
    let limit = input.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    let rows =
        store::research_protocol::protocol_list_tx(&mut *tx, ctx.tenant, input.project_id, limit)
            .await
            .map_err(|error| protocol_error(error, action))?;
    Ok(ProtocolListOut {
        protocols: rows.iter().map(protocol_view).collect(),
    })
}

// ── research.corpus_* ────────────────────────────────────────────────────────────────────

/// Create one research corpus identity and its first open version.
#[crate::action(
    name = "research.corpus_create",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_corpus_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CorpusCreateIn,
) -> Result<HandlerOutput<CorpusDetailOut>, ActionError> {
    let action = "research.corpus_create";
    let key = input.key.trim();
    if !valid_key(key) {
        return Err(invalid(
            "key",
            "invalid_value",
            "a corpus key matches ^[a-z][a-z0-9_-]{1,63}$",
        ));
    }
    let title = input.title.trim();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    let meta = json_object_or_empty(input.meta, "meta")?;
    let (corpus, version) = store::research_corpus::corpus_create_tx(
        &mut *tx,
        ctx.tenant,
        &NewResearchCorpus {
            key: key.to_owned(),
            title: title.to_owned(),
            description: input.description.unwrap_or_default().trim().to_owned(),
            project_id: input.project_id,
            meta,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| corpus_error(error, action))?;
    Ok(HandlerOutput::created(CorpusDetailOut {
        corpus: corpus_view(&corpus),
        version: Some(corpus_version_view(&version)),
        versions: vec![corpus_version_summary_from_row(&version)],
        members: Vec::new(),
    }))
}

/// Add one member to a corpus version (the open version, or a new version when sealed).
#[crate::action(
    name = "research.corpus_add",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_corpus_add(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CorpusAddIn,
) -> Result<HandlerOutput<CorpusMemberOut>, ActionError> {
    let action = "research.corpus_add";
    let meta = json_object_or_empty(input.meta, "meta")?;
    // R17-B: a linked source's kind must belong to the pinned profile's closed `source_kinds`
    // vocabulary when the corpus is anchored to a project pinned to a profile.
    if let Some(research_source_id) = input.research_source_id {
        let corpus = store::research_corpus::corpus_get_tx(&mut *tx, ctx.tenant, input.corpus_id)
            .await
            .map_err(|error| corpus_error(error, action))?;
        if let Some(project_id) = corpus.project_id
            && let Some(definition) =
                pinned_profile_definition_tx(&mut *tx, ctx.tenant, project_id, action).await?
        {
            let source =
                store::research_source::source_get_tx(&mut *tx, ctx.tenant, research_source_id)
                    .await
                    .map_err(|error| source_error(error, action))?;
            if let Err(detail) =
                store::research_profile::check_source_kind(&definition, &source.kind)
            {
                return Err(invalid("research_source_id", "invalid_value", detail));
            }
        }
    }
    let (_, member) = store::research_corpus::corpus_add_member_tx(
        &mut *tx,
        ctx.tenant,
        &NewCorpusMember {
            corpus_id: input.corpus_id,
            version_id: input.version_id,
            research_source_id: input.research_source_id,
            document_id: input.document_id,
            source_id: input.source_id,
            note: input.note.unwrap_or_default().trim().to_owned(),
            meta,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| corpus_error(error, action))?;
    Ok(HandlerOutput::created(corpus_member_view(&member)))
}

/// Seal a corpus version: pin every member's content hash and freeze the version.
#[crate::action(
    name = "research.corpus_seal",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_corpus_seal(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CorpusSealIn,
) -> Result<SealedCorpusOut, ActionError> {
    let action = "research.corpus_seal";
    let sealed = store::research_corpus::corpus_seal_tx(
        &mut *tx,
        ctx.tenant,
        input.corpus_id,
        input.version_id,
        recorded_actor(ctx.actor_id),
    )
    .await
    .map_err(|error| corpus_error(error, action))?;
    Ok(SealedCorpusOut {
        version: corpus_version_view(&sealed.version),
        members: sealed.members.iter().map(corpus_member_view).collect(),
    })
}

/// Read one corpus with its versions and the selected version's members.
#[crate::action(
    name = "research.corpus_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_corpus_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CorpusGetIn,
) -> Result<CorpusDetailOut, ActionError> {
    let action = "research.corpus_get";
    let corpus = match (input.corpus_id, input.key.as_deref()) {
        (Some(corpus_id), None) => {
            store::research_corpus::corpus_get_tx(&mut *tx, ctx.tenant, corpus_id)
                .await
                .map_err(|error| corpus_error(error, action))?
        }
        (None, Some(key)) => {
            let key = key.trim();
            store::research_corpus::corpus_get_by_key_tx(&mut *tx, ctx.tenant, key)
                .await
                .map_err(|error| corpus_error(error, action))?
        }
        _ => {
            return Err(invalid(
                "corpus_id",
                "required",
                "name exactly one of corpus_id or key",
            ));
        }
    };
    let version = match input.version_id {
        Some(version_id) => {
            let row =
                store::research_corpus::corpus_version_get_tx(&mut *tx, ctx.tenant, version_id)
                    .await
                    .map_err(|error| corpus_error(error, action))?;
            if row.corpus_id != corpus.id {
                return Err(ActionError::resource_not_found(
                    "such research corpus version",
                ));
            }
            Some(row)
        }
        None => store::research_corpus::corpus_latest_version_tx(&mut *tx, ctx.tenant, corpus.id)
            .await
            .map_err(|error| corpus_error(error, action))?,
    };
    let versions = store::research_corpus::corpus_version_list_tx(&mut *tx, ctx.tenant, corpus.id)
        .await
        .map_err(|error| corpus_error(error, action))?;
    let members = match &version {
        Some(version) => {
            store::research_corpus::corpus_members_list_tx(&mut *tx, ctx.tenant, version.id)
                .await
                .map_err(|error| corpus_error(error, action))?
        }
        None => Vec::new(),
    };
    Ok(CorpusDetailOut {
        corpus: corpus_view(&corpus),
        version: version.as_ref().map(corpus_version_view),
        versions: versions.iter().map(corpus_version_summary_view).collect(),
        members: members.iter().map(corpus_member_view).collect(),
    })
}

// ── approval gate effect ─────────────────────────────────────────────────────────────────

/// Apply an approved research gate decision to the row it names. Called inside
/// `approvals.decide`'s transaction; a failed effect rolls the decision back.
///
/// The six research gates — `research.protocol.lock`, `research.observation.accept`,
/// `research.observation.supersede`, `research.claim.accept`, `research.claim.supersede` and
/// `research.screening.complete` —
/// are human-only (enforced in the approval store's decision writer and re-checked here
/// through [`ensure_human_decision_tx`]). Each gate's target names its row in the
/// `meta.target` prefix (`research_protocol_version/<id>`, `research_observation/<id>`,
/// `research_claim/<id>`); the supersede gates carry the accepted successor in
/// `meta.successor_id`. The claim-accept effect re-runs the acceptance pre-check — the
/// interpretation ceiling and the evidence requirement — and, above `machine_proposed`, admits
/// only a seated holder of `research.interpretation_accept`.
pub(crate) async fn apply_research_gate_effect_tx(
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
    match gate {
        GATE_PROTOCOL_LOCK if target.starts_with(PROTOCOL_VERSION_TARGET_PREFIX) => {
            let Some(version_id) = target_uuid(target, PROTOCOL_VERSION_TARGET_PREFIX) else {
                return Ok(());
            };
            ensure_human_decision_tx(&mut *tx, tenant, record.approval.id, approver, gate).await?;
            let version =
                store::research_protocol::protocol_version_get_tx(&mut *tx, tenant, version_id)
                    .await
                    .map_err(|error| protocol_error(error, "approvals.decide"))?;
            if version.updated_at > record.created_at {
                return Err(ActionError::new(
                    409,
                    "approval_stale",
                    format!(
                        "approvals.decide: research protocol version {version_id} changed after \
                         the approval was requested"
                    ),
                ));
            }
            // Re-check the RACI accountable rule at decide time: the seat or its holder may
            // have changed since the gate was requested, and only the accountable holder may
            // approve the lock.
            let protocol =
                store::research_protocol::protocol_get_tx(&mut *tx, tenant, version.protocol_id)
                    .await
                    .map_err(|error| protocol_error(error, "approvals.decide"))?;
            let holder =
                protocol_accountable_holder_tx(&mut *tx, tenant, protocol.project_id).await?;
            if holder != approver {
                return Err(ActionError::new(
                    409,
                    "research_accountable_required",
                    "only the holder of the protocol project's RACI accountable (A) seat may \
                     approve the protocol lock",
                ));
            }
            store::research_protocol::apply_protocol_lock_tx(
                &mut *tx,
                tenant,
                version_id,
                record.approval.id,
                Some(approver),
            )
            .await
            .map_err(|error| protocol_error(error, "approvals.decide"))?;
            Ok(())
        }
        GATE_OBSERVATION_ACCEPT if target.starts_with(OBSERVATION_TARGET_PREFIX) => {
            let Some(observation_id) = target_uuid(target, OBSERVATION_TARGET_PREFIX) else {
                return Ok(());
            };
            ensure_human_decision_tx(&mut *tx, tenant, record.approval.id, approver, gate).await?;
            let row =
                store::research_observation::observation_get_tx(&mut *tx, tenant, observation_id)
                    .await
                    .map_err(|error| observation_error(error, "approvals.decide"))?;
            if row.state == "accepted" {
                return Ok(());
            }
            if row.state != "proposed" {
                return Err(ActionError::new(
                    409,
                    "approval_stale",
                    format!(
                        "approvals.decide: research observation {observation_id} is {} and can no \
                         longer be accepted",
                        row.state
                    ),
                ));
            }
            store::research_observation::apply_observation_accept_tx(
                &mut *tx,
                tenant,
                observation_id,
                record.approval.id,
                Some(approver),
            )
            .await
            .map_err(|error| observation_error(error, "approvals.decide"))?;
            Ok(())
        }
        GATE_OBSERVATION_SUPERSEDE if target.starts_with(OBSERVATION_TARGET_PREFIX) => {
            let Some(observation_id) = target_uuid(target, OBSERVATION_TARGET_PREFIX) else {
                return Ok(());
            };
            ensure_human_decision_tx(&mut *tx, tenant, record.approval.id, approver, gate).await?;
            let Some(successor_id) = meta_uuid(record, "successor_id") else {
                return Err(ActionError::new(
                    409,
                    "approval_stale",
                    "approvals.decide: the supersede gate names no successor observation",
                ));
            };
            store::research_observation::apply_observation_supersede_tx(
                &mut *tx,
                tenant,
                observation_id,
                successor_id,
                record.approval.id,
            )
            .await
            .map_err(|error| observation_error(error, "approvals.decide"))?;
            Ok(())
        }
        GATE_CLAIM_ACCEPT if target.starts_with(CLAIM_TARGET_PREFIX) => {
            let Some(claim_id) = target_uuid(target, CLAIM_TARGET_PREFIX) else {
                return Ok(());
            };
            ensure_human_decision_tx(&mut *tx, tenant, record.approval.id, approver, gate).await?;
            // Re-run the full pre-check at decide time: the seat or the pinned profile may have
            // changed since the gate was requested, and the ceiling is configuration.
            let check = match store::research_claim::claim_accept_check_tx(
                &mut *tx, tenant, claim_id,
            )
            .await
            {
                Ok(check) => check,
                Err(ResearchClaimStoreError::NotProposed(state)) if state == "accepted" => {
                    return Ok(());
                }
                Err(ResearchClaimStoreError::NotProposed(state)) => {
                    return Err(ActionError::new(
                        409,
                        "approval_stale",
                        format!(
                            "approvals.decide: research claim {claim_id} is {state} and can no \
                             longer be accepted"
                        ),
                    ));
                }
                Err(error) => return Err(claim_error(error, "approvals.decide")),
            };
            if let Some(state) = check.claim.interpretation_state.as_deref() {
                let floor = interpretation_rank(DEFAULT_INTERPRETATION_CEILING).unwrap_or(0);
                if interpretation_rank(state).unwrap_or(u8::MAX) > floor {
                    let holds = store::research_claim::approver_holds_interpretation_authority_tx(
                        &mut *tx, tenant, approver,
                    )
                    .await
                    .map_err(|error| claim_error(error, "approvals.decide"))?;
                    if !holds {
                        return Err(ActionError::new(
                            403,
                            "interpretation_authority_required",
                            format!(
                                "approvals.decide: an interpretation above {DEFAULT_INTERPRETATION_CEILING} \
                                 is accepted only by a seated holder of the legal-governance \
                                 interpretation authority"
                            ),
                        ));
                    }
                }
            }
            store::research_claim::apply_claim_accept_tx(
                &mut *tx,
                tenant,
                claim_id,
                record.approval.id,
                Some(approver),
            )
            .await
            .map_err(|error| claim_error(error, "approvals.decide"))?;
            Ok(())
        }
        GATE_CLAIM_SUPERSEDE if target.starts_with(CLAIM_TARGET_PREFIX) => {
            let Some(claim_id) = target_uuid(target, CLAIM_TARGET_PREFIX) else {
                return Ok(());
            };
            ensure_human_decision_tx(&mut *tx, tenant, record.approval.id, approver, gate).await?;
            let Some(successor_id) = meta_uuid(record, "successor_id") else {
                return Err(ActionError::new(
                    409,
                    "approval_stale",
                    "approvals.decide: the supersede gate names no successor claim",
                ));
            };
            store::research_claim::apply_claim_supersede_tx(
                &mut *tx,
                tenant,
                claim_id,
                successor_id,
                record.approval.id,
            )
            .await
            .map_err(|error| claim_error(error, "approvals.decide"))?;
            Ok(())
        }
        GATE_SCREENING_COMPLETE if target.starts_with(PROTOCOL_VERSION_TARGET_PREFIX) => {
            let Some(version_id) = target_uuid(target, PROTOCOL_VERSION_TARGET_PREFIX) else {
                return Ok(());
            };
            ensure_human_decision_tx(&mut *tx, tenant, record.approval.id, approver, gate).await?;
            store::research_screening::apply_screening_complete_tx(
                &mut *tx,
                tenant,
                version_id,
                record.approval.id,
                Some(approver),
            )
            .await
            .map_err(|error| screening_error(error, "approvals.decide"))?;
            Ok(())
        }
        GATE_OUTPUT_PUBLISH if target.starts_with(OUTPUT_TARGET_PREFIX) => {
            let Some(output_id) = target_uuid(target, OUTPUT_TARGET_PREFIX) else {
                return Ok(());
            };
            ensure_human_decision_tx(&mut *tx, tenant, record.approval.id, approver, gate).await?;
            // Re-run the publication preconditions at decide time: the pinned profile or the
            // sign-offs may have changed since the gate was opened, and a gate row forged
            // outside `research.output_publish` must not publish without them.
            let check =
                match store::research_output::publish_check_tx(&mut *tx, tenant, output_id).await {
                    Ok(check) => check,
                    Err(store::research_output::ResearchOutputStoreError::AlreadyPublished) => {
                        return Ok(());
                    }
                    Err(error) => return Err(output_error(error, "approvals.decide")),
                };
            let missing_signoffs = store::research_output::missing_output_signoffs_tx(
                &mut *tx,
                tenant,
                &check.row,
                &check.signoff_roles,
            )
            .await
            .map_err(|error| output_error(error, "approvals.decide"))?;
            if !missing_signoffs.is_empty() {
                return Err(ActionError::new(
                    409,
                    "research_signoff_missing",
                    format!(
                        "approvals.decide: the pinned profile requires the sign-off role(s) {} \
                         before publication (research.output_signoff)",
                        missing_signoffs.join(", ")
                    ),
                ));
            }
            if check.dual_control && record.approval.required_decisions < 2 {
                return Err(ActionError::new(
                    409,
                    "research_dual_control_required",
                    format!(
                        "approvals.decide: the pinned profile requires dual control (at least 2 \
                         decisions) to publish research output {output_id}"
                    ),
                ));
            }
            store::research_output::apply_output_publish_tx(
                &mut *tx,
                tenant,
                output_id,
                record.approval.id,
                Some(approver),
            )
            .await
            .map_err(|error| output_error(error, "approvals.decide"))?;
            Ok(())
        }
        GATE_OUTPUT_SIGNOFF if target.starts_with(OUTPUT_TARGET_PREFIX) => {
            ensure_human_decision_tx(&mut *tx, tenant, record.approval.id, approver, gate).await?;
            let role = record
                .meta
                .get("role")
                .and_then(Value::as_str)
                .unwrap_or_default();
            // R16-B: the pinned profile's `publication.role_authorities` binds each sign-off role
            // to the `position_authority.action` a seated decider must hold. A profile without
            // role_authorities keeps the kernel's legal-governance vacancy rule.
            let mut required_action: Option<String> = None;
            if let Some(output_id) = target_uuid(target, OUTPUT_TARGET_PREFIX)
                && let Some(row) =
                    store::research_output::output_get_tx(&mut *tx, tenant, output_id)
                        .await
                        .map_err(|error| output_error(error, "approvals.decide"))?
                && let Some(definition) =
                    store::research_output::output_profile_definition_tx(&mut *tx, tenant, &row)
                        .await
                        .map_err(|error| output_error(error, "approvals.decide"))?
            {
                required_action =
                    publication_role_authority(&definition, role, "approvals.decide")?;
            }
            if let Some(required_action) = required_action {
                let holds = approver_holds_action_authority_tx(
                    &mut *tx,
                    tenant,
                    approver,
                    &required_action,
                )
                .await?;
                if !holds {
                    if role == LEGAL_GOVERNANCE_SIGNOFF_ROLE {
                        return Err(ActionError::new(
                            409,
                            "position_vacant",
                            "the legal-governance seat is vacant; only a seated holder of \
                             research.interpretation_accept may sign off a legal-governance role",
                        ));
                    }
                    return Err(ActionError::new(
                        403,
                        "signoff_authority_required",
                        format!(
                            "approvals.decide: sign-off role {role:?} may be decided only by a \
                             seated holder of {required_action}"
                        ),
                    ));
                }
            } else if role == LEGAL_GOVERNANCE_SIGNOFF_ROLE {
                // The legal-governance sign-off stays behind the vacant seat: only a seated
                // holder of `research.interpretation_accept` may decide it.
                let holds = store::research_claim::approver_holds_interpretation_authority_tx(
                    &mut *tx, tenant, approver,
                )
                .await
                .map_err(|error| claim_error(error, "approvals.decide"))?;
                if !holds {
                    return Err(ActionError::new(
                        409,
                        "position_vacant",
                        "the legal-governance seat is vacant; only a seated holder of \
                         research.interpretation_accept may sign off a legal-governance role",
                    ));
                }
            }
            Ok(())
        }
        GATE_EXTRACTION_ACCEPT if target.starts_with(EXTRACTION_TARGET_PREFIX) => {
            let Some(proposal_id) = target_uuid(target, EXTRACTION_TARGET_PREFIX) else {
                return Ok(());
            };
            ensure_human_decision_tx(&mut *tx, tenant, record.approval.id, approver, gate).await?;
            let proposal =
                store::research_tooling::extraction_proposal_get_tx(&mut *tx, tenant, proposal_id)
                    .await
                    .map_err(|error| tooling_error(error, "approvals.decide"))?;
            let decision = record
                .meta
                .get("decision")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if !ACCEPTANCE_DECISIONS.contains(&decision) {
                return Err(ActionError::new(
                    409,
                    "approval_stale",
                    "approvals.decide: the extraction-acceptance gate names no accepted or rejected decision",
                ));
            }
            // R20-P: seated authority enforced at decide time.
            let holds = approver_holds_action_authority_tx(
                &mut *tx,
                tenant,
                approver,
                EXTRACTION_ACCEPT_AUTHORITY,
            )
            .await?;
            if !holds {
                return Err(ActionError::new(
                    403,
                    "acceptance_authority_required",
                    format!(
                        "approvals.decide: extraction proposal {proposal_id} may be decided only by a seated holder of \
                         {EXTRACTION_ACCEPT_AUTHORITY} (project {})",
                        proposal.project_id
                    ),
                ));
            }
            let note = record
                .meta
                .get("note")
                .and_then(Value::as_str)
                .unwrap_or_default();
            store::research_tooling::extraction_acceptance_record_tx(
                &mut *tx,
                tenant,
                proposal_id,
                decision,
                record.approval.id,
                note,
                Some(approver),
            )
            .await
            .map_err(|error| tooling_error(error, "approvals.decide"))?;
            Ok(())
        }
        GATE_APPRAISAL_JUDGE if target.starts_with(APPRAISAL_TARGET_PREFIX) => {
            let Some(draft_id) = target_uuid(target, APPRAISAL_TARGET_PREFIX) else {
                return Ok(());
            };
            ensure_human_decision_tx(&mut *tx, tenant, record.approval.id, approver, gate).await?;
            let draft = store::research_tooling::appraisal_draft_get_tx(&mut *tx, tenant, draft_id)
                .await
                .map_err(|error| tooling_error(error, "approvals.decide"))?;
            let decision = record
                .meta
                .get("decision")
                .and_then(Value::as_str)
                .unwrap_or_default();
            if !ACCEPTANCE_DECISIONS.contains(&decision) {
                return Err(ActionError::new(
                    409,
                    "approval_stale",
                    "approvals.decide: the appraisal-judgement gate names no accepted or rejected decision",
                ));
            }
            let holds = approver_holds_action_authority_tx(
                &mut *tx,
                tenant,
                approver,
                APPRAISAL_JUDGE_AUTHORITY,
            )
            .await?;
            if !holds {
                return Err(ActionError::new(
                    403,
                    "acceptance_authority_required",
                    format!(
                        "approvals.decide: appraisal draft {draft_id} may be judged only by a seated holder of \
                         {APPRAISAL_JUDGE_AUTHORITY} (project {})",
                        draft.project_id
                    ),
                ));
            }
            let note = record
                .meta
                .get("note")
                .and_then(Value::as_str)
                .unwrap_or_default();
            store::research_tooling::appraisal_judgement_record_tx(
                &mut *tx,
                tenant,
                draft_id,
                decision,
                record.approval.id,
                note,
                Some(approver),
            )
            .await
            .map_err(|error| tooling_error(error, "approvals.decide"))?;
            Ok(())
        }
        _ => Ok(()),
    }
}

/// The uuid named after a `meta.target` prefix, when the target is well-formed.
fn target_uuid(target: &str, prefix: &str) -> Option<Uuid> {
    target
        .strip_prefix(prefix)
        .and_then(|raw| Uuid::parse_str(raw).ok())
}

/// One uuid carried in the approval's `meta` under `key`.
fn meta_uuid(record: &store::approval::ApprovalRecord, key: &str) -> Option<Uuid> {
    record
        .meta
        .get(key)
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
}

/// Defence in depth: the deciding approver must be a recorded human approve decision.
async fn ensure_human_decision_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    approver: Uuid,
    gate: &str,
) -> Result<(), ActionError> {
    let kind: Option<String> = sqlx::query_scalar(
        "SELECT decided_by_kind
           FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2 AND approver_id = $3
            AND decision = 'approve'",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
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
    Ok(())
}

// ═════════════════════════════════════════════════════════════════════════════════════════
// R3 — evidence spine: evidence, observation, claim and trace
// ═════════════════════════════════════════════════════════════════════════════════════════

// ── R3 views ─────────────────────────────────────────────────────────────────────────────

/// One evidence location as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EvidenceOut {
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
    /// The human-readable locator.
    pub locator: String,
    /// The typed selector object.
    pub selector: Value,
    /// The quoted text.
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

/// One typed observation as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ObservationOut {
    /// Row id.
    pub id: Uuid,
    /// The protocol version the observation was extracted under, when anchored to one.
    pub protocol_version_id: Option<Uuid>,
    /// The evidence location the observation came from.
    pub evidence_id: Uuid,
    /// The subject the observation is about.
    pub subject: String,
    /// The field name the value is recorded under.
    pub field: String,
    /// The extracted value.
    pub value: Value,
    /// SHA-256 of the canonical observation content.
    pub content_hash: String,
    /// `proposed | accepted | rejected | superseded`.
    pub state: String,
    /// Who proposed the observation.
    pub proposed_by: Option<Uuid>,
    /// `user | agent | service`.
    pub proposed_by_kind: String,
    /// Who accepted the observation.
    pub accepted_by: Option<Uuid>,
    /// When the acceptance was applied.
    pub accepted_at: Option<DateTime<Utc>>,
    /// The approval row that accepted the observation.
    pub approval_id: Option<Uuid>,
    /// Who rejected the observation.
    pub rejected_by: Option<Uuid>,
    /// When the observation was rejected.
    pub rejected_at: Option<DateTime<Utc>>,
    /// Why the observation was rejected.
    pub rejection_reason: String,
    /// The prior observation this row corrects, when recorded at proposal.
    pub supersedes_id: Option<Uuid>,
    /// The accepted observation that supersedes this row, once the supersede gate is approved.
    pub superseded_by: Option<Uuid>,
    /// When the supersession was applied.
    pub superseded_at: Option<DateTime<Utc>>,
    /// The approval row that approved the supersession.
    pub supersede_approval_id: Option<Uuid>,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
    /// Start of the valid-time interval (`R20-N`).
    pub valid_from: DateTime<Utc>,
    /// End of the valid-time interval, when closed (`R20-N`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<DateTime<Utc>>,
    /// Start of the knowledge-time interval (`R20-N`).
    pub known_from: DateTime<Utc>,
    /// End of the knowledge-time interval, when closed (`R20-N`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub known_to: Option<DateTime<Utc>>,
}

/// One typed claim as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimOut {
    /// Row id.
    pub id: Uuid,
    /// The protocol version the claim was made under, when anchored to one.
    pub protocol_version_id: Option<Uuid>,
    /// `finding | recommendation | interpretation | mapping | hypothesis`.
    pub kind: String,
    /// The claim's statement.
    pub statement: String,
    /// `evidence | expert_assertion`.
    pub assertion_basis: String,
    /// The expert basis when `assertion_basis = 'expert_assertion'`.
    pub basis_text: String,
    /// `machine_proposed | non_authoritative_summary | authoritative | NULL`.
    pub interpretation_state: Option<String>,
    /// SHA-256 of the canonical claim content.
    pub content_hash: String,
    /// `proposed | accepted | rejected | superseded`.
    pub state: String,
    /// Who proposed the claim.
    pub proposed_by: Option<Uuid>,
    /// `user | agent | service`.
    pub proposed_by_kind: String,
    /// Who accepted the claim.
    pub accepted_by: Option<Uuid>,
    /// When the acceptance was applied.
    pub accepted_at: Option<DateTime<Utc>>,
    /// The approval row that accepted the claim.
    pub approval_id: Option<Uuid>,
    /// Who rejected the claim.
    pub rejected_by: Option<Uuid>,
    /// When the claim was rejected.
    pub rejected_at: Option<DateTime<Utc>>,
    /// Why the claim was rejected.
    pub rejection_reason: String,
    /// The prior claim this row corrects, when recorded at proposal.
    pub supersedes_id: Option<Uuid>,
    /// The accepted claim that supersedes this row, once the supersede gate is approved.
    pub superseded_by: Option<Uuid>,
    /// When the supersession was applied.
    pub superseded_at: Option<DateTime<Utc>>,
    /// The approval row that approved the supersession.
    pub supersede_approval_id: Option<Uuid>,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
    /// Start of the valid-time interval (`R20-N`).
    pub valid_from: DateTime<Utc>,
    /// End of the valid-time interval, when closed (`R20-N`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<DateTime<Utc>>,
    /// Start of the knowledge-time interval (`R20-N`).
    pub known_from: DateTime<Utc>,
    /// End of the knowledge-time interval, when closed (`R20-N`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub known_to: Option<DateTime<Utc>>,
}

/// One claim -> evidence link.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimEvidenceLinkOut {
    /// Row id.
    pub id: Uuid,
    /// The claim the link attaches to.
    pub claim_id: Uuid,
    /// The evidence location the claim cites.
    pub evidence_id: Uuid,
    /// `supports | refutes | context`.
    pub relation: String,
    /// The linker's note.
    pub note: String,
    /// Who linked the evidence.
    pub created_by: Option<Uuid>,
    /// Link instant.
    pub created_at: DateTime<Utc>,
}

/// The pending (or already pending) research gate an accept/supersede action opened.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GateOut {
    /// The approval row to decide.
    pub approval_id: Uuid,
    /// The gate name.
    pub gate: String,
    /// The gate's `meta.target`.
    pub target: String,
    /// The approval status (`pending`).
    pub status: String,
}

/// How one evidence row resolves against its target today.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EvidenceResolutionOut {
    /// The document's content hash, when the evidence names a document.
    pub document_hash: Option<String>,
    /// The research source record's canonical hash, when it names one.
    pub research_source_hash: Option<String>,
    /// The hash the target resolves to now.
    pub resolved_hash: Option<String>,
    /// True when the resolved hash still equals the hash pinned at capture.
    pub resolves: bool,
}

/// One evidence link in a claim trace, with its resolution.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TraceEvidenceOut {
    /// The link row id.
    pub link_id: Uuid,
    /// `supports | refutes | context`.
    pub relation: String,
    /// The linker's note.
    pub note: String,
    /// The evidence location.
    pub evidence: EvidenceOut,
    /// How the evidence resolves against its target now.
    pub resolution: EvidenceResolutionOut,
}

/// A claim reference in the reverse half of a trace.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimRefOut {
    /// Row id.
    pub id: Uuid,
    /// The claim kind.
    pub kind: String,
    /// The claim state.
    pub state: String,
    /// The claim statement.
    pub statement: String,
}

/// `research.claim_trace` output: claim -> evidence -> target -> hash, and the reverse claims.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimTraceOut {
    /// The claim.
    pub claim: ClaimOut,
    /// True when the claim has at least one evidence link and every link still resolves.
    pub resolvable: bool,
    /// The evidence chain.
    pub evidence: Vec<TraceEvidenceOut>,
    /// Other claims citing any of the same evidence rows.
    pub cited_by: Vec<ClaimRefOut>,
}

/// `research.evidence_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EvidenceListOut {
    /// The evidence rows, newest first.
    pub evidence: Vec<EvidenceOut>,
}

/// `research.observation_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ObservationListOut {
    /// The observations, newest first.
    pub observations: Vec<ObservationOut>,
}

/// `research.claim_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClaimListOut {
    /// The claims, newest first.
    pub claims: Vec<ClaimOut>,
}

// ── R3 inputs ────────────────────────────────────────────────────────────────────────────

/// `research.evidence_capture` input — name at least one target and a locator.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvidenceCaptureIn {
    /// The bibliographic research source the evidence names, if any.
    #[serde(default)]
    pub research_source_id: Option<Uuid>,
    /// The immutable document the evidence names, if any.
    #[serde(default)]
    pub document_id: Option<Uuid>,
    /// The conveyor knowledge source the evidence names, if any.
    #[serde(default)]
    pub source_id: Option<Uuid>,
    /// The `source_passage` the evidence names, if any.
    #[serde(default)]
    pub passage_id: Option<Uuid>,
    /// The human-readable locator (page, section, line, ...).
    #[serde(default)]
    pub locator: Option<String>,
    /// The typed selector object (char range, page, section, ...).
    #[serde(default)]
    pub selector: Option<Value>,
    /// The quoted text.
    #[serde(default)]
    pub quote: Option<String>,
    /// The rights object when no research source is linked (a linked source's rights win).
    #[serde(default)]
    pub rights: Option<Value>,
    /// Free metadata (a JSON object).
    #[serde(default)]
    pub meta: Option<Value>,
    /// The content language tag (e.g. `pl`, `en-GB`); recorded in `meta.language`.
    #[serde(default)]
    pub language: Option<String>,
    /// The translation status (`original | machine_translated | human_translated | reviewed`);
    /// recorded in `meta.translation_status`.
    #[serde(default)]
    pub translation_status: Option<String>,
    /// The protocol version whose project's pinned profile frames the capture's language
    /// vocabulary and rights defaults, when named (`R16-B`).
    #[serde(default)]
    pub protocol_version_id: Option<Uuid>,
    /// The project whose pinned profile frames the capture's language vocabulary and rights
    /// defaults, when named (`R16-B`).
    #[serde(default)]
    pub project_id: Option<Uuid>,
}

/// `research.evidence_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvidenceGetIn {
    /// The evidence row id.
    pub evidence_id: Uuid,
}

/// `research.evidence_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvidenceListIn {
    /// Narrow to one bibliographic source.
    #[serde(default)]
    pub research_source_id: Option<Uuid>,
    /// Narrow to one document.
    #[serde(default)]
    pub document_id: Option<Uuid>,
    /// Maximum rows (1–200, default 50).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.observation_propose` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObservationProposeIn {
    /// The protocol version to anchor the observation to, if any.
    #[serde(default)]
    pub protocol_version_id: Option<Uuid>,
    /// The evidence location the observation came from.
    pub evidence_id: Uuid,
    /// The subject the observation is about.
    pub subject: String,
    /// The field name the value is recorded under.
    pub field: String,
    /// The extracted value.
    pub value: Value,
    /// The prior observation this row corrects, if any.
    #[serde(default)]
    pub supersedes_id: Option<Uuid>,
    /// Free metadata (a JSON object).
    #[serde(default)]
    pub meta: Option<Value>,
    /// Start of the valid-time interval (RFC3339; default now) (`R20-N`).
    #[serde(default)]
    pub valid_from: Option<String>,
    /// End of the valid-time interval (RFC3339; open-ended when absent) (`R20-N`).
    #[serde(default)]
    pub valid_to: Option<String>,
    /// Start of the knowledge-time interval (RFC3339; default now) (`R20-N`).
    #[serde(default)]
    pub known_from: Option<String>,
    /// End of the knowledge-time interval (RFC3339; open-ended when absent) (`R20-N`).
    #[serde(default)]
    pub known_to: Option<String>,
}

/// `research.observation_accept` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObservationAcceptIn {
    /// The proposed observation to accept (through the `research.observation.accept` gate).
    pub observation_id: Uuid,
}

/// `research.observation_reject` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObservationRejectIn {
    /// The proposed observation to reject.
    pub observation_id: Uuid,
    /// Why the observation is rejected.
    #[serde(default)]
    pub reason: Option<String>,
}

/// `research.observation_supersede` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObservationSupersedeIn {
    /// The accepted observation to supersede.
    pub observation_id: Uuid,
    /// The accepted replacement observation.
    pub successor_id: Uuid,
    /// Why the correction supersedes the row.
    #[serde(default)]
    pub reason: Option<String>,
}

/// `research.observation_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObservationListIn {
    /// Narrow to one protocol version.
    #[serde(default)]
    pub protocol_version_id: Option<Uuid>,
    /// Narrow to one evidence row.
    #[serde(default)]
    pub evidence_id: Option<Uuid>,
    /// Narrow to one state (`proposed | accepted | rejected | superseded`).
    #[serde(default)]
    pub state: Option<String>,
    /// Transaction-time `as_of` (RFC3339): only rows whose knowledge window contains it
    /// (`R20-N`).
    #[serde(default)]
    pub as_of: Option<String>,
    /// Valid-time `valid_at` (RFC3339): only rows whose valid window contains it (`R20-N`).
    #[serde(default)]
    pub valid_at: Option<String>,
    /// Maximum rows (1–200, default 50).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.claim_propose` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClaimProposeIn {
    /// The protocol version to anchor the claim to, if any.
    #[serde(default)]
    pub protocol_version_id: Option<Uuid>,
    /// `finding | recommendation | interpretation | mapping | hypothesis`.
    pub kind: String,
    /// The claim's statement.
    pub statement: String,
    /// `evidence | expert_assertion` (default `evidence`).
    #[serde(default)]
    pub assertion_basis: Option<String>,
    /// The expert basis when `assertion_basis = 'expert_assertion'`.
    #[serde(default)]
    pub basis_text: Option<String>,
    /// `machine_proposed | non_authoritative_summary | authoritative`; required for an
    /// interpretation claim (default `machine_proposed`).
    #[serde(default)]
    pub interpretation_state: Option<String>,
    /// The prior claim this row corrects, if any.
    #[serde(default)]
    pub supersedes_id: Option<Uuid>,
    /// Free metadata (a JSON object).
    #[serde(default)]
    pub meta: Option<Value>,
    /// The content language tag (e.g. `pl`, `en-GB`); must be one of the pinned profile's
    /// `languages` when it declares them, and is recorded in `meta.language`.
    #[serde(default)]
    pub language: Option<String>,
    /// The translation status (`original | machine_translated | human_translated | reviewed`);
    /// recorded in `meta.translation_status`.
    #[serde(default)]
    pub translation_status: Option<String>,
    /// Start of the valid-time interval (RFC3339; default now) (`R20-N`).
    #[serde(default)]
    pub valid_from: Option<String>,
    /// End of the valid-time interval (RFC3339; open-ended when absent) (`R20-N`).
    #[serde(default)]
    pub valid_to: Option<String>,
    /// Start of the knowledge-time interval (RFC3339; default now) (`R20-N`).
    #[serde(default)]
    pub known_from: Option<String>,
    /// End of the knowledge-time interval (RFC3339; open-ended when absent) (`R20-N`).
    #[serde(default)]
    pub known_to: Option<String>,
}

/// `research.claim_link_evidence` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClaimLinkEvidenceIn {
    /// The proposed claim to link the evidence to.
    pub claim_id: Uuid,
    /// The evidence location to cite.
    pub evidence_id: Uuid,
    /// `supports | refutes | context` (default `supports`).
    #[serde(default)]
    pub relation: Option<String>,
    /// The linker's note.
    #[serde(default)]
    pub note: Option<String>,
}

/// `research.claim_accept` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClaimAcceptIn {
    /// The proposed claim to accept (through the `research.claim.accept` gate).
    pub claim_id: Uuid,
}

/// `research.claim_reject` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClaimRejectIn {
    /// The proposed claim to reject.
    pub claim_id: Uuid,
    /// Why the claim is rejected.
    #[serde(default)]
    pub reason: Option<String>,
}

/// `research.claim_supersede` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClaimSupersedeIn {
    /// The accepted claim to supersede.
    pub claim_id: Uuid,
    /// The accepted replacement claim.
    pub successor_id: Uuid,
    /// Why the correction supersedes the row.
    #[serde(default)]
    pub reason: Option<String>,
}

/// `research.claim_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClaimListIn {
    /// Narrow to one protocol version.
    #[serde(default)]
    pub protocol_version_id: Option<Uuid>,
    /// Narrow to one state (`proposed | accepted | rejected | superseded`).
    #[serde(default)]
    pub state: Option<String>,
    /// Narrow to one kind.
    #[serde(default)]
    pub kind: Option<String>,
    /// Transaction-time `as_of` (RFC3339): only rows whose knowledge window contains it
    /// (`R20-N`).
    #[serde(default)]
    pub as_of: Option<String>,
    /// Valid-time `valid_at` (RFC3339): only rows whose valid window contains it (`R20-N`).
    #[serde(default)]
    pub valid_at: Option<String>,
    /// Maximum rows (1–200, default 50).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.claim_trace` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClaimTraceIn {
    /// The claim to trace.
    pub claim_id: Uuid,
}

// ── R3 mapping ───────────────────────────────────────────────────────────────────────────

fn evidence_error(error: ResearchEvidenceStoreError, action: &str) -> ActionError {
    match error {
        ResearchEvidenceStoreError::Database(error) => store_error(error, action),
        ResearchEvidenceStoreError::NotFound(what) => {
            ActionError::resource_not_found(&format!("such {what}"))
        }
        ResearchEvidenceStoreError::Invalid(detail) => invalid("evidence", "invalid_value", detail),
        ResearchEvidenceStoreError::DocumentWithoutHash => ActionError::new(
            422,
            "evidence_document_without_hash",
            "the named document has no content hash to pin",
        ),
    }
}

fn observation_error(error: ResearchObservationStoreError, action: &str) -> ActionError {
    match error {
        ResearchObservationStoreError::Database(error) => store_error(error, action),
        ResearchObservationStoreError::NotFound(what) => {
            ActionError::resource_not_found(&format!("such {what}"))
        }
        ResearchObservationStoreError::Invalid(detail) => {
            invalid("observation", "invalid_value", detail)
        }
        ResearchObservationStoreError::NotProposed(state) => ActionError::new(
            409,
            "observation_not_proposed",
            format!("only a proposed observation can move; it is {state}"),
        ),
        ResearchObservationStoreError::SupersedeRequiresAccepted { role, state } => {
            ActionError::new(
                409,
                "observation_supersede_requires_accepted",
                format!("the {role} observation is {state}, not accepted"),
            )
        }
        ResearchObservationStoreError::SupersedeSameRow => ActionError::new(
            422,
            "observation_supersede_same_row",
            "the successor must differ from the superseded observation",
        ),
    }
}

fn claim_error(error: ResearchClaimStoreError, action: &str) -> ActionError {
    match error {
        ResearchClaimStoreError::Database(error) => store_error(error, action),
        ResearchClaimStoreError::NotFound(what) => {
            ActionError::resource_not_found(&format!("such {what}"))
        }
        ResearchClaimStoreError::Invalid(detail) => invalid("claim", "invalid_value", detail),
        ResearchClaimStoreError::NotProposed(state) => ActionError::new(
            409,
            "claim_not_proposed",
            format!("only a proposed claim can move; it is {state}"),
        ),
        ResearchClaimStoreError::WithoutEvidence => ActionError::new(
            422,
            "claim_without_evidence",
            "a claim with assertion_basis evidence links at least one evidence row",
        ),
        ResearchClaimStoreError::AboveCeiling {
            state,
            ceiling,
            seat_vacant,
        } => ActionError::new(
            409,
            "interpretation_ceiling",
            format!(
                "interpretation_state {state} is above the effective ceiling {ceiling}{}",
                if seat_vacant {
                    " (the legal-governance seat is vacant)"
                } else {
                    ""
                }
            ),
        ),
        ResearchClaimStoreError::EvidenceFrozen(state) => ActionError::new(
            409,
            "claim_evidence_frozen",
            format!(
                "the claim is {state}; its evidence set is frozen — a correction is a superseding \
                 claim"
            ),
        ),
        ResearchClaimStoreError::SupersedeRequiresAccepted { role, state } => ActionError::new(
            409,
            "claim_supersede_requires_accepted",
            format!("the {role} claim is {state}, not accepted"),
        ),
        ResearchClaimStoreError::SupersedeSameRow => ActionError::new(
            422,
            "claim_supersede_same_row",
            "the successor must differ from the superseded claim",
        ),
        ResearchClaimStoreError::UnresolvedEvidence(detail) => {
            ActionError::new(422, "claim_unresolved_evidence", detail)
        }
    }
}

fn evidence_view(row: &ResearchEvidenceRow) -> EvidenceOut {
    EvidenceOut {
        id: row.id,
        research_source_id: row.research_source_id,
        document_id: row.document_id,
        source_id: row.source_id,
        passage_id: row.passage_id,
        locator: row.locator.clone(),
        selector: row.selector.clone(),
        quote: row.quote.clone(),
        content_hash: row.content_hash.clone(),
        rights: row.rights.clone(),
        meta: row.meta.clone(),
        captured_by: row.captured_by,
        created_at: row.created_at,
    }
}

fn resolution_view(resolution: &EvidenceResolution) -> EvidenceResolutionOut {
    EvidenceResolutionOut {
        document_hash: resolution.document_hash.clone(),
        research_source_hash: resolution.research_source_hash.clone(),
        resolved_hash: resolution.resolved_hash.clone(),
        resolves: resolution.resolves,
    }
}

fn observation_view(row: &ResearchObservationRow) -> ObservationOut {
    ObservationOut {
        id: row.id,
        protocol_version_id: row.protocol_version_id,
        evidence_id: row.evidence_id,
        subject: row.subject.clone(),
        field: row.field.clone(),
        value: row.value.clone(),
        content_hash: row.content_hash.clone(),
        state: row.state.clone(),
        proposed_by: row.proposed_by,
        proposed_by_kind: row.proposed_by_kind.clone(),
        accepted_by: row.accepted_by,
        accepted_at: row.accepted_at,
        approval_id: row.approval_id,
        rejected_by: row.rejected_by,
        rejected_at: row.rejected_at,
        rejection_reason: row.rejection_reason.clone(),
        supersedes_id: row.supersedes_id,
        superseded_by: row.superseded_by,
        superseded_at: row.superseded_at,
        supersede_approval_id: row.supersede_approval_id,
        meta: row.meta.clone(),
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
        valid_from: row.valid_from,
        valid_to: row.valid_to,
        known_from: row.known_from,
        known_to: row.known_to,
    }
}

fn claim_view(row: &ResearchClaimRow) -> ClaimOut {
    ClaimOut {
        id: row.id,
        protocol_version_id: row.protocol_version_id,
        kind: row.kind.clone(),
        statement: row.statement.clone(),
        assertion_basis: row.assertion_basis.clone(),
        basis_text: row.basis_text.clone(),
        interpretation_state: row.interpretation_state.clone(),
        content_hash: row.content_hash.clone(),
        state: row.state.clone(),
        proposed_by: row.proposed_by,
        proposed_by_kind: row.proposed_by_kind.clone(),
        accepted_by: row.accepted_by,
        accepted_at: row.accepted_at,
        approval_id: row.approval_id,
        rejected_by: row.rejected_by,
        rejected_at: row.rejected_at,
        rejection_reason: row.rejection_reason.clone(),
        supersedes_id: row.supersedes_id,
        superseded_by: row.superseded_by,
        superseded_at: row.superseded_at,
        supersede_approval_id: row.supersede_approval_id,
        meta: row.meta.clone(),
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
        valid_from: row.valid_from,
        valid_to: row.valid_to,
        known_from: row.known_from,
        known_to: row.known_to,
    }
}

fn claim_link_view(row: &ResearchClaimEvidenceRow) -> ClaimEvidenceLinkOut {
    ClaimEvidenceLinkOut {
        id: row.id,
        claim_id: row.claim_id,
        evidence_id: row.evidence_id,
        relation: row.relation.clone(),
        note: row.note.clone(),
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

fn claim_ref_view(row: &ResearchClaimRef) -> ClaimRefOut {
    ClaimRefOut {
        id: row.id,
        kind: row.kind.clone(),
        state: row.state.clone(),
        statement: row.statement.clone(),
    }
}

/// The `proposed_by_kind` recorded for a caller: `user`, `agent` or `service`.
fn proposed_kind(actor_kind: &str) -> String {
    match actor_kind {
        "user" | "agent" | "service" => actor_kind.to_owned(),
        _ => "agent".to_owned(),
    }
}

/// A typed rights refusal (`409 rights_denied`): the content's rights snapshot refuses the
/// requested display or export (README §4.1 principle 6).
fn rights_denied(detail: impl Into<String>) -> ActionError {
    ActionError::new(409, "rights_denied", detail)
}

/// Validate the legal-vocabulary fields (`jurisdiction`, `authority_type`) against the pinned
/// profile's `terminology_bindings.jurisdictions` / `terminology_bindings.authority_types` when
/// the profile declares them (R15-D). An absent value is not checked; an empty value or a
/// value outside a declared non-empty vocabulary is refused with `422 invalid_value`.
fn validate_jurisdiction_and_authority(
    definition: Option<&Value>,
    jurisdiction: Option<&str>,
    authority_type: Option<&str>,
) -> Result<(), ActionError> {
    let bindings = definition.and_then(|definition| definition.get("terminology_bindings"));
    for (field, value, key) in [
        ("jurisdiction", jurisdiction, "jurisdictions"),
        ("authority_type", authority_type, "authority_types"),
    ] {
        let Some(raw) = value else {
            continue;
        };
        let value = raw.trim();
        if value.is_empty() {
            return Err(invalid(field, "required", "must not be empty"));
        }
        let vocabulary: Vec<&str> = bindings
            .and_then(|bindings| bindings.get(key))
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        if !vocabulary.is_empty()
            && !vocabulary
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(value))
        {
            return Err(invalid(
                field,
                "invalid_value",
                format!(
                    "{field} must be one of the pinned profile's terminology_bindings.{key}: {}",
                    vocabulary.join(", ")
                ),
            ));
        }
    }
    Ok(())
}

/// Validate and record the bilingual review fields (R15-C) in a row's metadata: `meta.language`
/// is a language tag (2–16 ASCII letters and `-`/`_`, lowercased) and must sit in the pinned
/// profile's `languages` vocabulary when one is declared; `meta.translation_status` is one of
/// [`store::research_evidence::TRANSLATION_STATUSES`].
fn validate_bilingual_fields(
    meta: &mut Value,
    language: Option<&str>,
    translation_status: Option<&str>,
    allowed_languages: &[String],
) -> Result<(), ActionError> {
    if let Some(raw) = language {
        let tag = raw.trim().to_ascii_lowercase();
        let valid_format = (2..=16).contains(&tag.len())
            && tag
                .chars()
                .all(|ch| ch.is_ascii_alphabetic() || ch == '-' || ch == '_')
            && !tag.starts_with('-')
            && !tag.starts_with('_')
            && !tag.ends_with('-')
            && !tag.ends_with('_');
        if !valid_format {
            return Err(invalid(
                "language",
                "invalid_value",
                "language must be a language tag such as pl or en-GB",
            ));
        }
        if !allowed_languages.is_empty()
            && !allowed_languages
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(&tag))
        {
            return Err(invalid(
                "language",
                "invalid_value",
                format!(
                    "language must be one of the pinned profile's languages: {}",
                    allowed_languages.join(", ")
                ),
            ));
        }
        if let Some(map) = meta.as_object_mut() {
            map.insert("language".to_owned(), json!(tag));
        }
    }
    if let Some(raw) = translation_status {
        let status = raw.trim();
        if !store::research_evidence::TRANSLATION_STATUSES.contains(&status) {
            return Err(invalid(
                "translation_status",
                "invalid_value",
                format!(
                    "translation_status is one of {}",
                    store::research_evidence::TRANSLATION_STATUSES.join(", ")
                ),
            ));
        }
        if let Some(map) = meta.as_object_mut() {
            map.insert("translation_status".to_owned(), json!(status));
        }
    }
    Ok(())
}

/// The project a protocol version anchors to, for the gate's `project_id`.
async fn protocol_project_id_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Option<Uuid>,
    action: &str,
) -> Result<Option<Uuid>, ActionError> {
    let Some(version_id) = protocol_version_id else {
        return Ok(None);
    };
    let version = store::research_protocol::protocol_version_get_tx(&mut *tx, tenant, version_id)
        .await
        .map_err(|error| protocol_error(error, action))?;
    let protocol = store::research_protocol::protocol_get_tx(&mut *tx, tenant, version.protocol_id)
        .await
        .map_err(|error| protocol_error(error, action))?;
    Ok(protocol.project_id)
}

/// Open (or return the pending) research gate on one target.
///
/// One pending gate per `(gate, target)`: a repeated request returns the gate already open
/// rather than duplicating it. The tenant's gate-policy row is the quorum floor (default 1).
async fn open_research_gate_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    gate: &'static str,
    target: String,
    project_id: Option<Uuid>,
    meta: Value,
    action: &str,
) -> Result<GateOut, ActionError> {
    let pending: Vec<(Uuid, Option<String>)> = sqlx::query_as(
        "SELECT id, meta->>'successor_id' FROM approval
          WHERE tenant_id = $1 AND gate = $2 AND status = 'pending'
            AND meta->>'target' = $3
          ORDER BY created_at",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(gate)
    .bind(&target)
    .fetch_all(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let successor = |meta: &Value| -> Option<String> {
        meta.get("successor_id")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
            .map(str::to_owned)
    };
    let requested_successor = successor(&meta);
    for (approval_id, pending_successor) in &pending {
        let pending_successor = pending_successor
            .as_deref()
            .map(str::trim)
            .filter(|raw| !raw.is_empty());
        if pending_successor == requested_successor.as_deref() {
            return Ok(GateOut {
                approval_id: *approval_id,
                gate: gate.to_owned(),
                target,
                status: "pending".to_owned(),
            });
        }
    }
    if let Some((existing_id, existing_successor)) = pending.first() {
        // A pending gate exists for this target but names a different successor: returning it
        // would decide the wrong supersession, so the new request is a typed conflict.
        return Err(ActionError::new(
            409,
            "approval_pending_conflict",
            format!(
                "{action}: a pending {gate} gate {existing_id} already exists for {target} with \
                 successor {}",
                existing_successor.as_deref().unwrap_or("none")
            ),
        ));
    }
    let required_decisions = match store::approval_policy::get(&mut *tx, ctx.tenant, gate).await {
        Ok(Some(policy)) => policy.required_decisions,
        Ok(None) => 1,
        Err(error) => {
            tracing::error!(%error, action, gate, "research: read the gate policy");
            return Err(ActionError::internal());
        }
    };
    let new = store::approval::NewApproval {
        project_id,
        gate: gate.to_owned(),
        kind: "gate".to_owned(),
        required_decisions,
        requested_by: Some(ctx.actor_id),
        meta,
        ..store::approval::NewApproval::new(gate, "gate")
    };
    let approval = store::approval::insert_approval_tx(&mut *tx, ctx.tenant, &new)
        .await
        .map_err(|error| approval_error(error, action))?;
    Ok(GateOut {
        approval_id: approval.id,
        gate: gate.to_owned(),
        target,
        status: approval.status.as_str().to_owned(),
    })
}

// ── research.evidence_* ──────────────────────────────────────────────────────────────────

/// Capture one evidence location — the exact, hash-pinned locator a claim resolves to.
#[crate::action(
    name = "research.evidence_capture",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_evidence_capture(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EvidenceCaptureIn,
) -> Result<HandlerOutput<EvidenceOut>, ActionError> {
    let action = "research.evidence_capture";
    let selector = json_object_or_empty(input.selector, "selector")?;
    let caller_rights = match input.rights.as_ref() {
        Some(value) => {
            if !value.is_object() {
                return Err(invalid("rights", "invalid_value", "must be a JSON object"));
            }
            Some(value.clone())
        }
        None => None,
    };
    // R16-B: when the capture names a protocol version or a project, the pinned profile's
    // `languages` and `rights` defaults frame it. Explicit caller rights are never overridden.
    let context_project = match (input.protocol_version_id, input.project_id) {
        (Some(version_id), project_id) => {
            let resolved =
                protocol_project_id_tx(&mut *tx, ctx.tenant, Some(version_id), action).await?;
            if let (Some(project_id), Some(resolved)) = (project_id, resolved)
                && project_id != resolved
            {
                return Err(invalid(
                    "project_id",
                    "invalid_value",
                    "the project is not the protocol version's project",
                ));
            }
            resolved.or(project_id)
        }
        (None, project_id) => project_id,
    };
    // With no explicit context, the pinned profile is still resolvable through the captured
    // document's project (directly or via the linked research source's document).
    let context_project = if context_project.is_some() {
        context_project
    } else {
        let document_id = match input.document_id {
            Some(document_id) => Some(document_id),
            None => match input.research_source_id {
                Some(source_id) => {
                    let source =
                        store::research_source::source_get_tx(&mut *tx, ctx.tenant, source_id)
                            .await
                            .map_err(|error| source_error(error, action))?;
                    source.document_id
                }
                None => None,
            },
        };
        match document_id {
            Some(document_id) => sqlx::query_scalar::<_, Option<Uuid>>(
                "SELECT project_id FROM document WHERE tenant_id = $1 AND id = $2",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(document_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|error| store_error(error, action))?
            .flatten(),
            None => None,
        }
    };
    let pinned_definition = match context_project {
        Some(project_id) => {
            pinned_profile_definition_tx(&mut *tx, ctx.tenant, project_id, action).await?
        }
        None => None,
    };
    // R17-B: a linked research source's kind must belong to the pinned profile's closed
    // `source_kinds` vocabulary when the project's profile declares one.
    if let (Some(definition), Some(source_id)) =
        (pinned_definition.as_ref(), input.research_source_id)
    {
        let linked = store::research_source::source_get_tx(&mut *tx, ctx.tenant, source_id)
            .await
            .map_err(|error| source_error(error, action))?;
        if let Err(detail) = store::research_profile::check_source_kind(definition, &linked.kind) {
            return Err(invalid("research_source_id", "invalid_value", detail));
        }
    }
    let allowed_languages = pinned_language_list(pinned_definition.as_ref());
    let mut meta = json_object_or_empty(input.meta, "meta")?;
    validate_bilingual_fields(
        &mut meta,
        input.language.as_deref(),
        input.translation_status.as_deref(),
        &allowed_languages,
    )?;
    let rights = match (caller_rights, pinned_definition.as_ref()) {
        (Some(caller), Some(definition)) => {
            let defaults = store::research_profile::profile_rights_snapshot(definition);
            Some(store::research_rights::merge_rights_snapshot(
                &caller, &defaults,
            ))
        }
        (Some(caller), None) => Some(caller),
        (None, Some(definition)) => {
            Some(store::research_profile::profile_rights_snapshot(definition))
        }
        (None, None) => None,
    };
    // store_allowed: an explicit denial refuses the capture before any row is written. A linked
    // research source's rights win in the store, so check that effective snapshot too.
    if let Some(caller) = &rights
        && !store::research_rights::store_allowed(caller)
        && input.research_source_id.is_none()
    {
        return Err(rights_denied(format!(
            "{action}: the rights snapshot forbids storing this evidence (store: false)"
        )));
    }
    if let Some(caller) = input.rights.as_ref()
        && !store::research_rights::store_allowed(caller)
    {
        return Err(rights_denied(format!(
            "{action}: the rights snapshot forbids storing this evidence (store: false)"
        )));
    }
    if let Some(source_id) = input.research_source_id {
        let source = store::research_source::source_get_tx(&mut *tx, ctx.tenant, source_id)
            .await
            .map_err(|error| source_error(error, action))?;
        let verdict = store::research_rights::evaluate_subject_use_tx(
            &mut *tx,
            ctx.tenant,
            "source",
            Some(source_id),
            &source.rights,
            action,
            "store",
            &store::research_rights::UseCheck::default(),
        )
        .await
        .map_err(|error| rights_grant_error(error, action))?;
        if !verdict.allowed {
            return Err(rights_denied(format!(
                "{action}: the rights snapshot of research source {source_id} forbids storing \
                 this evidence ({})",
                verdict.reason.unwrap_or("denied")
            )));
        }
    }
    let row = store::research_evidence::evidence_capture_tx(
        &mut *tx,
        ctx.tenant,
        &NewResearchEvidence {
            research_source_id: input.research_source_id,
            document_id: input.document_id,
            source_id: input.source_id,
            passage_id: input.passage_id,
            locator: input.locator.unwrap_or_default(),
            selector,
            quote: input.quote.unwrap_or_default(),
            rights,
            meta,
            captured_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| evidence_error(error, action))?;
    Ok(HandlerOutput::created(evidence_view(&row)))
}

/// Read one evidence location.
#[crate::action(
    name = "research.evidence_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_evidence_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EvidenceGetIn,
) -> Result<EvidenceOut, ActionError> {
    let action = "research.evidence_get";
    let row = store::research_evidence::evidence_get_tx(&mut *tx, ctx.tenant, input.evidence_id)
        .await
        .map_err(|error| evidence_error(error, action))?;
    if !store::research_rights::display_allowed(&row.rights) {
        return Err(rights_denied(format!(
            "{action}: the rights snapshot of evidence {} forbids display",
            row.id
        )));
    }
    Ok(evidence_view(&row))
}

/// `research.locator_resolve` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LocatorResolveIn {
    /// The evidence row whose locator is resolved.
    pub evidence_id: Uuid,
}

/// `research.locator_resolve` output — the typed selector kind, the quoted-text digest check
/// and the target hash resolution (the locator resolve round-trip, R20-E).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LocatorResolveOut {
    /// The evidence row id.
    pub evidence_id: Uuid,
    /// The selector's typed `kind`, when the selector is typed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector_kind: Option<String>,
    /// The recorded quoted-text digest, when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quoted_text_digest: Option<String>,
    /// Whether the recorded digest matches the quoted text; omitted when no digest is recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quoted_text_digest_matches: Option<bool>,
    /// Whether the stored selector is well-formed under the typed union.
    pub selector_valid: bool,
    /// The document's content hash, when the evidence names a document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_hash: Option<String>,
    /// The research source record's canonical hash, when it names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub research_source_hash: Option<String>,
    /// The hash the target resolves to now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolved_hash: Option<String>,
    /// True when the resolved hash still equals the hash pinned at capture.
    pub resolves: bool,
}

/// Resolve one evidence row's typed locator: re-validate the stored selector, compare the
/// recorded quoted-text digest with the quoted text, and recompute the target hash against the
/// pinned one (R20-E).
#[crate::action(
    name = "research.locator_resolve",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_locator_resolve(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: LocatorResolveIn,
) -> Result<LocatorResolveOut, ActionError> {
    let action = "research.locator_resolve";
    let resolved = store::research_evidence::evidence_locator_resolve_tx(
        &mut *tx,
        ctx.tenant,
        input.evidence_id,
    )
    .await
    .map_err(|error| evidence_error(error, action))?;
    if !store::research_rights::display_allowed(&resolved.evidence.rights) {
        return Err(rights_denied(format!(
            "{action}: the rights snapshot of evidence {} forbids display",
            resolved.evidence.id
        )));
    }
    Ok(LocatorResolveOut {
        evidence_id: resolved.evidence.id,
        selector_kind: resolved.selector_kind,
        quoted_text_digest: resolved.quoted_text_digest,
        quoted_text_digest_matches: resolved.quoted_text_digest_matches,
        selector_valid: resolved.selector_valid,
        document_hash: resolved.resolution.document_hash,
        research_source_hash: resolved.resolution.research_source_hash,
        resolved_hash: resolved.resolution.resolved_hash,
        resolves: resolved.resolution.resolves,
    })
}

/// List the tenant's evidence locations, newest first.
#[crate::action(
    name = "research.evidence_list",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_evidence_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EvidenceListIn,
) -> Result<EvidenceListOut, ActionError> {
    let action = "research.evidence_list";
    let limit = input.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    let rows = store::research_evidence::evidence_list_tx(
        &mut *tx,
        ctx.tenant,
        input.research_source_id,
        input.document_id,
        limit,
    )
    .await
    .map_err(|error| evidence_error(error, action))?;
    // R16-B: a row whose rights snapshot explicitly forbids display never leaks through the
    // list read; the refusal names the evidence id (consistent with `research.evidence_get`).
    if let Some(denied) = rows
        .iter()
        .find(|row| !store::research_rights::display_allowed(&row.rights))
    {
        return Err(rights_denied(format!(
            "{action}: the rights snapshot of evidence {} forbids display",
            denied.id
        )));
    }
    Ok(EvidenceListOut {
        evidence: rows.iter().map(evidence_view).collect(),
    })
}

// ── research.observation_* ───────────────────────────────────────────────────────────────

fn parse_instant(
    raw: Option<&str>,
    field: &'static str,
) -> Result<Option<DateTime<Utc>>, ActionError> {
    store::research_bitemporal::parse_optional_instant(raw, field)
        .map_err(|(field, detail)| invalid(field, "invalid_value", detail))
}

fn parse_bitemporal(
    valid_from: Option<&str>,
    valid_to: Option<&str>,
    known_from: Option<&str>,
    known_to: Option<&str>,
) -> Result<store::research_bitemporal::BitemporalInterval, ActionError> {
    let parse = |raw: Option<&str>, field: &'static str| {
        store::research_bitemporal::parse_optional_instant(raw, field)
            .map_err(|(field, detail)| invalid(field, "invalid_value", detail))
    };
    Ok(store::research_bitemporal::BitemporalInterval {
        valid_from: parse(valid_from, "valid_from")?,
        valid_to: parse(valid_to, "valid_to")?,
        known_from: parse(known_from, "known_from")?,
        known_to: parse(known_to, "known_to")?,
    })
}

/// Propose one typed observation anchored to an evidence location.
#[crate::action(
    name = "research.observation_propose",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_observation_propose(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ObservationProposeIn,
) -> Result<HandlerOutput<ObservationOut>, ActionError> {
    let action = "research.observation_propose";
    let meta = json_object_or_empty(input.meta, "meta")?;
    let bitemporal = parse_bitemporal(
        input.valid_from.as_deref(),
        input.valid_to.as_deref(),
        input.known_from.as_deref(),
        input.known_to.as_deref(),
    )?;
    let row = store::research_observation::observation_propose_tx(
        &mut *tx,
        ctx.tenant,
        &NewResearchObservation {
            protocol_version_id: input.protocol_version_id,
            evidence_id: input.evidence_id,
            subject: input.subject,
            field: input.field,
            value: input.value,
            supersedes_id: input.supersedes_id,
            meta,
            proposed_by: recorded_actor(ctx.actor_id),
            proposed_by_kind: proposed_kind(&ctx.actor_kind),
            bitemporal,
        },
    )
    .await
    .map_err(|error| observation_error(error, action))?;
    Ok(HandlerOutput::created(observation_view(&row)))
}

/// Open the `research.observation.accept` gate for one proposed observation.
#[crate::action(
    name = "research.observation_accept",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_observation_accept(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ObservationAcceptIn,
) -> Result<GateOut, ActionError> {
    let action = "research.observation_accept";
    let observation = store::research_observation::observation_accept_check_tx(
        &mut *tx,
        ctx.tenant,
        input.observation_id,
    )
    .await
    .map_err(|error| observation_error(error, action))?;
    let target = format!("{OBSERVATION_TARGET_PREFIX}{}", observation.id);
    let project_id = protocol_project_id_tx(
        &mut *tx,
        ctx.tenant,
        observation.protocol_version_id,
        action,
    )
    .await?;
    let meta = json!({
        "target": target,
        "description": format!(
            "Accept research observation {} ({} = {}) on evidence {}",
            observation.id, observation.field, observation.subject, observation.evidence_id
        ),
        "observation_id": observation.id,
        "evidence_id": observation.evidence_id,
        "content_hash": observation.content_hash,
    });
    open_research_gate_tx(
        &mut *tx,
        &ctx,
        GATE_OBSERVATION_ACCEPT,
        target,
        project_id,
        meta,
        action,
    )
    .await
}

/// Reject one proposed observation directly (`proposed -> rejected`).
#[crate::action(
    name = "research.observation_reject",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_observation_reject(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ObservationRejectIn,
) -> Result<ObservationOut, ActionError> {
    let action = "research.observation_reject";
    let row = store::research_observation::observation_reject_tx(
        &mut *tx,
        ctx.tenant,
        input.observation_id,
        recorded_actor(ctx.actor_id),
        &input.reason.unwrap_or_default(),
    )
    .await
    .map_err(|error| observation_error(error, action))?;
    Ok(observation_view(&row))
}

/// Open the `research.observation.supersede` gate for one accepted observation.
#[crate::action(
    name = "research.observation_supersede",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_observation_supersede(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ObservationSupersedeIn,
) -> Result<GateOut, ActionError> {
    let action = "research.observation_supersede";
    let (old, _successor) = store::research_observation::observation_supersede_check_tx(
        &mut *tx,
        ctx.tenant,
        input.observation_id,
        input.successor_id,
    )
    .await
    .map_err(|error| observation_error(error, action))?;
    let target = format!("{OBSERVATION_TARGET_PREFIX}{}", old.id);
    let project_id =
        protocol_project_id_tx(&mut *tx, ctx.tenant, old.protocol_version_id, action).await?;
    let meta = json!({
        "target": target,
        "description": format!(
            "Supersede accepted research observation {} with {}",
            old.id, input.successor_id
        ),
        "observation_id": old.id,
        "successor_id": input.successor_id,
        "reason": input.reason.unwrap_or_default().trim(),
    });
    open_research_gate_tx(
        &mut *tx,
        &ctx,
        GATE_OBSERVATION_SUPERSEDE,
        target,
        project_id,
        meta,
        action,
    )
    .await
}

/// List the tenant's observations, newest first.
#[crate::action(
    name = "research.observation_list",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_observation_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ObservationListIn,
) -> Result<ObservationListOut, ActionError> {
    let action = "research.observation_list";
    let limit = input.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    if let Some(state) = input.state.as_deref()
        && !OBSERVATION_STATES.contains(&state)
    {
        return Err(invalid(
            "state",
            "invalid_value",
            format!("state is one of {}", OBSERVATION_STATES.join(", ")),
        ));
    }
    let as_of = parse_instant(input.as_of.as_deref(), "as_of")?;
    let valid_at = parse_instant(input.valid_at.as_deref(), "valid_at")?;
    let rows = store::research_observation::observation_list_as_of_tx(
        &mut *tx,
        ctx.tenant,
        input.protocol_version_id,
        input.evidence_id,
        input.state.as_deref(),
        as_of,
        valid_at,
        limit,
    )
    .await
    .map_err(|error| observation_error(error, action))?;
    Ok(ObservationListOut {
        observations: rows.iter().map(observation_view).collect(),
    })
}

// ── research.claim_* ─────────────────────────────────────────────────────────────────────

/// Propose one typed claim (finding, recommendation, interpretation, mapping or hypothesis).
#[crate::action(
    name = "research.claim_propose",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_claim_propose(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClaimProposeIn,
) -> Result<HandlerOutput<ClaimOut>, ActionError> {
    let action = "research.claim_propose";
    let bitemporal = parse_bitemporal(
        input.valid_from.as_deref(),
        input.valid_to.as_deref(),
        input.known_from.as_deref(),
        input.known_to.as_deref(),
    )?;
    let kind = input.kind.trim();
    if !CLAIM_KINDS.contains(&kind) {
        return Err(invalid(
            "kind",
            "invalid_value",
            format!("kind is one of {}", CLAIM_KINDS.join(", ")),
        ));
    }
    if kind == "mapping" {
        return Err(ActionError::new(
            422,
            "mapping_requires_mapping_propose",
            "a terminology mapping claim is proposed with research.mapping_propose, which \
             records its structured relation",
        ));
    }
    let statement = input.statement.trim();
    if statement.is_empty() {
        return Err(invalid("statement", "required", "must not be empty"));
    }
    let assertion_basis = input
        .assertion_basis
        .as_deref()
        .unwrap_or("evidence")
        .trim();
    if !ASSERTION_BASES.contains(&assertion_basis) {
        return Err(invalid(
            "assertion_basis",
            "invalid_value",
            "assertion_basis is evidence or expert_assertion",
        ));
    }
    let basis_text = input.basis_text.unwrap_or_default().trim().to_owned();
    if assertion_basis == "expert_assertion" && basis_text.is_empty() {
        return Err(invalid(
            "basis_text",
            "required",
            "an expert assertion carries its basis_text",
        ));
    }
    let interpretation_state = match input.interpretation_state.as_deref() {
        Some(state) => {
            let state = state.trim();
            if !INTERPRETATION_STATES.contains(&state) {
                return Err(invalid(
                    "interpretation_state",
                    "invalid_value",
                    format!(
                        "interpretation_state is one of {}",
                        INTERPRETATION_STATES.join(", ")
                    ),
                ));
            }
            Some(state.to_owned())
        }
        None if kind == "interpretation" => Some(DEFAULT_INTERPRETATION_CEILING.to_owned()),
        None => None,
    };
    let mut meta = json_object_or_empty(input.meta, "meta")?;
    // R15-C/R15-D: the pinned profile of the claim's project frames the claim's vocabulary —
    // its `languages` for the bilingual review fields and its `terminology_bindings`
    // (`jurisdictions`, `authority_types`) for a meta jurisdiction / authority_type.
    let pinned_definition = match input.protocol_version_id {
        Some(_) => {
            match protocol_project_id_tx(&mut *tx, ctx.tenant, input.protocol_version_id, action)
                .await?
            {
                Some(project_id) => {
                    pinned_profile_definition_tx(&mut *tx, ctx.tenant, project_id, action).await?
                }
                None => None,
            }
        }
        None => None,
    };
    // R16-B: the pinned profile's closed vocabularies scope the claim's kind and interpretation
    // state.
    if let Some(definition) = pinned_definition.as_ref() {
        if let Err(detail) = store::research_profile::check_claim_kind(definition, kind) {
            return Err(invalid("kind", "invalid_value", detail));
        }
        if let Some(state) = interpretation_state.as_deref()
            && let Err(detail) =
                store::research_profile::check_interpretation_state(definition, state)
        {
            return Err(invalid("interpretation_state", "invalid_value", detail));
        }
    }
    let allowed_languages = pinned_language_list(pinned_definition.as_ref());
    validate_bilingual_fields(
        &mut meta,
        input.language.as_deref(),
        input.translation_status.as_deref(),
        &allowed_languages,
    )?;
    validate_jurisdiction_and_authority(
        pinned_definition.as_ref(),
        meta.get("jurisdiction").and_then(Value::as_str),
        meta.get("authority_type").and_then(Value::as_str),
    )?;
    let row = store::research_claim::claim_propose_tx(
        &mut *tx,
        ctx.tenant,
        &NewResearchClaim {
            protocol_version_id: input.protocol_version_id,
            kind: kind.to_owned(),
            statement: statement.to_owned(),
            assertion_basis: assertion_basis.to_owned(),
            basis_text,
            interpretation_state,
            supersedes_id: input.supersedes_id,
            meta,
            proposed_by: recorded_actor(ctx.actor_id),
            proposed_by_kind: proposed_kind(&ctx.actor_kind),
            bitemporal,
        },
    )
    .await
    .map_err(|error| claim_error(error, action))?;
    Ok(HandlerOutput::created(claim_view(&row)))
}

/// Link one evidence location to a proposed claim.
#[crate::action(
    name = "research.claim_link_evidence",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_claim_link_evidence(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClaimLinkEvidenceIn,
) -> Result<HandlerOutput<ClaimEvidenceLinkOut>, ActionError> {
    let action = "research.claim_link_evidence";
    let relation = input.relation.as_deref().unwrap_or("supports").trim();
    if !CLAIM_EVIDENCE_RELATIONS.contains(&relation) {
        return Err(invalid(
            "relation",
            "invalid_value",
            format!("relation is one of {}", CLAIM_EVIDENCE_RELATIONS.join(", ")),
        ));
    }
    let row = store::research_claim::claim_link_evidence_tx(
        &mut *tx,
        ctx.tenant,
        &NewClaimEvidenceLink {
            claim_id: input.claim_id,
            evidence_id: input.evidence_id,
            relation: relation.to_owned(),
            note: input.note.unwrap_or_default(),
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| claim_error(error, action))?;
    Ok(HandlerOutput::created(claim_link_view(&row)))
}

/// Open the `research.claim.accept` gate for one proposed claim.
///
/// The pre-check runs before the gate opens: the claim must be proposed, a non-expert claim
/// must cite evidence, and the interpretation ceiling must admit the claim's interpretation
/// state (`409 interpretation_ceiling` while the state sits above the effective ceiling — the
/// project's pinned profile ceiling, capped at `machine_proposed` while the legal-governance
/// seat is vacant). The effect in `approvals.decide` re-checks the ceiling and admits an
/// interpretation above `machine_proposed` only from a seated holder of the authority.
#[crate::action(
    name = "research.claim_accept",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_claim_accept(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClaimAcceptIn,
) -> Result<GateOut, ActionError> {
    open_claim_accept_gate_tx(&mut *tx, &ctx, input.claim_id, "research.claim_accept").await
}

/// Open (or return the pending) `research.claim.accept` gate for one proposed claim.
///
/// Shared by `research.claim_accept` and `research.mapping_accept` (a terminology mapping is
/// accepted through its mapping claim, so the reviewer is the claim's accepting human).
async fn open_claim_accept_gate_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    claim_id: Uuid,
    action: &str,
) -> Result<GateOut, ActionError> {
    let check = store::research_claim::claim_accept_check_tx(&mut *tx, ctx.tenant, claim_id)
        .await
        .map_err(|error| claim_error(error, action))?;
    let claim = check.claim;
    let target = format!("{CLAIM_TARGET_PREFIX}{}", claim.id);
    let project_id =
        protocol_project_id_tx(&mut *tx, ctx.tenant, claim.protocol_version_id, action).await?;
    let meta = json!({
        "target": target,
        "description": format!(
            "Accept research claim {} ({}, {})",
            claim.id, claim.kind, claim.assertion_basis
        ),
        "claim_id": claim.id,
        "content_hash": claim.content_hash,
        "interpretation_state": claim.interpretation_state,
        "effective_ceiling": check.authority.effective_ceiling,
    });
    open_research_gate_tx(
        &mut *tx,
        ctx,
        GATE_CLAIM_ACCEPT,
        target,
        project_id,
        meta,
        action,
    )
    .await
}

/// Reject one proposed claim directly (`proposed -> rejected`).
#[crate::action(
    name = "research.claim_reject",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_claim_reject(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClaimRejectIn,
) -> Result<ClaimOut, ActionError> {
    let action = "research.claim_reject";
    let row = store::research_claim::claim_reject_tx(
        &mut *tx,
        ctx.tenant,
        input.claim_id,
        recorded_actor(ctx.actor_id),
        &input.reason.unwrap_or_default(),
    )
    .await
    .map_err(|error| claim_error(error, action))?;
    Ok(claim_view(&row))
}

/// Open the `research.claim.supersede` gate for one accepted claim.
#[crate::action(
    name = "research.claim_supersede",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_claim_supersede(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClaimSupersedeIn,
) -> Result<GateOut, ActionError> {
    let action = "research.claim_supersede";
    let (old, _successor) = store::research_claim::claim_supersede_check_tx(
        &mut *tx,
        ctx.tenant,
        input.claim_id,
        input.successor_id,
    )
    .await
    .map_err(|error| claim_error(error, action))?;
    let target = format!("{CLAIM_TARGET_PREFIX}{}", old.id);
    let project_id =
        protocol_project_id_tx(&mut *tx, ctx.tenant, old.protocol_version_id, action).await?;
    let meta = json!({
        "target": target,
        "description": format!(
            "Supersede accepted research claim {} with {}",
            old.id, input.successor_id
        ),
        "claim_id": old.id,
        "successor_id": input.successor_id,
        "reason": input.reason.unwrap_or_default().trim(),
    });
    open_research_gate_tx(
        &mut *tx,
        &ctx,
        GATE_CLAIM_SUPERSEDE,
        target,
        project_id,
        meta,
        action,
    )
    .await
}

/// List the tenant's claims, newest first.
#[crate::action(
    name = "research.claim_list",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_claim_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClaimListIn,
) -> Result<ClaimListOut, ActionError> {
    let action = "research.claim_list";
    let limit = input.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    if let Some(state) = input.state.as_deref()
        && !CLAIM_STATES.contains(&state)
    {
        return Err(invalid(
            "state",
            "invalid_value",
            format!("state is one of {}", CLAIM_STATES.join(", ")),
        ));
    }
    if let Some(kind) = input.kind.as_deref()
        && !CLAIM_KINDS.contains(&kind)
    {
        return Err(invalid(
            "kind",
            "invalid_value",
            format!("kind is one of {}", CLAIM_KINDS.join(", ")),
        ));
    }
    let as_of = parse_instant(input.as_of.as_deref(), "as_of")?;
    let valid_at = parse_instant(input.valid_at.as_deref(), "valid_at")?;
    let rows = store::research_claim::claim_list_as_of_tx(
        &mut *tx,
        ctx.tenant,
        input.protocol_version_id,
        input.state.as_deref(),
        input.kind.as_deref(),
        as_of,
        valid_at,
        limit,
    )
    .await
    .map_err(|error| claim_error(error, action))?;
    Ok(ClaimListOut {
        claims: rows.iter().map(claim_view).collect(),
    })
}

/// Trace one claim: claim -> evidence -> target -> hash, and the claims citing the same
/// evidence (the reverse direction).
///
/// A non-expert claim with no evidence link, or with a link whose target no longer resolves to
/// the hash pinned at capture, is refused (`422 claim_unresolved_evidence`). An expert
/// assertion is returned with `resolvable: false` and no evidence requirement.
#[crate::action(
    name = "research.claim_trace",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_claim_trace(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClaimTraceIn,
) -> Result<ClaimTraceOut, ActionError> {
    let action = "research.claim_trace";
    let claim = store::research_claim::claim_get_tx(&mut *tx, ctx.tenant, input.claim_id)
        .await
        .map_err(|error| claim_error(error, action))?;
    let links = store::research_claim::claim_links_list_tx(&mut *tx, ctx.tenant, claim.id)
        .await
        .map_err(|error| claim_error(error, action))?;
    let mut evidence = Vec::with_capacity(links.len());
    let mut evidence_ids = Vec::with_capacity(links.len());
    let mut all_resolve = true;
    for link in &links {
        let row = store::research_evidence::evidence_get_tx(&mut *tx, ctx.tenant, link.evidence_id)
            .await
            .map_err(|error| evidence_error(error, action))?;
        // R16-B: the trace embeds evidence rows, so a display-denied snapshot refuses the trace
        // rather than leaking the row (consistent with `research.evidence_get`).
        if !store::research_rights::display_allowed(&row.rights) {
            return Err(rights_denied(format!(
                "{action}: the rights snapshot of evidence {} forbids display",
                row.id
            )));
        }
        let resolution =
            store::research_evidence::evidence_resolution_tx(&mut *tx, ctx.tenant, &row)
                .await
                .map_err(|error| evidence_error(error, action))?;
        if !resolution.resolves {
            all_resolve = false;
        }
        evidence_ids.push(row.id);
        evidence.push(TraceEvidenceOut {
            link_id: link.id,
            relation: link.relation.clone(),
            note: link.note.clone(),
            evidence: evidence_view(&row),
            resolution: resolution_view(&resolution),
        });
    }
    let resolvable = !links.is_empty() && all_resolve;
    let expert = claim.assertion_basis == "expert_assertion";
    if !expert && !resolvable {
        return Err(ActionError::new(
            422,
            "claim_unresolved_evidence",
            if links.is_empty() {
                "the claim links no evidence and is not an expert assertion"
            } else {
                "an evidence link no longer resolves to the hash pinned at capture"
            },
        ));
    }
    let cited_by = store::research_claim::claims_citing_evidence_tx(
        &mut *tx,
        ctx.tenant,
        &evidence_ids,
        claim.id,
        50,
    )
    .await
    .map_err(|error| claim_error(error, action))?;
    Ok(ClaimTraceOut {
        claim: claim_view(&claim),
        resolvable,
        evidence,
        cited_by: cited_by.iter().map(claim_ref_view).collect(),
    })
}

// ═════════════════════════════════════════════════════════════════════════════════════════
// R4 — screening: PRISMA decisions, conflicts, flow, auto-exclusion policy, dedupe clusters
// ═════════════════════════════════════════════════════════════════════════════════════════

// ── R4 views ─────────────────────────────────────────────────────────────────────────────

/// One screening assignment as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreeningAssignmentOut {
    /// Row id.
    pub id: Uuid,
    /// The protocol version.
    pub protocol_version_id: Uuid,
    /// The research source.
    pub source_id: Uuid,
    /// `title_abstract | full_text`.
    pub stage: String,
    /// The screening round.
    pub round_number: i32,
    /// The reviewer seat.
    pub reviewer_position_id: Uuid,
    /// `assigned | completed | withdrawn`.
    pub status: String,
    /// Who assigned it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assigned_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One screening decision as the writer returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreeningDecisionOut {
    /// Row id.
    pub id: Uuid,
    /// The assignment.
    pub assignment_id: Uuid,
    /// The protocol version.
    pub protocol_version_id: Uuid,
    /// The research source.
    pub source_id: Uuid,
    /// `title_abstract | full_text`.
    pub stage: String,
    /// The screening round.
    pub round_number: i32,
    /// The reviewer seat.
    pub reviewer_position_id: Uuid,
    /// `include | exclude | maybe | uncertain`.
    pub decision: String,
    /// The exclusion reason code.
    pub reason_code: String,
    /// Free rationale.
    pub rationale: String,
    /// The acting member.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_by_user_id: Option<Uuid>,
    /// `user | agent | service`.
    pub decided_by_kind: String,
    /// The active auto-exclusion policy that authorised a machine exclusion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screening_policy_id: Option<Uuid>,
    /// The current leaf decision this row supersedes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes_decision_id: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One decision as a read shows it: blinded fields are absent until unblinding.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BlindedDecisionOut {
    /// Row id.
    pub id: Uuid,
    /// The assignment.
    pub assignment_id: Uuid,
    /// The protocol version.
    pub protocol_version_id: Uuid,
    /// The research source.
    pub source_id: Uuid,
    /// `title_abstract | full_text`.
    pub stage: String,
    /// The screening round.
    pub round_number: i32,
    /// The reviewer seat.
    pub reviewer_position_id: Uuid,
    /// True when the decision is hidden from the caller (blinding).
    pub blinded: bool,
    /// `include | exclude | maybe | uncertain` (absent while blinded).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision: Option<String>,
    /// The exclusion reason code (absent while blinded).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<String>,
    /// Free rationale (absent while blinded).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rationale: Option<String>,
    /// The acting member (absent while blinded).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_by_user_id: Option<Uuid>,
    /// `user | agent | service` (absent while blinded).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_by_kind: Option<String>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One adjudication as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreeningAdjudicationOut {
    /// Row id.
    pub id: Uuid,
    /// The conflict.
    pub conflict_id: Uuid,
    /// `include | exclude | maybe | uncertain`.
    pub decision: String,
    /// The exclusion reason code.
    pub reason_code: String,
    /// The rationale.
    pub rationale: String,
    /// The adjudicator seat.
    pub adjudicator_position_id: Uuid,
    /// The acting member.
    pub decided_by_user_id: Uuid,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One conflict as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreeningConflictOut {
    /// Row id.
    pub id: Uuid,
    /// The protocol version.
    pub protocol_version_id: Uuid,
    /// The research source.
    pub source_id: Uuid,
    /// `title_abstract | full_text`.
    pub stage: String,
    /// The screening round.
    pub round_number: i32,
    /// `open | unblinded | adjudicated | resolved_consensus`.
    pub status: String,
    /// When the conflict opened.
    pub opened_at: DateTime<Utc>,
    /// True while the item's decisions are hidden (not yet unblinded).
    pub blinded: bool,
    /// When the conflict was unblinded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unblinded_at: Option<DateTime<Utc>>,
    /// The seat the decisions were disclosed to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unblinded_by_position_id: Option<Uuid>,
    /// Why the conflict was unblinded.
    pub unblinding_reason: String,
    /// When the conflict was resolved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolved_at: Option<DateTime<Utc>>,
    /// The item's current decisions (redacted while blinded).
    pub decisions: Vec<BlindedDecisionOut>,
    /// The adjudication, when adjudicated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adjudication: Option<ScreeningAdjudicationOut>,
}

/// One auto-exclusion policy row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreeningPolicyOut {
    /// Row id.
    pub id: Uuid,
    /// The protocol the policy is scoped to (`None` = the tenant default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol_id: Option<Uuid>,
    /// `draft | active | revoked`.
    pub status: String,
    /// The locked validation set.
    pub validation_set: Value,
    /// The error thresholds.
    pub error_thresholds: Value,
    /// The monitoring and stopping rule.
    pub monitoring: Value,
    /// The verification policy.
    pub verification_policy: Value,
    /// Whether the reversible audit trail is accepted.
    pub reversible_audit: bool,
    /// Who created it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Uuid>,
    /// Who last activated it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activated_by: Option<Uuid>,
    /// When it was last activated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activated_at: Option<DateTime<Utc>>,
    /// Who revoked it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revoked_by: Option<Uuid>,
    /// When it was revoked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revoked_at: Option<DateTime<Utc>>,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One proposal-only prioritisation score.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreeningScoreOut {
    /// Row id.
    pub id: Uuid,
    /// The protocol version.
    pub protocol_version_id: Uuid,
    /// The research source.
    pub source_id: Uuid,
    /// `title_abstract | full_text`.
    pub stage: String,
    /// The screening round.
    pub round_number: i32,
    /// The score, 0..=1.
    pub score: f64,
    /// Optional priority rank.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rank: Option<i32>,
    /// The scorer.
    pub scorer: String,
    /// Free rationale.
    pub rationale: String,
    /// The features the score was computed from.
    pub features: Value,
    /// The proposing actor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposed_by: Option<Uuid>,
    /// `user | agent | service`.
    pub proposed_by_kind: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One screening-completion snapshot.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreeningResultOut {
    /// Row id.
    pub id: Uuid,
    /// The protocol version.
    pub protocol_version_id: Uuid,
    /// The computed PRISMA flow counts.
    pub flow: Value,
    /// SHA-256 of the canonical flow counts.
    pub content_hash: String,
    /// The approval that completed the screening.
    pub approval_id: Uuid,
    /// The human decider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_by: Option<Uuid>,
    /// When completion was applied.
    pub decided_at: DateTime<Utc>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One dedupe cluster member.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DedupeMemberOut {
    /// The research source.
    pub research_source_id: Uuid,
    /// The similarity score, 0..=1, when recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
    /// What the pair matched on.
    pub matched_on: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One dedupe cluster resolution.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DedupeResolutionOut {
    /// Row id.
    pub id: Uuid,
    /// The cluster.
    pub cluster_id: Uuid,
    /// `merge | split | no_match`.
    pub resolution: String,
    /// The survivor source of a merge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub survivor_source_id: Option<Uuid>,
    /// The rationale.
    pub rationale: String,
    /// The deciding member.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_by: Option<Uuid>,
    /// The superseded resolution, when a correction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes_resolution_id: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One dedupe cluster with its members and current resolution.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DedupeClusterOut {
    /// Row id.
    pub id: Uuid,
    /// The protocol version.
    pub protocol_version_id: Uuid,
    /// The cluster key.
    pub cluster_key: String,
    /// The proposing actor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// The members, oldest first.
    pub members: Vec<DedupeMemberOut>,
    /// The current resolution, when resolved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_resolution: Option<DedupeResolutionOut>,
}

// ── R4 inputs and outputs ────────────────────────────────────────────────────────────────

/// `research.screen_assign` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScreenAssignIn {
    /// The locked protocol version to screen under.
    pub protocol_version_id: Uuid,
    /// The research sources to assign.
    pub source_ids: Vec<Uuid>,
    /// `title_abstract | full_text`.
    pub stage: String,
    /// The screening round (default 1).
    #[serde(default)]
    pub round_number: Option<i32>,
    /// The reviewer seats to assign.
    pub reviewer_position_ids: Vec<Uuid>,
}

/// `research.screen_assign` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreenAssignOut {
    /// The assignments created or already present.
    pub assignments: Vec<ScreeningAssignmentOut>,
}

/// `research.screen_decide` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScreenDecideIn {
    /// The assignment being decided.
    pub assignment_id: Uuid,
    /// `include | exclude | maybe | uncertain`.
    pub decision: String,
    /// The exclusion reason code (required on an exclude).
    #[serde(default)]
    pub reason_code: Option<String>,
    /// Free rationale.
    #[serde(default)]
    pub rationale: Option<String>,
    /// The current leaf decision this row corrects, when it is a correction.
    #[serde(default)]
    pub supersedes_decision_id: Option<Uuid>,
}

/// `research.screen_decisions` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScreenDecisionsIn {
    /// The protocol version.
    pub protocol_version_id: Uuid,
    /// Narrow to one research source.
    #[serde(default)]
    pub source_id: Option<Uuid>,
    /// Narrow to one stage.
    #[serde(default)]
    pub stage: Option<String>,
}

/// `research.screen_decisions` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreenDecisionsOut {
    /// The current decisions (redacted while blinded).
    pub decisions: Vec<BlindedDecisionOut>,
}

/// `research.screen_conflicts` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScreenConflictsIn {
    /// The protocol version.
    pub protocol_version_id: Uuid,
    /// Narrow to one conflict status.
    #[serde(default)]
    pub status: Option<String>,
}

/// `research.screen_conflicts` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreenConflictsOut {
    /// The conflicts, oldest first.
    pub conflicts: Vec<ScreeningConflictOut>,
}

/// `research.screen_unblind` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScreenUnblindIn {
    /// The conflict to unblind.
    pub conflict_id: Uuid,
    /// The adjudicator seat the decisions are disclosed to.
    pub adjudicator_position_id: Uuid,
    /// Why the conflict is unblinded.
    pub reason: String,
}

/// `research.screen_adjudicate` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScreenAdjudicateIn {
    /// The unblinded conflict.
    pub conflict_id: Uuid,
    /// The unblinded adjudicator seat.
    pub adjudicator_position_id: Uuid,
    /// `include | exclude | maybe | uncertain`.
    pub decision: String,
    /// The exclusion reason code (required on an exclude).
    #[serde(default)]
    pub reason_code: Option<String>,
    /// The required rationale.
    pub rationale: String,
}

/// `research.flow` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FlowIn {
    /// The protocol version.
    pub protocol_version_id: Uuid,
}

/// `research.flow` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct FlowOut {
    /// The protocol version.
    pub protocol_version_id: Uuid,
    /// The computed PRISMA flow counts.
    pub counts: Value,
    /// SHA-256 of the canonical counts.
    pub content_hash: String,
    /// True when the screening is completed and frozen.
    pub completed: bool,
    /// The completion snapshot, when completed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<ScreeningResultOut>,
}

/// `research.screen_policy_set` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScreenPolicySetIn {
    /// The protocol the policy is scoped to (`None` = the tenant default).
    #[serde(default)]
    pub protocol_id: Option<Uuid>,
    /// `draft | active | revoked` (`active` validates every required field).
    pub status: String,
    /// The locked validation set.
    #[serde(default)]
    pub validation_set: Option<Value>,
    /// The error thresholds.
    #[serde(default)]
    pub error_thresholds: Option<Value>,
    /// The monitoring and stopping rule.
    #[serde(default)]
    pub monitoring: Option<Value>,
    /// The verification policy.
    #[serde(default)]
    pub verification_policy: Option<Value>,
    /// Whether the reversible audit trail is accepted.
    #[serde(default)]
    pub reversible_audit: Option<bool>,
}

/// `research.screen_policy_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScreenPolicyGetIn {
    /// The protocol whose effective policy is read (`None` = the tenant default).
    #[serde(default)]
    pub protocol_id: Option<Uuid>,
}

/// `research.screen_policy_get` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreenPolicyGetOut {
    /// The effective policy, when one exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<ScreeningPolicyOut>,
}

/// `research.screen_complete` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScreenCompleteIn {
    /// The protocol version to complete.
    pub protocol_version_id: Uuid,
}

/// `research.screen_score` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScreenScoreIn {
    /// The protocol version.
    pub protocol_version_id: Uuid,
    /// The research source.
    pub source_id: Uuid,
    /// `title_abstract | full_text`.
    pub stage: String,
    /// The screening round (default 1).
    #[serde(default)]
    pub round_number: Option<i32>,
    /// The score, 0..=1.
    pub score: f64,
    /// Optional priority rank (1 = highest).
    #[serde(default)]
    pub rank: Option<i32>,
    /// The scorer (model or tool identity).
    pub scorer: String,
    /// Free rationale.
    #[serde(default)]
    pub rationale: Option<String>,
    /// The features the score was computed from (a JSON object).
    #[serde(default)]
    pub features: Option<Value>,
}

/// One member of a proposed dedupe cluster.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DedupeMemberIn {
    /// The research source.
    pub source_id: Uuid,
    /// The similarity score, 0..=1, when known.
    #[serde(default)]
    pub score: Option<f64>,
    /// What the pair matched on.
    #[serde(default)]
    pub matched_on: Option<String>,
}

/// One proposed dedupe cluster.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DedupeClusterInItem {
    /// The cluster key, unique within the protocol version.
    pub cluster_key: String,
    /// The cluster's members (at least two).
    pub members: Vec<DedupeMemberIn>,
}

/// `research.dedupe_cluster` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DedupeClusterIn {
    /// The protocol version.
    pub protocol_version_id: Uuid,
    /// The clusters to propose.
    pub clusters: Vec<DedupeClusterInItem>,
}

/// `research.dedupe_cluster` / `research.dedupe_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DedupeClustersOut {
    /// The clusters with their members and current resolutions.
    pub clusters: Vec<DedupeClusterOut>,
}

/// `research.dedupe_resolve` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DedupeResolveIn {
    /// The cluster to resolve.
    pub cluster_id: Uuid,
    /// `merge | split | no_match`.
    pub resolution: String,
    /// The survivor source (required for `merge`, forbidden otherwise).
    #[serde(default)]
    pub survivor_source_id: Option<Uuid>,
    /// The required rationale.
    pub rationale: String,
}

/// `research.dedupe_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DedupeListIn {
    /// The protocol version.
    pub protocol_version_id: Uuid,
}

// ── R4 mapping ───────────────────────────────────────────────────────────────────────────

fn screening_error(
    error: store::research_screening::ResearchScreeningStoreError,
    action: &str,
) -> ActionError {
    use store::research_screening::ResearchScreeningStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound(what) => ActionError::resource_not_found(&format!("such {what}")),
        E::Invalid(detail) => invalid("screening", "invalid_value", detail),
        E::ProtocolNotLocked(state) => ActionError::new(
            409,
            "protocol_version_not_locked",
            format!("the protocol version is {state}, not locked"),
        ),
        E::ScreeningFrozen => ActionError::new(
            409,
            "screening_frozen",
            "the protocol version's screening is complete and frozen",
        ),
        E::AssignmentWithdrawn => ActionError::new(
            409,
            "assignment_withdrawn",
            "the screening assignment is withdrawn",
        ),
        E::SeatNotHeld(position_id) => ActionError::new(
            403,
            "seat_not_held",
            format!("the actor does not hold the seat {position_id}"),
        ),
        E::DecisionExists(decision_id) => ActionError::new(
            409,
            "decision_exists",
            format!("the assignment already has decision {decision_id}; supersede it"),
        ),
        E::DecisionLeafMismatch(current) => ActionError::new(
            409,
            "decision_leaf_mismatch",
            format!("supersedes_decision_id must name the current decision {current:?}"),
        ),
        E::HumanRequired(decision) => ActionError::new(
            409,
            "screening_human_required",
            format!("a machine actor cannot write a {decision} decision"),
        ),
        E::AutoExclusionDisabled => ActionError::new(
            409,
            "auto_exclusion_disabled",
            "no active screening policy covers this protocol",
        ),
        E::ConflictNotOpen(status) => ActionError::new(
            409,
            "conflict_not_open",
            format!("the conflict is {status}"),
        ),
        E::ConflictNotUnblinded(status) => ActionError::new(
            409,
            "conflict_not_unblinded",
            format!("the conflict is {status}, not unblinded"),
        ),
        E::AdjudicatorNotUnblinded => ActionError::new(
            409,
            "adjudicator_not_unblinded",
            "the adjudicator seat is not the unblinded seat",
        ),
        E::AdjudicationSameSeat => ActionError::new(
            409,
            "adjudication_same_seat",
            "the adjudicator seat reviewed the item",
        ),
        E::ConflictAdjudicated => ActionError::new(
            409,
            "conflict_adjudicated",
            "the conflict is already adjudicated",
        ),
        E::RoundAdjudicated => ActionError::new(
            409,
            "round_adjudicated",
            "the item's round is adjudicated and final",
        ),
        E::PolicyIncomplete(detail) => ActionError::new(422, "screening_policy_incomplete", detail),
        E::PolicyThresholdExceeded(detail) => {
            ActionError::new(409, "screening_policy_threshold_exceeded", detail)
        }
        E::PolicyStoppingRuleReached(detail) => {
            ActionError::new(409, "screening_policy_stopping_rule_reached", detail)
        }
        E::ConflictOpen(count) => ActionError::new(
            409,
            "screening_conflicts_open",
            format!("{count} conflict(s) are unresolved"),
        ),
        E::AssignmentsPending(count) => ActionError::new(
            409,
            "screening_assignments_pending",
            format!("{count} assignment(s) have no decision"),
        ),
        E::ResultExists => ActionError::new(
            409,
            "screening_already_complete",
            "the protocol version's screening is already complete",
        ),
    }
}

fn dedupe_error(
    error: store::research_dedupe::ResearchDedupeStoreError,
    action: &str,
) -> ActionError {
    use store::research_dedupe::ResearchDedupeStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound(what) => ActionError::resource_not_found(&format!("such {what}")),
        E::Invalid(detail) => invalid("dedupe", "invalid_value", detail),
        E::SourceAlreadyClustered(source_id) => ActionError::new(
            409,
            "dedupe_source_clustered",
            format!("research source {source_id} is already in a cluster"),
        ),
        E::ScreeningFrozen => ActionError::new(
            409,
            "screening_frozen",
            "the protocol version's screening is complete and frozen",
        ),
    }
}

fn screening_assignment_view(
    row: &store::research_screening::ResearchScreeningAssignmentRow,
) -> ScreeningAssignmentOut {
    ScreeningAssignmentOut {
        id: row.id,
        protocol_version_id: row.protocol_version_id,
        source_id: row.source_id,
        stage: row.stage.clone(),
        round_number: row.round_number,
        reviewer_position_id: row.reviewer_position_id,
        status: row.status.clone(),
        assigned_by: row.assigned_by,
        created_at: row.created_at,
    }
}

fn screening_decision_view(
    row: &store::research_screening::ResearchScreeningDecisionRow,
) -> ScreeningDecisionOut {
    ScreeningDecisionOut {
        id: row.id,
        assignment_id: row.assignment_id,
        protocol_version_id: row.protocol_version_id,
        source_id: row.source_id,
        stage: row.stage.clone(),
        round_number: row.round_number,
        reviewer_position_id: row.reviewer_position_id,
        decision: row.decision.clone(),
        reason_code: row.reason_code.clone(),
        rationale: row.rationale.clone(),
        decided_by_user_id: row.decided_by_user_id,
        decided_by_kind: row.decided_by_kind.clone(),
        screening_policy_id: row.screening_policy_id,
        supersedes_decision_id: row.supersedes_decision_id,
        created_at: row.created_at,
    }
}

fn blinded_decision_view(
    row: &store::research_screening::ResearchScreeningDecisionRow,
    visible: bool,
) -> BlindedDecisionOut {
    BlindedDecisionOut {
        id: row.id,
        assignment_id: row.assignment_id,
        protocol_version_id: row.protocol_version_id,
        source_id: row.source_id,
        stage: row.stage.clone(),
        round_number: row.round_number,
        reviewer_position_id: row.reviewer_position_id,
        blinded: !visible,
        decision: visible.then_some(row.decision.clone()),
        reason_code: visible.then_some(row.reason_code.clone()),
        rationale: visible.then_some(row.rationale.clone()),
        decided_by_user_id: if visible {
            row.decided_by_user_id
        } else {
            None
        },
        decided_by_kind: visible.then_some(row.decided_by_kind.clone()),
        created_at: row.created_at,
    }
}

fn screening_adjudication_view(
    row: &store::research_screening::ResearchScreeningAdjudicationRow,
) -> ScreeningAdjudicationOut {
    ScreeningAdjudicationOut {
        id: row.id,
        conflict_id: row.conflict_id,
        decision: row.decision.clone(),
        reason_code: row.reason_code.clone(),
        rationale: row.rationale.clone(),
        adjudicator_position_id: row.adjudicator_position_id,
        decided_by_user_id: row.decided_by_user_id,
        created_at: row.created_at,
    }
}

fn screening_policy_view(
    row: &store::research_screening::ResearchScreeningPolicyRow,
) -> ScreeningPolicyOut {
    ScreeningPolicyOut {
        id: row.id,
        protocol_id: row.protocol_id,
        status: row.status.clone(),
        validation_set: row.validation_set.clone(),
        error_thresholds: row.error_thresholds.clone(),
        monitoring: row.monitoring.clone(),
        verification_policy: row.verification_policy.clone(),
        reversible_audit: row.reversible_audit,
        created_by: row.created_by,
        activated_by: row.activated_by,
        activated_at: row.activated_at,
        revoked_by: row.revoked_by,
        revoked_at: row.revoked_at,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn screening_score_view(
    row: &store::research_screening::ResearchScreeningScoreRow,
) -> ScreeningScoreOut {
    ScreeningScoreOut {
        id: row.id,
        protocol_version_id: row.protocol_version_id,
        source_id: row.source_id,
        stage: row.stage.clone(),
        round_number: row.round_number,
        score: row.score,
        rank: row.rank,
        scorer: row.scorer.clone(),
        rationale: row.rationale.clone(),
        features: row.features.clone(),
        proposed_by: row.proposed_by,
        proposed_by_kind: row.proposed_by_kind.clone(),
        created_at: row.created_at,
    }
}

fn screening_result_view(
    row: &store::research_screening::ResearchScreeningResultRow,
) -> ScreeningResultOut {
    ScreeningResultOut {
        id: row.id,
        protocol_version_id: row.protocol_version_id,
        flow: row.flow.clone(),
        content_hash: row.content_hash.clone(),
        approval_id: row.approval_id,
        decided_by: row.decided_by,
        decided_at: row.decided_at,
        created_at: row.created_at,
    }
}

fn dedupe_cluster_view(view: &store::research_dedupe::DedupeClusterView) -> DedupeClusterOut {
    DedupeClusterOut {
        id: view.cluster.id,
        protocol_version_id: view.cluster.protocol_version_id,
        cluster_key: view.cluster.cluster_key.clone(),
        created_by: view.cluster.created_by,
        created_at: view.cluster.created_at,
        members: view
            .members
            .iter()
            .map(|member| DedupeMemberOut {
                research_source_id: member.research_source_id,
                score: member.score,
                matched_on: member.matched_on.clone(),
                created_at: member.created_at,
            })
            .collect(),
        current_resolution: view.current_resolution.as_ref().map(|resolution| {
            DedupeResolutionOut {
                id: resolution.id,
                cluster_id: resolution.cluster_id,
                resolution: resolution.resolution.clone(),
                survivor_source_id: resolution.survivor_source_id,
                rationale: resolution.rationale.clone(),
                decided_by: resolution.decided_by,
                supersedes_resolution_id: resolution.supersedes_resolution_id,
                created_at: resolution.created_at,
            }
        }),
    }
}

/// Whether the caller may see the decisions of an unblinded or adjudicated conflict: the
/// member who unblinded it, the holder of the unblinding seat, or anyone once the screening
/// completed (R20 adversarial audit fix).
async fn conflict_unblinded_for_caller_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    conflict: &store::research_screening::ResearchScreeningConflictRow,
) -> Result<bool, ActionError> {
    if conflict.status != "unblinded" && conflict.status != "adjudicated" {
        return Ok(false);
    }
    let own = recorded_actor(ctx.actor_id);
    if own.is_some() && conflict.unblinded_by == own {
        return Ok(true);
    }
    let Some(position_id) = conflict.unblinded_by_position_id else {
        return Ok(false);
    };
    store::research_screening::position_held_by_tx(&mut *tx, ctx.tenant, position_id, own)
        .await
        .map_err(|error| store_error(error, "research.screen_conflicts"))
}

/// Build one conflict view: its decisions are visible only to the member who unblinded the
/// conflict, the holder of the unblinding seat, or anyone once the protocol version's
/// screening is complete.
async fn screening_conflict_view_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    conflict: &store::research_screening::ResearchScreeningConflictRow,
    completed: bool,
) -> Result<ScreeningConflictOut, ActionError> {
    let action = "research.screen_conflicts";
    let decisions = store::research_screening::decisions_current_tx(
        &mut *tx,
        ctx.tenant,
        conflict.protocol_version_id,
        Some(conflict.source_id),
        Some(&conflict.stage),
    )
    .await
    .map_err(|error| screening_error(error, action))?;
    let visible = completed || conflict_unblinded_for_caller_tx(&mut *tx, ctx, conflict).await?;
    let own = recorded_actor(ctx.actor_id);
    let decisions: Vec<BlindedDecisionOut> = decisions
        .iter()
        .filter(|row| row.round_number == conflict.round_number)
        .map(|row| {
            let show = visible || (own.is_some() && row.decided_by_user_id == own);
            blinded_decision_view(row, show)
        })
        .collect();
    let adjudication =
        store::research_screening::adjudication_get_tx(&mut *tx, ctx.tenant, conflict.id)
            .await
            .map_err(|error| screening_error(error, action))?;
    Ok(ScreeningConflictOut {
        id: conflict.id,
        protocol_version_id: conflict.protocol_version_id,
        source_id: conflict.source_id,
        stage: conflict.stage.clone(),
        round_number: conflict.round_number,
        status: conflict.status.clone(),
        opened_at: conflict.opened_at,
        blinded: !visible,
        unblinded_at: conflict.unblinded_at,
        unblinded_by_position_id: conflict.unblinded_by_position_id,
        unblinding_reason: conflict.unblinding_reason.clone(),
        resolved_at: conflict.resolved_at,
        decisions,
        adjudication: adjudication.as_ref().map(screening_adjudication_view),
    })
}

/// The closed screening-stage vocabulary — the migration's CHECK.
const SCREENING_STAGES: [&str; 2] = ["title_abstract", "full_text"];
/// The closed screening-conflict-status vocabulary.
const SCREENING_CONFLICT_STATUSES: [&str; 4] =
    ["open", "unblinded", "adjudicated", "resolved_consensus"];

// ── research.screen_* ────────────────────────────────────────────────────────────────────

/// Assign research sources to reviewer seats at one stage and round of a locked protocol
/// version.
#[crate::action(
    name = "research.screen_assign",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_screen_assign(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ScreenAssignIn,
) -> Result<ScreenAssignOut, ActionError> {
    let action = "research.screen_assign";
    if !SCREENING_STAGES.contains(&input.stage.as_str()) {
        return Err(invalid(
            "stage",
            "invalid_value",
            "stage is title_abstract or full_text",
        ));
    }
    if input.source_ids.is_empty() {
        return Err(invalid(
            "source_ids",
            "required",
            "at least one research source is required",
        ));
    }
    if input.reviewer_position_ids.is_empty() {
        return Err(invalid(
            "reviewer_position_ids",
            "required",
            "at least one reviewer seat is required",
        ));
    }
    if input.source_ids.len() > 500 || input.reviewer_position_ids.len() > 50 {
        return Err(invalid(
            "source_ids",
            "too_large",
            "at most 500 sources and 50 seats per call",
        ));
    }
    let round_number = input.round_number.unwrap_or(1);
    let mut assignments = Vec::new();
    for source_id in &input.source_ids {
        for reviewer_position_id in &input.reviewer_position_ids {
            let row = store::research_screening::assignment_assign_tx(
                &mut *tx,
                ctx.tenant,
                &store::research_screening::NewScreeningAssignment {
                    protocol_version_id: input.protocol_version_id,
                    source_id: *source_id,
                    stage: input.stage.clone(),
                    round_number,
                    reviewer_position_id: *reviewer_position_id,
                    assigned_by: recorded_actor(ctx.actor_id),
                },
            )
            .await
            .map_err(|error| screening_error(error, action))?;
            assignments.push(screening_assignment_view(&row));
        }
    }
    Ok(ScreenAssignOut { assignments })
}

/// Write one screening decision for a seat's assignment.
#[crate::action(
    name = "research.screen_decide",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_screen_decide(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ScreenDecideIn,
) -> Result<ScreeningDecisionOut, ActionError> {
    let action = "research.screen_decide";
    // R16-B: the pinned profile's `screening.decisions` vocabulary scopes the decision when the
    // assignment's protocol belongs to a project pinned to a profile.
    let assignment =
        store::research_screening::assignment_get_tx(&mut *tx, ctx.tenant, input.assignment_id)
            .await
            .map_err(|error| screening_error(error, action))?;
    if let Some(definition) = pinned_definition_for_protocol_tx(
        &mut *tx,
        ctx.tenant,
        Some(assignment.protocol_version_id),
        action,
    )
    .await?
        && let Err(detail) =
            store::research_profile::check_screening_decision(&definition, input.decision.trim())
    {
        return Err(invalid("decision", "invalid_value", detail));
    }
    let row = store::research_screening::decision_decide_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_screening::NewScreeningDecision {
            assignment_id: input.assignment_id,
            decision: input.decision,
            reason_code: input.reason_code.unwrap_or_default(),
            rationale: input.rationale.unwrap_or_default(),
            decided_by_user_id: recorded_actor(ctx.actor_id),
            decided_by_kind: proposed_kind(&ctx.actor_kind),
            supersedes_decision_id: input.supersedes_decision_id,
        },
    )
    .await
    .map_err(|error| screening_error(error, action))?;
    Ok(screening_decision_view(&row))
}

/// Read the current screening decisions of a protocol version; another seat's decision is
/// blinded until the item's conflict is unblinded or the screening completes.
#[crate::action(
    name = "research.screen_decisions",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_screen_decisions(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ScreenDecisionsIn,
) -> Result<ScreenDecisionsOut, ActionError> {
    let action = "research.screen_decisions";
    if let Some(stage) = input.stage.as_deref()
        && !SCREENING_STAGES.contains(&stage)
    {
        return Err(invalid(
            "stage",
            "invalid_value",
            "stage is title_abstract or full_text",
        ));
    }
    let completed =
        store::research_screening::result_get_tx(&mut *tx, ctx.tenant, input.protocol_version_id)
            .await
            .map_err(|error| screening_error(error, action))?
            .is_some();
    let decisions = store::research_screening::decisions_current_tx(
        &mut *tx,
        ctx.tenant,
        input.protocol_version_id,
        input.source_id,
        input.stage.as_deref(),
    )
    .await
    .map_err(|error| screening_error(error, action))?;
    let conflicts = store::research_screening::conflict_list_tx(
        &mut *tx,
        ctx.tenant,
        input.protocol_version_id,
        None,
    )
    .await
    .map_err(|error| screening_error(error, action))?;
    // Only a conflict the caller unblinded (acting member or held seat) reveals its
    // decisions before completion; another member's unblinded conflict stays blinded.
    let mut unblinded: Vec<(Uuid, String, i32)> = Vec::new();
    for conflict in &conflicts {
        if conflict_unblinded_for_caller_tx(&mut *tx, &ctx, conflict).await? {
            unblinded.push((
                conflict.source_id,
                conflict.stage.clone(),
                conflict.round_number,
            ));
        }
    }
    let own = recorded_actor(ctx.actor_id);
    let out = decisions
        .iter()
        .map(|row| {
            let show = completed
                || (own.is_some() && row.decided_by_user_id == own)
                || unblinded.iter().any(|(source_id, stage, round)| {
                    *source_id == row.source_id && *stage == row.stage && *round == row.round_number
                });
            blinded_decision_view(row, show)
        })
        .collect();
    Ok(ScreenDecisionsOut { decisions: out })
}

/// List the screening conflicts of a protocol version.
#[crate::action(
    name = "research.screen_conflicts",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_screen_conflicts(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ScreenConflictsIn,
) -> Result<ScreenConflictsOut, ActionError> {
    let action = "research.screen_conflicts";
    if let Some(status) = input.status.as_deref()
        && !SCREENING_CONFLICT_STATUSES.contains(&status)
    {
        return Err(invalid(
            "status",
            "invalid_value",
            "status is open, unblinded, adjudicated or resolved_consensus",
        ));
    }
    let completed =
        store::research_screening::result_get_tx(&mut *tx, ctx.tenant, input.protocol_version_id)
            .await
            .map_err(|error| screening_error(error, action))?
            .is_some();
    let conflicts = store::research_screening::conflict_list_tx(
        &mut *tx,
        ctx.tenant,
        input.protocol_version_id,
        input.status.as_deref(),
    )
    .await
    .map_err(|error| screening_error(error, action))?;
    let mut out = Vec::with_capacity(conflicts.len());
    for conflict in &conflicts {
        out.push(screening_conflict_view_tx(&mut *tx, &ctx, conflict, completed).await?);
    }
    Ok(ScreenConflictsOut { conflicts: out })
}

/// Unblind one conflict to its adjudicator seat (a seat that is not a reviewer seat of the
/// item and is held by the actor).
#[crate::action(
    name = "research.screen_unblind",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_screen_unblind(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ScreenUnblindIn,
) -> Result<ScreeningConflictOut, ActionError> {
    let action = "research.screen_unblind";
    if ctx.actor_kind != "user" {
        return Err(ActionError::new(
            403,
            "screening_requires_human",
            format!(
                "{action}: unblinding a screening conflict is a person's decision, not a {} principal's",
                ctx.actor_kind
            ),
        ));
    }
    let conflict = store::research_screening::conflict_unblind_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_screening::NewScreeningUnblind {
            conflict_id: input.conflict_id,
            adjudicator_position_id: input.adjudicator_position_id,
            actor: recorded_actor(ctx.actor_id),
            reason: input.reason,
        },
    )
    .await
    .map_err(|error| screening_error(error, action))?;
    let completed = store::research_screening::result_get_tx(
        &mut *tx,
        ctx.tenant,
        conflict.protocol_version_id,
    )
    .await
    .map_err(|error| screening_error(error, action))?
    .is_some();
    screening_conflict_view_tx(&mut *tx, &ctx, &conflict, completed).await
}

/// Adjudicate one unblinded conflict; the adjudicator seat must be the unblinded seat, held
/// by the actor, and not a reviewer seat of the item.
#[crate::action(
    name = "research.screen_adjudicate",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_screen_adjudicate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ScreenAdjudicateIn,
) -> Result<ScreeningConflictOut, ActionError> {
    let action = "research.screen_adjudicate";
    if ctx.actor_kind != "user" {
        return Err(ActionError::new(
            403,
            "screening_requires_human",
            format!(
                "{action}: adjudicating a screening conflict is a person's decision, not a {} principal's",
                ctx.actor_kind
            ),
        ));
    }
    let conflict =
        store::research_screening::conflict_get_tx(&mut *tx, ctx.tenant, input.conflict_id)
            .await
            .map_err(|error| screening_error(error, action))?;
    if let Some(definition) = pinned_definition_for_protocol_tx(
        &mut *tx,
        ctx.tenant,
        Some(conflict.protocol_version_id),
        action,
    )
    .await?
        && let Err(detail) =
            store::research_profile::check_screening_decision(&definition, input.decision.trim())
    {
        return Err(invalid("decision", "invalid_value", detail));
    }
    let actor = recorded_actor(ctx.actor_id).ok_or_else(|| {
        invalid(
            "adjudicator_position_id",
            "required",
            "an adjudication names the acting member",
        )
    })?;
    let (conflict, _adjudication) = store::research_screening::conflict_adjudicate_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_screening::NewScreeningAdjudication {
            conflict_id: input.conflict_id,
            adjudicator_position_id: input.adjudicator_position_id,
            decision: input.decision,
            reason_code: input.reason_code.unwrap_or_default(),
            rationale: input.rationale,
            decided_by_user_id: actor,
        },
    )
    .await
    .map_err(|error| screening_error(error, action))?;
    let completed = store::research_screening::result_get_tx(
        &mut *tx,
        ctx.tenant,
        conflict.protocol_version_id,
    )
    .await
    .map_err(|error| screening_error(error, action))?
    .is_some();
    screening_conflict_view_tx(&mut *tx, &ctx, &conflict, completed).await
}

/// Compute the PRISMA flow of one protocol version from its rows.
#[crate::action(
    name = "research.flow",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_flow(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: FlowIn,
) -> Result<FlowOut, ActionError> {
    let action = "research.flow";
    let flow = store::research_screening::flow_tx(&mut *tx, ctx.tenant, input.protocol_version_id)
        .await
        .map_err(|error| screening_error(error, action))?;
    let result =
        store::research_screening::result_get_tx(&mut *tx, ctx.tenant, input.protocol_version_id)
            .await
            .map_err(|error| screening_error(error, action))?;
    Ok(FlowOut {
        protocol_version_id: input.protocol_version_id,
        counts: flow.counts,
        content_hash: flow.content_hash,
        completed: result.is_some(),
        result: result.as_ref().map(screening_result_view),
    })
}

/// Upsert the tenant auto-exclusion policy for one protocol (or the tenant default);
/// `active` refuses a policy missing any required field.
#[crate::action(
    name = "research.screen_policy_set",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_screen_policy_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ScreenPolicySetIn,
) -> Result<ScreeningPolicyOut, ActionError> {
    let action = "research.screen_policy_set";
    let row = store::research_screening::policy_set_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_screening::NewScreeningPolicy {
            protocol_id: input.protocol_id,
            status: input.status,
            validation_set: input.validation_set,
            error_thresholds: input.error_thresholds,
            monitoring: input.monitoring,
            verification_policy: input.verification_policy,
            reversible_audit: input.reversible_audit,
            actor: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| screening_error(error, action))?;
    Ok(screening_policy_view(&row))
}

/// Read the effective auto-exclusion policy of one protocol (or the tenant default).
#[crate::action(
    name = "research.screen_policy_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_screen_policy_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ScreenPolicyGetIn,
) -> Result<ScreenPolicyGetOut, ActionError> {
    let action = "research.screen_policy_get";
    let policy = store::research_screening::policy_get_tx(&mut *tx, ctx.tenant, input.protocol_id)
        .await
        .map_err(|error| screening_error(error, action))?;
    Ok(ScreenPolicyGetOut {
        policy: policy.as_ref().map(screening_policy_view),
    })
}

/// Open the human-only `research.screening.complete` gate that freezes one protocol version's
/// screening with its computed flow snapshot.
#[crate::action(
    name = "research.screen_complete",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_screen_complete(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ScreenCompleteIn,
) -> Result<GateOut, ActionError> {
    let action = "research.screen_complete";
    let version = store::research_screening::screen_complete_check_tx(
        &mut *tx,
        ctx.tenant,
        input.protocol_version_id,
    )
    .await
    .map_err(|error| screening_error(error, action))?;
    let protocol =
        store::research_protocol::protocol_get_tx(&mut *tx, ctx.tenant, version.protocol_id)
            .await
            .map_err(|error| protocol_error(error, action))?;
    let target = format!("{PROTOCOL_VERSION_TARGET_PREFIX}{}", version.id);
    let project_id = protocol.project_id;
    let meta = json!({
        "target": target,
        "description": format!(
            "Complete screening for research protocol {} version {} (content {})",
            protocol.key, version.version_no, version.content_hash
        ),
        "protocol_id": version.protocol_id,
        "protocol_version_id": version.id,
        "content_hash": version.content_hash,
    });
    open_research_gate_tx(
        &mut *tx,
        &ctx,
        GATE_SCREENING_COMPLETE,
        target,
        project_id,
        meta,
        action,
    )
    .await
}

/// Append a proposal-only screening prioritisation score; it never writes a decision.
#[crate::action(
    name = "research.screen_score",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_screen_score(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ScreenScoreIn,
) -> Result<ScreeningScoreOut, ActionError> {
    let action = "research.screen_score";
    let features = json_object_or_empty(input.features, "features")?;
    let row = store::research_screening::score_propose_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_screening::NewScreeningScore {
            protocol_version_id: input.protocol_version_id,
            source_id: input.source_id,
            stage: input.stage,
            round_number: input.round_number.unwrap_or(1),
            score: input.score,
            rank: input.rank,
            scorer: input.scorer,
            rationale: input.rationale.unwrap_or_default(),
            features,
            proposed_by: recorded_actor(ctx.actor_id),
            proposed_by_kind: proposed_kind(&ctx.actor_kind),
        },
    )
    .await
    .map_err(|error| screening_error(error, action))?;
    Ok(screening_score_view(&row))
}

// ── research.dedupe_* ────────────────────────────────────────────────────────────────────

/// Propose duplicate clusters over the research sources of one protocol version.
#[crate::action(
    name = "research.dedupe_cluster",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_dedupe_cluster(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DedupeClusterIn,
) -> Result<DedupeClustersOut, ActionError> {
    let action = "research.dedupe_cluster";
    let clusters: Vec<store::research_dedupe::NewDedupeCluster> = input
        .clusters
        .iter()
        .map(|cluster| store::research_dedupe::NewDedupeCluster {
            cluster_key: cluster.cluster_key.clone(),
            members: cluster
                .members
                .iter()
                .map(|member| store::research_dedupe::NewDedupeMember {
                    source_id: member.source_id,
                    score: member.score,
                    matched_on: member.matched_on.clone().unwrap_or_default(),
                })
                .collect(),
        })
        .collect();
    let views = store::research_dedupe::cluster_propose_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_dedupe::NewDedupeClusters {
            protocol_version_id: input.protocol_version_id,
            clusters,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| dedupe_error(error, action))?;
    Ok(DedupeClustersOut {
        clusters: views.iter().map(dedupe_cluster_view).collect(),
    })
}

/// Resolve one duplicate cluster: `merge` (with a member survivor), `split` or `no_match`.
#[crate::action(
    name = "research.dedupe_resolve",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_dedupe_resolve(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DedupeResolveIn,
) -> Result<DedupeClusterOut, ActionError> {
    let action = "research.dedupe_resolve";
    if ctx.actor_kind != "user" {
        return Err(ActionError::new(
            403,
            "dedupe_resolve_requires_human",
            format!(
                "research.dedupe_resolve: duplicate-cluster survivorship is a person's decision, not a {} principal's",
                ctx.actor_kind
            ),
        ));
    }
    let view = store::research_dedupe::resolution_resolve_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_dedupe::NewDedupeResolution {
            cluster_id: input.cluster_id,
            resolution: input.resolution,
            survivor_source_id: input.survivor_source_id,
            rationale: input.rationale,
            decided_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| dedupe_error(error, action))?;
    Ok(dedupe_cluster_view(&view))
}

/// List the duplicate clusters of one protocol version.
#[crate::action(
    name = "research.dedupe_list",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_dedupe_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DedupeListIn,
) -> Result<DedupeClustersOut, ActionError> {
    let action = "research.dedupe_list";
    let views =
        store::research_dedupe::cluster_list_tx(&mut *tx, ctx.tenant, input.protocol_version_id)
            .await
            .map_err(|error| dedupe_error(error, action))?;
    Ok(DedupeClustersOut {
        clusters: views.iter().map(dedupe_cluster_view).collect(),
    })
}

// ── R5 — analysis specs, runs and the manifest ───────────────────────────────────────────

fn analysis_error(
    error: store::research_analysis::ResearchAnalysisStoreError,
    action: &str,
) -> ActionError {
    use store::research_analysis::ResearchAnalysisStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound(what) => ActionError::resource_not_found(&format!("such {what}")),
        E::Invalid(detail) => invalid("analysis", "invalid_value", detail),
    }
}

/// Refuse an analysis whose input is evidence whose rights snapshot denies processing
/// (`process: false` or `store: false`) — the analysis-input predicate (`R16-B`).
async fn ensure_analysis_input_rights_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    inputs: &[store::research_analysis::AnalysisInputRef],
    action: &str,
) -> Result<(), ActionError> {
    // R20 adversarial audit fix: an observation or claim input resolves to its evidence rows
    // (claim -> links -> evidence; observation -> evidence), and a document input resolves to
    // its linked research sources, so a `process: false` snapshot cannot be laundered through
    // an indirect analysis input.
    let mut evidence_ids: Vec<Uuid> = Vec::new();
    for input in inputs {
        match input.kind.as_str() {
            "research_evidence" => evidence_ids.push(input.id),
            "research_observation" => {
                let row =
                    store::research_observation::observation_get_tx(&mut *conn, tenant, input.id)
                        .await
                        .map_err(|error| observation_error(error, action))?;
                evidence_ids.push(row.evidence_id);
            }
            "research_claim" => {
                let links =
                    store::research_claim::claim_links_list_tx(&mut *conn, tenant, input.id)
                        .await
                        .map_err(|error| claim_error(error, action))?;
                for link in links {
                    evidence_ids.push(link.evidence_id);
                }
            }
            "document" => {
                ensure_document_source_rights_tx(&mut *conn, tenant, input.id, action).await?;
            }
            _ => {}
        }
    }
    let mut seen: Vec<Uuid> = Vec::new();
    for evidence_id in evidence_ids {
        if seen.contains(&evidence_id) {
            continue;
        }
        seen.push(evidence_id);
        let row = store::research_evidence::evidence_get_tx(&mut *conn, tenant, evidence_id)
            .await
            .map_err(|error| evidence_error(error, action))?;
        let verdict = store::research_rights::evaluate_subject_use_tx(
            &mut *conn,
            tenant,
            "evidence",
            Some(row.id),
            &row.rights,
            action,
            "analysis_input",
            &store::research_rights::UseCheck::default(),
        )
        .await
        .map_err(|error| rights_grant_error(error, action))?;
        if !verdict.allowed {
            return Err(rights_denied(format!(
                "{action}: the rights snapshot of evidence {} forbids use as an analysis input ({})",
                row.id,
                verdict.reason.unwrap_or("denied")
            )));
        }
    }
    Ok(())
}

/// R16-B: refuse a model draft (`research.extract_propose` / `research.appraise_draft` generate
/// paths) whose referenced evidence forbids use as an analysis input or display: the evidence
/// (and the content derived from it) is sent to the inference router, so the analysis-input and
/// display predicates of the rights snapshot both bind.
async fn ensure_draft_evidence_rights_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    evidence_ids: &[Uuid],
    action: &str,
) -> Result<(), ActionError> {
    let mut seen: Vec<Uuid> = Vec::with_capacity(evidence_ids.len());
    for evidence_id in evidence_ids {
        if seen.contains(evidence_id) {
            continue;
        }
        seen.push(*evidence_id);
        let row = store::research_evidence::evidence_get_tx(&mut *conn, tenant, *evidence_id)
            .await
            .map_err(|error| evidence_error(error, action))?;
        for basis in ["model_inference", "analysis_input", "display"] {
            let verdict = store::research_rights::evaluate_subject_use_tx(
                &mut *conn,
                tenant,
                "evidence",
                Some(row.id),
                &row.rights,
                action,
                basis,
                &store::research_rights::UseCheck::default(),
            )
            .await
            .map_err(|error| rights_grant_error(error, action))?;
            if !verdict.allowed {
                return Err(rights_denied(format!(
                    "{action}: the rights snapshot of evidence {} forbids {basis} ({})",
                    row.id,
                    verdict.reason.unwrap_or("denied")
                )));
            }
        }
    }
    Ok(())
}

/// The evidence ids captured over one document, for the drafting rights gate. Every row is
/// returned (no cap): a restricted evidence row past the thousandth still forbids the draft
/// (R20 adversarial audit fix).
async fn document_evidence_ids_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    document_id: Uuid,
    action: &str,
) -> Result<Vec<Uuid>, ActionError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM research_evidence
          WHERE tenant_id = $1 AND document_id = $2
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(document_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(ids)
}

/// R20-AUDIT-9: a document drafted through inference may belong to research sources that carry
/// their own rights snapshot (with no evidence rows yet); the analysis-input and display
/// predicates refuse the draft before the body leaves the tenant.
async fn ensure_document_source_rights_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    document_id: Uuid,
    action: &str,
) -> Result<(), ActionError> {
    let rows: Vec<(Uuid, Value)> = sqlx::query_as(
        "SELECT id, rights FROM research_source
          WHERE tenant_id = $1 AND document_id = $2
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(document_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(|error| store_error(error, action))?;
    for (id, rights) in rows {
        for basis in ["model_inference", "analysis_input", "display"] {
            let verdict = store::research_rights::evaluate_subject_use_tx(
                &mut *conn,
                tenant,
                "source",
                Some(id),
                &rights,
                action,
                basis,
                &store::research_rights::UseCheck::default(),
            )
            .await
            .map_err(|error| rights_grant_error(error, action))?;
            if !verdict.allowed {
                return Err(rights_denied(format!(
                    "{action}: the rights snapshot of research source {id} forbids {basis} ({})",
                    verdict.reason.unwrap_or("denied")
                )));
            }
        }
    }
    Ok(())
}

/// Enforce capability-pack entitlement for one analysis method (`R16-B`): when the tenant has at
/// least one installed `research_pack` row, the method's providing pack must be listed in the
/// pinned profile's `enabled_packs` (when declared) and installed in the tenant. A tenant with
/// no installed pack keeps the profile-enabled-methods gate only.
async fn enforce_analysis_pack_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    definition: Option<&Value>,
    method: &str,
    action: &str,
) -> Result<(), ActionError> {
    let installed = store::research_pack::pack_list_tx(&mut *conn, tenant)
        .await
        .map_err(|error| pack_error(error, action))?;
    if installed.is_empty() {
        return Ok(());
    }
    let providers = store::research_pack::packs_for_method(method);
    if providers.is_empty() {
        return Ok(());
    }
    // R17-B: a method is entitled when ANY built-in pack whose `provides.methods` names it is
    // enabled by the pinned profile (when the profile declares `enabled_packs`) and installed in
    // the tenant — packs overlap (e.g. `experiment` is provided by market-research and
    // evidence-synthesis), so one provider is enough.
    let enabled: Option<Vec<String>> = definition
        .filter(|definition| {
            definition
                .get("enabled_packs")
                .is_some_and(|value| !value.is_null())
        })
        .map(store::research_pack::enabled_pack_keys);
    let enabled_providers: Vec<&str> = providers
        .iter()
        .copied()
        .filter(|pack| {
            enabled
                .as_ref()
                .is_none_or(|names| names.iter().any(|name| name.as_str() == *pack))
        })
        .collect();
    if enabled_providers.is_empty() {
        let list = providers.join(", ");
        return Err(invalid(
            "method",
            "invalid_value",
            format!(
                "the pinned research profile does not enable a capability pack that provides \
                 {method:?} (providing packs: {list})"
            ),
        ));
    }
    if !installed
        .iter()
        .any(|row| enabled_providers.contains(&row.key.as_str()))
    {
        let list = enabled_providers.join(", ");
        return Err(ActionError::new(
            403,
            "pack_not_installed",
            format!(
                "{action}: no capability pack that provides {method:?} is installed in this \
                 tenant (providing packs: {list}; research.pack_install)"
            ),
        ));
    }
    Ok(())
}

/// Validate the pinned profile's economic-model inputs for an economic analysis method (`R16-B`).
fn check_economic_model_parameters(
    definition: Option<&Value>,
    method: &str,
    parameters: &Value,
) -> Result<(), ActionError> {
    if !ECONOMIC_MODEL_METHODS.contains(&method) {
        return Ok(());
    }
    let Some(definition) = definition else {
        return Ok(());
    };
    if let Err(detail) =
        store::research_profile::check_economic_model_inputs(definition, parameters)
    {
        return Err(invalid("parameters", "invalid_value", detail));
    }
    Ok(())
}

fn analysis_document_error(
    error: store::document::DocumentStoreError,
    action: &str,
) -> ActionError {
    use store::document::DocumentStoreError as E;
    match error {
        E::NotFound => ActionError::resource_not_found("document"),
        E::VersionMismatch { current } => ActionError::precondition(format!(
            "{action}: the document is at version {}",
            current.get()
        )),
        E::BadCursor | E::Parent(_) => ActionError::internal(),
        E::Database(error) => store_error(error, action),
    }
}

/// `research.analysis_spec` input tolerance: each bound defaults to the method's default.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnalysisToleranceIn {
    /// Allowed relative difference; defaults to the method default.
    #[serde(default)]
    pub relative: Option<f64>,
    /// Allowed absolute difference; defaults to the method default.
    #[serde(default)]
    pub absolute: Option<f64>,
}

/// One typed input reference of an analysis spec.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnalysisInputIn {
    /// `research_evidence | research_observation | research_claim | research_corpus_version | document`.
    pub kind: String,
    /// The row id of that kind in this tenant.
    pub id: Uuid,
}

/// `research.analysis_spec` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnalysisSpecIn {
    /// The project the spec belongs to.
    pub project_id: Uuid,
    /// The protocol version the analysis belongs to, when named.
    #[serde(default)]
    pub protocol_version_id: Option<Uuid>,
    /// `meta_analysis | confidence_interval | trend | formal_translate | formal_verify |
    /// lean4_check | lean4_prove`.
    pub method: String,
    /// `exploratory | publication` (default `exploratory`; R20-C).
    #[serde(default)]
    pub use_mode: Option<String>,
    /// The estimand, free text.
    #[serde(default)]
    pub estimand: Option<String>,
    /// The closed method parameters (a JSON object).
    pub parameters: Value,
    /// The typed inputs (at least one).
    pub inputs: Vec<AnalysisInputIn>,
    /// The method tolerance; absent bounds default per method.
    #[serde(default)]
    pub tolerance: Option<AnalysisToleranceIn>,
}

/// `research.analysis_spec` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnalysisSpecOut {
    /// Spec id.
    pub spec_id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version, when named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol_version_id: Option<Uuid>,
    /// The method.
    pub method: String,
    /// `exploratory | publication` (R20-C).
    pub use_mode: String,
    /// The estimand.
    pub estimand: String,
    /// The parameters.
    pub parameters: Value,
    /// The ordered typed input refs.
    pub inputs: Value,
    /// The tolerance in force.
    pub tolerance: Value,
    /// The canonical content hash.
    pub canonical_hash: String,
    /// True when this call created the spec; false when it resolved to the existing row.
    pub created: bool,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

fn analysis_spec_view(
    row: &store::research_analysis::ResearchAnalysisSpecRow,
    created: bool,
) -> AnalysisSpecOut {
    AnalysisSpecOut {
        spec_id: row.id,
        project_id: row.project_id,
        protocol_version_id: row.protocol_version_id,
        method: row.method.clone(),
        use_mode: row.use_mode.clone(),
        estimand: row.estimand.clone(),
        parameters: row.parameters.clone(),
        inputs: row.inputs.clone(),
        tolerance: row.tolerance.clone(),
        canonical_hash: row.canonical_hash.clone(),
        created,
        created_at: row.created_at,
    }
}

/// `research.analysis_run` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnalysisRunIn {
    /// The spec to execute.
    pub spec_id: Uuid,
}

/// `research.analysis_run` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnalysisRunOut {
    /// Run id.
    pub run_id: Uuid,
    /// The spec executed.
    pub spec_id: Uuid,
    /// `in_process | engine_invoke`.
    pub executor_kind: String,
    /// The engine name.
    pub engine: String,
    /// The engine version.
    pub engine_version: String,
    /// `exploratory | publication`, copied from the spec (R20-C).
    pub use_mode: String,
    /// The seed, when the engine takes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<i64>,
    /// The engine `action_invocation` ids.
    pub invocation_ids: Vec<Uuid>,
    /// The hash-pinned result document.
    pub result_document_id: Uuid,
    /// The canonical result hash.
    pub result_hash: String,
    /// The canonical manifest.
    pub manifest: Value,
    /// The canonical manifest hash.
    pub manifest_hash: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

fn analysis_run_view(row: &store::research_analysis::ResearchAnalysisRunRow) -> AnalysisRunOut {
    AnalysisRunOut {
        run_id: row.id,
        spec_id: row.spec_id,
        executor_kind: row.executor_kind.clone(),
        engine: row.engine.clone(),
        engine_version: row.engine_version.clone(),
        use_mode: row.use_mode.clone(),
        seed: row.seed,
        invocation_ids: row.invocation_ids.clone(),
        result_document_id: row.result_document_id,
        result_hash: row.result_hash.clone(),
        manifest: row.manifest.clone(),
        manifest_hash: row.manifest_hash.clone(),
        created_at: row.created_at,
    }
}

/// `research.analysis_get` input — name `run_id`, `spec_id`, or neither to list.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnalysisGetIn {
    /// The run to read (with its spec).
    #[serde(default)]
    pub run_id: Option<Uuid>,
    /// The spec to read (with its runs).
    #[serde(default)]
    pub spec_id: Option<Uuid>,
    /// Filter the run list to one project.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// Run list size (default 20, at most 200).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.analysis_get` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnalysisGetOut {
    /// The spec named or the run's spec.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spec: Option<AnalysisSpecOut>,
    /// The run named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<AnalysisRunOut>,
    /// The matching runs, newest first.
    pub runs: Vec<AnalysisRunOut>,
}

/// The mutually exclusive verify/build target of `research.manifest_build` and
/// `research.snapshot_verify` (`R16-B`).
enum VerifyTarget {
    Run(Uuid),
    Output(Uuid),
    EvidenceSnapshot(Uuid),
}

/// Require exactly one of `run_id`, `output_id` or `evidence_snapshot_id`.
fn verify_target(
    run_id: Option<Uuid>,
    output_id: Option<Uuid>,
    evidence_snapshot_id: Option<Uuid>,
) -> Result<VerifyTarget, ActionError> {
    let count = u8::from(run_id.is_some())
        + u8::from(output_id.is_some())
        + u8::from(evidence_snapshot_id.is_some());
    if count != 1 {
        return Err(invalid(
            "run_id",
            "invalid_value",
            "name exactly one of run_id, output_id or evidence_snapshot_id",
        ));
    }
    if let Some(run_id) = run_id {
        Ok(VerifyTarget::Run(run_id))
    } else if let Some(output_id) = output_id {
        Ok(VerifyTarget::Output(output_id))
    } else if let Some(evidence_snapshot_id) = evidence_snapshot_id {
        Ok(VerifyTarget::EvidenceSnapshot(evidence_snapshot_id))
    } else {
        Err(invalid(
            "run_id",
            "invalid_value",
            "name exactly one of run_id, output_id or evidence_snapshot_id",
        ))
    }
}

/// `research.manifest_build` input — name exactly one of `run_id`, `output_id` or
/// `evidence_snapshot_id` (`R16-B`).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ManifestBuildIn {
    /// The run whose manifest is assembled from the rows.
    #[serde(default)]
    pub run_id: Option<Uuid>,
    /// The compiled research output whose manifest and artifact are verified (`R16-B`).
    #[serde(default)]
    pub output_id: Option<Uuid>,
    /// The evidence snapshot whose manifest and member hashes are verified (`R16-B`).
    #[serde(default)]
    pub evidence_snapshot_id: Option<Uuid>,
}

/// `research.manifest_build` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ManifestBuildOut {
    /// The run, when a run was targeted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// The output, when an output was targeted (`R16-B`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_id: Option<Uuid>,
    /// The evidence snapshot, when one was targeted (`R16-B`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_snapshot_id: Option<Uuid>,
    /// The manifest assembled from the current rows (or the stored manifest).
    pub manifest: Value,
    /// Its canonical hash.
    pub manifest_hash: String,
    /// The manifest hash recorded on the target.
    pub recorded_manifest_hash: String,
    /// True when the assembled manifest is identical to the recorded one (or the target
    /// verified).
    pub matches: bool,
    /// True when the targeted output or evidence snapshot verified (absent for a run).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified: Option<bool>,
    /// The verified output's artifact hash, when an output was targeted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact_hash: Option<String>,
    /// The verified evidence snapshot's canonical content hash, when one was targeted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot_hash: Option<String>,
    /// Every mismatch found (empty when verified).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mismatches: Vec<String>,
}

/// `research.snapshot_verify` input — name exactly one of `run_id`, `output_id` or
/// `evidence_snapshot_id` (`R16-B`).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SnapshotVerifyIn {
    /// The run whose snapshot is verified.
    #[serde(default)]
    pub run_id: Option<Uuid>,
    /// The compiled research output whose artifact and documents are verified (`R16-B`).
    #[serde(default)]
    pub output_id: Option<Uuid>,
    /// The evidence snapshot whose hash and member hashes are verified (`R16-B`).
    #[serde(default)]
    pub evidence_snapshot_id: Option<Uuid>,
    /// Re-fetch externally sourced input documents when the webscraper is configured (default
    /// true).
    #[serde(default)]
    pub refetch: Option<bool>,
}

/// One failed hash or ledger check.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SnapshotIssueOut {
    /// The manifest item that failed.
    pub item: String,
    /// What the manifest recorded.
    pub expected: String,
    /// What is read now.
    pub actual: String,
}

/// One externally sourced input document re-fetch result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SnapshotExternalOut {
    /// The input kind (`document`).
    pub kind: String,
    /// The input row id.
    pub id: Uuid,
    /// The recorded external URL.
    pub url: String,
    /// `unchanged | drifted | unavailable | not_checked`.
    pub status: String,
    /// The recorded content hash.
    pub recorded_hash: String,
    /// The re-fetched content hash, when the fetch succeeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_hash: Option<String>,
    /// Why the fetch was unavailable or skipped, when it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// `research.snapshot_verify` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SnapshotVerifyOut {
    /// The run verified, when a run was targeted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// The output verified, when an output was targeted (`R16-B`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_id: Option<Uuid>,
    /// The evidence snapshot verified, when one was targeted (`R16-B`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_snapshot_id: Option<Uuid>,
    /// True when no hash or ledger check failed.
    pub intact: bool,
    /// The failed checks (empty when intact).
    pub issues: Vec<SnapshotIssueOut>,
    /// Every mismatch found for an output or evidence snapshot (empty when intact).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mismatches: Vec<String>,
    /// The external input re-fetch results.
    pub external: Vec<SnapshotExternalOut>,
    /// The result hash recorded on the run (or the output artifact / snapshot content hash).
    pub result_hash: String,
    /// The manifest hash recorded on the run (empty for an output or evidence snapshot target).
    pub manifest_hash: String,
    /// The verified output's artifact hash, when an output was targeted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact_hash: Option<String>,
    /// The verified evidence snapshot's content hash, when one was targeted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot_hash: Option<String>,
}

/// `research.analysis_run` metadata parameter fields for meta_analysis.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MetaStudyParam {
    effect_size: f64,
    standard_error: f64,
    sample_size: i64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MetaAnalysisParams {
    studies: Vec<MetaStudyParam>,
    #[serde(default)]
    method: Option<String>,
    #[serde(default)]
    confidence_level: Option<f64>,
    /// `dl` (default DerSimonian-Laird), `reml` (REML tau^2) or `hk` (REML + Hartung-Knapp).
    #[serde(default)]
    estimator: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct IntervalParams {
    values: Vec<f64>,
    #[serde(default)]
    confidence_level: Option<f64>,
    #[serde(default)]
    method: Option<String>,
    #[serde(default)]
    n_bootstrap: Option<u32>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TrendPointParam {
    timestamp: f64,
    value: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TrendParams {
    data: Vec<TrendPointParam>,
    #[serde(default)]
    test: Option<String>,
}

fn bad_parameter(detail: impl Into<String>) -> ActionError {
    invalid("parameters", "invalid_value", detail)
}

// ── R13-C — the wider analysis engines ──────────────────────────────────────────────────

/// `research.analysis_run` parameters for `diagnostic_accuracy`: a 2x2 confusion table.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DiagnosticAccuracyParams {
    tp: i64,
    fp: i64,
    #[serde(rename = "fn")]
    fn_count: i64,
    tn: i64,
}

/// `research.analysis_run` parameters for `experiment`: one arm of a two-arm comparison.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExperimentArmParam {
    n: i64,
    mean: f64,
    sd: f64,
}

/// `research.analysis_run` parameters for `experiment`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExperimentParams {
    control: ExperimentArmParam,
    treatment: ExperimentArmParam,
    #[serde(default)]
    confidence_level: Option<f64>,
}

/// One chance branch of a decision-tree strategy.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DecisionBranchParam {
    probability: f64,
    cost: f64,
    qaly: f64,
}

/// One strategy of a decision tree.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DecisionStrategyParam {
    name: String,
    branches: Vec<DecisionBranchParam>,
}

/// `research.analysis_run` parameters for `decision_tree`. The optional economic-model metadata
/// fields carry a pinned profile's `economic_model.inputs` (`R16-B`) and are accepted (ignored
/// by this engine) so a profile-required economic analysis can pass them.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct DecisionTreeParams {
    strategies: Vec<DecisionStrategyParam>,
    #[serde(default)]
    perspective: Option<String>,
    #[serde(default)]
    time_horizon: Option<String>,
    #[serde(default)]
    discount_rate: Option<f64>,
    #[serde(default)]
    cycle_length: Option<f64>,
}

/// One Markov model: the transition matrix, state costs and utilities.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MarkovModelParam {
    #[serde(default)]
    initial: Option<std::collections::BTreeMap<String, f64>>,
    transition: Vec<Vec<f64>>,
    costs: std::collections::BTreeMap<String, f64>,
    utilities: std::collections::BTreeMap<String, f64>,
}

/// `research.analysis_run` parameters for `markov_cohort`: a cohort model and, optionally,
/// its comparator.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct MarkovCohortParams {
    states: Vec<String>,
    cycles: i64,
    initial: std::collections::BTreeMap<String, f64>,
    transition: Vec<Vec<f64>>,
    costs: std::collections::BTreeMap<String, f64>,
    utilities: std::collections::BTreeMap<String, f64>,
    #[serde(default)]
    discount_rate: Option<f64>,
    #[serde(default)]
    cycle_length: Option<f64>,
    #[serde(default)]
    comparator: Option<MarkovModelParam>,
    #[serde(default)]
    perspective: Option<String>,
    #[serde(default)]
    time_horizon: Option<String>,
}

/// `research.analysis_run` parameters for `cost_effectiveness` (R14-B): one arm's cost and
/// effect.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CostEffectivenessArmParam {
    cost: f64,
    effect: f64,
}

/// `research.analysis_run` parameters for `cost_effectiveness` (R14-B), with the optional
/// economic-model inputs a pinned profile may require (`R16-B`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct CostEffectivenessParams {
    comparator: CostEffectivenessArmParam,
    intervention: CostEffectivenessArmParam,
    willingness_to_pay: f64,
    #[serde(default)]
    perspective: Option<String>,
    #[serde(default)]
    time_horizon: Option<String>,
    #[serde(default)]
    discount_rate: Option<f64>,
    #[serde(default)]
    cycle_length: Option<f64>,
}

/// `research.analysis_run` parameters for `budget_impact` (R14-B).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct BudgetImpactParams {
    years: i64,
    population: f64,
    uptake: Vec<f64>,
    annual_cost: f64,
    #[serde(default)]
    discount_rate: Option<f64>,
    #[serde(default)]
    perspective: Option<String>,
    #[serde(default)]
    time_horizon: Option<String>,
    #[serde(default)]
    cycle_length: Option<f64>,
}

/// One study of a `rate_meta` pool (R14-B).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RateMetaStudyParam {
    events: i64,
    n: i64,
}

/// `research.analysis_run` parameters for `rate_meta` (R14-B), with the optional economic-model
/// inputs a pinned profile may require (`R16-B`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct RateMetaParams {
    studies: Vec<RateMetaStudyParam>,
    transform: String,
    #[serde(default)]
    confidence_level: Option<f64>,
    #[serde(default)]
    perspective: Option<String>,
    #[serde(default)]
    time_horizon: Option<String>,
    #[serde(default)]
    discount_rate: Option<f64>,
    #[serde(default)]
    cycle_length: Option<f64>,
}

/// One parameter distribution of a probabilistic sensitivity analysis (`R16-B`): a closed
/// distribution family (`normal | beta | uniform | triangular | gamma`) parameterised by mean
/// and standard deviation.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PsaDistributionParam {
    dist: String,
    mean: f64,
    sd: f64,
}

/// `research.analysis_run` parameters for `probabilistic_analysis` (`R16-B`): seeded Monte Carlo
/// over independent mean/sd-distributed parameters with one or more outcome expressions.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct ProbabilisticAnalysisParams {
    seed: i64,
    #[serde(default)]
    n_samples: Option<usize>,
    #[serde(default)]
    confidence_level: Option<f64>,
    distributions: std::collections::BTreeMap<String, PsaDistributionParam>,
    #[serde(alias = "outcomes", alias = "outcome_expression")]
    outcome: Value,
    #[serde(default, alias = "comparator_outcome")]
    comparator: Option<Value>,
    #[serde(default)]
    perspective: Option<String>,
    #[serde(default)]
    time_horizon: Option<String>,
    #[serde(default)]
    discount_rate: Option<f64>,
    #[serde(default)]
    cycle_length: Option<f64>,
}

/// One validated PSA distribution, pre-parameterised from mean/sd.
#[derive(Clone, Copy, Debug)]
enum PsaShape {
    Normal { mean: f64, sd: f64 },
    Beta { alpha: f64, beta: f64 },
    Uniform { low: f64, high: f64 },
    Triangular { low: f64, mode: f64, high: f64 },
    Gamma { shape: f64, scale: f64 },
}

impl PsaShape {
    /// One deterministic sample from the shape using the seeded generator.
    fn sample(self, rng: &mut PsaRng) -> f64 {
        match self {
            PsaShape::Normal { mean, sd } => mean + sd * rng.next_normal(),
            PsaShape::Beta { alpha, beta } => {
                let a = psa_sample_gamma(rng, alpha);
                let b = psa_sample_gamma(rng, beta);
                if a + b <= 0.0 { 0.0 } else { a / (a + b) }
            }
            PsaShape::Uniform { low, high } => low + (high - low) * rng.next_unit(),
            PsaShape::Triangular { low, mode, high } => {
                let u = rng.next_unit();
                let split = (mode - low) / (high - low);
                if u < split {
                    low + ((high - low) * (mode - low) * u).sqrt()
                } else {
                    high - ((high - low) * (high - mode) * (1.0 - u)).sqrt()
                }
            }
            PsaShape::Gamma { shape, scale } => psa_sample_gamma(rng, shape) * scale,
        }
    }
}

/// A deterministic splitmix64 generator — no wall-clock or OS entropy input.
struct PsaRng {
    state: u64,
}

impl PsaRng {
    fn new(seed: i64) -> Self {
        Self { state: seed as u64 }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A 53-bit uniform in (0, 1): strictly positive so a Box-Muller log never sees zero.
    fn next_unit(&mut self) -> f64 {
        let bits = self.next_u64() >> 11;
        (bits as f64 + 1.0) / ((1_u64 << 53) as f64 + 2.0)
    }

    /// A standard-normal draw (Box-Muller).
    fn next_normal(&mut self) -> f64 {
        let u1 = self.next_unit();
        let u2 = self.next_unit();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

/// Marsaglia-Tsang gamma sample for shape > 0 (a shape below 1 is boosted by `U^(1/shape)`).
fn psa_sample_gamma(rng: &mut PsaRng, shape: f64) -> f64 {
    if shape < 1.0 {
        let u = rng.next_unit();
        return psa_sample_gamma(rng, shape + 1.0) * u.powf(1.0 / shape);
    }
    let d = shape - 1.0 / 3.0;
    let c = 1.0 / (9.0 * d).sqrt();
    loop {
        let x = rng.next_normal();
        let v = (1.0 + c * x).powi(3);
        if v <= 0.0 {
            continue;
        }
        let u = rng.next_unit();
        if u < 1.0 - 0.0331 * x.powi(4) {
            return d * v;
        }
        if u.ln() < 0.5 * x * x + d * (1.0 - v + v.ln()) {
            return d * v;
        }
    }
}

/// One token of an outcome expression over PSA distribution names.
#[derive(Clone, Debug, PartialEq)]
enum PsaToken {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
}

fn psa_tokenize(expression: &str) -> Result<Vec<PsaToken>, String> {
    let chars: Vec<char> = expression.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if ch.is_whitespace() {
            index += 1;
            continue;
        }
        match ch {
            '+' => {
                tokens.push(PsaToken::Plus);
                index += 1;
            }
            '-' => {
                tokens.push(PsaToken::Minus);
                index += 1;
            }
            '*' => {
                tokens.push(PsaToken::Star);
                index += 1;
            }
            '/' => {
                tokens.push(PsaToken::Slash);
                index += 1;
            }
            '(' => {
                tokens.push(PsaToken::LParen);
                index += 1;
            }
            ')' => {
                tokens.push(PsaToken::RParen);
                index += 1;
            }
            _ if ch.is_ascii_alphabetic() || ch == '_' => {
                let start = index;
                while index < chars.len()
                    && (chars[index].is_ascii_alphanumeric() || chars[index] == '_')
                {
                    index += 1;
                }
                tokens.push(PsaToken::Ident(chars[start..index].iter().collect()));
            }
            _ if ch.is_ascii_digit() || ch == '.' => {
                let start = index;
                let mut seen_dot = false;
                while index < chars.len()
                    && (chars[index].is_ascii_digit() || (chars[index] == '.' && !seen_dot))
                {
                    if chars[index] == '.' {
                        seen_dot = true;
                    }
                    index += 1;
                }
                let text: String = chars[start..index].iter().collect();
                let value: f64 = text
                    .parse()
                    .map_err(|_| format!("invalid number {text:?} in outcome expression"))?;
                if !value.is_finite() {
                    return Err("outcome expression number is not finite".to_owned());
                }
                tokens.push(PsaToken::Number(value));
            }
            other => {
                return Err(format!(
                    "unexpected character {other:?} in outcome expression"
                ));
            }
        }
    }
    Ok(tokens)
}

/// Syntax and identifier validation for one tokenised outcome expression.
fn psa_validate_tokens(
    tokens: &[PsaToken],
    names: &std::collections::BTreeMap<String, PsaShape>,
) -> Result<(), String> {
    if tokens.is_empty() {
        return Err("outcome expression is empty".to_owned());
    }
    let mut depth: i32 = 0;
    let mut expect_operand = true;
    for token in tokens {
        match token {
            PsaToken::Number(value) => {
                if !value.is_finite() {
                    return Err("outcome expression number is not finite".to_owned());
                }
                if !expect_operand {
                    return Err("unexpected number in outcome expression".to_owned());
                }
                expect_operand = false;
            }
            PsaToken::Ident(name) => {
                if !names.contains_key(name.as_str()) {
                    return Err(format!("unknown parameter {name:?} in outcome expression"));
                }
                if !expect_operand {
                    return Err("unexpected parameter in outcome expression".to_owned());
                }
                expect_operand = false;
            }
            PsaToken::Plus | PsaToken::Minus => {
                expect_operand = true;
            }
            PsaToken::Star | PsaToken::Slash => {
                if expect_operand {
                    return Err("operator without a left operand in outcome expression".to_owned());
                }
                expect_operand = true;
            }
            PsaToken::LParen => {
                if !expect_operand {
                    return Err("unexpected '(' in outcome expression".to_owned());
                }
                depth += 1;
                expect_operand = true;
            }
            PsaToken::RParen => {
                if expect_operand {
                    return Err("unexpected ')' in outcome expression".to_owned());
                }
                depth -= 1;
                if depth < 0 {
                    return Err("unbalanced parentheses in outcome expression".to_owned());
                }
                expect_operand = false;
            }
        }
    }
    if depth != 0 {
        return Err("unbalanced parentheses in outcome expression".to_owned());
    }
    if expect_operand {
        return Err("outcome expression ends with an operator".to_owned());
    }
    Ok(())
}

/// Recursive-descent evaluator for one outcome expression over the sampled parameter values.
struct PsaExprParser<'a> {
    tokens: &'a [PsaToken],
    index: usize,
    values: &'a std::collections::BTreeMap<String, f64>,
}

impl<'a> PsaExprParser<'a> {
    fn parse(
        tokens: &'a [PsaToken],
        values: &'a std::collections::BTreeMap<String, f64>,
    ) -> Result<f64, String> {
        if tokens.is_empty() {
            return Err("outcome expression is empty".to_owned());
        }
        let mut parser = Self {
            tokens,
            index: 0,
            values,
        };
        let value = parser.expr()?;
        if parser.index != parser.tokens.len() {
            return Err("outcome expression has trailing tokens".to_owned());
        }
        if !value.is_finite() {
            return Err("outcome expression is not finite".to_owned());
        }
        Ok(value)
    }

    fn expr(&mut self) -> Result<f64, String> {
        let mut value = self.term()?;
        loop {
            match self.tokens.get(self.index) {
                Some(PsaToken::Plus) => {
                    self.index += 1;
                    value += self.term()?;
                }
                Some(PsaToken::Minus) => {
                    self.index += 1;
                    value -= self.term()?;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    fn term(&mut self) -> Result<f64, String> {
        let mut value = self.unary()?;
        loop {
            match self.tokens.get(self.index) {
                Some(PsaToken::Star) => {
                    self.index += 1;
                    value *= self.unary()?;
                }
                Some(PsaToken::Slash) => {
                    self.index += 1;
                    let rhs = self.unary()?;
                    if rhs == 0.0 {
                        return Err("division by zero in outcome expression".to_owned());
                    }
                    value /= rhs;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    fn unary(&mut self) -> Result<f64, String> {
        match self.tokens.get(self.index) {
            Some(PsaToken::Plus) => {
                self.index += 1;
                self.unary()
            }
            Some(PsaToken::Minus) => {
                self.index += 1;
                let value = self.unary()?;
                Ok(-value)
            }
            _ => self.primary(),
        }
    }

    fn primary(&mut self) -> Result<f64, String> {
        match self.tokens.get(self.index).cloned() {
            Some(PsaToken::Number(value)) => {
                self.index += 1;
                Ok(value)
            }
            Some(PsaToken::Ident(name)) => {
                self.index += 1;
                self.values
                    .get(name.as_str())
                    .copied()
                    .ok_or_else(|| format!("unknown parameter {name:?} in outcome expression"))
            }
            Some(PsaToken::LParen) => {
                self.index += 1;
                let value = self.expr()?;
                match self.tokens.get(self.index) {
                    Some(PsaToken::RParen) => {
                        self.index += 1;
                        Ok(value)
                    }
                    _ => Err("unbalanced parentheses in outcome expression".to_owned()),
                }
            }
            _ => Err("unexpected token in outcome expression".to_owned()),
        }
    }
}

/// Parse the `outcome` / `comparator` parameter: one expression string (named `outcome`) or an
/// object mapping outcome names to expressions.
fn psa_outcomes(
    raw: &Value,
    field: &str,
) -> Result<std::collections::BTreeMap<String, String>, ActionError> {
    match raw {
        Value::String(expression) => {
            let expression = expression.trim();
            if expression.is_empty() {
                return Err(bad_parameter(format!("{field} must not be empty")));
            }
            let mut outcomes = std::collections::BTreeMap::new();
            outcomes.insert("outcome".to_owned(), expression.to_owned());
            Ok(outcomes)
        }
        Value::Object(map) => {
            if map.is_empty() {
                return Err(bad_parameter(format!(
                    "{field} must name at least one outcome expression"
                )));
            }
            let mut outcomes = std::collections::BTreeMap::new();
            for (name, value) in map {
                let Some(expression) = value.as_str() else {
                    return Err(bad_parameter(format!(
                        "{field}.{name} must be a string outcome expression"
                    )));
                };
                let expression = expression.trim();
                if name.trim().is_empty() || expression.is_empty() {
                    return Err(bad_parameter(format!(
                        "{field} outcome names and expressions must not be empty"
                    )));
                }
                outcomes.insert(name.clone(), expression.to_owned());
            }
            Ok(outcomes)
        }
        _ => Err(bad_parameter(format!(
            "{field} is an expression string or an object of named expressions"
        ))),
    }
}

/// Summary statistics of one sample vector: mean, population sd, the 5th/50th/95th quantiles
/// and the confidence interval at `confidence_level` (linear-interpolated empirical quantiles).
fn psa_summary(values: &[f64], confidence_level: f64) -> Result<Value, ActionError> {
    if values.is_empty() {
        return Err(bad_parameter("a PSA sample vector is empty"));
    }
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
    let sd = variance.sqrt();
    let mut sorted = values.to_vec();
    sorted.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    let quantile = |q: f64| -> f64 {
        let position = q.clamp(0.0, 1.0) * (sorted.len() - 1) as f64;
        let lower = position.floor() as usize;
        let upper = position.ceil() as usize;
        if lower == upper {
            return sorted[lower];
        }
        let weight = position - lower as f64;
        sorted[lower] * (1.0 - weight) + sorted[upper] * weight
    };
    let alpha = (1.0 - confidence_level) / 2.0;
    let p05 = quantile(0.05);
    let p50 = quantile(0.50);
    let p95 = quantile(0.95);
    let ci_lower = quantile(alpha);
    let ci_upper = quantile(1.0 - alpha);
    for (label, value) in [
        ("mean", mean),
        ("sd", sd),
        ("p05", p05),
        ("p50", p50),
        ("p95", p95),
        ("ci_lower", ci_lower),
        ("ci_upper", ci_upper),
    ] {
        if !value.is_finite() {
            return Err(bad_parameter(format!(
                "the PSA outcome summary {label} is not a finite number"
            )));
        }
    }
    Ok(json!({
        "mean": mean,
        "sd": sd,
        "p05": p05,
        "p50": p50,
        "p95": p95,
        "ci_lower": ci_lower,
        "ci_upper": ci_upper,
    }))
}

/// `probabilistic_analysis` (`R16-B`) — seeded Monte Carlo PSA: sample each declared
/// distribution independently (`n_samples` draws), evaluate the named outcome expression(s) per
/// sample, and report per-parameter means/quantiles, the expected outcome(s), the 90% CI and —
/// when a comparator expression is given — the incremental result and ICER. The same seed and
/// parameters yield the identical result (and manifest) hash.
fn run_probabilistic_analysis(parameters: &Value) -> Result<Value, ActionError> {
    let params: ProbabilisticAnalysisParams = serde_json::from_value(parameters.clone())
        .map_err(|error| bad_parameter(format!("probabilistic_analysis parameters: {error}")))?;
    let n_samples = params.n_samples.unwrap_or(1000);
    if !(100..=100_000).contains(&n_samples) {
        return Err(bad_parameter("n_samples must be between 100 and 100000"));
    }
    let confidence_level = params.confidence_level.unwrap_or(0.9);
    if !confidence_level.is_finite() || !(confidence_level > 0.0 && confidence_level < 1.0) {
        return Err(bad_parameter(
            "confidence_level must be between 0 and 1 (exclusive)",
        ));
    }
    if params.distributions.is_empty() || params.distributions.len() > 50 {
        return Err(bad_parameter(
            "distributions must contain between 1 and 50 parameters",
        ));
    }
    let mut shapes: std::collections::BTreeMap<String, PsaShape> =
        std::collections::BTreeMap::new();
    for (name, spec) in &params.distributions {
        if name.trim().is_empty()
            || !name
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
        {
            return Err(bad_parameter(format!(
                "distribution name {name:?} must be a non-empty identifier"
            )));
        }
        if !spec.mean.is_finite() || !spec.sd.is_finite() {
            return Err(bad_parameter(format!(
                "distribution {name:?} needs a finite mean and sd"
            )));
        }
        let shape = match spec.dist.trim() {
            "normal" => {
                if spec.sd < 0.0 {
                    return Err(bad_parameter(format!(
                        "distribution {name:?} sd must not be negative"
                    )));
                }
                PsaShape::Normal {
                    mean: spec.mean,
                    sd: spec.sd,
                }
            }
            "beta" => {
                if spec.sd <= 0.0 {
                    return Err(bad_parameter(format!(
                        "beta distribution {name:?} needs sd > 0"
                    )));
                }
                if !(0.0..1.0).contains(&spec.mean) {
                    return Err(bad_parameter(format!(
                        "beta distribution {name:?} mean must be in (0, 1)"
                    )));
                }
                let variance = spec.sd * spec.sd;
                let bound = spec.mean * (1.0 - spec.mean);
                if variance >= bound {
                    return Err(bad_parameter(format!(
                        "beta distribution {name:?} sd is too large for its mean"
                    )));
                }
                let k = bound / variance - 1.0;
                let alpha = spec.mean * k;
                let beta = (1.0 - spec.mean) * k;
                if !k.is_finite() || k <= 0.0 || !alpha.is_finite() || !beta.is_finite() {
                    return Err(bad_parameter(format!(
                        "beta distribution {name:?} shape is not finite"
                    )));
                }
                PsaShape::Beta { alpha, beta }
            }
            "uniform" => {
                if spec.sd <= 0.0 {
                    return Err(bad_parameter(format!(
                        "uniform distribution {name:?} needs sd > 0"
                    )));
                }
                let half = 3.0_f64.sqrt() * spec.sd;
                PsaShape::Uniform {
                    low: spec.mean - half,
                    high: spec.mean + half,
                }
            }
            "triangular" => {
                if spec.sd <= 0.0 {
                    return Err(bad_parameter(format!(
                        "triangular distribution {name:?} needs sd > 0"
                    )));
                }
                let half = 6.0_f64.sqrt() * spec.sd;
                PsaShape::Triangular {
                    low: spec.mean - half,
                    mode: spec.mean,
                    high: spec.mean + half,
                }
            }
            "gamma" => {
                if spec.mean <= 0.0 || spec.sd <= 0.0 {
                    return Err(bad_parameter(format!(
                        "gamma distribution {name:?} needs mean > 0 and sd > 0"
                    )));
                }
                let shape = (spec.mean / spec.sd) * (spec.mean / spec.sd);
                let scale = spec.sd * spec.sd / spec.mean;
                if !shape.is_finite() || !scale.is_finite() || shape <= 0.0 || scale <= 0.0 {
                    return Err(bad_parameter(format!(
                        "gamma distribution {name:?} shape or scale is not finite"
                    )));
                }
                PsaShape::Gamma { shape, scale }
            }
            other => {
                return Err(bad_parameter(format!(
                    "distribution {name:?} is {other:?}; dist is normal, beta, uniform, \
                     triangular or gamma"
                )));
            }
        };
        shapes.insert(name.clone(), shape);
    }
    let outcomes = psa_outcomes(&params.outcome, "outcome")?;
    let mut compiled_outcomes: std::collections::BTreeMap<String, Vec<PsaToken>> =
        std::collections::BTreeMap::new();
    for (name, expression) in &outcomes {
        let tokens = psa_tokenize(expression)
            .map_err(|detail| bad_parameter(format!("outcome {name:?}: {detail}")))?;
        psa_validate_tokens(&tokens, &shapes)
            .map_err(|detail| bad_parameter(format!("outcome {name:?}: {detail}")))?;
        compiled_outcomes.insert(name.clone(), tokens);
    }
    let comparator = match &params.comparator {
        Some(raw) => Some(psa_outcomes(raw, "comparator")?),
        None => None,
    };
    let mut compiled_comparator: std::collections::BTreeMap<String, Vec<PsaToken>> =
        std::collections::BTreeMap::new();
    if let Some(comparator) = &comparator {
        for (name, expression) in comparator {
            if !outcomes.contains_key(name.as_str()) {
                return Err(bad_parameter(format!(
                    "comparator outcome {name:?} has no matching outcome expression"
                )));
            }
            let tokens = psa_tokenize(expression)
                .map_err(|detail| bad_parameter(format!("comparator {name:?}: {detail}")))?;
            psa_validate_tokens(&tokens, &shapes)
                .map_err(|detail| bad_parameter(format!("comparator {name:?}: {detail}")))?;
            compiled_comparator.insert(name.clone(), tokens);
        }
    }
    let mut samples: std::collections::BTreeMap<String, Vec<f64>> = shapes
        .keys()
        .map(|name| (name.clone(), Vec::with_capacity(n_samples)))
        .collect();
    let mut outcome_samples: std::collections::BTreeMap<String, Vec<f64>> = outcomes
        .keys()
        .map(|name| (name.clone(), Vec::with_capacity(n_samples)))
        .collect();
    let mut incremental_samples: std::collections::BTreeMap<String, Vec<f64>> = compiled_comparator
        .keys()
        .map(|name| (name.clone(), Vec::with_capacity(n_samples)))
        .collect();
    let mut rng = PsaRng::new(params.seed);
    let mut values: std::collections::BTreeMap<String, f64> = std::collections::BTreeMap::new();
    for _ in 0..n_samples {
        values.clear();
        for (name, shape) in &shapes {
            let value = shape.sample(&mut rng);
            if !value.is_finite() {
                return Err(bad_parameter(format!(
                    "distribution {name:?} produced a non-finite sample"
                )));
            }
            values.insert(name.clone(), value);
            if let Some(column) = samples.get_mut(name.as_str()) {
                column.push(value);
            }
        }
        let mut outcome_now: std::collections::BTreeMap<String, f64> =
            std::collections::BTreeMap::new();
        for (name, tokens) in &compiled_outcomes {
            let value = PsaExprParser::parse(tokens, &values)
                .map_err(|detail| bad_parameter(format!("outcome {name:?}: {detail}")))?;
            outcome_now.insert(name.clone(), value);
            if let Some(column) = outcome_samples.get_mut(name.as_str()) {
                column.push(value);
            }
        }
        for (name, tokens) in &compiled_comparator {
            let comparator_value = PsaExprParser::parse(tokens, &values)
                .map_err(|detail| bad_parameter(format!("comparator {name:?}: {detail}")))?;
            let primary = outcome_now.get(name.as_str()).copied().unwrap_or(0.0);
            let delta = primary - comparator_value;
            if !delta.is_finite() {
                return Err(bad_parameter(format!(
                    "incremental outcome {name:?} is not a finite number"
                )));
            }
            if let Some(column) = incremental_samples.get_mut(name.as_str()) {
                column.push(delta);
            }
        }
    }
    let mut distribution_stats = serde_json::Map::new();
    for (name, values) in &samples {
        let mut summary = psa_summary(values, confidence_level)?;
        if let Some(spec) = params.distributions.get(name.as_str()) {
            summary["dist"] = json!(spec.dist.trim());
        }
        distribution_stats.insert(name.clone(), summary);
    }
    let mut outcome_stats = serde_json::Map::new();
    let mut expected_cost: Option<f64> = None;
    let mut expected_effect: Option<f64> = None;
    for (name, values) in &outcome_samples {
        let summary = psa_summary(values, confidence_level)?;
        let mean = summary.get("mean").and_then(Value::as_f64);
        if name == "cost" {
            expected_cost = mean;
        }
        if name == "effect" {
            expected_effect = mean;
        }
        outcome_stats.insert(name.clone(), summary);
    }
    let mut incremental_stats = serde_json::Map::new();
    let mut incremental_cost: Option<f64> = None;
    let mut incremental_effect: Option<f64> = None;
    for (name, values) in &incremental_samples {
        let summary = psa_summary(values, confidence_level)?;
        let mean = summary.get("mean").and_then(Value::as_f64);
        if name == "cost" {
            incremental_cost = mean;
        }
        if name == "effect" {
            incremental_effect = mean;
        }
        incremental_stats.insert(name.clone(), summary);
    }
    let icer = match (incremental_cost, incremental_effect) {
        (Some(cost), Some(effect)) if effect.abs() > 1e-12 => {
            let value = cost / effect;
            value.is_finite().then_some(value)
        }
        _ => None,
    };
    let mut result = json!({
        "method": "probabilistic_analysis",
        "seed": params.seed,
        "n_samples": n_samples,
        "confidence_level": confidence_level,
        "distributions": distribution_stats,
        "outcomes": outcome_stats,
    });
    if let Some(cost) = expected_cost {
        result["expected_cost"] = json!(cost);
    }
    if let Some(effect) = expected_effect {
        result["expected_effect"] = json!(effect);
    }
    if !incremental_stats.is_empty() {
        result["incremental"] = Value::Object(incremental_stats);
    }
    if let Some(cost) = incremental_cost {
        result["incremental_cost"] = json!(cost);
    }
    if let Some(effect) = incremental_effect {
        result["incremental_effect"] = json!(effect);
    }
    if let Some(icer) = icer {
        result["icer"] = json!(icer);
    }
    Ok(result)
}

/// The two-sided p-value of a standard-normal statistic `z`: `erfc(|z| / √2)`.
///
/// Abramowitz & Stegun 7.1.26 rational approximation of the complementary error function (max
/// absolute error 1.5e-7): deterministic, dependency-free, no wall-clock or RNG input.
fn two_sided_normal_p(z: f64) -> f64 {
    if !z.is_finite() {
        return if z.is_nan() { f64::NAN } else { 0.0 };
    }
    let x = z.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let poly = t
        * (0.254829592
            + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
    (poly * (-x * x).exp()).clamp(0.0, 1.0)
}

/// `diagnostic_accuracy` — the 2x2 counts to sensitivity, specificity, predictive values,
/// likelihood ratios, accuracy and prevalence. A zero denominator answers `null` for the
/// ratio it belongs to.
fn run_diagnostic_accuracy(parameters: &Value) -> Result<Value, ActionError> {
    let params: DiagnosticAccuracyParams = serde_json::from_value(parameters.clone())
        .map_err(|error| bad_parameter(format!("diagnostic_accuracy parameters: {error}")))?;
    for (label, value) in [
        ("tp", params.tp),
        ("fp", params.fp),
        ("fn", params.fn_count),
        ("tn", params.tn),
    ] {
        if value < 0 {
            return Err(bad_parameter(format!("{label} must not be negative")));
        }
    }
    let tp = params.tp as f64;
    let fp = params.fp as f64;
    let fn_count = params.fn_count as f64;
    let tn = params.tn as f64;
    let total = tp + fp + fn_count + tn;
    if total <= 0.0 {
        return Err(bad_parameter(
            "the 2x2 table must carry at least one subject",
        ));
    }
    let ratio = |numerator: f64, denominator: f64| -> Option<f64> {
        (denominator > 0.0).then_some(numerator / denominator)
    };
    let sensitivity = ratio(tp, tp + fn_count);
    let specificity = ratio(tn, tn + fp);
    let ppv = ratio(tp, tp + fp);
    let npv = ratio(tn, tn + fn_count);
    let positive_likelihood_ratio = match (sensitivity, specificity) {
        (Some(sens), Some(spec)) if spec < 1.0 => Some(sens / (1.0 - spec)),
        _ => None,
    };
    let negative_likelihood_ratio = match (sensitivity, specificity) {
        (Some(sens), Some(spec)) if spec > 0.0 => Some((1.0 - sens) / spec),
        _ => None,
    };
    Ok(json!({
        "tp": params.tp,
        "fp": params.fp,
        "fn": params.fn_count,
        "tn": params.tn,
        "sensitivity": sensitivity,
        "specificity": specificity,
        "ppv": ppv,
        "npv": npv,
        "positive_likelihood_ratio": positive_likelihood_ratio,
        "negative_likelihood_ratio": negative_likelihood_ratio,
        "accuracy": (tp + tn) / total,
        "prevalence": (tp + fn_count) / total,
    }))
}

/// `experiment` — a two-arm comparison (n, mean, sd per arm) to the difference in means, its
/// standard error, the z statistic, the two-sided p-value and the confidence interval.
fn run_experiment(parameters: &Value) -> Result<Value, ActionError> {
    let params: ExperimentParams = serde_json::from_value(parameters.clone())
        .map_err(|error| bad_parameter(format!("experiment parameters: {error}")))?;
    for (label, arm) in [
        ("control", &params.control),
        ("treatment", &params.treatment),
    ] {
        if arm.n < 2 {
            return Err(bad_parameter(format!("{label}.n must be at least 2")));
        }
        if !arm.mean.is_finite() || !arm.sd.is_finite() || arm.sd < 0.0 {
            return Err(bad_parameter(format!(
                "{label} needs a finite mean and a non-negative finite sd"
            )));
        }
    }
    let confidence_level = params.confidence_level.unwrap_or(0.95);
    if !(confidence_level > 0.0 && confidence_level < 1.0) {
        return Err(bad_parameter(
            "confidence_level must be between 0 and 1 (exclusive)",
        ));
    }
    let n_c = params.control.n as f64;
    let n_t = params.treatment.n as f64;
    let variance = params.treatment.sd * params.treatment.sd / n_t
        + params.control.sd * params.control.sd / n_c;
    let standard_error = variance.sqrt();
    if !standard_error.is_finite() || standard_error <= 0.0 {
        return Err(bad_parameter(
            "the standard error is zero: the arms report no variance or sample",
        ));
    }
    let difference = params.treatment.mean - params.control.mean;
    let statistic = difference / standard_error;
    let p_value = two_sided_normal_p(statistic);
    let z = conveyor_scientific::stats::z_critical(confidence_level);
    Ok(json!({
        "difference_in_means": difference,
        "standard_error": standard_error,
        "statistic": statistic,
        "p_value": p_value,
        "confidence_level": confidence_level,
        "ci_lower": difference - z * standard_error,
        "ci_upper": difference + z * standard_error,
        "control_n": params.control.n,
        "treatment_n": params.treatment.n,
    }))
}

/// `decision_tree` — expected cost, expected QALY and the ICER of every strategy against the
/// first (comparator) strategy.
fn run_decision_tree(parameters: &Value) -> Result<Value, ActionError> {
    let params: DecisionTreeParams = serde_json::from_value(parameters.clone())
        .map_err(|error| bad_parameter(format!("decision_tree parameters: {error}")))?;
    if params.strategies.is_empty() || params.strategies.len() > 20 {
        return Err(bad_parameter(
            "strategies must contain between 1 and 20 entries",
        ));
    }
    let mut expected = Vec::with_capacity(params.strategies.len());
    for strategy in &params.strategies {
        if strategy.name.trim().is_empty() {
            return Err(bad_parameter("every strategy carries a name"));
        }
        if strategy.branches.is_empty() || strategy.branches.len() > 200 {
            return Err(bad_parameter(format!(
                "strategy {:?} needs between 1 and 200 branches",
                strategy.name
            )));
        }
        let mut probability_sum = 0.0;
        let mut cost = 0.0;
        let mut qaly = 0.0;
        for branch in &strategy.branches {
            if !branch.probability.is_finite()
                || branch.probability < 0.0
                || branch.probability > 1.0
            {
                return Err(bad_parameter(format!(
                    "strategy {:?} has a branch probability outside [0, 1]",
                    strategy.name
                )));
            }
            if !branch.cost.is_finite() || !branch.qaly.is_finite() {
                return Err(bad_parameter(format!(
                    "strategy {:?} has a non-finite cost or QALY",
                    strategy.name
                )));
            }
            probability_sum += branch.probability;
            cost += branch.probability * branch.cost;
            qaly += branch.probability * branch.qaly;
        }
        if (probability_sum - 1.0).abs() > 1e-6 {
            return Err(bad_parameter(format!(
                "strategy {:?} probabilities sum to {probability_sum}, not 1",
                strategy.name
            )));
        }
        if !cost.is_finite() || !qaly.is_finite() {
            return Err(bad_parameter(format!(
                "strategy {:?} expected cost or QALY is not finite",
                strategy.name
            )));
        }
        expected.push((strategy.name.trim().to_owned(), cost, qaly));
    }
    let (_, base_cost, base_qaly) = &expected[0];
    let mut strategies = Vec::with_capacity(expected.len());
    for (name, cost, qaly) in &expected {
        let incremental_cost = cost - base_cost;
        let incremental_qaly = qaly - base_qaly;
        let icer = if incremental_qaly.abs() > 1e-12 {
            let value = incremental_cost / incremental_qaly;
            if !value.is_finite() {
                return Err(bad_parameter(format!(
                    "strategy {name:?} has a non-finite ICER"
                )));
            }
            Some(value)
        } else {
            None
        };
        strategies.push(json!({
            "name": name,
            "expected_cost": cost,
            "expected_qaly": qaly,
            "incremental_cost": incremental_cost,
            "incremental_qaly": incremental_qaly,
            "icer": icer,
        }));
    }
    Ok(json!({
        "comparator": expected[0].0,
        "strategies": strategies,
    }))
}

/// The discounted total cost and QALYs of one cohort Markov model.
#[allow(clippy::too_many_arguments)]
fn markov_model_totals(
    states: &[String],
    cycles: i64,
    initial: &std::collections::BTreeMap<String, f64>,
    transition: &[Vec<f64>],
    costs: &std::collections::BTreeMap<String, f64>,
    utilities: &std::collections::BTreeMap<String, f64>,
    discount_rate: f64,
    cycle_length: f64,
    label: &str,
) -> Result<(f64, f64), ActionError> {
    let n = states.len();
    if transition.len() != n || transition.iter().any(|row| row.len() != n) {
        return Err(bad_parameter(format!(
            "{label}: transition must be a {n}x{n} matrix"
        )));
    }
    for row in transition {
        let mut sum = 0.0;
        for value in row {
            if !value.is_finite() || *value < 0.0 || *value > 1.0 {
                return Err(bad_parameter(format!(
                    "{label}: transition probabilities must be in [0, 1]"
                )));
            }
            sum += value;
        }
        if (sum - 1.0).abs() > 1e-6 {
            return Err(bad_parameter(format!(
                "{label}: a transition row sums to {sum}, not 1"
            )));
        }
    }
    let mut initial_sum = 0.0;
    let mut vector = Vec::with_capacity(n);
    let mut state_costs = Vec::with_capacity(n);
    let mut state_utilities = Vec::with_capacity(n);
    for state in states {
        let weight = initial.get(state).copied().unwrap_or(0.0);
        if !weight.is_finite() || weight < 0.0 {
            return Err(bad_parameter(format!(
                "{label}: initial weight for {state:?} must be non-negative and finite"
            )));
        }
        let cost = *costs
            .get(state)
            .ok_or_else(|| bad_parameter(format!("{label}: costs names no value for {state:?}")))?;
        if !cost.is_finite() {
            return Err(bad_parameter(format!(
                "{label}: cost for {state:?} must be finite"
            )));
        }
        let utility = *utilities.get(state).ok_or_else(|| {
            bad_parameter(format!("{label}: utilities names no value for {state:?}"))
        })?;
        if !utility.is_finite() {
            return Err(bad_parameter(format!(
                "{label}: utility for {state:?} must be finite"
            )));
        }
        initial_sum += weight;
        vector.push(weight);
        state_costs.push(cost);
        state_utilities.push(utility);
    }
    if initial_sum <= 0.0 {
        return Err(bad_parameter(format!(
            "{label}: initial weights must sum to a positive cohort"
        )));
    }
    if (initial_sum - 1.0).abs() > 1e-6 {
        for weight in &mut vector {
            *weight /= initial_sum;
        }
    }
    let mut total_cost = 0.0;
    let mut total_qaly = 0.0;
    for cycle in 0..cycles {
        let factor = 1.0 / (1.0 + discount_rate).powf(cycle as f64 * cycle_length);
        let cycle_cost: f64 = (0..n).map(|i| vector[i] * state_costs[i]).sum();
        let cycle_qaly: f64 = (0..n).map(|i| vector[i] * state_utilities[i]).sum();
        total_cost += cycle_cost * cycle_length * factor;
        total_qaly += cycle_qaly * cycle_length * factor;
        let mut next = vec![0.0; n];
        for (i, row) in transition.iter().enumerate() {
            let mass = vector[i];
            if mass == 0.0 {
                continue;
            }
            for (j, probability) in row.iter().enumerate() {
                next[j] += mass * probability;
            }
        }
        vector = next;
    }
    if !total_cost.is_finite() || !total_qaly.is_finite() {
        return Err(bad_parameter(format!(
            "{label}: total cost or QALY is not finite"
        )));
    }
    Ok((total_cost, total_qaly))
}

/// `markov_cohort` — a cohort Markov model (and, optionally, its comparator) to the discounted
/// total cost and QALYs; with a comparator, the incremental figures and the ICER.
fn run_markov_cohort(parameters: &Value) -> Result<Value, ActionError> {
    let params: MarkovCohortParams = serde_json::from_value(parameters.clone())
        .map_err(|error| bad_parameter(format!("markov_cohort parameters: {error}")))?;
    if params.states.is_empty() || params.states.len() > 50 {
        return Err(bad_parameter(
            "states must contain between 1 and 50 entries",
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    for state in &params.states {
        if state.trim().is_empty() || !seen.insert(state.as_str()) {
            return Err(bad_parameter("states must be non-empty and distinct"));
        }
    }
    if !(1..=200).contains(&params.cycles) {
        return Err(bad_parameter("cycles must be between 1 and 200"));
    }
    let discount_rate = params.discount_rate.unwrap_or(0.0);
    if !discount_rate.is_finite() || !(0.0..1.0).contains(&discount_rate) {
        return Err(bad_parameter("discount_rate must be in [0, 1)"));
    }
    let cycle_length = params.cycle_length.unwrap_or(1.0);
    if !cycle_length.is_finite() || cycle_length <= 0.0 || cycle_length > 1000.0 {
        return Err(bad_parameter(
            "cycle_length must be a positive finite number at most 1000",
        ));
    }
    let (total_cost, total_qaly) = markov_model_totals(
        &params.states,
        params.cycles,
        &params.initial,
        &params.transition,
        &params.costs,
        &params.utilities,
        discount_rate,
        cycle_length,
        "model",
    )?;
    let mut out = json!({
        "total_cost": total_cost,
        "total_qaly": total_qaly,
        "cycles": params.cycles,
        "discount_rate": discount_rate,
        "cycle_length": cycle_length,
    });
    if let Some(comparator) = &params.comparator {
        let initial = comparator.initial.as_ref().unwrap_or(&params.initial);
        let (comparator_cost, comparator_qaly) = markov_model_totals(
            &params.states,
            params.cycles,
            initial,
            &comparator.transition,
            &comparator.costs,
            &comparator.utilities,
            discount_rate,
            cycle_length,
            "comparator",
        )?;
        let incremental_cost = total_cost - comparator_cost;
        let incremental_qaly = total_qaly - comparator_qaly;
        let icer = if incremental_qaly.abs() > 1e-12 {
            Some(incremental_cost / incremental_qaly)
        } else {
            None
        };
        out["comparator_total_cost"] = json!(comparator_cost);
        out["comparator_total_qaly"] = json!(comparator_qaly);
        out["incremental_cost"] = json!(incremental_cost);
        out["incremental_qaly"] = json!(incremental_qaly);
        out["icer"] = json!(icer);
    }
    Ok(out)
}

/// R14-B — cost-effectiveness: incremental cost, effect, ICER, net monetary benefit and the
/// cost-effectiveness plane quadrant of one intervention against a comparator.
fn run_cost_effectiveness(parameters: &Value) -> Result<Value, ActionError> {
    let params: CostEffectivenessParams = serde_json::from_value(parameters.clone())
        .map_err(|error| bad_parameter(format!("cost_effectiveness parameters: {error}")))?;
    for (label, value) in [
        ("comparator.cost", params.comparator.cost),
        ("comparator.effect", params.comparator.effect),
        ("intervention.cost", params.intervention.cost),
        ("intervention.effect", params.intervention.effect),
        ("willingness_to_pay", params.willingness_to_pay),
    ] {
        if !value.is_finite() {
            return Err(bad_parameter(format!("{label} must be a finite number")));
        }
    }
    if params.willingness_to_pay < 0.0 {
        return Err(bad_parameter("willingness_to_pay must be zero or greater"));
    }
    let incremental_cost = params.intervention.cost - params.comparator.cost;
    let incremental_effect = params.intervention.effect - params.comparator.effect;
    let icer = if incremental_effect.abs() > 1e-12 {
        Some(incremental_cost / incremental_effect)
    } else {
        None
    };
    if let Some(icer) = icer
        && !icer.is_finite()
    {
        return Err(bad_parameter("the ICER is not a finite number"));
    }
    let comparator_nmb =
        params.willingness_to_pay * params.comparator.effect - params.comparator.cost;
    let intervention_nmb =
        params.willingness_to_pay * params.intervention.effect - params.intervention.cost;
    let net_monetary_benefit = intervention_nmb - comparator_nmb;
    if !net_monetary_benefit.is_finite() {
        return Err(bad_parameter("net monetary benefit is not a finite number"));
    }
    let quadrant = if incremental_cost < 0.0 && incremental_effect > 0.0 {
        "dominant"
    } else if incremental_cost > 0.0 && incremental_effect < 0.0 {
        "dominated"
    } else if net_monetary_benefit >= 0.0 {
        "cost_effective"
    } else {
        "cost_ineffective"
    };
    Ok(json!({
        "comparator_cost": params.comparator.cost,
        "comparator_effect": params.comparator.effect,
        "intervention_cost": params.intervention.cost,
        "intervention_effect": params.intervention.effect,
        "incremental_cost": incremental_cost,
        "incremental_effect": incremental_effect,
        "icer": icer,
        "willingness_to_pay": params.willingness_to_pay,
        "net_monetary_benefit": net_monetary_benefit,
        "net_monetary_benefit_comparator": comparator_nmb,
        "net_monetary_benefit_intervention": intervention_nmb,
        "quadrant": quadrant,
    }))
}

/// R14-B — budget impact: yearly treated population, yearly cost and the discounted total.
fn run_budget_impact(parameters: &Value) -> Result<Value, ActionError> {
    let params: BudgetImpactParams = serde_json::from_value(parameters.clone())
        .map_err(|error| bad_parameter(format!("budget_impact parameters: {error}")))?;
    if !(1..=30).contains(&params.years) {
        return Err(bad_parameter("years must be between 1 and 30"));
    }
    if params.uptake.len() != params.years as usize {
        return Err(bad_parameter(
            "uptake must carry one entry per year (years entries)",
        ));
    }
    if !params.population.is_finite() || params.population <= 0.0 {
        return Err(bad_parameter("population must be a finite positive number"));
    }
    if !params.annual_cost.is_finite() || params.annual_cost < 0.0 {
        return Err(bad_parameter(
            "annual_cost must be a finite number zero or greater",
        ));
    }
    let discount_rate = params.discount_rate.unwrap_or(0.0);
    if !discount_rate.is_finite() || !(0.0..1.0).contains(&discount_rate) {
        return Err(bad_parameter("discount_rate must be in [0, 1)"));
    }
    let mut yearly = Vec::with_capacity(params.years as usize);
    let mut total_cost = 0.0;
    let mut discounted_total_cost = 0.0;
    for (index, uptake) in params.uptake.iter().enumerate() {
        if !uptake.is_finite() || !(0.0..=1.0).contains(uptake) {
            return Err(bad_parameter("every uptake entry must be in [0, 1]"));
        }
        let year = index as i64 + 1;
        let treated = params.population * uptake;
        let cost = treated * params.annual_cost;
        if !cost.is_finite() {
            return Err(bad_parameter("yearly cost is not a finite number"));
        }
        total_cost += cost;
        discounted_total_cost += cost / (1.0 + discount_rate).powi(index as i32);
        yearly.push(json!({
            "year": year,
            "uptake": uptake,
            "treated": treated,
            "cost": cost,
        }));
    }
    if !total_cost.is_finite() || !discounted_total_cost.is_finite() {
        return Err(bad_parameter("total cost is not a finite number"));
    }
    Ok(json!({
        "years": params.years,
        "population": params.population,
        "annual_cost": params.annual_cost,
        "discount_rate": discount_rate,
        "total_cost": total_cost,
        "discounted_total_cost": discounted_total_cost,
        "yearly": yearly,
    }))
}

fn rate_meta_logistic(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// Back-transform a double-arcsine (Freeman-Tukey) value to a proportion using the harmonic
/// mean of the study sizes (`n_eff = k / Σ (1 / n_i)`).
fn rate_meta_freeman_tukey_inverse(value: f64, n_eff: f64) -> f64 {
    let s = value.sin();
    let c = value.cos();
    if s.abs() < 1e-12 {
        return if c < 0.0 { 1.0 } else { 0.0 };
    }
    let inner = s + (s - 1.0 / s) / (4.0 * n_eff);
    let rad = (1.0 - inner * inner).clamp(0.0, 1.0).sqrt();
    (1.0 - (if c >= 0.0 { 1.0 } else { -1.0 }) * rad) / 2.0
}

/// R14-B — rate meta-analysis: pool study proportions on the logit or Freeman-Tukey scale by
/// inverse-variance fixed effects, with Cochran's Q and I².
fn run_rate_meta(parameters: &Value) -> Result<Value, ActionError> {
    let params: RateMetaParams = serde_json::from_value(parameters.clone())
        .map_err(|error| bad_parameter(format!("rate_meta parameters: {error}")))?;
    if !(2..=500).contains(&params.studies.len()) {
        return Err(bad_parameter(
            "studies must contain between 2 and 500 entries",
        ));
    }
    if !matches!(params.transform.as_str(), "logit" | "freeman_tukey") {
        return Err(bad_parameter("transform is logit or freeman_tukey"));
    }
    let confidence_level = params.confidence_level.unwrap_or(0.95);
    if !confidence_level.is_finite() || !(0.0..1.0).contains(&confidence_level) {
        return Err(bad_parameter("confidence_level must be between 0 and 1"));
    }
    let mut ys = Vec::with_capacity(params.studies.len());
    let mut vars = Vec::with_capacity(params.studies.len());
    let mut harmonic_denominator = 0.0;
    for study in &params.studies {
        if study.n < 1 {
            return Err(bad_parameter("every study needs n >= 1"));
        }
        if study.events < 0 || study.events > study.n {
            return Err(bad_parameter("every study needs 0 <= events <= n"));
        }
        let n = study.n as f64;
        harmonic_denominator += 1.0 / n;
        let (y, var) = if params.transform == "logit" {
            let mut e = study.events as f64;
            let mut n_adj = n;
            if study.events == 0 || study.events == study.n {
                e += 0.5;
                n_adj += 1.0;
            }
            ((e / (n_adj - e)).ln(), 1.0 / e + 1.0 / (n_adj - e))
        } else {
            let e = study.events as f64;
            let y = (e / (n + 1.0)).sqrt().asin() + ((e + 1.0) / (n + 1.0)).sqrt().asin();
            (y, 1.0 / (n + 0.5))
        };
        if !y.is_finite() || !var.is_finite() || var <= 0.0 {
            return Err(bad_parameter(
                "a study produced a non-finite effect or variance",
            ));
        }
        ys.push(y);
        vars.push(var);
    }
    let weights: Vec<f64> = vars.iter().map(|v| 1.0 / v).collect();
    let weight_sum: f64 = weights.iter().sum();
    let theta: f64 = ys.iter().zip(&weights).map(|(y, w)| w * y).sum::<f64>() / weight_sum;
    let se = (1.0 / weight_sum).sqrt();
    let z = conveyor_scientific::stats::z_critical(confidence_level);
    let low_t = theta - z * se;
    let high_t = theta + z * se;
    let k = params.studies.len();
    let df = k - 1;
    let q: f64 = ys
        .iter()
        .zip(&weights)
        .map(|(y, w)| w * (y - theta) * (y - theta))
        .sum();
    let i_squared = if q > 0.0 {
        ((q - df as f64) / q).max(0.0)
    } else {
        0.0
    };
    let n_eff = k as f64 / harmonic_denominator;
    let back = |value: f64| -> f64 {
        if params.transform == "logit" {
            rate_meta_logistic(value)
        } else {
            rate_meta_freeman_tukey_inverse(value, n_eff)
        }
    };
    let pooled_proportion = back(theta);
    let ci_lower = back(low_t);
    let ci_upper = back(high_t);
    for (label, value) in [
        ("pooled_proportion", pooled_proportion),
        ("ci_lower", ci_lower),
        ("ci_upper", ci_upper),
        ("heterogeneity_q", q),
        ("heterogeneity_i_squared", i_squared),
    ] {
        if !value.is_finite() {
            return Err(bad_parameter(format!("{label} is not a finite number")));
        }
    }
    let study_weights: Vec<f64> = weights.iter().map(|w| w / weight_sum).collect();
    Ok(json!({
        "transform": params.transform,
        "k": k,
        "df": df,
        "pooled_proportion": pooled_proportion,
        "ci_lower": ci_lower,
        "ci_upper": ci_upper,
        "confidence_level": confidence_level,
        "heterogeneity_q": q,
        "heterogeneity_i_squared": i_squared,
        "pooled_transformed": theta,
        "standard_error": se,
        "study_weights": study_weights,
    }))
}

/// Run one statistics method in-process through the `conveyor_scientific::stats` library. The
/// result is deterministic: it carries no timing or other wall-clock field.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MetaRegressionParams {
    studies: Vec<MetaStudyParam>,
    covariates: Vec<Vec<f64>>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawArmParam {
    events_treatment: f64,
    n_treatment: f64,
    events_control: f64,
    n_control: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawArmMetaParams {
    studies: Vec<RawArmParam>,
    measure: String,
    #[serde(default)]
    confidence_level: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SurvivalFitParams {
    times: Vec<f64>,
    events: Vec<bool>,
    #[serde(default)]
    horizon: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EconomicSampleParam {
    strategy: String,
    cost: f64,
    qaly: f64,
    #[serde(default)]
    run: Option<usize>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EvpiParams {
    samples: Vec<EconomicSampleParam>,
    wtp: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CeacParams {
    samples: Vec<EconomicSampleParam>,
    thresholds: Vec<f64>,
}

fn economic_samples(
    params: &[EconomicSampleParam],
) -> Vec<conveyor_scientific::stats::EconomicSample> {
    params
        .iter()
        .map(|sample| conveyor_scientific::stats::EconomicSample {
            run: sample.run.unwrap_or(0),
            strategy: sample.strategy.clone(),
            cost: sample.cost,
            qaly: sample.qaly,
        })
        .collect()
}

fn run_meta_regression(parameters: &Value) -> Result<Value, ActionError> {
    let params: MetaRegressionParams = serde_json::from_value(parameters.clone())
        .map_err(|error| bad_parameter(format!("meta_regression parameters: {error}")))?;
    let studies: Vec<conveyor_scientific::stats::Study> = params
        .studies
        .iter()
        .map(|study| conveyor_scientific::stats::Study {
            effect_size: study.effect_size,
            standard_error: study.standard_error,
            sample_size: study.sample_size,
        })
        .collect();
    let result = conveyor_scientific::stats::meta_regression(&studies, &params.covariates)
        .ok_or_else(|| {
            bad_parameter(
                "meta_regression needs at least two more studies than covariates and a non-singular design",
            )
        })?;
    let egger = conveyor_scientific::stats::egger_test(&studies).map(|egger| {
        json!({
            "intercept": egger.intercept,
            "slope": egger.slope,
            "se_intercept": egger.se_intercept,
            "t": egger.t,
            "p_value": egger.p_value,
        })
    });
    let pet_peese = conveyor_scientific::stats::pet_peese(&studies).map(
        |(pet_intercept, pet_slope, peese_intercept)| {
            json!({
                "pet_intercept": pet_intercept,
                "pet_slope": pet_slope,
                "peese_intercept": peese_intercept,
            })
        },
    );
    Ok(json!({
        "intercept": result.intercept,
        "slopes": result.slopes,
        "standard_errors": result.standard_errors,
        "residual_q": result.residual_q,
        "residual_df": result.residual_df,
        "egger": egger,
        "pet_peese": pet_peese,
    }))
}

fn run_raw_arm_meta(parameters: &Value) -> Result<Value, ActionError> {
    let params: RawArmMetaParams = serde_json::from_value(parameters.clone())
        .map_err(|error| bad_parameter(format!("raw_arm_meta parameters: {error}")))?;
    let confidence_level = params.confidence_level.unwrap_or(0.95);
    if !(confidence_level > 0.0 && confidence_level < 1.0) {
        return Err(bad_parameter(
            "confidence_level must be between 0 and 1 (exclusive)",
        ));
    }
    let mut effects = Vec::new();
    let mut studies = Vec::new();
    let mut corrected = 0usize;
    for study in &params.studies {
        let raw = conveyor_scientific::stats::RawArmStudy {
            events_treatment: study.events_treatment,
            n_treatment: study.n_treatment,
            events_control: study.events_control,
            n_control: study.n_control,
        };
        let effect = conveyor_scientific::stats::raw_arm_effect(&raw, &params.measure)
            .ok_or_else(|| bad_parameter("a raw-arm study has invalid events or totals"))?;
        if effect.continuity_corrected {
            corrected += 1;
        }
        effects.push(json!({
            "effect": effect.effect,
            "standard_error": effect.standard_error,
            "continuity_corrected": effect.continuity_corrected,
        }));
        studies.push(conveyor_scientific::stats::Study {
            effect_size: effect.effect,
            standard_error: effect.standard_error,
            sample_size: (study.n_treatment + study.n_control).round() as i64,
        });
    }
    if studies.len() < 2 {
        return Err(bad_parameter("studies must contain at least 2 entries"));
    }
    let pooled = conveyor_scientific::stats::meta_analysis(&studies, true, confidence_level);
    let tau2 = conveyor_scientific::stats::reml_tau2(&studies);
    let (hk_pooled, hk_lower, hk_upper) =
        conveyor_scientific::stats::hartung_knapp(&studies, tau2, confidence_level);
    let (pi_lower, pi_upper) = conveyor_scientific::stats::prediction_interval(
        pooled.pooled_effect,
        pooled.pooled_se,
        tau2,
        studies.len(),
        confidence_level,
    );
    Ok(json!({
        "measure": params.measure,
        "effects": effects,
        "continuity_corrected": corrected,
        "pooled_effect": pooled.pooled_effect,
        "pooled_se": pooled.pooled_se,
        "ci_lower": pooled.ci_lower,
        "ci_upper": pooled.ci_upper,
        "tau2_reml": tau2,
        "hk_pooled": hk_pooled,
        "hk_ci_lower": hk_lower,
        "hk_ci_upper": hk_upper,
        "prediction_interval": [pi_lower, pi_upper],
    }))
}

fn run_survival_fit(parameters: &Value) -> Result<Value, ActionError> {
    let params: SurvivalFitParams = serde_json::from_value(parameters.clone())
        .map_err(|error| bad_parameter(format!("survival_fit parameters: {error}")))?;
    let fit =
        conveyor_scientific::stats::survival_fit(&params.times, &params.events, params.horizon)
            .ok_or_else(|| {
                bad_parameter("survival_fit needs times and events of equal non-negative length")
            })?;
    Ok(json!({
        "curve": fit
            .curve
            .iter()
            .map(|point| json!({"time": point.time, "survival": point.survival}))
            .collect::<Vec<_>>(),
        "median_survival": fit.median_survival,
        "rmst": fit.rmst,
    }))
}

fn run_partitioned_survival(parameters: &Value) -> Result<Value, ActionError> {
    let input: conveyor_scientific::stats::PartitionedSurvivalInput =
        serde_json::from_value(parameters.clone())
            .map_err(|error| bad_parameter(format!("partitioned_survival parameters: {error}")))?;
    let result = conveyor_scientific::stats::partitioned_survival(&input)
        .ok_or_else(|| bad_parameter("partitioned_survival needs equal-length per-cycle arrays and a non-negative discount_rate"))?;
    Ok(json!({
        "cost_a": result.cost_a,
        "qaly_a": result.qaly_a,
        "cost_b": result.cost_b,
        "qaly_b": result.qaly_b,
        "icer": result.icer,
    }))
}

/// Run one in-process statistics method behind `research.analysis_run`.
fn run_in_process_stats(method: &str, parameters: &Value) -> Result<Value, ActionError> {
    use conveyor_scientific::stats::{IntervalMethod, Study, TimeSeriesPoint, TrendTest};
    match method {
        "meta_analysis" => {
            let params: MetaAnalysisParams = serde_json::from_value(parameters.clone())
                .map_err(|error| bad_parameter(format!("meta_analysis parameters: {error}")))?;
            if params.studies.len() < 2 {
                return Err(bad_parameter("studies must contain at least 2 entries"));
            }
            if params
                .studies
                .iter()
                .any(|study| study.standard_error <= 0.0 || study.sample_size <= 0)
            {
                return Err(bad_parameter(
                    "every study needs a positive standard_error and sample_size",
                ));
            }
            let method_name = params.method.unwrap_or_else(|| "random".to_owned());
            if method_name != "fixed" && method_name != "random" {
                return Err(bad_parameter("method must be 'fixed' or 'random'"));
            }
            let confidence_level = params.confidence_level.unwrap_or(0.95);
            if !(confidence_level > 0.0 && confidence_level < 1.0) {
                return Err(bad_parameter(
                    "confidence_level must be between 0 and 1 (exclusive)",
                ));
            }
            let studies: Vec<Study> = params
                .studies
                .iter()
                .map(|study| Study {
                    effect_size: study.effect_size,
                    standard_error: study.standard_error,
                    sample_size: study.sample_size,
                })
                .collect();
            let result = conveyor_scientific::stats::meta_analysis(
                &studies,
                method_name == "random",
                confidence_level,
            );
            let estimator = params.estimator.as_deref().unwrap_or("dl");
            if !["dl", "reml", "hk"].contains(&estimator) {
                return Err(bad_parameter("estimator must be 'dl', 'reml' or 'hk'"));
            }
            let tau2 = conveyor_scientific::stats::reml_tau2(&studies);
            let (hk_pooled, hk_lower, hk_upper) =
                conveyor_scientific::stats::hartung_knapp(&studies, tau2, confidence_level);
            let (pi_lower, pi_upper) = conveyor_scientific::stats::prediction_interval(
                result.pooled_effect,
                result.pooled_se,
                tau2,
                studies.len(),
                confidence_level,
            );
            let pooled_effect = if estimator == "hk" {
                hk_pooled
            } else {
                result.pooled_effect
            };
            let (ci_lower, ci_upper) = if estimator == "hk" {
                (hk_lower, hk_upper)
            } else {
                (result.ci_lower, result.ci_upper)
            };
            Ok(json!({
                "pooled_effect": pooled_effect,
                "pooled_se": result.pooled_se,
                "ci_lower": ci_lower,
                "ci_upper": ci_upper,
                "heterogeneity_q": result.heterogeneity_q,
                "heterogeneity_i_squared": result.heterogeneity_i_squared,
                "confidence_level": confidence_level,
                "method": method_name,
                "estimator": estimator,
                "tau2_reml": tau2,
                "prediction_interval": [pi_lower, pi_upper],
                "study_weights": result.study_weights,
            }))
        }
        "confidence_interval" => {
            let params: IntervalParams =
                serde_json::from_value(parameters.clone()).map_err(|error| {
                    bad_parameter(format!("confidence_interval parameters: {error}"))
                })?;
            if params.values.len() < 2 || params.values.len() > 100_000 {
                return Err(bad_parameter(
                    "values must contain between 2 and 100000 entries",
                ));
            }
            let confidence_level = params.confidence_level.unwrap_or(0.95);
            if !(confidence_level > 0.0 && confidence_level < 1.0) {
                return Err(bad_parameter(
                    "confidence_level must be between 0 and 1 (exclusive)",
                ));
            }
            let n_bootstrap = params.n_bootstrap.unwrap_or(10_000);
            if !(100..=100_000).contains(&n_bootstrap) {
                return Err(bad_parameter("n_bootstrap must be between 100 and 100000"));
            }
            let method_name = params.method.unwrap_or_else(|| "bootstrap".to_owned());
            let interval_method = match method_name.as_str() {
                "bootstrap" => IntervalMethod::Bootstrap,
                "normal" => IntervalMethod::Normal,
                _ => return Err(bad_parameter("method must be 'bootstrap' or 'normal'")),
            };
            let result = conveyor_scientific::stats::confidence_interval(
                &params.values,
                confidence_level,
                interval_method,
                n_bootstrap,
            );
            Ok(json!({
                "mean": result.mean,
                "ci_lower": result.ci_lower,
                "ci_upper": result.ci_upper,
                "confidence_level": confidence_level,
                "method": method_name,
                "n_bootstrap": n_bootstrap,
            }))
        }
        "trend" => {
            let params: TrendParams = serde_json::from_value(parameters.clone())
                .map_err(|error| bad_parameter(format!("trend parameters: {error}")))?;
            if params.data.len() < 3 || params.data.len() > 10_000 {
                return Err(bad_parameter(
                    "data must contain between 3 and 10000 points",
                ));
            }
            let test_name = params.test.unwrap_or_else(|| "mann_kendall".to_owned());
            let test = match test_name.as_str() {
                "mann_kendall" => TrendTest::MannKendall,
                "linear_regression" => TrendTest::LinearRegression,
                _ => {
                    return Err(bad_parameter(
                        "test must be 'mann_kendall' or 'linear_regression'",
                    ));
                }
            };
            let points: Vec<TimeSeriesPoint> = params
                .data
                .iter()
                .map(|point| TimeSeriesPoint {
                    timestamp: point.timestamp,
                    value: point.value,
                })
                .collect();
            let result = conveyor_scientific::stats::trend(&points, test);
            Ok(json!({
                "trend": result.trend,
                "p_value": result.p_value,
                "statistic": result.statistic,
                "slope": result.slope,
                "intercept": result.intercept,
            }))
        }
        "diagnostic_accuracy" => run_diagnostic_accuracy(parameters),
        "decision_tree" => run_decision_tree(parameters),
        "markov_cohort" => run_markov_cohort(parameters),
        "experiment" => run_experiment(parameters),
        "cost_effectiveness" => run_cost_effectiveness(parameters),
        "budget_impact" => run_budget_impact(parameters),
        "rate_meta" => run_rate_meta(parameters),
        "probabilistic_analysis" => run_probabilistic_analysis(parameters),
        "meta_regression" => run_meta_regression(parameters),
        "raw_arm_meta" => run_raw_arm_meta(parameters),
        "survival_fit" => run_survival_fit(parameters),
        "partitioned_survival" => run_partitioned_survival(parameters),
        "evpi" => {
            let params: EvpiParams = serde_json::from_value(parameters.clone())
                .map_err(|error| bad_parameter(format!("evpi parameters: {error}")))?;
            if !params.wtp.is_finite() || params.wtp < 0.0 {
                return Err(bad_parameter("wtp must be a finite non-negative number"));
            }
            let samples = economic_samples(&params.samples);
            conveyor_scientific::stats::evpi(&samples, params.wtp)
                .map(|value| json!({"evpi": value, "wtp": params.wtp}))
                .ok_or_else(|| bad_parameter("evpi needs at least one sample and a finite wtp"))
        }
        "ceac" => {
            let params: CeacParams = serde_json::from_value(parameters.clone())
                .map_err(|error| bad_parameter(format!("ceac parameters: {error}")))?;
            let samples = economic_samples(&params.samples);
            let curves = conveyor_scientific::stats::ceac(&samples, &params.thresholds);
            Ok(json!({
                "thresholds": params.thresholds,
                "curves": curves
                    .into_iter()
                    .map(|curve| curve
                        .into_iter()
                        .map(|(strategy, probability)| json!({"strategy": strategy, "probability": probability}))
                        .collect::<Vec<_>>())
                    .collect::<Vec<_>>(),
            }))
        }
        "ceaf" => {
            let params: CeacParams = serde_json::from_value(parameters.clone())
                .map_err(|error| bad_parameter(format!("ceaf parameters: {error}")))?;
            let samples = economic_samples(&params.samples);
            let frontier = conveyor_scientific::stats::ceaf(&samples, &params.thresholds);
            Ok(json!({
                "frontier": frontier
                    .into_iter()
                    .map(|(threshold, strategy, probability)| json!({
                        "threshold": threshold,
                        "strategy": strategy,
                        "probability": probability,
                    }))
                    .collect::<Vec<_>>(),
            }))
        }
        _ => Err(ActionError::internal()),
    }
}

/// Run one formal or Lean 4 method through the engine (`crate::invoke::invoke`) on the serving
/// pool. An unconfigured backend is a typed `analysis_executor_unavailable` and stores nothing.
async fn run_engine_method(
    ctx: &HandlerCtx,
    action_name: &str,
    parameters: &Value,
) -> Result<(Value, Vec<Uuid>), ActionError> {
    let Some(pool) = ctx.pool.as_ref() else {
        return Err(ActionError::new(
            503,
            "analysis_executor_unavailable",
            format!("{action_name} is not available in this invocation context"),
        ));
    };
    let request = crate::invoke::InvokeRequest {
        credential_alias: None,
        action: action_name.to_owned(),
        input: parameters.clone(),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: ctx.actor_id,
        actor_kind: "service".to_owned(),
        role: conveyor_auth::Role::KataExecutor,
        policy: Default::default(),
        authority: crate::invoke::Authority::Internal,
        request_id: Some(format!(
            "research.analysis_run:{action_name}:{}",
            Uuid::now_v7()
        )),
        trace_id: None,
        depth: ctx.depth.saturating_add(1),
        app_key: ctx.app_key.clone(),
        usage: None,
    };
    match crate::invoke::invoke(pool, crate::registry::registry(), ctx.tenant, request).await {
        Ok(outcome) if (200..300).contains(&outcome.status) => {
            let output = outcome.body.get("output").cloned().unwrap_or(Value::Null);
            let ids: Vec<Uuid> = outcome.invocation_id.into_iter().collect();
            Ok((output, ids))
        }
        Ok(outcome) => {
            let code = outcome
                .body
                .get("code")
                .and_then(Value::as_str)
                .unwrap_or("error");
            if outcome.status == 503 || code == "unconfigured" {
                return Err(ActionError::new(
                    503,
                    "analysis_executor_unavailable",
                    format!("{action_name} is not configured ({code})"),
                ));
            }
            Err(ActionError::new(
                502,
                "analysis_executor_failed",
                format!(
                    "{action_name} refused the run with status {}",
                    outcome.status
                ),
            ))
        }
        Err(error) if error.status == 503 || error.code == "unconfigured" => Err(ActionError::new(
            503,
            "analysis_executor_unavailable",
            format!("{action_name} is not configured ({})", error.detail),
        )),
        Err(error) => Err(ActionError::new(
            502,
            "analysis_executor_failed",
            format!("{action_name} failed: {} ({})", error.detail, error.code),
        )),
    }
}

/// Create or resolve a content-addressed analysis specification.
#[crate::action(
    name = "research.analysis_spec",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_analysis_spec(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnalysisSpecIn,
) -> Result<AnalysisSpecOut, ActionError> {
    let action = "research.analysis_spec";
    if input.inputs.len() > 500 {
        return Err(invalid(
            "inputs",
            "too_large",
            "at most 500 inputs per spec",
        ));
    }
    // A pinned profile's enabled_methods restrict the analysis methods: a project pinned to a
    // profile that enables particular engines refuses a method outside that list.
    let pinned_definition =
        pinned_profile_definition_tx(&mut *tx, ctx.tenant, input.project_id, action).await?;
    if let Some(definition) = pinned_definition.as_ref()
        && let Err(detail) =
            store::research_profile::check_enabled_method(definition, &input.method)
    {
        return Err(invalid("method", "invalid_value", detail));
    }
    enforce_analysis_pack_tx(
        &mut *tx,
        ctx.tenant,
        pinned_definition.as_ref(),
        &input.method,
        action,
    )
    .await?;
    check_economic_model_parameters(pinned_definition.as_ref(), &input.method, &input.parameters)?;
    let default = store::research_analysis::default_tolerance(&input.method);
    let failure = input.tolerance.as_ref().and_then(|tolerance| {
        match (tolerance.relative, tolerance.absolute) {
            (Some(relative), _) if !relative.is_finite() || relative < 0.0 => Some("relative"),
            (_, Some(absolute)) if !absolute.is_finite() || absolute < 0.0 => Some("absolute"),
            _ => None,
        }
    });
    if let Some(field) = failure {
        return Err(invalid(
            field,
            "invalid_value",
            "tolerance values must be finite and non-negative",
        ));
    }
    let tolerance = store::research_analysis::Tolerance {
        relative: input
            .tolerance
            .as_ref()
            .and_then(|tolerance| tolerance.relative)
            .unwrap_or(default.relative),
        absolute: input
            .tolerance
            .as_ref()
            .and_then(|tolerance| tolerance.absolute)
            .unwrap_or(default.absolute),
    };
    let inputs: Vec<store::research_analysis::AnalysisInputRef> = input
        .inputs
        .iter()
        .map(|item| store::research_analysis::AnalysisInputRef {
            kind: item.kind.clone(),
            id: item.id,
        })
        .collect();
    ensure_analysis_input_rights_tx(&mut *tx, ctx.tenant, &inputs, action).await?;
    let (row, created) = store::research_analysis::spec_create_or_get_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_analysis::NewAnalysisSpec {
            project_id: input.project_id,
            protocol_version_id: input.protocol_version_id,
            method: input.method,
            use_mode: input.use_mode,
            estimand: input.estimand.unwrap_or_default(),
            parameters: input.parameters,
            inputs,
            tolerance,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| analysis_error(error, action))?;
    Ok(analysis_spec_view(&row, created))
}

/// Execute one analysis specification: the in-process statistics engine or a formal / Lean 4
/// method through the engine; the result is a hash-pinned document and the run records the
/// canonical manifest.
#[crate::action(
    name = "research.analysis_run",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 180000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_analysis_run(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnalysisRunIn,
) -> Result<AnalysisRunOut, ActionError> {
    let action = "research.analysis_run";
    let spec = store::research_analysis::spec_get_tx(&mut *tx, ctx.tenant, input.spec_id)
        .await
        .map_err(|error| analysis_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such research analysis spec"))?;
    // R16-B: the spec's project's pinned profile frames the run's method pack entitlement,
    // economic-model inputs, and evidence-input rights.
    let pinned_definition =
        pinned_profile_definition_tx(&mut *tx, ctx.tenant, spec.project_id, action).await?;
    // A pinned profile's enabled_methods restrict the analysis methods: re-check the pinned
    // definition at run time, mirroring `research.analysis_spec`.
    if let Some(definition) = pinned_definition.as_ref()
        && let Err(detail) = store::research_profile::check_enabled_method(definition, &spec.method)
    {
        return Err(invalid("method", "invalid_value", detail));
    }
    enforce_analysis_pack_tx(
        &mut *tx,
        ctx.tenant,
        pinned_definition.as_ref(),
        &spec.method,
        action,
    )
    .await?;
    check_economic_model_parameters(pinned_definition.as_ref(), &spec.method, &spec.parameters)?;
    let spec_inputs: Vec<store::research_analysis::AnalysisInputRef> =
        serde_json::from_value(spec.inputs.clone()).map_err(|error| {
            tracing::error!(%error, "research.analysis_run: decode the spec inputs");
            ActionError::internal()
        })?;
    ensure_analysis_input_rights_tx(&mut *tx, ctx.tenant, &spec_inputs, action).await?;
    let (input_hashes, rights, approvals) =
        store::research_analysis::manifest_inputs_tx(&mut *tx, ctx.tenant, &spec)
            .await
            .map_err(|error| analysis_error(error, action))?;
    let context = store::research_analysis::manifest_context_tx(&mut *tx, ctx.tenant, &spec)
        .await
        .map_err(|error| analysis_error(error, action))?;
    let parameters_hash = conveyor_domain::compare::content_hash(&spec.parameters);
    let (executor_kind, engine, engine_version, seed, tools, result, invocation_ids) =
        match spec.method.as_str() {
            "meta_analysis"
            | "confidence_interval"
            | "trend"
            | "diagnostic_accuracy"
            | "decision_tree"
            | "markov_cohort"
            | "experiment"
            | "cost_effectiveness"
            | "budget_impact"
            | "rate_meta"
            | "probabilistic_analysis"
            | "meta_regression"
            | "raw_arm_meta"
            | "survival_fit"
            | "partitioned_survival"
            | "evpi"
            | "ceac"
            | "ceaf" => {
                let result = run_in_process_stats(&spec.method, &spec.parameters)?;
                let seed = match spec.method.as_str() {
                    "confidence_interval" => Some(42_i64),
                    "probabilistic_analysis" => spec.parameters.get("seed").and_then(Value::as_i64),
                    _ => None,
                };
                (
                    "in_process".to_owned(),
                    "conveyor-scientific".to_owned(),
                    env!("CARGO_PKG_VERSION").to_owned(),
                    seed,
                    Vec::new(),
                    result,
                    Vec::new(),
                )
            }
            "formal_translate" | "formal_verify" | "lean4_check" | "lean4_prove" => {
                let action_name = match spec.method.as_str() {
                    "formal_translate" => "scientific_formal.translate",
                    "formal_verify" => "scientific_formal.verify",
                    "lean4_check" => "lean4.check",
                    _ => "lean4.prove",
                };
                let (result, invocation_ids) =
                    run_engine_method(&ctx, action_name, &spec.parameters).await?;
                // Record the engine's own version when it reports one; never a hardcoded
                // placeholder (R18-A, README §4.6).
                let engine_version = result
                    .get("version")
                    .or_else(|| result.get("engine_version"))
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned)
                    .unwrap_or_else(|| "unreported".to_owned());
                let tools = vec![json!({
                    "action": action_name,
                    "input_hash": parameters_hash,
                })];
                (
                    "engine_invoke".to_owned(),
                    action_name.to_owned(),
                    engine_version,
                    None,
                    tools,
                    result,
                    invocation_ids,
                )
            }
            _ => return Err(ActionError::internal()),
        };
    if !result.is_object() && !result.is_array() {
        return Err(ActionError::new(
            502,
            "analysis_executor_failed",
            format!("{} returned no structured result", spec.method),
        ));
    }
    let body = serde_json::to_string(&result).map_err(|error| {
        tracing::error!(%error, "research.analysis_run: serialise the result");
        ActionError::internal()
    })?;
    if body.len() > 262_144 {
        return Err(invalid(
            "result",
            "too_large",
            "the analysis result exceeds the 256 KiB document body limit",
        ));
    }
    let result_hash = crate::spec::sha256_hex(body.as_bytes());
    let document_id = Uuid::now_v7();
    let run_id = Uuid::now_v7();
    store::document::create_document_tx(
        &mut *tx,
        ctx.tenant,
        &store::document::NewDocument {
            id: document_id,
            project_id: Some(spec.project_id),
            card_id: None,
            parent_document_id: None,
            kind: "report".to_owned(),
            title: format!("Research analysis result — {}", spec.method),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(result_hash.clone()),
            body: Some(body),
            external_ref: None,
            meta: json!({
                "spec_id": spec.id,
                "run_id": run_id,
                "method": spec.method,
                "result_hash": result_hash,
            }),
            publishable: false,
            category: Some("research_analysis".to_owned()),
            unit: None,
            created_by: recorded_actor(ctx.actor_id),
            updated_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| analysis_document_error(error, action))?;
    let manifest = store::research_analysis::build_manifest_with_context(
        &spec,
        &store::research_analysis::ManifestParts {
            input_hashes,
            rights,
            approvals,
            executor_kind: executor_kind.clone(),
            engine: engine.clone(),
            engine_version: engine_version.clone(),
            seed,
            tools,
            result_hash: result_hash.clone(),
            environment: store::research_analysis::analysis_environment(
                &executor_kind,
                &engine,
                &spec.tolerance,
                seed,
            ),
        },
        &context,
    );
    let manifest_hash = store::research_analysis::manifest_hash(&manifest);
    let row = store::research_analysis::run_insert_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_analysis::NewAnalysisRun {
            spec_id: spec.id,
            executor_kind,
            engine,
            engine_version,
            seed,
            tolerances: spec.tolerance.clone(),
            invocation_ids,
            result_document_id: document_id,
            result_hash,
            manifest,
            manifest_hash,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| analysis_error(error, action))?;
    Ok(analysis_run_view(&row))
}

/// Read an analysis run (with its spec), an analysis spec (with its runs), or list runs.
#[crate::action(
    name = "research.analysis_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_analysis_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnalysisGetIn,
) -> Result<AnalysisGetOut, ActionError> {
    let action = "research.analysis_get";
    if input.run_id.is_some() && input.spec_id.is_some() {
        return Err(invalid(
            "run_id",
            "invalid_value",
            "name a run_id or a spec_id, not both",
        ));
    }
    let limit = input.limit.unwrap_or(20);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    if let Some(run_id) = input.run_id {
        let run = store::research_analysis::run_get_tx(&mut *tx, ctx.tenant, run_id)
            .await
            .map_err(|error| analysis_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such research analysis run"))?;
        let spec = store::research_analysis::spec_get_tx(&mut *tx, ctx.tenant, run.spec_id)
            .await
            .map_err(|error| analysis_error(error, action))?;
        return Ok(AnalysisGetOut {
            spec: spec.as_ref().map(|row| analysis_spec_view(row, false)),
            run: Some(analysis_run_view(&run)),
            runs: Vec::new(),
        });
    }
    if let Some(spec_id) = input.spec_id {
        let spec = store::research_analysis::spec_get_tx(&mut *tx, ctx.tenant, spec_id)
            .await
            .map_err(|error| analysis_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such research analysis spec"))?;
        let runs = store::research_analysis::run_list_tx(
            &mut *tx,
            ctx.tenant,
            input.project_id.or(Some(spec.project_id)),
            Some(spec_id),
            limit,
        )
        .await
        .map_err(|error| analysis_error(error, action))?;
        return Ok(AnalysisGetOut {
            spec: Some(analysis_spec_view(&spec, false)),
            run: None,
            runs: runs.iter().map(analysis_run_view).collect(),
        });
    }
    let runs =
        store::research_analysis::run_list_tx(&mut *tx, ctx.tenant, input.project_id, None, limit)
            .await
            .map_err(|error| analysis_error(error, action))?;
    Ok(AnalysisGetOut {
        spec: None,
        run: None,
        runs: runs.iter().map(analysis_run_view).collect(),
    })
}

/// Assemble run manifest from the ledger rows and compare it to the recorded manifest
/// (read-only; a mismatch is reported, never overwritten).
#[crate::action(
    name = "research.manifest_build",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_manifest_build(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ManifestBuildIn,
) -> Result<ManifestBuildOut, ActionError> {
    let action = "research.manifest_build";
    match verify_target(input.run_id, input.output_id, input.evidence_snapshot_id)? {
        VerifyTarget::Run(run_id) => {
            let run = store::research_analysis::run_get_tx(&mut *tx, ctx.tenant, run_id)
                .await
                .map_err(|error| analysis_error(error, action))?
                .ok_or_else(|| ActionError::resource_not_found("such research analysis run"))?;
            let spec = store::research_analysis::spec_get_tx(&mut *tx, ctx.tenant, run.spec_id)
                .await
                .map_err(|error| analysis_error(error, action))?
                .ok_or_else(|| ActionError::resource_not_found("such research analysis spec"))?;
            let (input_hashes, rights, approvals) =
                store::research_analysis::manifest_inputs_tx(&mut *tx, ctx.tenant, &spec)
                    .await
                    .map_err(|error| analysis_error(error, action))?;
            let context =
                store::research_analysis::manifest_context_tx(&mut *tx, ctx.tenant, &spec)
                    .await
                    .map_err(|error| analysis_error(error, action))?;
            let parameters_hash = conveyor_domain::compare::content_hash(&spec.parameters);
            let actions = store::research_analysis::invocation_actions_tx(
                &mut *tx,
                ctx.tenant,
                &run.invocation_ids,
            )
            .await
            .map_err(|error| analysis_error(error, action))?;
            let tools: Vec<Value> = actions
                .iter()
                .map(|action_name| {
                    json!({
                        "action": action_name.clone().unwrap_or_default(),
                        "input_hash": parameters_hash,
                    })
                })
                .collect();
            let manifest = store::research_analysis::build_manifest_with_context(
                &spec,
                &store::research_analysis::ManifestParts {
                    input_hashes,
                    rights,
                    approvals,
                    executor_kind: run.executor_kind.clone(),
                    engine: run.engine.clone(),
                    engine_version: run.engine_version.clone(),
                    seed: run.seed,
                    tools: if run.executor_kind == "in_process" {
                        Vec::new()
                    } else {
                        tools
                    },
                    result_hash: run.result_hash.clone(),
                    environment: store::research_analysis::analysis_environment(
                        &run.executor_kind,
                        &run.engine,
                        &spec.tolerance,
                        run.seed,
                    ),
                },
                &context,
            );
            let manifest_hash = store::research_analysis::manifest_hash(&manifest);
            Ok(ManifestBuildOut {
                run_id: Some(run.id),
                output_id: None,
                evidence_snapshot_id: None,
                matches: manifest == run.manifest && manifest_hash == run.manifest_hash,
                manifest,
                manifest_hash,
                recorded_manifest_hash: run.manifest_hash,
                verified: None,
                artifact_hash: None,
                snapshot_hash: None,
                mismatches: Vec::new(),
            })
        }
        VerifyTarget::Output(output_id) => {
            let row = store::research_output::output_get_tx(&mut *tx, ctx.tenant, output_id)
                .await
                .map_err(|error| output_error(error, action))?
                .ok_or_else(|| ActionError::resource_not_found("such research output"))?;
            let report = store::research_output::verify_output_tx(&mut *tx, ctx.tenant, output_id)
                .await
                .map_err(|error| output_error(error, action))?;
            let recorded = row.manifest_hash.clone().unwrap_or_default();
            Ok(ManifestBuildOut {
                run_id: None,
                output_id: Some(report.output_id),
                evidence_snapshot_id: None,
                manifest: row.manifest.clone(),
                manifest_hash: recorded.clone(),
                recorded_manifest_hash: recorded,
                matches: report.verified,
                verified: Some(report.verified),
                artifact_hash: Some(report.artifact_hash),
                snapshot_hash: Some(row.snapshot_hash),
                mismatches: report.mismatches,
            })
        }
        VerifyTarget::EvidenceSnapshot(snapshot_id) => {
            let row =
                store::research_compat::evidence_snapshot_get_tx(&mut *tx, ctx.tenant, snapshot_id)
                    .await
                    .map_err(|error| compat_error(error, action))?;
            let report = store::research_compat::verify_evidence_snapshot_tx(
                &mut *tx,
                ctx.tenant,
                snapshot_id,
            )
            .await
            .map_err(|error| compat_error(error, action))?;
            Ok(ManifestBuildOut {
                run_id: None,
                output_id: None,
                evidence_snapshot_id: Some(report.snapshot_id),
                manifest: row.manifest.clone(),
                manifest_hash: row.content_hash.clone(),
                recorded_manifest_hash: row.content_hash.clone(),
                matches: report.verified,
                verified: Some(report.verified),
                artifact_hash: None,
                snapshot_hash: Some(row.content_hash),
                mismatches: report.mismatches,
            })
        }
    }
}

/// Verify every hash and ledger fact a run's manifest names, and re-fetch externally sourced
/// input documents (R5.3: a result document whose hash does not match the manifest is a `409
/// snapshot_hash_mismatch`).
#[crate::action(
    name = "research.snapshot_verify",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 120000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_snapshot_verify(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SnapshotVerifyIn,
) -> Result<SnapshotVerifyOut, ActionError> {
    let action = "research.snapshot_verify";
    let run_id = match verify_target(input.run_id, input.output_id, input.evidence_snapshot_id)? {
        VerifyTarget::Run(run_id) => run_id,
        VerifyTarget::Output(output_id) => {
            let report = store::research_output::verify_output_tx(&mut *tx, ctx.tenant, output_id)
                .await
                .map_err(|error| output_error(error, action))?;
            if let Some(first) = report.mismatches.first() {
                return Err(ActionError::new(
                    409,
                    "snapshot_hash_mismatch",
                    format!(
                        "output {output_id}: {first} ({} check(s) failed)",
                        report.mismatches.len()
                    ),
                ));
            }
            return Ok(SnapshotVerifyOut {
                run_id: None,
                output_id: Some(report.output_id),
                evidence_snapshot_id: None,
                intact: report.verified,
                issues: Vec::new(),
                mismatches: report.mismatches,
                external: Vec::new(),
                result_hash: report.artifact_hash.clone(),
                manifest_hash: String::new(),
                artifact_hash: Some(report.artifact_hash),
                snapshot_hash: None,
            });
        }
        VerifyTarget::EvidenceSnapshot(snapshot_id) => {
            let report = store::research_compat::verify_evidence_snapshot_tx(
                &mut *tx,
                ctx.tenant,
                snapshot_id,
            )
            .await
            .map_err(|error| compat_error(error, action))?;
            if let Some(first) = report.mismatches.first() {
                return Err(ActionError::new(
                    409,
                    "snapshot_hash_mismatch",
                    format!(
                        "evidence snapshot {snapshot_id}: {first} ({} check(s) failed)",
                        report.mismatches.len()
                    ),
                ));
            }
            let row =
                store::research_compat::evidence_snapshot_get_tx(&mut *tx, ctx.tenant, snapshot_id)
                    .await
                    .map_err(|error| compat_error(error, action))?;
            return Ok(SnapshotVerifyOut {
                run_id: None,
                output_id: None,
                evidence_snapshot_id: Some(report.snapshot_id),
                intact: report.verified,
                issues: Vec::new(),
                mismatches: report.mismatches,
                external: Vec::new(),
                result_hash: row.content_hash.clone(),
                manifest_hash: row.content_hash.clone(),
                artifact_hash: None,
                snapshot_hash: Some(row.content_hash),
            });
        }
    };
    let check = store::research_analysis::snapshot_verify_tx(&mut *tx, ctx.tenant, run_id)
        .await
        .map_err(|error| analysis_error(error, action))?;
    if let Some(first) = check.issues.first() {
        return Err(ActionError::new(
            409,
            "snapshot_hash_mismatch",
            format!(
                "{}: expected {}, got {} ({} check(s) failed)",
                first.item,
                first.expected,
                first.actual,
                check.issues.len()
            ),
        ));
    }
    let refetch = input.refetch.unwrap_or(true);
    let mut external = Vec::with_capacity(check.external_inputs.len());
    if !check.external_inputs.is_empty() {
        let base = std::env::var("CONVEYOR_EXTERNAL_WEBSCRAPER_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .or_else(|| {
                std::env::var("RESEARCH_WEBSCRAPER_URL")
                    .ok()
                    .filter(|value| !value.trim().is_empty())
            });
        for item in &check.external_inputs {
            if !refetch {
                external.push(SnapshotExternalOut {
                    kind: item.kind.clone(),
                    id: item.id,
                    url: item.url.clone(),
                    status: "not_checked".to_owned(),
                    recorded_hash: item.recorded_hash.clone(),
                    current_hash: None,
                    reason: Some("refetch was not requested".to_owned()),
                });
                continue;
            }
            let Some(base) = base.as_deref() else {
                external.push(SnapshotExternalOut {
                    kind: item.kind.clone(),
                    id: item.id,
                    url: item.url.clone(),
                    status: "unavailable".to_owned(),
                    recorded_hash: item.recorded_hash.clone(),
                    current_hash: None,
                    reason: Some("the webscraper is not configured".to_owned()),
                });
                continue;
            };
            let http = crate::integrations::research_evidence::research_http(
                std::time::Duration::from_secs(60),
            );
            match crate::integrations::research_evidence::capture_static(&http, base, &item.url)
                .await
            {
                crate::integrations::research_evidence::CaptureResult::Captured(capture) => {
                    let current_hash = crate::spec::sha256_hex(capture.markdown.as_bytes());
                    let status = if current_hash == item.recorded_hash {
                        "unchanged"
                    } else {
                        "drifted"
                    };
                    external.push(SnapshotExternalOut {
                        kind: item.kind.clone(),
                        id: item.id,
                        url: item.url.clone(),
                        status: status.to_owned(),
                        recorded_hash: item.recorded_hash.clone(),
                        current_hash: Some(current_hash),
                        reason: None,
                    });
                }
                crate::integrations::research_evidence::CaptureResult::Unavailable { reason } => {
                    external.push(SnapshotExternalOut {
                        kind: item.kind.clone(),
                        id: item.id,
                        url: item.url.clone(),
                        status: "unavailable".to_owned(),
                        recorded_hash: item.recorded_hash.clone(),
                        current_hash: None,
                        reason: Some(reason),
                    });
                }
            }
        }
    }
    Ok(SnapshotVerifyOut {
        run_id: Some(check.run.id),
        output_id: None,
        evidence_snapshot_id: None,
        intact: check.issues.is_empty(),
        issues: check
            .issues
            .iter()
            .map(|issue| SnapshotIssueOut {
                item: issue.item.clone(),
                expected: issue.expected.clone(),
                actual: issue.actual.clone(),
            })
            .collect(),
        mismatches: Vec::new(),
        external,
        result_hash: check.run.result_hash,
        manifest_hash: check.run.manifest_hash,
        artifact_hash: None,
        snapshot_hash: None,
    })
}

// ── R6 — output compilation and publication ──────────────────────────────────────────────

fn output_error(
    error: store::research_output::ResearchOutputStoreError,
    action: &str,
) -> ActionError {
    use store::research_output::ResearchOutputStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound(what) => ActionError::resource_not_found(&format!("such {what}")),
        E::Invalid(detail) => invalid("output", "invalid_value", detail),
        E::UnresolvedClaim { claim_id, state } => ActionError::new(
            409,
            "output_unresolved_claim",
            format!("{action}: claim {claim_id} is {state}, not accepted"),
        ),
        E::UnresolvedObservation {
            observation_id,
            state,
        } => ActionError::new(
            409,
            "output_unresolved_observation",
            format!("{action}: observation {observation_id} is {state}, not accepted"),
        ),
        E::NotCompiled(state) => ActionError::new(
            409,
            "output_not_compiled",
            format!("{action}: the output is {state}; compile it first"),
        ),
        E::AlreadyPublished => ActionError::new(
            409,
            "output_already_published",
            format!("{action}: the output is already published"),
        ),
        E::ApprovalNotPassed => ActionError::new(
            409,
            "output_approval_not_passed",
            format!("{action}: the publication approval has not passed"),
        ),
        E::Withdrawn(state) => ActionError::new(
            409,
            "output_withdrawn",
            format!("{action}: the output is {state} and cannot move"),
        ),
    }
}

/// One research output as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OutputOut {
    /// Row id.
    pub output_id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The pinned protocol version.
    pub protocol_version_id: Uuid,
    /// The pinned sealed corpus version, when named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corpus_version_id: Option<Uuid>,
    /// The pinned accepted claims.
    pub claim_ids: Vec<Uuid>,
    /// The pinned accepted observations.
    pub observation_ids: Vec<Uuid>,
    /// The pinned analysis runs.
    pub analysis_run_ids: Vec<Uuid>,
    /// The canonical snapshot document.
    pub snapshot: Value,
    /// The canonical snapshot hash.
    pub snapshot_hash: String,
    /// The template name.
    pub template_name: String,
    /// The pinned profile version that supplied the template, when it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_profile_version_id: Option<Uuid>,
    /// The SHA-256 of the template object.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_content_hash: Option<String>,
    /// `prepared | compiled | published | withdrawn | superseded`.
    pub status: String,
    /// `{json, html, csv}` -> `{document_id, content_hash}`.
    pub documents: Value,
    /// The canonical JSON artifact hash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact_hash: Option<String>,
    /// The canonical manifest.
    pub manifest: Value,
    /// The canonical manifest hash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest_hash: Option<String>,
    /// The governed publication asset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub governed_asset_id: Option<Uuid>,
    /// The approval that published the output.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publication_approval_id: Option<Uuid>,
    /// Who approved the publication.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published_by: Option<Uuid>,
    /// When the output was published.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published_at: Option<DateTime<Utc>>,
    /// The predecessor this output supersedes, when it supersedes one (R20-D).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes_id: Option<Uuid>,
    /// The person who withdrew or superseded the output (R20-D).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawn_by: Option<Uuid>,
    /// When the output was withdrawn or superseded (R20-D).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawn_at: Option<DateTime<Utc>>,
    /// Why the output was withdrawn or superseded (R20-D).
    pub withdraw_reason: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

fn output_view(row: &store::research_output::ResearchOutputRow) -> OutputOut {
    OutputOut {
        output_id: row.id,
        project_id: row.project_id,
        protocol_version_id: row.protocol_version_id,
        corpus_version_id: row.corpus_version_id,
        claim_ids: row.claim_ids.clone(),
        observation_ids: row.observation_ids.clone(),
        analysis_run_ids: row.analysis_run_ids.clone(),
        snapshot: row.snapshot.clone(),
        snapshot_hash: row.snapshot_hash.clone(),
        template_name: row.template_name.clone(),
        template_profile_version_id: row.template_profile_version_id,
        template_content_hash: row.template_content_hash.clone(),
        status: row.status.clone(),
        documents: row.documents.clone(),
        artifact_hash: row.artifact_hash.clone(),
        manifest: row.manifest.clone(),
        manifest_hash: row.manifest_hash.clone(),
        governed_asset_id: row.governed_asset_id,
        publication_approval_id: row.publication_approval_id,
        published_by: row.published_by,
        published_at: row.published_at,
        supersedes_id: row.supersedes_id,
        withdrawn_by: row.withdrawn_by,
        withdrawn_at: row.withdrawn_at,
        withdraw_reason: row.withdraw_reason.clone(),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

/// `research.output_prepare` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutputPrepareIn {
    /// The protocol version to snapshot (its protocol anchors the project).
    pub protocol_version_id: Uuid,
    /// The sealed corpus version to pin, when named.
    #[serde(default)]
    pub corpus_version_id: Option<Uuid>,
    /// Explicit claim ids; omitted takes every accepted claim of the protocol version.
    #[serde(default)]
    pub claim_ids: Option<Vec<Uuid>>,
    /// Explicit observation ids; omitted takes every accepted observation of the protocol version.
    #[serde(default)]
    pub observation_ids: Option<Vec<Uuid>>,
    /// Explicit analysis run ids; omitted takes every run of the protocol version.
    #[serde(default)]
    pub analysis_run_ids: Option<Vec<Uuid>>,
    /// The template name; `default` is the built-in renderer.
    #[serde(default)]
    pub template_name: Option<String>,
}

/// `research.output_prepare` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OutputPrepareOut {
    /// Output id.
    pub output_id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The pinned protocol version.
    pub protocol_version_id: Uuid,
    /// The pinned sealed corpus version, when named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corpus_version_id: Option<Uuid>,
    /// The canonical snapshot hash.
    pub snapshot_hash: String,
    /// The template name.
    pub template_name: String,
    /// The pinned profile version that supplied the template, when it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_profile_version_id: Option<Uuid>,
    /// The SHA-256 of the template object.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_content_hash: Option<String>,
    /// `prepared | compiled | published`.
    pub status: String,
    /// True when this call created the output; false when it resolved to the existing row.
    pub created: bool,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// `research.output_compile` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutputCompileIn {
    /// The prepared output to compile.
    pub output_id: Uuid,
}

/// `research.output_compile` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OutputCompileOut {
    /// Output id.
    pub output_id: Uuid,
    /// `compiled | published`.
    pub status: String,
    /// The canonical JSON artifact hash.
    pub artifact_hash: String,
    /// The canonical manifest hash.
    pub manifest_hash: String,
    /// `{json, html, csv}` -> `{document_id, content_hash}`.
    pub documents: Value,
    /// The governed publication asset.
    pub governed_asset_id: Uuid,
    /// True when this call compiled the output; false when it was already compiled.
    pub compiled: bool,
}

/// `research.output_publish` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutputPublishIn {
    /// The compiled output to publish.
    pub output_id: Uuid,
}

/// `research.output_publish` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OutputPublishOut {
    /// The pending `research.output.publish` approval.
    pub approval_id: Uuid,
    /// The gate name.
    pub gate: String,
    /// `research_output/<id>`.
    pub target: String,
    /// `pending` (the approval decides the publication).
    pub status: String,
    /// The quorum required (2 when the pinned profile sets `publication.dual_control`).
    pub required_decisions: u16,
}

/// `research.output_get` input — name an `output_id`, or list.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutputGetIn {
    /// The output to read.
    #[serde(default)]
    pub output_id: Option<Uuid>,
    /// Filter the list to one project.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// Filter the list to one status.
    #[serde(default)]
    pub status: Option<String>,
    /// List size (default 20, at most 200).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.output_get` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OutputGetOut {
    /// The output named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<OutputOut>,
    /// The matching outputs, newest first.
    pub outputs: Vec<OutputOut>,
}

/// Prepare a content-addressed output snapshot of an approved protocol version.
#[crate::action(
    name = "research.output_prepare",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_output_prepare(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OutputPrepareIn,
) -> Result<OutputPrepareOut, ActionError> {
    let action = "research.output_prepare";
    let (row, created) = store::research_output::prepare_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_output::NewResearchOutput {
            protocol_version_id: input.protocol_version_id,
            corpus_version_id: input.corpus_version_id,
            claim_ids: input.claim_ids,
            observation_ids: input.observation_ids,
            analysis_run_ids: input.analysis_run_ids,
            template_name: input.template_name,
            created_by: recorded_actor(ctx.actor_id),
            created_by_kind: proposed_kind(&ctx.actor_kind),
        },
    )
    .await
    .map_err(|error| output_error(error, action))?;
    Ok(OutputPrepareOut {
        output_id: row.id,
        project_id: row.project_id,
        protocol_version_id: row.protocol_version_id,
        corpus_version_id: row.corpus_version_id,
        snapshot_hash: row.snapshot_hash.clone(),
        template_name: row.template_name.clone(),
        template_profile_version_id: row.template_profile_version_id,
        template_content_hash: row.template_content_hash.clone(),
        status: row.status.clone(),
        created,
        created_at: row.created_at,
    })
}

/// Compile a prepared output into hash-pinned JSON, HTML and CSV documents plus a governed
/// publication asset draft. Refuses an unresolved snapshotted claim with its id (R6.1).
#[crate::action(
    name = "research.output_compile",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_output_compile(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OutputCompileIn,
) -> Result<OutputCompileOut, ActionError> {
    let action = "research.output_compile";
    let row = store::research_output::compile_check_tx(&mut *tx, ctx.tenant, input.output_id)
        .await
        .map_err(|error| output_error(error, action))?;
    if row.status != "prepared" {
        let Some(artifact_hash) = row.artifact_hash.clone() else {
            return Err(ActionError::internal());
        };
        let Some(manifest_hash) = row.manifest_hash.clone() else {
            return Err(ActionError::internal());
        };
        let Some(governed_asset_id) = row.governed_asset_id else {
            return Err(ActionError::internal());
        };
        return Ok(OutputCompileOut {
            output_id: row.id,
            status: row.status.clone(),
            artifact_hash,
            manifest_hash,
            documents: row.documents.clone(),
            governed_asset_id,
            compiled: false,
        });
    }
    let evidence_rights =
        store::research_output::output_evidence_rights_tx(&mut *tx, ctx.tenant, &row)
            .await
            .map_err(|error| store_error(error, action))?;
    if let Some((evidence_id, _)) = evidence_rights
        .iter()
        .find(|(_, rights)| !store::research_rights::display_allowed(rights))
    {
        return Err(rights_denied(format!(
            "{action}: the rights snapshot of evidence {evidence_id} forbids display"
        )));
    }
    let template = store::research_output::template_for_output_tx(&mut *tx, ctx.tenant, &row)
        .await
        .map_err(|error| output_error(error, action))?;
    let artifact = store::research_output::build_artifact_tx(&mut *tx, ctx.tenant, &row)
        .await
        .map_err(|error| output_error(error, action))?;
    let json_body = store::research_output::render_json(&artifact);
    let html_body = store::research_output::render_html(&artifact, &template);
    let csv_body = store::research_output::render_csv(&artifact, &template);
    for (format, body) in [
        ("json", &json_body),
        ("html", &html_body),
        ("csv", &csv_body),
    ] {
        if body.len() > 2_097_152 {
            return Err(invalid(
                "output",
                "too_large",
                format!("the compiled {format} document exceeds the 2 MiB body limit"),
            ));
        }
    }
    let json_hash = crate::spec::sha256_hex(json_body.as_bytes());
    let html_hash = crate::spec::sha256_hex(html_body.as_bytes());
    let csv_hash = crate::spec::sha256_hex(csv_body.as_bytes());
    let json_id = Uuid::now_v7();
    let html_id = Uuid::now_v7();
    let csv_id = Uuid::now_v7();
    let documents = json!({
        "json": {"document_id": json_id, "content_hash": json_hash},
        "html": {"document_id": html_id, "content_hash": html_hash},
        "csv": {"document_id": csv_id, "content_hash": csv_hash},
    });
    for (format, document_id, body, hash) in [
        ("json", json_id, json_body, json_hash.clone()),
        ("html", html_id, html_body, html_hash.clone()),
        ("csv", csv_id, csv_body, csv_hash.clone()),
    ] {
        store::document::create_document_tx(
            &mut *tx,
            ctx.tenant,
            &store::document::NewDocument {
                id: document_id,
                project_id: Some(row.project_id),
                card_id: None,
                parent_document_id: None,
                kind: "report".to_owned(),
                title: format!("Research output {} — {}", row.id, format.to_uppercase()),
                status: "active".to_owned(),
                object_key: None,
                content_hash: Some(hash.clone()),
                body: Some(body),
                external_ref: None,
                meta: json!({
                    "output_id": row.id,
                    "format": format,
                    "snapshot_hash": row.snapshot_hash,
                    "content_hash": hash,
                }),
                publishable: false,
                category: Some("research_output".to_owned()),
                unit: None,
                created_by: recorded_actor(ctx.actor_id),
                updated_by: recorded_actor(ctx.actor_id),
            },
        )
        .await
        .map_err(|error| analysis_document_error(error, action))?;
    }
    let approvals = store::research_output::output_approvals_tx(&mut *tx, ctx.tenant, &row)
        .await
        .map_err(|error| output_error(error, action))?;
    let manifest_context =
        store::research_output::output_manifest_context_tx(&mut *tx, ctx.tenant, &row)
            .await
            .map_err(|error| output_error(error, action))?;
    let manifest = store::research_output::build_output_manifest_with_context(
        &row,
        &documents,
        &json_hash,
        &approvals,
        &manifest_context,
    );
    let manifest_hash = store::research_output::manifest_hash(&manifest);
    let governed_asset_id = store::research_output::create_publication_asset_tx(
        &mut *tx,
        ctx.tenant,
        &row,
        &json_hash,
        &format!("Research output {}", row.id),
        recorded_actor(ctx.actor_id),
    )
    .await
    .map_err(|error| output_error(error, action))?;
    let compiled = store::research_output::mark_compiled_tx(
        &mut *tx,
        ctx.tenant,
        row.id,
        &store::research_output::NewCompiledOutput {
            documents: documents.clone(),
            artifact_hash: json_hash.clone(),
            manifest,
            manifest_hash: manifest_hash.clone(),
            governed_asset_id,
        },
    )
    .await
    .map_err(|error| output_error(error, action))?;
    Ok(OutputCompileOut {
        output_id: compiled.id,
        status: compiled.status,
        artifact_hash: json_hash,
        manifest_hash,
        documents,
        governed_asset_id,
        compiled: true,
    })
}

/// Open the human-only `research.output.publish` gate for one compiled output.
#[crate::action(
    name = "research.output_publish",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_output_publish(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OutputPublishIn,
) -> Result<OutputPublishOut, ActionError> {
    let action = "research.output_publish";
    let check = store::research_output::publish_check_tx(&mut *tx, ctx.tenant, input.output_id)
        .await
        .map_err(|error| output_error(error, action))?;
    let target = format!("{OUTPUT_TARGET_PREFIX}{}", check.row.id);
    // R15-C: every role the pinned profile declares in `publication.signoff` must have an
    // approved sign-off approval over this exact compiled artifact before the publication gate
    // may open (the legal-governance role stays behind the vacant seat).
    let missing_signoffs = store::research_output::missing_output_signoffs_tx(
        &mut *tx,
        ctx.tenant,
        &check.row,
        &check.signoff_roles,
    )
    .await
    .map_err(|error| output_error(error, action))?;
    if !missing_signoffs.is_empty() {
        return Err(ActionError::new(
            409,
            "research_signoff_missing",
            format!(
                "{action}: the pinned profile requires the sign-off role(s) {} before \
                 publication (research.output_signoff)",
                missing_signoffs.join(", ")
            ),
        ));
    }
    let pending: Option<(Uuid, i32)> = sqlx::query_as(
        "SELECT id, required_decisions FROM approval
          WHERE tenant_id = $1 AND gate = $2 AND status = 'pending'
            AND meta->>'target' = $3
          ORDER BY created_at
          LIMIT 1",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(GATE_OUTPUT_PUBLISH)
    .bind(&target)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    if let Some((approval_id, required)) = pending {
        return Ok(OutputPublishOut {
            approval_id,
            gate: GATE_OUTPUT_PUBLISH.to_owned(),
            target,
            status: "pending".to_owned(),
            required_decisions: u16::try_from(required).unwrap_or(1),
        });
    }
    let policy_floor =
        match store::approval_policy::get(&mut *tx, ctx.tenant, GATE_OUTPUT_PUBLISH).await {
            Ok(Some(policy)) => policy.required_decisions,
            Ok(None) => 1,
            Err(error) => {
                tracing::error!(%error, "research: read the publication gate policy");
                return Err(ActionError::internal());
            }
        };
    let required_decisions = if check.dual_control {
        2.max(policy_floor)
    } else {
        policy_floor
    };
    let meta = json!({
        "target": target,
        "description": format!(
            "Publish research output {} (artifact {})",
            check.row.id,
            check.row.artifact_hash.clone().unwrap_or_default()
        ),
        "output_id": check.row.id,
        "snapshot_hash": check.row.snapshot_hash,
        "artifact_hash": check.row.artifact_hash,
        "dual_control": check.dual_control,
    });
    let new = store::approval::NewApproval {
        project_id: Some(check.row.project_id),
        gate: GATE_OUTPUT_PUBLISH.to_owned(),
        kind: "publication".to_owned(),
        required_decisions,
        requested_by: Some(ctx.actor_id),
        meta,
        ..store::approval::NewApproval::new(GATE_OUTPUT_PUBLISH, "publication")
    };
    let approval = store::approval::insert_approval_tx(&mut *tx, ctx.tenant, &new)
        .await
        .map_err(|error| approval_error(error, action))?;
    Ok(OutputPublishOut {
        approval_id: approval.id,
        gate: GATE_OUTPUT_PUBLISH.to_owned(),
        target,
        status: approval.status.as_str().to_owned(),
        required_decisions,
    })
}

/// `research.output_signoff` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutputSignoffIn {
    /// The compiled output to sign off.
    pub output_id: Uuid,
    /// One of the pinned profile's `publication.signoff` roles.
    pub role: String,
}

/// `research.output_signoff` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OutputSignoffOut {
    /// The sign-off approval row.
    pub approval_id: Uuid,
    /// The sign-off gate (`research.output.signoff`).
    pub gate: String,
    /// `research_output/<id>`.
    pub target: String,
    /// The role signed.
    pub role: String,
    /// `pending | approved`.
    pub status: String,
    /// Decisions required (1: each role is its own human sign-off).
    pub required_decisions: u16,
}

/// Open (or return the existing) human-only `research.output.signoff` gate for one declared
/// role of a compiled output. The profile's `publication.signoff` array names the roles; the
/// sign-off is bound to the exact compiled artifact hash, so a recompiled output needs a fresh
/// sign-off. The decision is person-only; the `legal_governance` role can be decided only by
/// the seated legal-governance holder (the seat stays vacant by default).
#[crate::action(
    name = "research.output_signoff",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_output_signoff(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OutputSignoffIn,
) -> Result<OutputSignoffOut, ActionError> {
    let action = "research.output_signoff";
    let role = input.role.trim();
    if role.is_empty() {
        return Err(invalid("role", "required", "role must not be empty"));
    }
    let check = store::research_output::publish_check_tx(&mut *tx, ctx.tenant, input.output_id)
        .await
        .map_err(|error| output_error(error, action))?;
    if !check.signoff_roles.iter().any(|declared| declared == role) {
        return Err(invalid(
            "role",
            "invalid_value",
            format!(
                "role is not a publication sign-off role declared by the pinned profile ({})",
                if check.signoff_roles.is_empty() {
                    "none declared".to_owned()
                } else {
                    check.signoff_roles.join(", ")
                }
            ),
        ));
    }
    let Some(artifact_hash) = check.row.artifact_hash.clone() else {
        return Err(ActionError::internal());
    };
    let target = format!("{OUTPUT_TARGET_PREFIX}{}", check.row.id);
    let existing: Option<(Uuid, String, i32)> = sqlx::query_as(
        "SELECT id, status, required_decisions FROM approval
          WHERE tenant_id = $1 AND gate = $2 AND status IN ('pending', 'approved')
            AND meta->>'target' = $3 AND meta->>'role' = $4
            AND COALESCE(meta->>'artifact_hash', '') = $5
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(GATE_OUTPUT_SIGNOFF)
    .bind(&target)
    .bind(role)
    .bind(&artifact_hash)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    if let Some((approval_id, status, required)) = existing {
        return Ok(OutputSignoffOut {
            approval_id,
            gate: GATE_OUTPUT_SIGNOFF.to_owned(),
            target,
            role: role.to_owned(),
            status,
            required_decisions: u16::try_from(required).unwrap_or(1),
        });
    }
    let meta = json!({
        "target": target,
        "description": format!(
            "Sign off research output {} as {role} (artifact {artifact_hash})",
            check.row.id
        ),
        "output_id": check.row.id,
        "role": role,
        "artifact_hash": artifact_hash,
    });
    let new = store::approval::NewApproval {
        project_id: Some(check.row.project_id),
        gate: GATE_OUTPUT_SIGNOFF.to_owned(),
        kind: "signoff".to_owned(),
        required_decisions: 1,
        requested_by: Some(ctx.actor_id),
        meta,
        ..store::approval::NewApproval::new(GATE_OUTPUT_SIGNOFF, "signoff")
    };
    let approval = store::approval::insert_approval_tx(&mut *tx, ctx.tenant, &new)
        .await
        .map_err(|error| approval_error(error, action))?;
    Ok(OutputSignoffOut {
        approval_id: approval.id,
        gate: GATE_OUTPUT_SIGNOFF.to_owned(),
        target,
        role: role.to_owned(),
        status: approval.status.as_str().to_owned(),
        required_decisions: 1,
    })
}

/// Read one research output (with its snapshot, documents and manifest), or list outputs.
#[crate::action(
    name = "research.output_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_output_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OutputGetIn,
) -> Result<OutputGetOut, ActionError> {
    let action = "research.output_get";
    if let Some(output_id) = input.output_id {
        let row = store::research_output::output_get_tx(&mut *tx, ctx.tenant, output_id)
            .await
            .map_err(|error| output_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such research output"))?;
        return Ok(OutputGetOut {
            output: Some(output_view(&row)),
            outputs: Vec::new(),
        });
    }
    let limit = input.limit.unwrap_or(20);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    if let Some(status) = input.status.as_deref()
        && !matches!(status, "prepared" | "compiled" | "published")
    {
        return Err(invalid(
            "status",
            "invalid_value",
            "status is prepared, compiled or published",
        ));
    }
    let rows = store::research_output::output_list_tx(
        &mut *tx,
        ctx.tenant,
        input.project_id,
        input.status.as_deref(),
        limit,
    )
    .await
    .map_err(|error| output_error(error, action))?;
    Ok(OutputGetOut {
        output: None,
        outputs: rows.iter().map(output_view).collect(),
    })
}

// ── research.mapping_* (R7: the legal research profile's terminology mapping) ────────────

/// `research.mapping_propose` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MappingProposeIn {
    /// The protocol version (of a project) the mapping claim is anchored to.
    pub protocol_version_id: Uuid,
    /// The mapping claim's statement.
    pub statement: String,
    /// `evidence | expert_assertion` (default `evidence`).
    #[serde(default)]
    pub assertion_basis: Option<String>,
    /// The expert basis when `assertion_basis = 'expert_assertion'`.
    #[serde(default)]
    pub basis_text: Option<String>,
    /// The prior claim this mapping claim corrects, if any.
    #[serde(default)]
    pub supersedes_id: Option<Uuid>,
    /// Free claim metadata (a JSON object).
    #[serde(default)]
    pub meta: Option<Value>,
    /// The vocabulary the `from` term belongs to.
    pub from_vocabulary: String,
    /// The `from` term's code in its vocabulary.
    pub from_code: String,
    /// The system the `from` term's release is pinned to, when pinned (`R20-I`).
    #[serde(default)]
    pub from_system: Option<String>,
    /// The release of the `from` system the code was read from, when pinned (`R20-I`).
    #[serde(default)]
    pub from_release: Option<String>,
    /// The `from` term's display label.
    #[serde(default)]
    pub from_label: Option<String>,
    /// The vocabulary the `to` term belongs to.
    pub to_vocabulary: String,
    /// The `to` term's code in its vocabulary.
    pub to_code: String,
    /// The system the `to` term's release is pinned to, when pinned (`R20-I`).
    #[serde(default)]
    pub to_system: Option<String>,
    /// The release of the `to` system the code was read from, when pinned (`R20-I`).
    #[serde(default)]
    pub to_release: Option<String>,
    /// The `to` term's display label.
    #[serde(default)]
    pub to_label: Option<String>,
    /// `exact | broader | narrower | related | not_equivalent`.
    pub relation: String,
    /// How the mapping was established.
    pub method: String,
    /// The mapping confidence in [0, 1].
    pub confidence: f64,
    /// Free notes.
    #[serde(default)]
    pub notes: Option<String>,
    /// When the mapping is effective from (an RFC3339 timestamp), when declared (`R16-B`).
    #[serde(default)]
    pub effective_from: Option<String>,
    /// When the mapping stops being effective (an RFC3339 timestamp), when declared (`R16-B`).
    #[serde(default)]
    pub effective_to: Option<String>,
    /// The mapped content's licence class, when declared (`R16-B`).
    #[serde(default)]
    pub licence_class: Option<String>,
    /// The mapped content's display class (`public | internal | confidential | restricted`),
    /// when declared (`R16-B`).
    #[serde(default)]
    pub display_class: Option<String>,
}

/// One terminology mapping as every read returns it, with its claim's state and reviewer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MappingOut {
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
    /// The system the `from` term's release is pinned to, when pinned (`R20-I`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_system: Option<String>,
    /// The release of the `from` system the code was read from, when pinned (`R20-I`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_release: Option<String>,
    /// The `from` term's display label.
    pub from_label: String,
    /// The vocabulary the `to` term belongs to.
    pub to_vocabulary: String,
    /// The `to` term's code in its vocabulary.
    pub to_code: String,
    /// The system the `to` term's release is pinned to, when pinned (`R20-I`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_system: Option<String>,
    /// The release of the `to` system the code was read from, when pinned (`R20-I`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_release: Option<String>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effective_from: Option<DateTime<Utc>>,
    /// When the mapping stops being effective, when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effective_to: Option<DateTime<Utc>>,
    /// The mapped content's licence class, when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub licence_class: Option<String>,
    /// The mapped content's display class, when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_class: Option<String>,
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
    /// Who proposed the mapping claim.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// `research.mapping_propose` output: the claim and its structured mapping row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MappingProposeOut {
    /// The proposed mapping claim (`kind = 'mapping'`).
    pub claim: ClaimOut,
    /// The structured mapping row.
    pub mapping: MappingOut,
}

/// `research.mapping_accept` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MappingAcceptIn {
    /// The mapping to accept (through its mapping claim's acceptance gate).
    pub mapping_id: Uuid,
}

/// `research.mapping_get` input (`R14-C`): exactly one of the mapping id or its claim id.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MappingGetIn {
    /// The mapping row id.
    #[serde(default)]
    pub mapping_id: Option<Uuid>,
    /// The mapping claim id.
    #[serde(default)]
    pub claim_id: Option<Uuid>,
}

/// `research.mapping_for_term` input (`R14-C`): one term side of a mapping in a project.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MappingForTermIn {
    /// The project to search mappings in.
    pub project_id: Uuid,
    /// The vocabulary the `from` term belongs to.
    #[serde(default)]
    pub from_vocabulary: Option<String>,
    /// The `from` term's code.
    #[serde(default)]
    pub from_code: Option<String>,
    /// The vocabulary the `to` term belongs to.
    #[serde(default)]
    pub to_vocabulary: Option<String>,
    /// The `to` term's code.
    #[serde(default)]
    pub to_code: Option<String>,
    /// Filter by the mapping claim's state.
    #[serde(default)]
    pub claim_state: Option<String>,
    /// Maximum rows (1–200, default 50).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.mapping_for_term` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MappingForTermOut {
    /// The matching mappings, newest first.
    pub mappings: Vec<MappingOut>,
}

/// `research.mapping_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MappingListIn {
    /// The project to list mappings for.
    pub project_id: Uuid,
    /// Filter by the mapping claim's state.
    #[serde(default)]
    pub claim_state: Option<String>,
    /// Filter by relation.
    #[serde(default)]
    pub relation: Option<String>,
    /// Maximum rows (1–200, default 50).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.mapping_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MappingListOut {
    /// The mappings, newest first.
    pub mappings: Vec<MappingOut>,
}

fn mapping_view(row: &store::research_terminology_mapping::ResearchMappingViewRow) -> MappingOut {
    MappingOut {
        id: row.id,
        project_id: row.project_id,
        claim_id: row.claim_id,
        from_vocabulary: row.from_vocabulary.clone(),
        from_code: row.from_code.clone(),
        from_system: row.from_system.clone(),
        from_release: row.from_release.clone(),
        from_label: row.from_label.clone(),
        to_vocabulary: row.to_vocabulary.clone(),
        to_code: row.to_code.clone(),
        to_system: row.to_system.clone(),
        to_release: row.to_release.clone(),
        to_label: row.to_label.clone(),
        relation: row.relation.clone(),
        method: row.method.clone(),
        confidence: row.confidence,
        notes: row.notes.clone(),
        effective_from: row.effective_from,
        effective_to: row.effective_to,
        licence_class: row.licence_class.clone(),
        display_class: row.display_class.clone(),
        claim_state: row.claim_state.clone(),
        claim_statement: row.claim_statement.clone(),
        reviewer_user_id: row.reviewer_user_id,
        reviewed_at: row.reviewed_at,
        approval_id: row.approval_id,
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

fn mapping_error(
    error: store::research_terminology_mapping::ResearchMappingStoreError,
    action: &str,
) -> ActionError {
    use store::research_terminology_mapping::ResearchMappingStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound(what) => ActionError::resource_not_found(&format!("such {what}")),
        E::Invalid(detail) => invalid("mapping", "invalid_value", detail),
        E::Claim(error) => claim_error(error, action),
    }
}

/// Propose one terminology mapping: its mapping claim and its structured relation, in one
/// transaction. Acceptance is `research.mapping_accept` (the human-only `research.claim.accept`
/// gate on the mapping claim).
#[crate::action(
    name = "research.mapping_propose",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_mapping_propose(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MappingProposeIn,
) -> Result<HandlerOutput<MappingProposeOut>, ActionError> {
    let action = "research.mapping_propose";
    let statement = input.statement.trim();
    if statement.is_empty() {
        return Err(invalid("statement", "required", "must not be empty"));
    }
    let assertion_basis = input
        .assertion_basis
        .as_deref()
        .unwrap_or("evidence")
        .trim();
    if !ASSERTION_BASES.contains(&assertion_basis) {
        return Err(invalid(
            "assertion_basis",
            "invalid_value",
            "assertion_basis is evidence or expert_assertion",
        ));
    }
    let basis_text = input.basis_text.unwrap_or_default().trim().to_owned();
    if assertion_basis == "expert_assertion" && basis_text.is_empty() {
        return Err(invalid(
            "basis_text",
            "required",
            "an expert assertion carries its basis_text",
        ));
    }
    let relation = input.relation.trim();
    if !store::research_terminology_mapping::MAPPING_RELATIONS.contains(&relation) {
        return Err(invalid(
            "relation",
            "invalid_value",
            format!(
                "relation is one of {}",
                store::research_terminology_mapping::MAPPING_RELATIONS.join(", ")
            ),
        ));
    }
    let project_id = protocol_project_id_tx(
        &mut *tx,
        ctx.tenant,
        Some(input.protocol_version_id),
        action,
    )
    .await?
    .ok_or_else(|| {
        ActionError::new(
            422,
            "mapping_project_required",
            "a terminology mapping is anchored to a protocol version of a project",
        )
    })?;
    // R15-D: the pinned profile's `terminology_bindings` scopes the mapping vocabulary — the
    // declared methods, the confidence range [min_confidence, max_confidence] and the
    // jurisdiction / authority_type fields.
    let definition = pinned_profile_definition_tx(&mut *tx, ctx.tenant, project_id, action).await?;
    // R16-B: the pinned profile's closed relation and vocabulary vocabularies scope the mapping.
    if let Some(definition) = definition.as_ref() {
        // R17-B: a mapping proposal creates a `research_claim(kind = "mapping")`, so the pinned
        // profile's `claim_kinds` must admit `mapping`.
        if let Err(detail) = store::research_profile::check_claim_kind(definition, "mapping") {
            return Err(invalid("kind", "invalid_value", detail));
        }
        if let Err(detail) = store::research_profile::check_mapping_relation(definition, relation) {
            return Err(invalid("relation", "invalid_value", detail));
        }
        for (field, vocabulary) in [
            ("from_vocabulary", input.from_vocabulary.trim()),
            ("to_vocabulary", input.to_vocabulary.trim()),
        ] {
            if let Err(detail) =
                store::research_profile::check_mapping_vocabulary(definition, vocabulary)
            {
                return Err(invalid(field, "invalid_value", detail));
            }
        }
    }
    if let Some(bindings) = definition
        .as_ref()
        .and_then(|definition| definition.get("terminology_bindings"))
    {
        if let Some(methods) = bindings.get("methods").and_then(Value::as_array) {
            let methods: Vec<&str> = methods.iter().filter_map(Value::as_str).collect();
            if !methods.is_empty()
                && !methods
                    .iter()
                    .any(|allowed| *allowed == input.method.trim())
            {
                return Err(invalid(
                    "method",
                    "invalid_value",
                    format!(
                        "method must be one of the pinned profile's terminology_bindings.methods: {}",
                        methods.join(", ")
                    ),
                ));
            }
        }
        let min_confidence = bindings
            .get("min_confidence")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let max_confidence = bindings
            .get("max_confidence")
            .and_then(Value::as_f64)
            .unwrap_or(1.0);
        if !input.confidence.is_finite()
            || input.confidence < min_confidence
            || input.confidence > max_confidence
        {
            return Err(invalid(
                "confidence",
                "invalid_value",
                format!(
                    "confidence must be between the pinned profile's min_confidence \
                     {min_confidence} and max_confidence {max_confidence}"
                ),
            ));
        }
    }
    let meta = json_object_or_empty(input.meta, "meta")?;
    validate_jurisdiction_and_authority(
        definition.as_ref(),
        meta.get("jurisdiction").and_then(Value::as_str),
        meta.get("authority_type").and_then(Value::as_str),
    )?;
    let parse_effective =
        |field: &str, raw: Option<&str>| -> Result<Option<DateTime<Utc>>, ActionError> {
            let Some(raw) = raw.map(str::trim).filter(|raw| !raw.is_empty()) else {
                return Ok(None);
            };
            DateTime::parse_from_rfc3339(raw)
                .map(|parsed| Some(parsed.with_timezone(&Utc)))
                .map_err(|_| invalid(field, "invalid_value", "must be an RFC3339 timestamp"))
        };
    let effective_from = parse_effective("effective_from", input.effective_from.as_deref())?;
    let effective_to = parse_effective("effective_to", input.effective_to.as_deref())?;
    if let (Some(from), Some(to)) = (effective_from.as_ref(), effective_to.as_ref())
        && to < from
    {
        return Err(invalid(
            "effective_to",
            "invalid_value",
            "effective_to must not precede effective_from",
        ));
    }
    let licence_class = input
        .licence_class
        .as_deref()
        .map(str::trim)
        .filter(|class| !class.is_empty())
        .map(str::to_owned);
    let display_class = input
        .display_class
        .as_deref()
        .map(str::trim)
        .filter(|class| !class.is_empty())
        .map(str::to_owned);
    if let Some(class) = display_class.as_deref()
        && !store::research_terminology_mapping::DISPLAY_CLASSES.contains(&class)
    {
        return Err(invalid(
            "display_class",
            "invalid_value",
            format!(
                "display_class is one of {}",
                store::research_terminology_mapping::DISPLAY_CLASSES.join(", ")
            ),
        ));
    }
    let (claim, row) = store::research_terminology_mapping::mapping_propose_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_terminology_mapping::NewResearchMapping {
            project_id,
            protocol_version_id: input.protocol_version_id,
            statement: statement.to_owned(),
            assertion_basis: assertion_basis.to_owned(),
            basis_text,
            supersedes_id: input.supersedes_id,
            meta,
            proposed_by: recorded_actor(ctx.actor_id),
            proposed_by_kind: proposed_kind(&ctx.actor_kind),
            from_vocabulary: input.from_vocabulary,
            from_code: input.from_code,
            from_system: input.from_system,
            from_release: input.from_release,
            from_label: input.from_label.unwrap_or_default(),
            to_vocabulary: input.to_vocabulary,
            to_code: input.to_code,
            to_system: input.to_system,
            to_release: input.to_release,
            to_label: input.to_label.unwrap_or_default(),
            relation: relation.to_owned(),
            method: input.method,
            confidence: input.confidence,
            notes: input.notes.unwrap_or_default(),
            effective_from,
            effective_to,
            licence_class,
            display_class,
        },
    )
    .await
    .map_err(|error| mapping_error(error, action))?;
    let view = store::research_terminology_mapping::ResearchMappingViewRow {
        id: row.id,
        project_id: row.project_id,
        claim_id: row.claim_id,
        from_vocabulary: row.from_vocabulary,
        from_code: row.from_code,
        from_system: row.from_system,
        from_release: row.from_release,
        from_label: row.from_label,
        to_vocabulary: row.to_vocabulary,
        to_code: row.to_code,
        to_system: row.to_system,
        to_release: row.to_release,
        to_label: row.to_label,
        relation: row.relation,
        method: row.method,
        confidence: row.confidence,
        notes: row.notes,
        effective_from: row.effective_from,
        effective_to: row.effective_to,
        licence_class: row.licence_class,
        display_class: row.display_class,
        created_by: row.created_by,
        created_at: row.created_at,
        claim_state: claim.state.clone(),
        claim_statement: claim.statement.clone(),
        reviewer_user_id: claim.accepted_by,
        reviewed_at: claim.accepted_at,
        approval_id: claim.approval_id,
    };
    Ok(HandlerOutput::created(MappingProposeOut {
        claim: claim_view(&claim),
        mapping: mapping_view(&view),
    }))
}

/// Open the `research.claim.accept` gate for one mapping (through its mapping claim). The
/// reviewer is the human who decides the gate.
#[crate::action(
    name = "research.mapping_accept",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_mapping_accept(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MappingAcceptIn,
) -> Result<GateOut, ActionError> {
    let action = "research.mapping_accept";
    let claim_id = store::research_terminology_mapping::mapping_claim_id_tx(
        &mut *tx,
        ctx.tenant,
        input.mapping_id,
    )
    .await
    .map_err(|error| mapping_error(error, action))?;
    open_claim_accept_gate_tx(&mut *tx, &ctx, claim_id, action).await
}

/// List the tenant's terminology mappings for one project, newest first.
#[crate::action(
    name = "research.mapping_list",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_mapping_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MappingListIn,
) -> Result<MappingListOut, ActionError> {
    let action = "research.mapping_list";
    let limit = input.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    let rows = store::research_terminology_mapping::mapping_list_tx(
        &mut *tx,
        ctx.tenant,
        input.project_id,
        input.claim_state.as_deref(),
        input.relation.as_deref(),
        limit,
    )
    .await
    .map_err(|error| mapping_error(error, action))?;
    Ok(MappingListOut {
        mappings: rows.iter().map(mapping_view).collect(),
    })
}

/// Read one terminology mapping by its mapping id or mapping claim id (`R14-C`).
#[crate::action(
    name = "research.mapping_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_mapping_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MappingGetIn,
) -> Result<MappingOut, ActionError> {
    let action = "research.mapping_get";
    let row = match (input.mapping_id, input.claim_id) {
        (Some(mapping_id), None) => {
            store::research_terminology_mapping::mapping_get_tx(&mut *tx, ctx.tenant, mapping_id)
                .await
        }
        (None, Some(claim_id)) => {
            store::research_terminology_mapping::mapping_get_by_claim_tx(
                &mut *tx, ctx.tenant, claim_id,
            )
            .await
        }
        _ => {
            return Err(invalid(
                "mapping_id",
                "invalid_value",
                "supply exactly one of mapping_id or claim_id",
            ));
        }
    }
    .map_err(|error| mapping_error(error, action))?;
    Ok(mapping_view(&row))
}

/// List the mappings for one term side in a project, newest first (`R14-C`).
#[crate::action(
    name = "research.mapping_for_term",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_mapping_for_term(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MappingForTermIn,
) -> Result<MappingForTermOut, ActionError> {
    let action = "research.mapping_for_term";
    let limit = input.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    let rows = store::research_terminology_mapping::mapping_for_term_tx(
        &mut *tx,
        ctx.tenant,
        input.project_id,
        input.from_vocabulary.as_deref(),
        input.from_code.as_deref(),
        input.to_vocabulary.as_deref(),
        input.to_code.as_deref(),
        input.claim_state.as_deref(),
        limit,
    )
    .await
    .map_err(|error| mapping_error(error, action))?;
    Ok(MappingForTermOut {
        mappings: rows.iter().map(mapping_view).collect(),
    })
}

/// `research.mapping_diff` input (`R20-I`): compare the accepted mappings pinned to two
/// releases of one terminology system.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MappingDiffIn {
    /// The project whose accepted mappings are compared.
    pub project_id: Uuid,
    /// The terminology system the `from` side's release pin names.
    pub system: String,
    /// The first release compared.
    pub release_a: String,
    /// The second release compared.
    pub release_b: String,
}

/// One release-pinned mapping entry in the diff output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MappingDiffEntryOut {
    /// The mapping row id.
    pub mapping_id: Uuid,
    /// The `from` side's concept code.
    pub from_code: String,
    /// The `to` side's vocabulary.
    pub to_vocabulary: String,
    /// The `to` side's concept code.
    pub to_code: String,
    /// The mapping relation.
    pub relation: String,
    /// The mapping confidence in [0, 1].
    pub confidence: f64,
    /// The `from` release the mapping is pinned to.
    pub from_release: String,
    /// The `to` release the mapping is pinned to, when pinned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_release: Option<String>,
}

/// One mapping whose relation, confidence or target release changed between the releases.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MappingDiffChangedOut {
    /// The mapping in the first release.
    pub before: MappingDiffEntryOut,
    /// The mapping in the second release.
    pub after: MappingDiffEntryOut,
}

/// `research.mapping_diff` output — mappings added, removed, changed and unchanged between two
/// releases of a system.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MappingDiffOut {
    /// The first release compared.
    pub release_a: String,
    /// The second release compared.
    pub release_b: String,
    /// Mappings accepted in `release_b` with no counterpart in `release_a`.
    pub added: Vec<MappingDiffEntryOut>,
    /// Mappings accepted in `release_a` with no counterpart in `release_b`.
    pub removed: Vec<MappingDiffEntryOut>,
    /// Mappings whose relation, confidence or target release changed.
    pub changed: Vec<MappingDiffChangedOut>,
    /// Mappings unchanged between the two releases.
    pub unchanged: usize,
}

fn mapping_diff_entry_out(
    entry: &store::research_terminology_mapping::MappingDiffEntry,
) -> MappingDiffEntryOut {
    MappingDiffEntryOut {
        mapping_id: entry.mapping_id,
        from_code: entry.from_code.clone(),
        to_vocabulary: entry.to_vocabulary.clone(),
        to_code: entry.to_code.clone(),
        relation: entry.relation.clone(),
        confidence: entry.confidence,
        from_release: entry.from_release.clone(),
        to_release: entry.to_release.clone(),
    }
}

/// Compare the accepted mappings pinned to two releases of a terminology system (`R20-I`,
/// `@verify=R20.9`).
#[crate::action(
    name = "research.mapping_diff",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_mapping_diff(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MappingDiffIn,
) -> Result<MappingDiffOut, ActionError> {
    let action = "research.mapping_diff";
    let diff = store::research_terminology_mapping::mapping_diff_tx(
        &mut *tx,
        ctx.tenant,
        input.project_id,
        &input.system,
        &input.release_a,
        &input.release_b,
    )
    .await
    .map_err(|error| mapping_error(error, action))?;
    Ok(MappingDiffOut {
        release_a: diff.release_a,
        release_b: diff.release_b,
        added: diff.added.iter().map(mapping_diff_entry_out).collect(),
        removed: diff.removed.iter().map(mapping_diff_entry_out).collect(),
        changed: diff
            .changed
            .iter()
            .map(|change| MappingDiffChangedOut {
                before: mapping_diff_entry_out(&change.before),
                after: mapping_diff_entry_out(&change.after),
            })
            .collect(),
        unchanged: diff.unchanged,
    })
}

// ── R8 — research tools ──────────────────────────────────────────────────────────────────

/// The pinned prompt version recorded by `research.extract_propose` when it drafts through
/// `inference.chat` (R8: the prompt and model are pinned on the proposal row).
pub const EXTRACT_PROMPT_VERSION: &str = "research.extract_propose/1";
/// The pinned prompt version recorded by `research.appraise_draft` when it drafts through
/// `inference.chat`.
pub const APPRAISE_PROMPT_VERSION: &str = "research.appraise_draft/1";
/// The default rights snapshot for a source resolved from an identifier (restricted display,
/// process and store only — the legal profile's default rights class).
const DEFAULT_SOURCE_RIGHTS: &str = r#"{"default_display":"restricted","store":true,"process":true,"export":false,"redistribute":false}"#;

fn tooling_error(
    error: store::research_tooling::ResearchToolingStoreError,
    action: &str,
) -> ActionError {
    use store::research_tooling::ResearchToolingStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound(what) => ActionError::resource_not_found(&format!("such {what}")),
        E::Invalid(detail) => invalid("research_tooling", "invalid_value", detail),
    }
}

/// The outcome of an in-process engine invocation a research tool makes.
enum ToolInvoke {
    /// The action answered successfully with its output document.
    Ok(Value),
    /// The action answered that nothing matched (`404` / `not_found`).
    NotFound(String),
    /// The backend is unconfigured or unreachable (`503` / `unconfigured`).
    Unavailable(String),
    /// The action refused with a non-2xx status (`status` is the action error's HTTP status).
    Failed { status: u16, reason: String },
}

/// Invoke one registered action through the engine on the serving pool (the R5 pattern).
///
/// An absent pool is a typed `unavailable`, never an empty success (R8.2): a tool that cannot
/// reach its backend says so.
async fn invoke_tool_action(
    ctx: &HandlerCtx,
    action_name: &str,
    input: Value,
    reason: &str,
) -> Result<ToolInvoke, ActionError> {
    let Some(pool) = ctx.pool.as_ref() else {
        return Ok(ToolInvoke::Unavailable(format!(
            "{reason} is not available in this invocation context"
        )));
    };
    let request = crate::invoke::InvokeRequest {
        credential_alias: None,
        action: action_name.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: ctx.actor_id,
        actor_kind: "service".to_owned(),
        role: conveyor_auth::Role::KataExecutor,
        policy: Default::default(),
        authority: crate::invoke::Authority::Internal,
        request_id: Some(format!("{action_name}:research_tool:{}", Uuid::now_v7())),
        trace_id: None,
        depth: ctx.depth.saturating_add(1),
        app_key: ctx.app_key.clone(),
        usage: None,
    };
    match crate::invoke::invoke(pool, crate::registry::registry(), ctx.tenant, request).await {
        Ok(outcome) if (200..300).contains(&outcome.status) => Ok(ToolInvoke::Ok(
            outcome.body.get("output").cloned().unwrap_or(Value::Null),
        )),
        Ok(outcome) => {
            let code = outcome
                .body
                .get("code")
                .and_then(Value::as_str)
                .unwrap_or("error");
            if outcome.status == 503 || code == "unconfigured" || code == "unavailable" {
                Ok(ToolInvoke::Unavailable(format!(
                    "{reason} is not configured ({code})"
                )))
            } else if outcome.status == 404 || code == "not_found" {
                Ok(ToolInvoke::NotFound(format!(
                    "{reason} found nothing ({code})"
                )))
            } else {
                Ok(ToolInvoke::Failed {
                    status: outcome.status,
                    reason: format!(
                        "{reason} refused the call with status {} ({code})",
                        outcome.status
                    ),
                })
            }
        }
        Err(error) if error.status == 503 || error.code == "unconfigured" => Ok(
            ToolInvoke::Unavailable(format!("{reason} is not configured ({})", error.code)),
        ),
        Err(error) => Ok(ToolInvoke::Failed {
            status: error.status,
            reason: format!("{reason} failed ({})", error.code),
        }),
    }
}

/// One parsed bibliographic identifier: its kind (`doi | pmid | arxiv | url`), its bare value
/// and the identifier spelling `discovery.paper` accepts.
struct ParsedIdentifier {
    kind: &'static str,
    value: String,
    lookup_id: String,
}

fn parse_research_identifier(raw: &str) -> Option<ParsedIdentifier> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("doi:") {
        let value = trimmed[4..].trim();
        if !value.is_empty() {
            return Some(ParsedIdentifier {
                kind: "doi",
                value: value.to_owned(),
                lookup_id: format!("doi:{value}"),
            });
        }
    }
    for prefix in ["https://doi.org/", "http://doi.org/", "https://dx.doi.org/"] {
        if lower.starts_with(prefix) {
            let value = trimmed[prefix.len()..].trim().trim_end_matches('/');
            if !value.is_empty() {
                return Some(ParsedIdentifier {
                    kind: "doi",
                    value: value.to_owned(),
                    lookup_id: format!("doi:{value}"),
                });
            }
        }
    }
    if lower.starts_with("10.") && trimmed.contains('/') {
        return Some(ParsedIdentifier {
            kind: "doi",
            value: trimmed.to_owned(),
            lookup_id: format!("doi:{trimmed}"),
        });
    }
    for prefix in ["pmid:", "pmid :"] {
        if let Some(value) = lower.strip_prefix(prefix).map(|_| &trimmed[prefix.len()..]) {
            let value = value.trim();
            if !value.is_empty() && value.chars().all(|ch| ch.is_ascii_digit()) {
                return Some(ParsedIdentifier {
                    kind: "pmid",
                    value: value.to_owned(),
                    lookup_id: format!("pmid:{value}"),
                });
            }
        }
    }
    for prefix in [
        "https://pubmed.ncbi.nlm.nih.gov/",
        "http://pubmed.ncbi.nlm.nih.gov/",
        "https://www.ncbi.nlm.nih.gov/pubmed/",
    ] {
        if lower.starts_with(prefix) {
            let value = trimmed[prefix.len()..].trim().trim_end_matches('/');
            if !value.is_empty() && value.chars().all(|ch| ch.is_ascii_digit()) {
                return Some(ParsedIdentifier {
                    kind: "pmid",
                    value: value.to_owned(),
                    lookup_id: format!("pmid:{value}"),
                });
            }
        }
    }
    for prefix in ["arxiv:", "https://arxiv.org/abs/", "http://arxiv.org/abs/"] {
        if lower.starts_with(prefix) {
            let value = trimmed[prefix.len()..].trim().trim_end_matches('/');
            if !value.is_empty() {
                return Some(ParsedIdentifier {
                    kind: "arxiv",
                    value: value.to_owned(),
                    lookup_id: format!("arxiv:{value}"),
                });
            }
        }
    }
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Some(ParsedIdentifier {
            kind: "url",
            value: trimmed.to_owned(),
            lookup_id: trimmed.to_owned(),
        });
    }
    None
}

fn first_str_in<'a>(value: &'a Value, pointers: &[&str]) -> Option<&'a str> {
    pointers
        .iter()
        .filter_map(|pointer| value.pointer(pointer)?.as_str())
        .map(str::trim)
        .find(|text| !text.is_empty())
}

fn pointer_truthy(value: &Value, pointers: &[&str]) -> bool {
    pointers.iter().any(|pointer| match value.pointer(pointer) {
        Some(Value::Bool(true)) => true,
        Some(Value::String(text)) => text.eq_ignore_ascii_case("true"),
        _ => false,
    })
}

fn pointer_contains_retraction(value: &Value, pointers: &[&str]) -> bool {
    pointers.iter().any(|pointer| {
        value
            .pointer(pointer)
            .and_then(Value::as_str)
            .is_some_and(|text| text.to_ascii_lowercase().contains("retract"))
    })
}

/// One work read out of a `discovery.paper` answer.
struct DiscoveredWork {
    title: String,
    authors: Value,
    year: Option<i32>,
    kind: String,
    retracted: bool,
    identifiers: Option<Value>,
}

fn read_discovery_work(parsed: &ParsedIdentifier, output: &Value) -> Option<DiscoveredWork> {
    let title = first_str_in(
        output,
        &["/title", "/work/title", "/paper/title", "/output/title"],
    )?
    .to_owned();
    let authors_value = [
        "/authors",
        "/work/authors",
        "/paper/authors",
        "/authorships",
    ]
    .iter()
    .find_map(|pointer| output.pointer(pointer))
    .cloned();
    let authors = match authors_value {
        Some(Value::Array(items)) => Value::Array(
            items
                .into_iter()
                .map(|item| {
                    if item.is_string() {
                        item
                    } else {
                        let name =
                            first_str_in(&item, &["/name", "/author/name", "/author/display_name"]);
                        name.map(|name| Value::String(name.to_owned()))
                            .unwrap_or(item)
                    }
                })
                .collect(),
        ),
        _ => json!([]),
    };
    let year = [
        "/year",
        "/work/year",
        "/publication_year",
        "/work/publication_year",
        "/published_year",
    ]
    .iter()
    .find_map(|pointer| {
        output.pointer(pointer).and_then(|value| {
            // Range-check the parsed integer before casting: a wrapped `i64 as i32` (for example
            // 4294968296 -> 1000) must not pass as a plausible publication year.
            if let Some(year) = value.as_i64() {
                return (1000..=9999).contains(&year).then_some(year as i32);
            }
            let year = value.as_str()?.trim().get(..4)?.parse::<i64>().ok()?;
            (1000..=9999).contains(&year).then_some(year as i32)
        })
    });
    let raw_kind = first_str_in(
        output,
        &[
            "/kind",
            "/work/kind",
            "/type",
            "/work/type",
            "/publication_type",
            "/work/publication_type",
            "/content_type",
        ],
    )
    .unwrap_or("")
    .to_ascii_lowercase();
    let kind = if raw_kind.contains("preprint") {
        "preprint"
    } else if raw_kind.contains("chapter") {
        "book_chapter"
    } else if raw_kind.contains("book") {
        "book"
    } else if raw_kind.contains("dataset") {
        "dataset"
    } else if raw_kind.contains("report") {
        "report"
    } else if raw_kind.contains("guideline") {
        "guideline"
    } else if raw_kind.contains("standard") {
        "standard"
    } else if raw_kind.contains("web") {
        "web_page"
    } else if raw_kind.contains("article")
        || raw_kind.contains("journal")
        || raw_kind.contains("paper")
    {
        "journal_article"
    } else if parsed.kind == "arxiv" {
        "preprint"
    } else {
        "journal_article"
    };
    let retracted = pointer_truthy(
        output,
        &[
            "/retracted",
            "/is_retracted",
            "/work/retracted",
            "/work/is_retracted",
            "/output/retracted",
        ],
    ) || pointer_contains_retraction(
        output,
        &[
            "/type",
            "/work/type",
            "/publication_type",
            "/work/publication_type",
            "/status",
            "/work/status",
        ],
    );
    let identifiers = ["/identifiers", "/ids", "/work/identifiers", "/work/ids"]
        .iter()
        .find_map(|pointer| output.pointer(pointer))
        .filter(|value| value.is_object())
        .cloned();
    Some(DiscoveredWork {
        title,
        authors,
        year,
        kind: kind.to_owned(),
        retracted,
        identifiers,
    })
}

/// `research.source_resolve` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SourceResolveIn {
    /// A DOI (`10....`, `doi:...`), PMID (`pmid:...`), arXiv id (`arxiv:...`) or URL.
    pub identifier: String,
    /// The rights class to snapshot when a new record is written (default restricted display,
    /// store and process only).
    #[serde(default)]
    pub rights: Option<Value>,
    /// Extra origin metadata recorded with a new record (merged with the lookup provenance).
    #[serde(default)]
    pub origin: Option<Value>,
}

/// `research.source_resolve` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum SourceResolveOut {
    /// The identifier resolved to a research source (newly registered or deduplicated).
    Resolved {
        /// The research source record.
        source: Box<SourceOut>,
        /// True when an existing record matched the identifier and was returned unchanged.
        deduped: bool,
    },
    /// The discovery service answered and found no work for the identifier.
    NotFound {
        /// The identifier that was looked up.
        identifier: String,
    },
    /// The lookup backend is unconfigured or unreachable — never an empty success (R8.2).
    Unavailable {
        /// Why the backend could not be asked.
        reason: String,
    },
}

/// Resolve a bibliographic identifier to a `research_source` record, deduplicating against the
/// tenant's existing records by identifier before registering a new one.
#[crate::action(
    name = "research.source_resolve",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_source_resolve(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SourceResolveIn,
) -> Result<SourceResolveOut, ActionError> {
    let action = "research.source_resolve";
    let Some(parsed) = parse_research_identifier(&input.identifier) else {
        return Err(invalid(
            "identifier",
            "invalid_value",
            "identifier is a DOI, PMID (pmid:<id>), arXiv id (arxiv:<id>) or URL",
        ));
    };
    let rights = match input.rights {
        Some(value) if value.is_object() => value,
        Some(_) => {
            return Err(invalid(
                "rights",
                "invalid_value",
                "rights must be a JSON object",
            ));
        }
        None => serde_json::from_str(DEFAULT_SOURCE_RIGHTS).map_err(|_| ActionError::internal())?,
    };
    if !store::research_rights::store_allowed(&rights) {
        return Err(rights_denied(format!(
            "{action}: the rights snapshot forbids storing this research source (store: false)"
        )));
    }
    let mut origin = match input.origin {
        Some(value) if value.is_object() => value,
        Some(_) => {
            return Err(invalid(
                "origin",
                "invalid_value",
                "origin must be a JSON object",
            ));
        }
        None => json!({}),
    };
    // Serialize concurrent resolves of the same identifier so two callers cannot both miss
    // the lookup and register the same work twice (R20 adversarial audit fix).
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), hashtext($2))")
        .bind("research_source")
        .bind(format!(
            "{}:{}:{}",
            ctx.tenant.as_uuid(),
            parsed.kind,
            parsed.value
        ))
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
    if let Some(existing) = store::research_source::source_find_by_identifier_tx(
        &mut *tx,
        ctx.tenant,
        parsed.kind,
        &parsed.value,
    )
    .await
    .map_err(|error| source_error(error, action))?
    {
        // The dedupe path must not leak a record whose rights snapshot forbids display.
        if !store::research_rights::display_allowed(&existing.rights) {
            return Err(rights_denied(format!(
                "{action}: the rights snapshot of the matching research source {} forbids display",
                existing.id
            )));
        }
        return Ok(SourceResolveOut::Resolved {
            source: Box::new(source_view(&existing)),
            deduped: true,
        });
    }
    let (title, authors, year, kind, meta) = if parsed.kind == "url" {
        (
            parsed.value.clone(),
            json!([]),
            None,
            "web_page".to_owned(),
            json!({"url": parsed.value, "identifier": parsed.lookup_id}),
        )
    } else {
        let output = match invoke_tool_action(
            &ctx,
            "discovery.paper",
            json!({"id": parsed.lookup_id}),
            "the discovery service",
        )
        .await?
        {
            ToolInvoke::Ok(output) => output,
            ToolInvoke::Unavailable(reason) => {
                return Ok(SourceResolveOut::Unavailable { reason });
            }
            ToolInvoke::NotFound(_) => {
                return Ok(SourceResolveOut::NotFound {
                    identifier: input.identifier.trim().to_owned(),
                });
            }
            ToolInvoke::Failed { reason, .. } => {
                return Ok(SourceResolveOut::Unavailable { reason });
            }
        };
        let Some(work) = read_discovery_work(&parsed, &output) else {
            // A 200 answer with no work is a typed absence, not a record with an empty title.
            return Ok(SourceResolveOut::Unavailable {
                reason: "the discovery service answered a body with no work title".to_owned(),
            });
        };
        // R18-B: dedupe against every identifier the discovered work carries, not only the
        // queried one — a work first registered from a pmid-only lookup is still the same
        // source when a later doi lookup returns it (mirrors the search path).
        let mut candidates: Vec<(String, String)> = Vec::new();
        if let Some(map) = work.identifiers.as_ref().and_then(Value::as_object) {
            for key in ["doi", "pmid", "arxiv", "openalex", "s2"] {
                if let Some(value) = map
                    .get(key)
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                {
                    let pair = (key.to_owned(), value.to_string());
                    if pair.0 != parsed.kind
                        && !candidates
                            .iter()
                            .any(|existing| existing.0 == pair.0 && existing.1 == pair.1)
                    {
                        candidates.push(pair);
                    }
                }
            }
        }
        for (lookup_key, value) in &candidates {
            if let Some(existing) = store::research_source::source_find_by_identifier_tx(
                &mut *tx, ctx.tenant, lookup_key, value,
            )
            .await
            .map_err(|error| source_error(error, action))?
            {
                if !store::research_rights::display_allowed(&existing.rights) {
                    return Err(rights_denied(format!(
                        "{action}: the rights snapshot of the matching research source {} forbids display",
                        existing.id
                    )));
                }
                return Ok(SourceResolveOut::Resolved {
                    source: Box::new(source_view(&existing)),
                    deduped: true,
                });
            }
        }
        let mut meta = serde_json::Map::new();
        meta.insert(parsed.kind.to_owned(), json!(parsed.value));
        meta.insert("identifier".to_owned(), json!(parsed.lookup_id));
        if let Some(identifiers) = work.identifiers {
            meta.insert("identifiers".to_owned(), identifiers);
        }
        (
            work.title,
            work.authors,
            work.year,
            work.kind,
            Value::Object(meta),
        )
    };
    // The discovery stamps belong to the discovery branch; a plain URL capture never called it.
    if parsed.kind != "url"
        && let Some(map) = origin.as_object_mut()
    {
        map.insert("via".to_owned(), json!("discovery.paper"));
        map.insert("identifier".to_owned(), json!(parsed.lookup_id));
        map.insert("retrieved_at".to_owned(), json!(Utc::now().to_rfc3339()));
    }
    let origin_value = origin;
    let created = store::research_source::source_register_tx(
        &mut *tx,
        ctx.tenant,
        &NewResearchSource {
            kind,
            title,
            authors,
            year,
            meta,
            rights,
            origin: origin_value,
            source_id: None,
            document_id: None,
            created_by: recorded_actor(ctx.actor_id),
            authority_level: None,
        },
    )
    .await
    .map_err(|error| source_error(error, action))?;
    Ok(SourceResolveOut::Resolved {
        source: Box::new(source_view(&created)),
        deduped: false,
    })
}

/// `research.source_capture` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SourceCaptureIn {
    /// The page or document URL to capture through the webscraper (R18-B: exactly one of
    /// `url` or `document_id`).
    #[serde(default)]
    pub url: Option<String>,
    /// An existing hash-pinned `document` holding full text — for example the output of the
    /// strata_ingest/docling PDF path (`research.documents.ingest`). Exactly one of `url` or
    /// `document_id` (README §4.4).
    #[serde(default)]
    pub document_id: Option<Uuid>,
    /// Page/section locators (objects such as `{"page": 3}` or `{"section": "methods"}`);
    /// each is persisted as a `research_evidence` row on the captured document (R18-B).
    #[serde(default)]
    pub locators: Option<Vec<Value>>,
    /// The rights snapshot recorded on the persisted evidence rows (default: the restricted
    /// kernel default — internal display, store/process allowed, export allowed, redistribute
    /// refused).
    #[serde(default)]
    pub rights: Option<Value>,
}

/// `research.source_capture` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum SourceCaptureOut {
    /// The source was captured into an immutable document.
    Captured {
        /// The stored document id.
        document_id: Uuid,
        /// The document title.
        title: String,
        /// The document's content hash (bytes sha256 or the captured Markdown sha256).
        content_hash: Option<String>,
        /// The captured Markdown sha256, lowercase hex.
        text_sha256: String,
        /// The captured word count.
        word_count: u32,
        /// When the page was fetched (RFC 3339 UTC).
        fetched_at: String,
        /// The page's links.
        links: Vec<String>,
        /// The page/section locators retained with the capture.
        locators: Vec<Value>,
        /// The evidence row ids persisted for the locators (empty when no locator was given).
        evidence_ids: Vec<Uuid>,
    },
    /// The capture backend is unconfigured or the page yielded no static text.
    Unavailable {
        /// Why the page could not be captured.
        reason: String,
    },
}

/// Capture a source URL into an immutable `document` through `research.web_capture`, returning
/// the document id, content hash and the page/section locators the caller names.
#[crate::action(
    name = "research.source_capture",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_source_capture(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SourceCaptureIn,
) -> Result<SourceCaptureOut, ActionError> {
    let action = "research.source_capture";
    let url = input
        .url
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if url.is_none() && input.document_id.is_none() {
        return Err(invalid(
            "url",
            "required",
            "provide a url or a document_id to capture",
        ));
    }
    if url.is_some() && input.document_id.is_some() {
        return Err(invalid(
            "url",
            "invalid_value",
            "provide exactly one of url or document_id",
        ));
    }
    let caller_rights = match input.rights {
        Some(value) if value.is_object() => Some(value),
        Some(_) => {
            return Err(invalid(
                "rights",
                "invalid_value",
                "rights must be a JSON object",
            ));
        }
        None => None,
    };
    // R20 adversarial audit fix: a capture anchored to a document of a pinned project takes
    // the pinned profile's rights defaults, exactly like `research.evidence_capture`.
    let profile_defaults = match input.document_id {
        Some(document_id) => {
            let project_id: Option<Uuid> = sqlx::query_scalar(
                "SELECT project_id FROM document WHERE tenant_id = $1 AND id = $2",
            )
            .bind(ctx.tenant.as_uuid())
            .bind(document_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|error| store_error(error, action))?
            .flatten();
            match project_id {
                Some(project_id) => {
                    pinned_profile_definition_tx(&mut *tx, ctx.tenant, project_id, action)
                        .await?
                        .map(|definition| {
                            store::research_profile::profile_rights_snapshot(&definition)
                        })
                }
                None => None,
            }
        }
        None => None,
    };
    let rights = match (caller_rights, profile_defaults) {
        (Some(caller), Some(defaults)) => {
            store::research_rights::merge_rights_snapshot(&caller, &defaults)
        }
        (Some(caller), None) => caller,
        (None, Some(defaults)) => defaults,
        (None, None) => {
            serde_json::from_str(DEFAULT_SOURCE_RIGHTS).map_err(|_| ActionError::internal())?
        }
    };
    if !store::research_rights::store_allowed(&rights) {
        return Err(rights_denied(format!(
            "{action}: the rights snapshot forbids storing this research evidence (store: false)"
        )));
    }
    let locators = input.locators.unwrap_or_default();
    for locator in &locators {
        // Mirror `evidence_capture_tx`'s locator rule before any side effect: a locator must be
        // a JSON object and carry at least one entry (a `{}` selector with empty locator text is
        // refused by the store after `research.web_capture` has already committed a document).
        let non_empty = locator.as_object().is_some_and(|map| !map.is_empty());
        if !non_empty {
            return Err(invalid(
                "locators",
                "invalid_value",
                "each locator must be a non-empty JSON object such as {\"page\": 3}",
            ));
        }
    }
    // R18-B: two capture paths share one output shape — the URL path through
    // `research.web_capture`, and the document/PDF path over an existing hash-pinned document
    // (for example one produced by the strata_ingest/docling extraction).
    let (document, text_sha256, word_count, fetched_at, links) = if let Some(url) = url {
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return Err(invalid(
                "url",
                "invalid_value",
                "url must be an http or https URL",
            ));
        }
        let output = match invoke_tool_action(
            &ctx,
            "research.web_capture",
            json!({"url": url}),
            "the webscraper",
        )
        .await?
        {
            ToolInvoke::Ok(output) => output,
            ToolInvoke::Unavailable(reason) | ToolInvoke::Failed { reason, .. } => {
                return Ok(SourceCaptureOut::Unavailable { reason });
            }
            ToolInvoke::NotFound(reason) => {
                return Ok(SourceCaptureOut::Unavailable { reason });
            }
        };
        let status = output
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("unavailable");
        if status != "found" {
            return Ok(SourceCaptureOut::Unavailable {
                reason: output
                    .get("reason")
                    .and_then(Value::as_str)
                    .unwrap_or("the capture returned no document")
                    .to_owned(),
            });
        }
        let Some(document_id) = output
            .get("document_id")
            .and_then(Value::as_str)
            .and_then(|text| Uuid::parse_str(text).ok())
        else {
            return Err(ActionError::new(
                502,
                "capture_invalid_output",
                "research.web_capture returned no document id",
            ));
        };
        let document = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "research.source_capture: read the captured document");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                ActionError::new(
                    502,
                    "capture_invalid_output",
                    format!(
                        "research.web_capture named document {document_id}, which does not exist"
                    ),
                )
            })?;
        let text_sha256 = output
            .get("text_sha256")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let word_count = output
            .get("word_count")
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32;
        let fetched_at = output
            .get("fetched_at")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let links = output
            .get("links")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        (document, text_sha256, word_count, fetched_at, links)
    } else {
        let document_id = input.document_id.expect("checked above");
        let document = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "research.source_capture: read the document");
                ActionError::internal()
            })?
            .ok_or_else(|| ActionError::resource_not_found("such document"))?;
        let body = document.body.clone().unwrap_or_default();
        let word_count = body.split_whitespace().count() as u32;
        let text_sha256 = document.content_hash.clone().unwrap_or_default();
        (document, text_sha256, word_count, String::new(), Vec::new())
    };
    let content_hash = document
        .content_hash
        .clone()
        .or_else(|| (!text_sha256.is_empty()).then(|| text_sha256.clone()));
    // R18-B: the locators are persisted, not only echoed: one research_evidence row per
    // locator, anchored to the captured document's pinned content hash.
    let mut evidence_ids = Vec::with_capacity(locators.len());
    for locator in &locators {
        if !content_hash
            .as_deref()
            .is_some_and(|hash| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
        {
            return Err(invalid(
                "document_id",
                "invalid_value",
                "the captured document has no pinned content hash to anchor its locators",
            ));
        }
        let locator_text = locator
            .as_object()
            .map(|map| {
                map.iter()
                    .map(|(key, value)| match value {
                        Value::String(text) => format!("{key} {text}"),
                        other => format!("{key} {other}"),
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        // The action is idempotent: a retry with the same document and locator reuses the
        // existing evidence row instead of appending a duplicate (R20 adversarial audit fix).
        let sealed_selector = store::research_evidence::sealed_selector(locator, "")
            .map_err(|detail| invalid("locators", "invalid_value", detail))?;
        let pinned_hash = content_hash.clone().unwrap_or_default();
        let existing = store::research_evidence::evidence_find_matching_tx(
            &mut *tx,
            ctx.tenant,
            document.id,
            &sealed_selector,
            "",
            &pinned_hash,
        )
        .await
        .map_err(|error| evidence_error(error, action))?;
        let evidence_id = match existing {
            Some(evidence) => evidence.id,
            None => {
                let evidence = store::research_evidence::evidence_capture_tx(
                    &mut *tx,
                    ctx.tenant,
                    &NewResearchEvidence {
                        research_source_id: None,
                        document_id: Some(document.id),
                        source_id: None,
                        passage_id: None,
                        locator: locator_text,
                        selector: locator.clone(),
                        quote: String::new(),
                        rights: Some(rights.clone()),
                        meta: json!({"source": action, "document_id": document.id}),
                        captured_by: recorded_actor(ctx.actor_id),
                    },
                )
                .await
                .map_err(|error| evidence_error(error, action))?;
                evidence.id
            }
        };
        evidence_ids.push(evidence_id);
    }
    Ok(SourceCaptureOut::Captured {
        document_id: document.id,
        title: document.title.clone(),
        content_hash,
        text_sha256,
        word_count,
        fetched_at,
        links,
        locators,
        evidence_ids,
    })
}

// ── R15-B: CS repo evidence capture (composite over research.repo_snapshot/repo_read) ────────

/// `research.repo_capture` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RepoCaptureIn {
    /// The project the captured evidence anchors to.
    pub project_id: Uuid,
    /// The protocol version the capture runs under (must belong to the project).
    pub protocol_version_id: Uuid,
    /// `owner/name` or a `github.com` URL.
    pub repo: String,
    /// The branch the snapshot resolves; defaults to `main`.
    #[serde(default)]
    pub ref_name: Option<String>,
    /// Paths or trailing-`*` prefixes inside the existing `docs/` allow-list; empty matches the
    /// whole `docs/` allow-list subtree (`docs/**`).
    #[serde(default)]
    pub paths: Vec<String>,
    /// The rights class snapshotted on every captured source and evidence row (default:
    /// internal display, store/process/export allowed, redistribute refused).
    #[serde(default)]
    pub rights: Option<Value>,
    /// The maximum number of matched files materialised in one capture (1..=25, default 10).
    #[serde(default)]
    pub limit: Option<u32>,
}

/// One materialised repository file: its hash-pinned document, research source and evidence.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RepoCaptureEntryOut {
    /// The repository-relative path inside the `docs/` allow-list.
    pub path: String,
    /// The git blob SHA-1 the commit pins.
    pub blob_sha: String,
    /// The sha256 of the file bytes, lowercase hex (the document's content hash).
    pub content_sha256: String,
    /// The immutable document id holding the file bytes.
    pub document_id: Uuid,
    /// The registered research source id for the file.
    pub source_id: Uuid,
    /// The captured evidence id locating the file at the commit.
    pub evidence_id: Uuid,
    /// The evidence location text (`<commit>:<path>`).
    pub locator: String,
}

/// `research.repo_capture` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum RepoCaptureOut {
    /// The branch was snapshotted and its matched files materialised.
    Captured {
        /// The repository captured.
        repo: String,
        /// The commit the snapshot pinned.
        commit: String,
        /// One entry per materialised file.
        entries: Vec<RepoCaptureEntryOut>,
        /// Number of files materialised.
        count: usize,
        /// Number of allow-list files the snapshot matched before the limit was applied.
        total_matched: usize,
        /// True when matched files were omitted because of the limit.
        truncated: bool,
        /// Allow-list paths that matched but were omitted by the limit, in snapshot order.
        omitted_paths: Vec<String>,
    },
    /// The repository, branch or transport could not be reached, or nothing matched.
    Unavailable {
        /// Why no capture exists.
        reason: String,
    },
}

/// Materialise one repository snapshot into hash-pinned research evidence: resolves the branch
/// to a commit and matches files through `research.repo_snapshot`, reads each file at the pinned
/// commit through `research.repo_read`, and writes one immutable `document`, one
/// `research_source` (with commit/path/blob locator and the rights snapshot) and one
/// `research_evidence` per file. The existing `docs/` allow-list applies unchanged; a path
/// outside it is refused before any read is issued.
#[crate::action(
    name = "research.repo_capture",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_repo_capture(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RepoCaptureIn,
) -> Result<RepoCaptureOut, ActionError> {
    let action = "research.repo_capture";
    let repo = input.repo.trim();
    if repo.is_empty() {
        return Err(invalid("repo", "required", "must not be empty"));
    }
    let ref_name = input
        .ref_name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or("main");
    let limit = input.limit.unwrap_or(10);
    if !(1..=25).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 25",
        ));
    }
    for path in &input.paths {
        if !crate::integrations::research_evidence::allowed_path(path) {
            return Err(invalid(
                "paths",
                "invalid_value",
                format!(
                    "{path:?} is outside the research allow-list (the repository docs/ subtree)"
                ),
            ));
        }
    }
    // The protocol version must belong to the named project: the capture anchors its evidence
    // to the project's own protocol, never to another project's version.
    let version = store::research_protocol::protocol_version_get_tx(
        &mut *tx,
        ctx.tenant,
        input.protocol_version_id,
    )
    .await
    .map_err(|error| protocol_error(error, action))?;
    let protocol =
        store::research_protocol::protocol_get_tx(&mut *tx, ctx.tenant, version.protocol_id)
            .await
            .map_err(|error| protocol_error(error, action))?;
    if protocol.project_id != Some(input.project_id) {
        return Err(invalid(
            "protocol_version_id",
            "invalid_value",
            "the protocol version does not belong to the project",
        ));
    }
    // R17-B: repository captures are typed `repo` and held to the pinned profile's closed
    // `source_kinds` vocabulary; the profile's rights defaults frame the capture and a
    // `store: false` snapshot refuses the capture before any row is written.
    let pinned_definition =
        pinned_profile_definition_tx(&mut *tx, ctx.tenant, input.project_id, action).await?;
    if let Some(definition) = pinned_definition.as_ref()
        && let Err(detail) = store::research_profile::check_source_kind(definition, "repo")
    {
        return Err(invalid("project_id", "invalid_value", detail));
    }
    let caller_rights = match input.rights {
        Some(value) => {
            if !value.is_object() {
                return Err(invalid("rights", "invalid_value", "must be a JSON object"));
            }
            Some(value)
        }
        None => None,
    };
    let rights = match (caller_rights, pinned_definition.as_ref()) {
        (Some(caller), Some(definition)) => {
            let defaults = store::research_profile::profile_rights_snapshot(definition);
            store::research_rights::merge_rights_snapshot(&caller, &defaults)
        }
        (Some(caller), None) => caller,
        (None, Some(definition)) => store::research_profile::profile_rights_snapshot(definition),
        (None, None) => json!({
            "default_display": "internal",
            "store": true,
            "process": true,
            "export": true,
            "redistribute": false
        }),
    };
    if !store::research_rights::store_allowed(&rights) {
        return Err(rights_denied(format!(
            "{action}: the rights snapshot forbids storing the captured repository evidence \
             (store: false)"
        )));
    }

    // R16-B: an empty `paths` matches the whole existing `docs/` allow-list subtree (`docs/**`)
    // rather than only the six documented blog registers; explicit paths are unchanged.
    let snapshot_paths: Vec<String> = if input.paths.is_empty() {
        vec!["docs/*".to_owned()]
    } else {
        input.paths.clone()
    };
    let snapshot = match invoke_tool_action(
        &ctx,
        "research.repo_snapshot",
        json!({"repo": repo, "ref": ref_name, "paths": snapshot_paths}),
        "GitHub",
    )
    .await?
    {
        ToolInvoke::Ok(output) => output,
        ToolInvoke::Unavailable(reason) | ToolInvoke::NotFound(reason) => {
            return Ok(RepoCaptureOut::Unavailable { reason });
        }
        ToolInvoke::Failed { status, reason } if (400..500).contains(&status) => {
            return Err(invalid("repo", "invalid_value", reason));
        }
        ToolInvoke::Failed { reason, .. } => {
            return Ok(RepoCaptureOut::Unavailable { reason });
        }
    };
    if snapshot.get("status").and_then(Value::as_str) != Some("found") {
        return Ok(RepoCaptureOut::Unavailable {
            reason: snapshot
                .get("reason")
                .and_then(Value::as_str)
                .unwrap_or("the snapshot resolved no commit")
                .to_owned(),
        });
    }
    let Some(commit) = snapshot
        .get("commit")
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        return Ok(RepoCaptureOut::Unavailable {
            reason: "the snapshot named no commit".to_owned(),
        });
    };
    let matched = snapshot
        .get("entries")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    // R18-B: never truncate silently. The allow-list is applied first, so the reported total
    // and the omitted paths name exactly the files the limit left out.
    let eligible: Vec<&Value> = matched
        .iter()
        .filter(|entry| {
            entry
                .get("path")
                .and_then(Value::as_str)
                .is_some_and(crate::integrations::research_evidence::allowed_path)
        })
        .collect();
    let total_matched = eligible.len();
    let mut omitted_paths: Vec<String> = eligible
        .iter()
        .skip(limit as usize)
        .filter_map(|entry| entry.get("path").and_then(Value::as_str).map(str::to_owned))
        .collect();
    let mut entries = Vec::new();
    for entry in eligible.iter().take(limit as usize) {
        let Some(path) = entry.get("path").and_then(Value::as_str) else {
            continue;
        };
        let blob_sha = entry
            .get("blob_sha")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let read = match invoke_tool_action(
            &ctx,
            "research.repo_read",
            json!({"repo": repo, "commit": commit, "path": path}),
            "GitHub",
        )
        .await?
        {
            ToolInvoke::Ok(output) => output,
            // A file the read action refuses or cannot find is skipped; the snapshot's other
            // files still materialise, and the path is reported as omitted so omission is
            // never silent.
            ToolInvoke::Unavailable(_) | ToolInvoke::NotFound(_) | ToolInvoke::Failed { .. } => {
                omitted_paths.push(path.to_owned());
                continue;
            }
        };
        if read.get("status").and_then(Value::as_str) != Some("found") {
            omitted_paths.push(path.to_owned());
            continue;
        }
        let content = read
            .get("content")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let content_sha256 = read
            .get("content_sha256")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if content_sha256.len() != 64
            || !content_sha256
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            omitted_paths.push(path.to_owned());
            continue;
        }
        let document_id = Uuid::now_v7();
        store::document::create_document_tx(
            &mut *tx,
            ctx.tenant,
            &store::document::NewDocument {
                id: document_id,
                project_id: Some(input.project_id),
                card_id: None,
                parent_document_id: None,
                kind: "report".to_owned(),
                title: format!("{repo}@{commit}:{path}"),
                status: "active".to_owned(),
                object_key: None,
                content_hash: Some(content_sha256.clone()),
                body: Some(content),
                external_ref: None,
                meta: json!({
                    "repo": repo,
                    "commit": commit,
                    "path": path,
                    "blob_sha": blob_sha,
                    "content_sha256": content_sha256,
                    "source": action,
                }),
                publishable: false,
                category: Some("research_repo".to_owned()),
                unit: None,
                created_by: recorded_actor(ctx.actor_id),
                updated_by: recorded_actor(ctx.actor_id),
            },
        )
        .await
        .map_err(|error| analysis_document_error(error, action))?;
        let source = store::research_source::source_register_tx(
            &mut *tx,
            ctx.tenant,
            &NewResearchSource {
                kind: "repo".to_owned(),
                title: path.to_owned(),
                authors: json!([]),
                year: None,
                meta: json!({
                    "repo": repo,
                    "commit": commit,
                    "path": path,
                    "blob_sha": blob_sha,
                    "document_id": document_id,
                }),
                rights: rights.clone(),
                origin: json!({
                    "via": action,
                    "repo": repo,
                    "commit": commit,
                    "path": path,
                    "blob_sha": blob_sha,
                }),
                source_id: None,
                document_id: Some(document_id),
                created_by: recorded_actor(ctx.actor_id),
                authority_level: None,
            },
        )
        .await
        .map_err(|error| source_error(error, action))?;
        let locator = format!("{commit}:{path}");
        let evidence = store::research_evidence::evidence_capture_tx(
            &mut *tx,
            ctx.tenant,
            &NewResearchEvidence {
                research_source_id: Some(source.id),
                document_id: Some(document_id),
                source_id: None,
                passage_id: None,
                locator: locator.clone(),
                selector: json!({
                    "repo": repo,
                    "commit": commit,
                    "path": path,
                    "blob_sha": blob_sha,
                }),
                quote: String::new(),
                rights: Some(rights.clone()),
                meta: json!({"content_sha256": content_sha256}),
                captured_by: recorded_actor(ctx.actor_id),
            },
        )
        .await
        .map_err(|error| evidence_error(error, action))?;
        entries.push(RepoCaptureEntryOut {
            path: path.to_owned(),
            blob_sha,
            content_sha256,
            document_id,
            source_id: source.id,
            evidence_id: evidence.id,
            locator,
        });
    }
    if entries.is_empty() {
        return Ok(RepoCaptureOut::Unavailable {
            reason: format!(
                "{action}: no file under the research allow-list matched in {repo}@{commit}"
            ),
        });
    }
    let count = entries.len();
    let truncated = !omitted_paths.is_empty();
    Ok(RepoCaptureOut::Captured {
        repo: repo.to_owned(),
        commit,
        entries,
        count,
        total_matched,
        truncated,
        omitted_paths,
    })
}

// ── R15-D: the ordinary (non-canonical) legal guideline registry ─────────────────────────────

/// `research.guideline_register` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GuidelineRegisterIn {
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version of the project's protocol the entry is anchored to.
    pub protocol_version_id: Uuid,
    /// The guideline's title.
    pub title: String,
    /// The issuing body.
    pub issuer: String,
    /// The jurisdiction; validated against the pinned profile's `terminology_bindings.jurisdictions`
    /// when it declares them.
    pub jurisdiction: String,
    /// The authority type; validated against the pinned profile's
    /// `terminology_bindings.authority_types` when it declares them.
    #[serde(default)]
    pub authority_type: Option<String>,
    /// The publication year, when known.
    #[serde(default)]
    pub published_year: Option<i32>,
    /// The immutable document the guideline is stored in, when named.
    #[serde(default)]
    pub document_id: Option<Uuid>,
    /// The bibliographic research source, when named.
    #[serde(default)]
    pub research_source_id: Option<Uuid>,
    /// Free metadata (a JSON object).
    #[serde(default)]
    pub meta: Option<Value>,
    /// Start of the valid-time interval (RFC3339; default now) (`R20-N`).
    #[serde(default)]
    pub valid_from: Option<String>,
    /// End of the valid-time interval (RFC3339; open-ended when absent) (`R20-N`).
    #[serde(default)]
    pub valid_to: Option<String>,
    /// Start of the knowledge-time interval (RFC3339; default now) (`R20-N`).
    #[serde(default)]
    pub known_from: Option<String>,
    /// End of the knowledge-time interval (RFC3339; open-ended when absent) (`R20-N`).
    #[serde(default)]
    pub known_to: Option<String>,
}

/// One ordinary (non-canonical) guideline entry as reads return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GuidelineOut {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the entry is anchored to.
    pub protocol_version_id: Uuid,
    /// The immutable document the guideline is stored in, when named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// The bibliographic research source, when named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub research_source_id: Option<Uuid>,
    /// The guideline's title.
    pub title: String,
    /// The issuing body.
    pub issuer: String,
    /// The jurisdiction.
    pub jurisdiction: String,
    /// The authority type (empty when not recorded).
    pub authority_type: String,
    /// The publication year, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published_year: Option<i32>,
    /// Always `ordinary`: the registry is not the canonical regulatory model.
    pub canonicity: String,
    /// Free metadata.
    pub meta: Value,
    /// The registering actor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Uuid>,
    /// Registration instant.
    pub created_at: DateTime<Utc>,
    /// Start of the valid-time interval (`R20-N`).
    pub valid_from: DateTime<Utc>,
    /// End of the valid-time interval, when closed (`R20-N`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<DateTime<Utc>>,
    /// Start of the knowledge-time interval (`R20-N`).
    pub known_from: DateTime<Utc>,
    /// End of the knowledge-time interval, when closed (`R20-N`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub known_to: Option<DateTime<Utc>>,
}

/// `research.guideline_get` input: name a guideline id, or list the registry.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GuidelineGetIn {
    /// One guideline entry to read.
    #[serde(default)]
    pub guideline_id: Option<Uuid>,
    /// Narrow the list to one project.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// Transaction-time `as_of` (RFC3339): only rows whose knowledge window contains it
    /// (`R20-N`).
    #[serde(default)]
    pub as_of: Option<String>,
    /// Valid-time `valid_at` (RFC3339): only rows whose valid window contains it (`R20-N`).
    #[serde(default)]
    pub valid_at: Option<String>,
    /// List size (default 50, at most 200).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.guideline_get` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GuidelineGetOut {
    /// The entry read by id, when one was named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guideline: Option<GuidelineOut>,
    /// The listed entries, newest first.
    pub guidelines: Vec<GuidelineOut>,
}

fn guideline_view(row: &store::research_guideline::ResearchGuidelineRow) -> GuidelineOut {
    GuidelineOut {
        id: row.id,
        project_id: row.project_id,
        protocol_version_id: row.protocol_version_id,
        document_id: row.document_id,
        research_source_id: row.research_source_id,
        title: row.title.clone(),
        issuer: row.issuer.clone(),
        jurisdiction: row.jurisdiction.clone(),
        authority_type: row.authority_type.clone(),
        published_year: row.published_year,
        canonicity: row.canonicity.clone(),
        meta: row.meta.clone(),
        created_by: row.created_by,
        created_at: row.created_at,
        valid_from: row.valid_from,
        valid_to: row.valid_to,
        known_from: row.known_from,
        known_to: row.known_to,
    }
}

fn guideline_error(
    error: store::research_guideline::ResearchGuidelineStoreError,
    action: &str,
) -> ActionError {
    use store::research_guideline::ResearchGuidelineStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound(what) => ActionError::resource_not_found(&format!("such {what}")),
        E::Invalid(detail) => invalid("guideline", "invalid_value", detail),
    }
}

/// Register one ordinary (non-canonical) legal guideline entry. The jurisdiction and
/// authority type are validated against the pinned profile's `terminology_bindings`; the
/// entry anchors to a `document` or a `research_source`; `canonicity` is always `ordinary`
/// (the canonical regulatory model stays behind the ADR and the denylist).
#[crate::action(
    name = "research.guideline_register",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_guideline_register(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GuidelineRegisterIn,
) -> Result<HandlerOutput<GuidelineOut>, ActionError> {
    let action = "research.guideline_register";
    let bitemporal = parse_bitemporal(
        input.valid_from.as_deref(),
        input.valid_to.as_deref(),
        input.known_from.as_deref(),
        input.known_to.as_deref(),
    )?;
    let version_project = protocol_project_id_tx(
        &mut *tx,
        ctx.tenant,
        Some(input.protocol_version_id),
        action,
    )
    .await?;
    if version_project != Some(input.project_id) {
        return Err(invalid(
            "protocol_version_id",
            "invalid_value",
            "the protocol version does not belong to the project",
        ));
    }
    let definition =
        pinned_profile_definition_tx(&mut *tx, ctx.tenant, input.project_id, action).await?;
    // R16-B: a profile that declares `terminology_bindings.authority_types` requires the
    // guideline's authority type to be named (and then validated against the vocabulary).
    let requires_authority_type = definition
        .as_ref()
        .and_then(|definition| definition.get("terminology_bindings"))
        .and_then(|bindings| bindings.get("authority_types"))
        .and_then(Value::as_array)
        .is_some_and(|items| !items.is_empty());
    if requires_authority_type
        && input
            .authority_type
            .as_deref()
            .map(str::trim)
            .is_none_or(|value| value.is_empty())
    {
        return Err(invalid(
            "authority_type",
            "required",
            "the pinned research profile declares terminology_bindings.authority_types; \
             authority_type is required",
        ));
    }
    validate_jurisdiction_and_authority(
        definition.as_ref(),
        Some(&input.jurisdiction),
        input.authority_type.as_deref(),
    )?;
    let meta = json_object_or_empty(input.meta, "meta")?;
    let row = store::research_guideline::guideline_register_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_guideline::NewResearchGuideline {
            project_id: input.project_id,
            protocol_version_id: input.protocol_version_id,
            document_id: input.document_id,
            research_source_id: input.research_source_id,
            title: input.title,
            issuer: input.issuer,
            jurisdiction: input.jurisdiction,
            authority_type: input.authority_type.unwrap_or_default(),
            published_year: input.published_year,
            meta,
            created_by: recorded_actor(ctx.actor_id),
            bitemporal,
        },
    )
    .await
    .map_err(|error| guideline_error(error, action))?;
    Ok(HandlerOutput::created(guideline_view(&row)))
}

/// Read one ordinary guideline entry by id, or list the tenant's entries.
#[crate::action(
    name = "research.guideline_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_guideline_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GuidelineGetIn,
) -> Result<GuidelineGetOut, ActionError> {
    let action = "research.guideline_get";
    let as_of = parse_instant(input.as_of.as_deref(), "as_of")?;
    let valid_at = parse_instant(input.valid_at.as_deref(), "valid_at")?;
    if let Some(guideline_id) = input.guideline_id {
        let row = store::research_guideline::guideline_get_tx(&mut *tx, ctx.tenant, guideline_id)
            .await
            .map_err(|error| guideline_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such research guideline"))?;
        if let Some(as_of) = as_of
            && !store::research_bitemporal::contains_instant(row.known_from, row.known_to, as_of)
        {
            return Err(ActionError::resource_not_found(
                "such research guideline at that as_of",
            ));
        }
        if let Some(valid_at) = valid_at
            && !store::research_bitemporal::contains_instant(row.valid_from, row.valid_to, valid_at)
        {
            return Err(ActionError::resource_not_found(
                "such research guideline at that valid_at",
            ));
        }
        return Ok(GuidelineGetOut {
            guideline: Some(guideline_view(&row)),
            guidelines: Vec::new(),
        });
    }
    let limit = input.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    let rows = store::research_guideline::guideline_list_as_of_tx(
        &mut *tx,
        ctx.tenant,
        input.project_id,
        as_of,
        valid_at,
        limit,
    )
    .await
    .map_err(|error| guideline_error(error, action))?;
    Ok(GuidelineGetOut {
        guideline: None,
        guidelines: rows.iter().map(guideline_view).collect(),
    })
}

/// `research.citation_verify` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CitationVerifyIn {
    /// A DOI, PMID or arXiv identifier to verify.
    pub identifier: String,
}

/// `research.citation_verify` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum CitationVerifyOut {
    /// The identifier resolved to a live (non-retracted) work.
    Verified {
        /// The identifier checked.
        identifier: String,
        /// The work's title.
        title: String,
        /// The publication year, when known.
        year: Option<i32>,
        /// The normalised lookup id.
        lookup_id: String,
    },
    /// The lookup answered and matched no work.
    Unresolved {
        /// The identifier checked.
        identifier: String,
        /// What was looked up.
        lookup_id: String,
        /// Why it did not resolve.
        reason: String,
    },
    /// The identifier resolved to a retracted work.
    Retracted {
        /// The identifier checked.
        identifier: String,
        /// The work's title.
        title: String,
        /// The normalised lookup id.
        lookup_id: String,
    },
    /// The lookup backend is unconfigured or unreachable — a typed absence, not an empty
    /// success (R8.2).
    Unavailable {
        /// Why the backend could not be asked.
        reason: String,
    },
}

/// Verify a citation identifier: `verified | unresolved | retracted | unavailable` — the four
/// outcomes are distinct, and an unavailable backend is never reported as unresolved.
#[crate::action(
    name = "research.citation_verify",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_citation_verify(
    _tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CitationVerifyIn,
) -> Result<CitationVerifyOut, ActionError> {
    let Some(parsed) = parse_research_identifier(&input.identifier) else {
        return Err(invalid(
            "identifier",
            "invalid_value",
            "identifier is a DOI, PMID (pmid:<id>) or arXiv id (arxiv:<id>)",
        ));
    };
    if parsed.kind == "url" {
        return Err(invalid(
            "identifier",
            "invalid_value",
            "citation_verify checks a DOI, PMID or arXiv id, not a URL",
        ));
    }
    let output = match invoke_tool_action(
        &ctx,
        "discovery.paper",
        json!({"id": parsed.lookup_id}),
        "the discovery service",
    )
    .await?
    {
        ToolInvoke::Ok(output) => output,
        ToolInvoke::Unavailable(reason) => {
            return Ok(CitationVerifyOut::Unavailable { reason });
        }
        ToolInvoke::NotFound(reason) => {
            return Ok(CitationVerifyOut::Unresolved {
                identifier: input.identifier.trim().to_owned(),
                lookup_id: parsed.lookup_id,
                reason,
            });
        }
        ToolInvoke::Failed { reason, .. } => {
            return Ok(CitationVerifyOut::Unavailable { reason });
        }
    };
    let Some(work) = read_discovery_work(&parsed, &output) else {
        return Ok(CitationVerifyOut::Unresolved {
            identifier: input.identifier.trim().to_owned(),
            lookup_id: parsed.lookup_id,
            reason: "the discovery service answered a body with no work title".to_owned(),
        });
    };
    if work.retracted {
        return Ok(CitationVerifyOut::Retracted {
            identifier: input.identifier.trim().to_owned(),
            title: work.title,
            lookup_id: parsed.lookup_id,
        });
    }
    Ok(CitationVerifyOut::Verified {
        identifier: input.identifier.trim().to_owned(),
        title: work.title,
        year: work.year,
        lookup_id: parsed.lookup_id,
    })
}

/// `research.search_strategy` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchStrategyIn {
    /// The project the strategy belongs to.
    pub project_id: Uuid,
    /// The protocol version the strategy was run under.
    pub protocol_version_id: Uuid,
    /// Display name of the strategy.
    pub name: String,
    /// The databases searched (non-empty list of names).
    pub databases: Vec<String>,
    /// The queries run (a non-empty JSON array).
    pub queries: Value,
    /// Earliest publication date searched (`YYYY-MM-DD`).
    #[serde(default)]
    pub date_from: Option<String>,
    /// Latest publication date searched (`YYYY-MM-DD`).
    #[serde(default)]
    pub date_to: Option<String>,
    /// Per-database hit counts (a JSON object).
    #[serde(default)]
    pub hit_counts: Option<Value>,
    /// When the strategy was executed (RFC 3339).
    #[serde(default)]
    pub executed_at: Option<String>,
    /// Free notes.
    #[serde(default)]
    pub notes: Option<String>,
}

/// One recorded search strategy.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SearchStrategyOut {
    /// Row id.
    pub id: Uuid,
    /// The project the strategy belongs to.
    pub project_id: Uuid,
    /// The protocol version the strategy was run under.
    pub protocol_version_id: Uuid,
    /// Display name.
    pub name: String,
    /// The databases searched.
    pub databases: Value,
    /// The queries run.
    pub queries: Value,
    /// Earliest publication date.
    pub date_from: Option<NaiveDate>,
    /// Latest publication date.
    pub date_to: Option<NaiveDate>,
    /// Per-database hit counts.
    pub hit_counts: Value,
    /// When the strategy was executed.
    pub executed_at: Option<DateTime<Utc>>,
    /// Free notes.
    pub notes: String,
    /// Who recorded it.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

fn search_strategy_view(
    row: &store::research_tooling::ResearchSearchStrategyRow,
) -> SearchStrategyOut {
    SearchStrategyOut {
        id: row.id,
        project_id: row.project_id,
        protocol_version_id: row.protocol_version_id,
        name: row.name.clone(),
        databases: row.databases.clone(),
        queries: row.queries.clone(),
        date_from: row.date_from,
        date_to: row.date_to,
        hit_counts: row.hit_counts.clone(),
        executed_at: row.executed_at,
        notes: row.notes.clone(),
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

fn parse_optional_date(
    field: &str,
    value: Option<String>,
) -> Result<Option<NaiveDate>, ActionError> {
    match value
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    {
        None => Ok(None),
        Some(text) => NaiveDate::parse_from_str(text, "%Y-%m-%d")
            .map(Some)
            .map_err(|_| invalid(field, "invalid_value", "expected YYYY-MM-DD")),
    }
}

/// Record a search strategy (databases, queries, dates, hit counts) for PRISMA identification.
#[crate::action(
    name = "research.search_strategy",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_search_strategy(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SearchStrategyIn,
) -> Result<HandlerOutput<SearchStrategyOut>, ActionError> {
    let action = "research.search_strategy";
    let date_from = parse_optional_date("date_from", input.date_from)?;
    let date_to = parse_optional_date("date_to", input.date_to)?;
    let hit_counts = match input.hit_counts {
        Some(value) => value,
        None => json!({}),
    };
    let executed_at = match input
        .executed_at
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    {
        None => None,
        Some(text) => Some(
            DateTime::parse_from_rfc3339(text)
                .map(|value| value.with_timezone(&Utc))
                .map_err(|_| {
                    invalid(
                        "executed_at",
                        "invalid_value",
                        "expected an RFC 3339 instant",
                    )
                })?,
        ),
    };
    let row = store::research_tooling::search_strategy_create_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_tooling::NewSearchStrategy {
            project_id: input.project_id,
            protocol_version_id: input.protocol_version_id,
            name: input.name,
            databases: json!(input.databases),
            queries: input.queries,
            date_from,
            date_to,
            hit_counts,
            executed_at,
            notes: input.notes.unwrap_or_default(),
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| tooling_error(error, action))?;
    Ok(HandlerOutput::created(search_strategy_view(&row)))
}

/// `research.extract_propose` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExtractProposeIn {
    /// The project the proposal belongs to.
    pub project_id: Uuid,
    /// The protocol version the extraction runs under.
    pub protocol_version_id: Uuid,
    /// The document the fields are extracted from.
    pub document_id: Uuid,
    /// The evidence row the extraction is pinned to, when named.
    #[serde(default)]
    pub evidence_id: Option<Uuid>,
    /// The closed extraction schema key.
    pub schema_key: String,
    /// The caller-supplied draft fields (required when `generate` is not true).
    #[serde(default)]
    pub fields: Option<Value>,
    /// The evidence spans (a JSON array; default `[]`).
    #[serde(default)]
    pub spans: Option<Value>,
    /// When true, draft the proposal through `inference.chat` (pinned prompt version).
    #[serde(default)]
    pub generate: Option<bool>,
    /// The model to route the draft to, when `generate` is true.
    #[serde(default)]
    pub model: Option<String>,
    /// Optional extra instruction given to the model, when `generate` is true.
    #[serde(default)]
    pub instruction: Option<String>,
    /// The proposal classification, when given (`R20-O`).
    #[serde(default)]
    pub classification: Option<String>,
    /// The calibrated confidence in [0, 1], when given (`R20-O`).
    #[serde(default)]
    pub calibrated_confidence: Option<f64>,
    /// The alternatives considered (a JSON array, default `[]`) (`R20-O`).
    #[serde(default)]
    pub alternatives: Option<Value>,
    /// The validation issues recorded (a JSON array, default `[]`) (`R20-O`).
    #[serde(default)]
    pub validation_issues: Option<Value>,
}

/// One extraction proposal (proposal only — never an accepted research row).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ExtractionProposalOut {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the extraction runs under.
    pub protocol_version_id: Uuid,
    /// The document the fields were extracted from.
    pub document_id: Uuid,
    /// The evidence row the extraction is pinned to, when named.
    pub evidence_id: Option<Uuid>,
    /// The closed extraction schema key.
    pub schema_key: String,
    /// The extracted fields (a JSON object).
    pub fields: Value,
    /// The evidence spans.
    pub spans: Value,
    /// `caller_supplied | inference`.
    pub method: String,
    /// The model that drafted the proposal, when `inference`.
    pub model: String,
    /// The prompt version that drafted the proposal, when `inference`.
    pub prompt_version: String,
    /// SHA-256 of the canonical extraction input.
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

fn extraction_proposal_view(
    row: &store::research_tooling::ResearchExtractionProposalRow,
) -> ExtractionProposalOut {
    ExtractionProposalOut {
        id: row.id,
        project_id: row.project_id,
        protocol_version_id: row.protocol_version_id,
        document_id: row.document_id,
        evidence_id: row.evidence_id,
        schema_key: row.schema_key.clone(),
        fields: row.fields.clone(),
        spans: row.spans.clone(),
        method: row.method.clone(),
        model: row.model.clone(),
        prompt_version: row.prompt_version.clone(),
        input_hash: row.input_hash.clone(),
        classification: row.classification.clone(),
        calibrated_confidence: row.calibrated_confidence,
        alternatives: row.alternatives.clone(),
        validation_issues: row.validation_issues.clone(),
        created_by: row.created_by,
        created_by_kind: row.created_by_kind.clone(),
        created_at: row.created_at,
    }
}

fn strip_json_fence(content: &str) -> String {
    let trimmed = content.trim();
    if let Some(rest) = trimmed.strip_prefix("```") {
        let rest = rest
            .trim_start_matches("json")
            .trim_start_matches("JSON")
            .trim_start();
        if let Some(body) = rest.strip_suffix("```") {
            return body.trim().to_owned();
        }
    }
    trimmed.to_owned()
}

/// Draft one JSON proposal through `inference.chat`. An unconfigured or unreachable router is a
/// typed `503 inference_unavailable`; an unparseable model answer is `422 draft_unparseable`.
async fn inference_draft(
    ctx: &HandlerCtx,
    system: &str,
    user: &str,
    model: Option<&str>,
) -> Result<(Value, String), ActionError> {
    let mut input = json!({
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user},
        ]
    });
    if let Some(model) = model.map(str::trim).filter(|model| !model.is_empty()) {
        input["model"] = json!(model);
    }
    let output =
        match invoke_tool_action(ctx, "inference.chat", input, "the inference router").await? {
            ToolInvoke::Ok(output) => output,
            ToolInvoke::Unavailable(reason) => {
                return Err(ActionError::new(503, "inference_unavailable", reason));
            }
            ToolInvoke::NotFound(reason) | ToolInvoke::Failed { reason, .. } => {
                return Err(ActionError::new(502, "inference_failed", reason));
            }
        };
    let content = output
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .or_else(|| output.get("content").and_then(Value::as_str))
        .ok_or_else(|| {
            ActionError::new(
                502,
                "inference_failed",
                "the inference router answered no message content",
            )
        })?;
    let parsed: Value = serde_json::from_str(&strip_json_fence(content)).map_err(|_| {
        ActionError::new(
            422,
            "draft_unparseable",
            "the model answer is not one JSON object",
        )
    })?;
    if !parsed.is_object() {
        return Err(ActionError::new(
            422,
            "draft_unparseable",
            "the model answer is not one JSON object",
        ));
    }
    let recorded_model = output
        .get("model")
        .and_then(Value::as_str)
        .filter(|model| !model.trim().is_empty())
        .map(str::to_owned)
        .or_else(|| {
            model
                .map(str::trim)
                .filter(|model| !model.is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "router-default".to_owned());
    Ok((parsed, recorded_model))
}

fn canonical_sha256(value: &Value) -> String {
    crate::spec::sha256_hex(value.to_string().as_bytes())
}

fn truncate_for_prompt(text: &str, max_chars: usize) -> String {
    text.chars().take(max_chars).collect()
}

/// Propose a schema-constrained extraction with evidence spans. Proposal only: the row is
/// append-only and carries no accepted state (R8.3); acceptance is a separate human gate.
#[crate::action(
    name = "research.extract_propose",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_extract_propose(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ExtractProposeIn,
) -> Result<HandlerOutput<ExtractionProposalOut>, ActionError> {
    let action = "research.extract_propose";
    let schema_key = input.schema_key.trim().to_owned();
    if schema_key.is_empty() {
        return Err(invalid("schema_key", "required", "must not be empty"));
    }
    let generated = input.generate.unwrap_or(false);
    let pinned_definition =
        pinned_profile_definition_tx(&mut *tx, ctx.tenant, input.project_id, action).await?;
    let (fields, spans, method, model, prompt_version, input_hash) = if generated {
        let document = store::document::get_document_tx(&mut *tx, ctx.tenant, input.document_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "research.extract_propose: read the document");
                ActionError::internal()
            })?
            .ok_or_else(|| ActionError::resource_not_found("such document"))?;
        // R16-B: the document (and the evidence captured from it) is sent to the model, so the
        // referenced evidence's rights snapshot must admit analysis use and display.
        let mut referenced_evidence = Vec::new();
        if let Some(evidence_id) = input.evidence_id {
            referenced_evidence.push(evidence_id);
        }
        referenced_evidence
            .extend(document_evidence_ids_tx(&mut *tx, ctx.tenant, document.id, action).await?);
        ensure_document_source_rights_tx(&mut *tx, ctx.tenant, document.id, action).await?;
        ensure_draft_evidence_rights_tx(&mut *tx, ctx.tenant, &referenced_evidence, action).await?;
        let body = document.body.as_deref().unwrap_or("");
        let instruction = input.instruction.as_deref().unwrap_or("").trim();
        let system = "You draft a research extraction proposal for a human to review. Answer \
                      with one JSON object: {\"fields\": { ... }, \"spans\": [ ... ]}. A span is \
                      an object naming where in the document a field was found. Never claim the \
                      proposal is accepted; it is a draft.";
        let schema_line = pinned_definition
            .as_ref()
            .and_then(|definition| {
                store::research_profile::extraction_schema_summary(definition, &schema_key)
            })
            .map(|summary| format!("extraction schema fields: {summary}\n"))
            .unwrap_or_default();
        let user = format!(
            "schema_key: {schema_key}\n{schema_line}document_id: {}\ndocument_title: {}\ndocument_sha256: {}\ninstruction: {}\n\ndocument:\n{}",
            document.id,
            document.title,
            document.content_hash.as_deref().unwrap_or(""),
            instruction,
            truncate_for_prompt(body, 12000),
        );
        let (parsed, recorded_model) =
            inference_draft(&ctx, system, &user, input.model.as_deref()).await?;
        let fields = match parsed.get("fields") {
            Some(value) if value.is_object() => value.clone(),
            _ => {
                return Err(ActionError::new(
                    422,
                    "draft_unparseable",
                    "the model answer carries no fields object",
                ));
            }
        };
        let spans = match parsed.get("spans") {
            Some(value) if value.is_array() => value.clone(),
            Some(_) => {
                return Err(ActionError::new(
                    422,
                    "draft_unparseable",
                    "the model answer's spans is not a JSON array",
                ));
            }
            None => input.spans.unwrap_or_else(|| json!([])),
        };
        if !spans.is_array() {
            return Err(invalid("spans", "invalid_value", "must be a JSON array"));
        }
        let canonical = json!({
            "prompt_version": EXTRACT_PROMPT_VERSION,
            "schema_key": schema_key,
            "document_id": input.document_id,
            "document_content_hash": document.content_hash,
            "instruction": instruction,
            "model": input.model.as_deref().unwrap_or(""),
        });
        (
            fields,
            spans,
            "inference".to_owned(),
            recorded_model,
            EXTRACT_PROMPT_VERSION.to_owned(),
            canonical_sha256(&canonical),
        )
    } else {
        let fields = match input.fields {
            Some(value) if value.is_object() => value,
            Some(_) => return Err(invalid("fields", "invalid_value", "must be a JSON object")),
            None => {
                return Err(invalid(
                    "fields",
                    "required",
                    "a caller-supplied proposal carries its fields object",
                ));
            }
        };
        let spans = input.spans.unwrap_or_else(|| json!([]));
        if !spans.is_array() {
            return Err(invalid("spans", "invalid_value", "must be a JSON array"));
        }
        let canonical = json!({
            "schema_key": schema_key,
            "document_id": input.document_id,
            "fields": fields,
            "spans": spans,
        });
        (
            fields,
            spans,
            "caller_supplied".to_owned(),
            String::new(),
            String::new(),
            canonical_sha256(&canonical),
        )
    };
    if let Some(definition) = &pinned_definition
        && let Err(detail) =
            store::research_profile::validate_extraction_fields(definition, &schema_key, &fields)
    {
        return Err(invalid("fields", "invalid_value", detail));
    }
    let empty_arrays = Value::Array(Vec::new());
    let alternatives = input.alternatives.unwrap_or_else(|| empty_arrays.clone());
    let validation_issues = input.validation_issues.unwrap_or(empty_arrays);
    if let Err(detail) = store::research_tooling::validate_proposal_bundle_shape(
        &store::research_tooling::ProposalBundle {
            classification: input.classification.clone(),
            calibrated_confidence: input.calibrated_confidence,
            alternatives: alternatives.clone(),
            validation_issues: validation_issues.clone(),
        },
    ) {
        return Err(invalid("bundle", "invalid_value", detail));
    }
    if let Some(definition) = &pinned_definition
        && let Err(detail) = store::research_profile::validate_proposal_bundle(
            definition,
            input.classification.as_deref(),
            input.calibrated_confidence,
            &alternatives,
            &validation_issues,
        )
    {
        let field = if detail.contains("classification") {
            "classification"
        } else if detail.contains("confidence") {
            "calibrated_confidence"
        } else if detail.contains("validation_issues") {
            "validation_issues"
        } else {
            "alternatives"
        };
        return Err(invalid(field, "invalid_value", detail));
    }
    let row = store::research_tooling::extraction_proposal_create_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_tooling::NewExtractionProposal {
            project_id: input.project_id,
            protocol_version_id: input.protocol_version_id,
            document_id: input.document_id,
            evidence_id: input.evidence_id,
            schema_key,
            fields,
            spans,
            method,
            model,
            prompt_version,
            input_hash,
            bundle: store::research_tooling::ProposalBundle {
                classification: input.classification,
                calibrated_confidence: input.calibrated_confidence,
                alternatives,
                validation_issues,
            },
            created_by: recorded_actor(ctx.actor_id),
            created_by_kind: proposed_kind(&ctx.actor_kind),
        },
    )
    .await
    .map_err(|error| tooling_error(error, action))?;
    Ok(HandlerOutput::created(extraction_proposal_view(&row)))
}

/// `research.appraise_draft` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AppraiseDraftIn {
    /// The project the draft belongs to.
    pub project_id: Uuid,
    /// The protocol version the appraisal runs under.
    pub protocol_version_id: Uuid,
    /// `observation | claim | document`.
    pub target_kind: String,
    /// The target row id.
    pub target_id: Uuid,
    /// `rob | grade | agree | applicability`.
    pub framework: String,
    /// The caller-supplied draft judgements (required when `generate` is not true).
    #[serde(default)]
    pub judgements: Option<Value>,
    /// The rationale for the judgements.
    #[serde(default)]
    pub rationale: Option<String>,
    /// When true, draft the appraisal through `inference.chat` (pinned prompt version).
    #[serde(default)]
    pub generate: Option<bool>,
    /// The model to route the draft to, when `generate` is true.
    #[serde(default)]
    pub model: Option<String>,
    /// Optional extra instruction given to the model, when `generate` is true.
    #[serde(default)]
    pub instruction: Option<String>,
    /// The proposal classification, when given (`R20-O`).
    #[serde(default)]
    pub classification: Option<String>,
    /// The calibrated confidence in [0, 1], when given (`R20-O`).
    #[serde(default)]
    pub calibrated_confidence: Option<f64>,
    /// The alternatives considered (a JSON array, default `[]`) (`R20-O`).
    #[serde(default)]
    pub alternatives: Option<Value>,
    /// The validation issues recorded (a JSON array, default `[]`) (`R20-O`).
    #[serde(default)]
    pub validation_issues: Option<Value>,
}

/// One appraisal draft (proposal only — never an accepted research row).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AppraisalDraftOut {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the appraisal runs under.
    pub protocol_version_id: Uuid,
    /// `observation | claim | document`.
    pub target_kind: String,
    /// The target row id.
    pub target_id: Uuid,
    /// `rob | grade | agree | applicability`.
    pub framework: String,
    /// The draft judgements.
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

fn appraisal_draft_view(
    row: &store::research_tooling::ResearchAppraisalDraftRow,
) -> AppraisalDraftOut {
    AppraisalDraftOut {
        id: row.id,
        project_id: row.project_id,
        protocol_version_id: row.protocol_version_id,
        target_kind: row.target_kind.clone(),
        target_id: row.target_id,
        framework: row.framework.clone(),
        judgements: row.judgements.clone(),
        rationale: row.rationale.clone(),
        classification: row.classification.clone(),
        calibrated_confidence: row.calibrated_confidence,
        alternatives: row.alternatives.clone(),
        validation_issues: row.validation_issues.clone(),
        method: row.method.clone(),
        model: row.model.clone(),
        prompt_version: row.prompt_version.clone(),
        created_by: row.created_by,
        created_by_kind: row.created_by_kind.clone(),
        created_at: row.created_at,
    }
}

/// Draft an appraisal (RoB, GRADE, AGREE or applicability) for a document, observation or claim.
/// Proposal only: the row is append-only and carries no accepted state (R8.3).
#[crate::action(
    name = "research.appraise_draft",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_appraise_draft(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AppraiseDraftIn,
) -> Result<HandlerOutput<AppraisalDraftOut>, ActionError> {
    let action = "research.appraise_draft";
    let target_kind = input.target_kind.trim().to_owned();
    if !store::research_tooling::APPRAISAL_TARGET_KINDS.contains(&target_kind.as_str()) {
        return Err(invalid(
            "target_kind",
            "invalid_value",
            "target_kind is observation, claim or document",
        ));
    }
    let framework = input.framework.trim().to_owned();
    if !store::research_tooling::APPRAISAL_FRAMEWORKS.contains(&framework.as_str()) {
        return Err(invalid(
            "framework",
            "invalid_value",
            format!(
                "framework is one of {}",
                store::research_tooling::APPRAISAL_FRAMEWORKS.join(", ")
            ),
        ));
    }
    let pinned_definition =
        pinned_profile_definition_tx(&mut *tx, ctx.tenant, input.project_id, action).await?;
    if let Some(definition) = &pinned_definition
        && let Err(detail) =
            store::research_profile::check_appraisal_framework(definition, &framework)
    {
        return Err(invalid("framework", "invalid_value", detail));
    }
    let generated = input.generate.unwrap_or(false);
    let (judgements, rationale, method, model, prompt_version) = if generated {
        let mut referenced_evidence: Vec<Uuid> = Vec::new();
        let target_body = match target_kind.as_str() {
            "document" => {
                referenced_evidence.extend(
                    document_evidence_ids_tx(&mut *tx, ctx.tenant, input.target_id, action).await?,
                );
                ensure_document_source_rights_tx(&mut *tx, ctx.tenant, input.target_id, action)
                    .await?;
                store::document::get_document_tx(&mut *tx, ctx.tenant, input.target_id)
                    .await
                    .map_err(|error| {
                        tracing::error!(%error, "research.appraise_draft: read the document");
                        ActionError::internal()
                    })?
                    .ok_or_else(|| ActionError::resource_not_found("such document"))?
                    .body
                    .unwrap_or_default()
            }
            "observation" => {
                let row = store::research_observation::observation_get_tx(
                    &mut *tx,
                    ctx.tenant,
                    input.target_id,
                )
                .await
                .map_err(|error| observation_error(error, action))?;
                referenced_evidence.push(row.evidence_id);
                serde_json::to_string(&json!({
                    "subject": row.subject,
                    "field": row.field,
                    "value": row.value,
                    "state": row.state,
                }))
                .unwrap_or_default()
            }
            "claim" => {
                let row =
                    store::research_claim::claim_get_tx(&mut *tx, ctx.tenant, input.target_id)
                        .await
                        .map_err(|error| claim_error(error, action))?;
                let links =
                    store::research_claim::claim_links_list_tx(&mut *tx, ctx.tenant, row.id)
                        .await
                        .map_err(|error| claim_error(error, action))?;
                referenced_evidence.extend(links.iter().map(|link| link.evidence_id));
                serde_json::to_string(&json!({
                    "kind": row.kind,
                    "statement": row.statement,
                    "assertion_basis": row.assertion_basis,
                    "basis_text": row.basis_text,
                    "interpretation_state": row.interpretation_state,
                    "state": row.state,
                }))
                .unwrap_or_default()
            }
            _ => String::new(),
        };
        // R16-B: the target (and its evidence) is sent to the model, so the referenced
        // evidence's rights snapshot must admit analysis use and display.
        ensure_draft_evidence_rights_tx(&mut *tx, ctx.tenant, &referenced_evidence, action).await?;
        let instruction = input.instruction.as_deref().unwrap_or("").trim();
        let system = "You draft a research appraisal for a human to review. Answer with one \
                      JSON object: {\"judgements\": { ... }, \"rationale\": \"...\"}. Never claim \
                      the appraisal is accepted; it is a draft.";
        let schema_line = pinned_definition
            .as_ref()
            .and_then(|definition| {
                store::research_profile::appraisal_schema_summary(definition, &framework)
            })
            .map(|summary| format!("appraisal schema fields: {summary}\n"))
            .unwrap_or_default();
        let user = format!(
            "framework: {framework}\n{schema_line}target_kind: {target_kind}\ntarget_id: {}\ninstruction: {}\n\ntarget:\n{}",
            input.target_id,
            instruction,
            truncate_for_prompt(&target_body, 12000),
        );
        let (parsed, recorded_model) =
            inference_draft(&ctx, system, &user, input.model.as_deref()).await?;
        let judgements = match parsed.get("judgements") {
            Some(value) if value.is_object() => value.clone(),
            _ => {
                return Err(ActionError::new(
                    422,
                    "draft_unparseable",
                    "the model answer carries no judgements object",
                ));
            }
        };
        let rationale = parsed
            .get("rationale")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| input.rationale.clone())
            .unwrap_or_default();
        (
            judgements,
            rationale,
            "inference".to_owned(),
            recorded_model,
            APPRAISE_PROMPT_VERSION.to_owned(),
        )
    } else {
        let judgements = match input.judgements {
            Some(value) if value.is_object() => value,
            Some(_) => {
                return Err(invalid(
                    "judgements",
                    "invalid_value",
                    "must be a JSON object",
                ));
            }
            None => {
                return Err(invalid(
                    "judgements",
                    "required",
                    "a caller-supplied appraisal carries its judgements object",
                ));
            }
        };
        (
            judgements,
            input.rationale.unwrap_or_default(),
            "caller_supplied".to_owned(),
            String::new(),
            String::new(),
        )
    };
    if let Some(definition) = &pinned_definition
        && let Err(detail) = store::research_profile::validate_appraisal_judgements(
            definition,
            &framework,
            &judgements,
        )
    {
        return Err(invalid("judgements", "invalid_value", detail));
    }
    let empty_arrays = Value::Array(Vec::new());
    let alternatives = input.alternatives.unwrap_or_else(|| empty_arrays.clone());
    let validation_issues = input.validation_issues.unwrap_or(empty_arrays);
    if let Err(detail) = store::research_tooling::validate_proposal_bundle_shape(
        &store::research_tooling::ProposalBundle {
            classification: input.classification.clone(),
            calibrated_confidence: input.calibrated_confidence,
            alternatives: alternatives.clone(),
            validation_issues: validation_issues.clone(),
        },
    ) {
        return Err(invalid("bundle", "invalid_value", detail));
    }
    if let Some(definition) = &pinned_definition
        && let Err(detail) = store::research_profile::validate_proposal_bundle(
            definition,
            input.classification.as_deref(),
            input.calibrated_confidence,
            &alternatives,
            &validation_issues,
        )
    {
        let field = if detail.contains("classification") {
            "classification"
        } else if detail.contains("confidence") {
            "calibrated_confidence"
        } else if detail.contains("validation_issues") {
            "validation_issues"
        } else {
            "alternatives"
        };
        return Err(invalid(field, "invalid_value", detail));
    }
    let row = store::research_tooling::appraisal_draft_create_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_tooling::NewAppraisalDraft {
            project_id: input.project_id,
            protocol_version_id: input.protocol_version_id,
            target_kind,
            target_id: input.target_id,
            framework,
            judgements,
            rationale,
            bundle: store::research_tooling::ProposalBundle {
                classification: input.classification,
                calibrated_confidence: input.calibrated_confidence,
                alternatives,
                validation_issues,
            },
            method,
            model,
            prompt_version,
            created_by: recorded_actor(ctx.actor_id),
            created_by_kind: proposed_kind(&ctx.actor_kind),
        },
    )
    .await
    .map_err(|error| tooling_error(error, action))?;
    Ok(HandlerOutput::created(appraisal_draft_view(&row)))
}

// ── R9-B — apps/scientific evidence-review compatibility primitives ──────────────────────

fn compat_error(
    error: store::research_compat::ResearchCompatStoreError,
    action: &str,
) -> ActionError {
    use store::research_compat::ResearchCompatStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound(what) => ActionError::resource_not_found(&format!("such {what}")),
        E::Invalid(detail) => invalid("research_compat", "invalid_value", detail),
        E::OutputNotPublished(status) => ActionError::new(
            422,
            "output_not_published",
            format!(
                "{action}: the research output is {status}; only a published output may be exported"
            ),
        ),
        E::RightsDenied(evidence_id) => rights_denied(format!(
            "{action}: the rights snapshot of evidence {evidence_id} refuses export"
        )),
    }
}

/// `research.screen_queue` input — the reviewer queue / stage projection of one protocol version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScreenQueueIn {
    /// The protocol version.
    pub protocol_version_id: Uuid,
    /// Narrow to one stage (`title_abstract | full_text`).
    #[serde(default)]
    pub stage: Option<String>,
    /// Narrow to one reviewer seat.
    #[serde(default)]
    pub position_id: Option<Uuid>,
}

/// One assignment of the reviewer queue, blinded for the viewer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreenQueueAssignmentOut {
    /// The assignment id.
    pub assignment_id: Uuid,
    /// The research source being screened.
    pub source_id: Uuid,
    /// `title_abstract | full_text`.
    pub stage: String,
    /// The screening round.
    pub round_number: i32,
    /// The reviewer seat.
    pub reviewer_position_id: Uuid,
    /// `assigned | completed | withdrawn`.
    pub assignment_status: String,
    /// Whether the assignment has a current decision.
    pub decided: bool,
    /// The decision when visible to the caller (own seat, own decision, unblinded conflict or
    /// completed screening); omitted while blinded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision: Option<String>,
}

/// Per-stage counts of the reviewer queue.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreenQueueStageOut {
    /// `title_abstract | full_text`.
    pub stage: String,
    /// Assignments in the stage.
    pub total: i64,
    /// Assignments with a current decision.
    pub decided: i64,
    /// Assignments without a current decision.
    pub pending: i64,
}

/// `research.screen_queue` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreenQueueOut {
    /// The queue assignments, blinded for the caller. While the screening is still blinded the
    /// list is own-assignments-only (seats the caller holds and decisions the caller recorded).
    pub assignments: Vec<ScreenQueueAssignmentOut>,
    /// Per-stage counts; empty while the screening is still blinded (no aggregate is returned
    /// before completion, R20-B).
    pub stages: Vec<ScreenQueueStageOut>,
    /// Whether the protocol version's screening is complete.
    pub completed: bool,
    /// Whether the screening is still blinded (`!completed`).
    pub blinded: bool,
}

/// Project the reviewer queue / stage summary of one protocol version.
#[crate::action(
    name = "research.screen_queue",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_screen_queue(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ScreenQueueIn,
) -> Result<ScreenQueueOut, ActionError> {
    let action = "research.screen_queue";
    let projection = store::research_compat::screening_queue_tx(
        &mut *tx,
        ctx.tenant,
        input.protocol_version_id,
        input.stage.as_deref(),
        input.position_id,
        recorded_actor(ctx.actor_id),
    )
    .await
    .map_err(|error| compat_error(error, action))?;
    Ok(ScreenQueueOut {
        assignments: projection
            .assignments
            .into_iter()
            .map(|row| ScreenQueueAssignmentOut {
                assignment_id: row.assignment_id,
                source_id: row.source_id,
                stage: row.stage,
                round_number: row.round_number,
                reviewer_position_id: row.reviewer_position_id,
                assignment_status: row.assignment_status,
                decided: row.decided,
                decision: row.decision,
            })
            .collect(),
        stages: projection
            .stages
            .into_iter()
            .map(|stage| ScreenQueueStageOut {
                stage: stage.stage,
                total: stage.total,
                decided: stage.decided,
                pending: stage.pending,
            })
            .collect(),
        completed: projection.completed,
        blinded: projection.blinded,
    })
}

/// `research.import_create` input — one bibliographic import batch.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportCreateIn {
    /// The owning research project.
    pub project_id: Uuid,
    /// The protocol version the import is anchored to.
    pub protocol_version_id: Uuid,
    /// The source system the records came from (e.g. `pubmed`, `ris_file`).
    pub source_system: String,
    /// The raw bibliographic records (each a JSON object: `kind`, `title`, `authors`, `year`,
    /// `meta`, `rights`, `origin`). Invalid records are quarantined, not refused.
    pub records: Vec<Value>,
}

/// One `research_import_batch` row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ImportBatchOut {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the import is anchored to.
    pub protocol_version_id: Uuid,
    /// The source system the records came from.
    pub source_system: String,
    /// Records submitted.
    pub record_count: i32,
    /// Records imported as `research_source` rows.
    pub imported_count: i32,
    /// Records quarantined.
    pub quarantined_count: i32,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// The creating actor.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One `research_import_record` row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ImportRecordOut {
    /// Row id.
    pub id: Uuid,
    /// The batch it belongs to.
    pub import_batch_id: Uuid,
    /// The created `research_source` row when imported.
    pub research_source_id: Option<Uuid>,
    /// `imported | quarantined`.
    pub status: String,
    /// The closed-set quarantine reason when quarantined.
    pub quarantine_reason: Option<String>,
    /// The submitted record as received.
    pub raw_payload: Value,
    /// SHA-256 of the canonical raw payload.
    pub record_hash: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// `research.import_create` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ImportCreateOut {
    /// The batch row.
    pub batch: ImportBatchOut,
    /// The imported record ids, in submission order.
    pub imported_record_ids: Vec<Uuid>,
    /// The quarantined record ids, in submission order.
    pub quarantined_record_ids: Vec<Uuid>,
}

/// `research.import_get` input — one batch by id, or the tenant's batches (optionally by project).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ImportGetIn {
    /// The batch to read, with its records.
    #[serde(default)]
    pub batch_id: Option<Uuid>,
    /// Narrow the batch list to one project.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// List size (1–200, default 20).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.import_get` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ImportGetOut {
    /// The batch named by `batch_id`, when one was named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch: Option<ImportBatchOut>,
    /// The records of the batch named by `batch_id`.
    pub records: Vec<ImportRecordOut>,
    /// The batch list (empty when a batch id was named).
    pub batches: Vec<ImportBatchOut>,
}

/// `research.quarantine_list` input — quarantined records by batch and/or protocol version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct QuarantineListIn {
    /// Narrow to one import batch.
    #[serde(default)]
    pub batch_id: Option<Uuid>,
    /// Narrow to the batches of one protocol version.
    #[serde(default)]
    pub protocol_version_id: Option<Uuid>,
    /// List size (1–200, default 50).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.quarantine_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QuarantineListOut {
    /// The quarantined records, newest first.
    pub records: Vec<ImportRecordOut>,
}

fn import_batch_view(row: &store::research_compat::ResearchImportBatchRow) -> ImportBatchOut {
    ImportBatchOut {
        id: row.id,
        project_id: row.project_id,
        protocol_version_id: row.protocol_version_id,
        source_system: row.source_system.clone(),
        record_count: row.record_count,
        imported_count: row.imported_count,
        quarantined_count: row.quarantined_count,
        created_by_kind: row.created_by_kind.clone(),
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

fn import_record_view(row: &store::research_compat::ResearchImportRecordRow) -> ImportRecordOut {
    ImportRecordOut {
        id: row.id,
        import_batch_id: row.import_batch_id,
        research_source_id: row.research_source_id,
        status: row.status.clone(),
        quarantine_reason: row.quarantine_reason.clone(),
        raw_payload: row.raw_payload.clone(),
        record_hash: row.record_hash.clone(),
        created_at: row.created_at,
    }
}

/// Create one bibliographic import batch over `research_source`: valid records import, invalid
/// records are quarantined with a closed-set reason.
#[crate::action(
    name = "research.import_create",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_import_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ImportCreateIn,
) -> Result<HandlerOutput<ImportCreateOut>, ActionError> {
    let action = "research.import_create";
    // R20 adversarial audit fix: the project's pinned profile rights defaults frame every
    // record that carries no rights snapshot of its own, so a profile that forbids storing
    // quarantines imported records with `rights_denied` instead of storing them.
    let pinned_definition =
        pinned_profile_definition_tx(&mut *tx, ctx.tenant, input.project_id, action).await?;
    let records: Vec<Value> = match pinned_definition.as_ref() {
        Some(definition) => {
            let defaults = store::research_profile::profile_rights_snapshot(definition);
            input
                .records
                .iter()
                .map(|record| {
                    let mut record = record.clone();
                    if let Some(map) = record.as_object_mut() {
                        let existing = map.get("rights").cloned().unwrap_or_else(|| json!({}));
                        if existing.is_object() {
                            map.insert(
                                "rights".to_owned(),
                                store::research_rights::merge_rights_snapshot(&existing, &defaults),
                            );
                        }
                    }
                    record
                })
                .collect()
        }
        None => input.records.clone(),
    };
    let outcome = store::research_compat::import_batch_create_tx(
        &mut *tx,
        ctx.tenant,
        input.project_id,
        input.protocol_version_id,
        &input.source_system,
        &records,
        &proposed_kind(&ctx.actor_kind),
        recorded_actor(ctx.actor_id),
    )
    .await
    .map_err(|error| compat_error(error, action))?;
    Ok(HandlerOutput::created(ImportCreateOut {
        batch: import_batch_view(&outcome.batch),
        imported_record_ids: outcome.imported_record_ids,
        quarantined_record_ids: outcome.quarantined_record_ids,
    }))
}

/// Read one import batch with its records, or list the tenant's batches.
#[crate::action(
    name = "research.import_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_import_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ImportGetIn,
) -> Result<ImportGetOut, ActionError> {
    let action = "research.import_get";
    if let Some(batch_id) = input.batch_id {
        let batch = store::research_compat::import_batch_get_tx(&mut *tx, ctx.tenant, batch_id)
            .await
            .map_err(|error| compat_error(error, action))?;
        let records = store::research_compat::import_records_tx(&mut *tx, ctx.tenant, batch_id)
            .await
            .map_err(|error| compat_error(error, action))?;
        return Ok(ImportGetOut {
            batch: Some(import_batch_view(&batch)),
            records: records.iter().map(import_record_view).collect(),
            batches: Vec::new(),
        });
    }
    let limit = input.limit.unwrap_or(20);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    let batches =
        store::research_compat::import_list_tx(&mut *tx, ctx.tenant, input.project_id, limit)
            .await
            .map_err(|error| compat_error(error, action))?;
    Ok(ImportGetOut {
        batch: None,
        records: Vec::new(),
        batches: batches.iter().map(import_batch_view).collect(),
    })
}

/// List quarantined import records by batch and/or protocol version.
#[crate::action(
    name = "research.quarantine_list",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_quarantine_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: QuarantineListIn,
) -> Result<QuarantineListOut, ActionError> {
    let action = "research.quarantine_list";
    if input.batch_id.is_none() && input.protocol_version_id.is_none() {
        return Err(invalid(
            "batch_id",
            "required",
            "name a batch_id or a protocol_version_id",
        ));
    }
    let limit = input.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    let records = store::research_compat::quarantine_list_tx(
        &mut *tx,
        ctx.tenant,
        input.batch_id,
        input.protocol_version_id,
        limit,
    )
    .await
    .map_err(|error| compat_error(error, action))?;
    Ok(QuarantineListOut {
        records: records.iter().map(import_record_view).collect(),
    })
}

/// `research.output_export` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutputExportIn {
    /// The published research output to export.
    pub output_id: Uuid,
}

/// One `research_export` row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ExportOut {
    /// Row id.
    pub id: Uuid,
    /// The published research output the bundle pins.
    pub output_id: Uuid,
    /// The pinned JSON artifact document.
    pub document_id: Uuid,
    /// The canonical bundle manifest.
    pub bundle_manifest: Value,
    /// SHA-256 of the canonical bundle manifest.
    pub bundle_hash: String,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// The creating actor.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// `research.export_verify` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExportVerifyIn {
    /// The sealed export bundle to verify.
    pub export_id: Uuid,
}

/// `research.export_verify` output — the export detail and the verified/drifted verdict.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ExportVerifyOut {
    /// The stored export row.
    pub export: ExportOut,
    /// `verified | drifted | output_missing`.
    pub verdict: String,
    /// The stored bundle hash.
    pub stored_hash: String,
    /// The hash re-derived from the current output, when the output still exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recomputed_hash: Option<String>,
    /// The current output status, when the output still exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_status: Option<String>,
}

fn export_view(row: &store::research_compat::ResearchExportRow) -> ExportOut {
    ExportOut {
        id: row.id,
        output_id: row.output_id,
        document_id: row.document_id,
        bundle_manifest: row.bundle_manifest.clone(),
        bundle_hash: row.bundle_hash.clone(),
        created_by_kind: row.created_by_kind.clone(),
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

/// Create (or return the existing) sealed export bundle over a published research output.
#[crate::action(
    name = "research.output_export",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_output_export(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OutputExportIn,
) -> Result<HandlerOutput<ExportOut>, ActionError> {
    let action = "research.output_export";
    let row = store::research_compat::export_create_tx(
        &mut *tx,
        ctx.tenant,
        input.output_id,
        &proposed_kind(&ctx.actor_kind),
        recorded_actor(ctx.actor_id),
    )
    .await
    .map_err(|error| compat_error(error, action))?;
    Ok(HandlerOutput::created(export_view(&row)))
}

/// Verify one sealed export bundle against the current state of its output.
#[crate::action(
    name = "research.export_verify",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_export_verify(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ExportVerifyIn,
) -> Result<ExportVerifyOut, ActionError> {
    let action = "research.export_verify";
    let outcome = store::research_compat::export_verify_tx(&mut *tx, ctx.tenant, input.export_id)
        .await
        .map_err(|error| compat_error(error, action))?;
    Ok(ExportVerifyOut {
        export: export_view(&outcome.export),
        verdict: outcome.verdict.to_owned(),
        stored_hash: outcome.stored_hash,
        recomputed_hash: outcome.recomputed_hash,
        output_status: outcome.output_status,
    })
}

/// `research.output_export_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExportListIn {
    /// Restrict to the exports of one output, when named.
    #[serde(default)]
    pub output_id: Option<Uuid>,
    /// Maximum exports returned (1..=200, default 50).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.output_export_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ExportListOut {
    /// The sealed export bundles, newest first.
    pub exports: Vec<ExportOut>,
    /// Number of exports returned.
    pub count: i64,
}

/// List the sealed export bundles of the tenant (optionally one output), newest first (R18-D:
/// the compat exports `list` surface).
#[crate::action(
    name = "research.output_export_list",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_output_export_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ExportListIn,
) -> Result<ExportListOut, ActionError> {
    let action = "research.output_export_list";
    let limit = input.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    let rows = store::research_compat::export_list_tx(&mut *tx, ctx.tenant, input.output_id, limit)
        .await
        .map_err(|error| compat_error(error, action))?;
    let exports: Vec<ExportOut> = rows.iter().map(export_view).collect();
    let count = exports.len() as i64;
    Ok(ExportListOut { exports, count })
}

// ── R12: evidence-review compat gaps (0257) — stages, snapshots, dedupe runs, object revise ─

/// `research.screen_stages` input — the screening stage resource of one protocol version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScreenStagesIn {
    /// The protocol version whose stages are read.
    pub protocol_version_id: Uuid,
}

/// One screening stage of a protocol version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreenStageOut {
    /// `title_abstract | full_text`.
    pub stage: String,
    /// Blinded reviewer seats required per source.
    pub reviewers_required: i64,
    /// Assignments in the stage.
    pub total: i64,
    /// Assignments with a current decision.
    pub decided: i64,
    /// Assignments without a current decision.
    pub pending: i64,
}

/// `research.screen_stages` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ScreenStagesOut {
    /// The stages, in the protocol's declared order. While the screening is still blinded the
    /// per-stage counts are withheld as zero (no aggregate before completion, R20-B).
    pub stages: Vec<ScreenStageOut>,
    /// Number of stages.
    pub count: i64,
    /// Whether the screening of the protocol version is complete.
    pub completed: bool,
    /// Whether the screening is still blinded (`!completed`): the counts are withheld.
    pub blinded: bool,
}

/// Read the screening stage resource of one protocol version: stage keys, reviewers required and
/// per-stage total/decided/pending counts.
#[crate::action(
    name = "research.screen_stages",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_screen_stages(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ScreenStagesIn,
) -> Result<ScreenStagesOut, ActionError> {
    let action = "research.screen_stages";
    let projection =
        store::research_compat::screen_stages_tx(&mut *tx, ctx.tenant, input.protocol_version_id)
            .await
            .map_err(|error| compat_error(error, action))?;
    let stages: Vec<ScreenStageOut> = projection
        .stages
        .iter()
        .map(|row| ScreenStageOut {
            stage: row.stage.clone(),
            reviewers_required: row.reviewers_required,
            total: row.total,
            decided: row.decided,
            pending: row.pending,
        })
        .collect();
    Ok(ScreenStagesOut {
        count: stages.len() as i64,
        stages,
        completed: projection.completed,
        blinded: projection.blinded,
    })
}

/// `research.reliability_compute` input — inter-rater reliability over blinded screening
/// decisions or appraisal drafts of one protocol version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReliabilityComputeIn {
    /// The protocol version whose ratings are read.
    pub protocol_version_id: Uuid,
    /// `screening | appraisal` (default `screening`).
    #[serde(default)]
    pub kind: Option<String>,
    /// Narrow screening decisions to one stage (`title_abstract | full_text`).
    #[serde(default)]
    pub stage: Option<String>,
}

/// `research.reliability_compute` output — counts and coefficients only, never a rater
/// identity.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReliabilityComputeOut {
    /// `screening | appraisal`.
    pub kind: String,
    /// The protocol version whose ratings were read.
    pub protocol_version_id: Uuid,
    /// The stage filter, when one was named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    /// Items with at least two ratings.
    pub items: i64,
    /// Distinct raters across the ratings.
    pub raters: i64,
    /// Rater pairs that rated at least one item together.
    pub pair_count: i64,
    /// Share of items on which every rater agrees (0..=1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agreement_rate: Option<f64>,
    /// Mean pairwise Cohen's kappa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cohen_kappa: Option<f64>,
    /// Fleiss' kappa.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fleiss_kappa: Option<f64>,
    /// One-way random-effects ICC(1,1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icc_1_1: Option<f64>,
}

fn reliability_error(
    error: store::research_reliability::ResearchReliabilityError,
    action: &str,
) -> ActionError {
    use store::research_reliability::ResearchReliabilityError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound(what) => ActionError::resource_not_found(&format!("such {what}")),
        E::Blinded => ActionError::new(
            409,
            "screening_blinded",
            format!(
                "{action}: the screening has not completed; no reliability aggregate is released while blinded"
            ),
        ),
        E::Invalid(detail) => invalid("reliability", "invalid_value", detail),
    }
}

/// Compute inter-rater reliability (Cohen's kappa, Fleiss' kappa, ICC(1,1), agreement rate)
/// over the blinded screening decisions or appraisal drafts of one protocol version. The
/// report carries counts and coefficients only — never a rater identity; the screening kind is
/// refused with `409 screening_blinded` while the screening is still blinded.
#[crate::action(
    name = "research.reliability_compute",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_reliability_compute(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReliabilityComputeIn,
) -> Result<ReliabilityComputeOut, ActionError> {
    let action = "research.reliability_compute";
    let kind = input.kind.as_deref().unwrap_or("screening");
    let report = store::research_reliability::reliability_compute_tx(
        &mut *tx,
        ctx.tenant,
        input.protocol_version_id,
        kind,
        input.stage.as_deref(),
    )
    .await
    .map_err(|error| reliability_error(error, action))?;
    Ok(ReliabilityComputeOut {
        kind: report.kind,
        protocol_version_id: report.protocol_version_id,
        stage: report.stage,
        items: report.items,
        raters: report.raters,
        pair_count: report.pair_count,
        agreement_rate: report.agreement_rate,
        cohen_kappa: report.cohen_kappa,
        fleiss_kappa: report.fleiss_kappa,
        icc_1_1: report.icc_1_1,
    })
}

/// `research.evidence_snapshot` input — pin the accepted evidence spine of one protocol version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvidenceSnapshotCreateIn {
    /// The protocol version whose accepted evidence spine is pinned.
    pub protocol_version_id: Uuid,
    /// What the snapshot is for (recorded verbatim in the manifest; default empty).
    #[serde(default)]
    pub intended_use: Option<String>,
}

/// One `research_evidence_snapshot` row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EvidenceSnapshotOut {
    /// Row id.
    pub id: Uuid,
    /// The protocol version whose accepted evidence spine the snapshot pins.
    pub protocol_version_id: Uuid,
    /// The canonical snapshot manifest.
    pub manifest: Value,
    /// SHA-256 of the canonical manifest.
    pub content_hash: String,
    /// Members pinned (observations + claims + evidence rows).
    pub member_count: i32,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// The creating actor.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// `research.evidence_snapshot_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvidenceSnapshotGetIn {
    /// The snapshot to read.
    pub snapshot_id: Uuid,
}

/// `research.evidence_snapshot_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvidenceSnapshotListIn {
    /// The protocol version whose snapshots are listed.
    pub protocol_version_id: Uuid,
    /// Page size (1..=200, default 50).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.evidence_snapshot_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EvidenceSnapshotListOut {
    /// The snapshots, newest first.
    pub items: Vec<EvidenceSnapshotOut>,
}

fn evidence_snapshot_view(
    row: &store::research_compat::ResearchEvidenceSnapshotRow,
) -> EvidenceSnapshotOut {
    EvidenceSnapshotOut {
        id: row.id,
        protocol_version_id: row.protocol_version_id,
        manifest: row.manifest.clone(),
        content_hash: row.content_hash.clone(),
        member_count: row.member_count,
        created_by_kind: row.created_by_kind.clone(),
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

/// Create one immutable evidence snapshot of a protocol version's accepted evidence spine.
#[crate::action(
    name = "research.evidence_snapshot",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_evidence_snapshot(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EvidenceSnapshotCreateIn,
) -> Result<HandlerOutput<EvidenceSnapshotOut>, ActionError> {
    let action = "research.evidence_snapshot";
    let row = store::research_compat::evidence_snapshot_create_tx(
        &mut *tx,
        ctx.tenant,
        input.protocol_version_id,
        input.intended_use.as_deref(),
        &proposed_kind(&ctx.actor_kind),
        recorded_actor(ctx.actor_id),
    )
    .await
    .map_err(|error| compat_error(error, action))?;
    Ok(HandlerOutput::created(evidence_snapshot_view(&row)))
}

/// Read one evidence snapshot by id.
#[crate::action(
    name = "research.evidence_snapshot_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_evidence_snapshot_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EvidenceSnapshotGetIn,
) -> Result<EvidenceSnapshotOut, ActionError> {
    let action = "research.evidence_snapshot_get";
    let row =
        store::research_compat::evidence_snapshot_get_tx(&mut *tx, ctx.tenant, input.snapshot_id)
            .await
            .map_err(|error| compat_error(error, action))?;
    Ok(evidence_snapshot_view(&row))
}

/// List a protocol version's evidence snapshots, newest first.
#[crate::action(
    name = "research.evidence_snapshot_list",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_evidence_snapshot_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: EvidenceSnapshotListIn,
) -> Result<EvidenceSnapshotListOut, ActionError> {
    let action = "research.evidence_snapshot_list";
    let limit = input.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    let rows = store::research_compat::evidence_snapshot_list_tx(
        &mut *tx,
        ctx.tenant,
        input.protocol_version_id,
        limit,
    )
    .await
    .map_err(|error| compat_error(error, action))?;
    Ok(EvidenceSnapshotListOut {
        items: rows.iter().map(evidence_snapshot_view).collect(),
    })
}

/// `research.dedupe_run` input — record one dedupe pass over a protocol version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DedupeRunIn {
    /// The protocol version the pass ran over.
    pub protocol_version_id: Uuid,
    /// The pass configuration (a JSON object; hashed into `config_hash`).
    pub config: Value,
}

/// One `research_dedupe_run` row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DedupeRunOut {
    /// Row id.
    pub id: Uuid,
    /// The protocol version the pass ran over.
    pub protocol_version_id: Uuid,
    /// The pass configuration.
    pub config: Value,
    /// SHA-256 of the canonical configuration.
    pub config_hash: String,
    /// Candidate sources in the pass's clusters.
    pub candidate_count: i32,
    /// Clusters of the protocol version at record time.
    pub cluster_count: i32,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// The creating actor.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// `research.dedupe_runs` input — list the dedupe runs of one protocol version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DedupeRunsIn {
    /// The protocol version whose runs are listed.
    pub protocol_version_id: Uuid,
    /// Page size (1..=200, default 50).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.dedupe_runs` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DedupeRunsOut {
    /// The runs, newest first.
    pub items: Vec<DedupeRunOut>,
}

fn dedupe_run_view(row: &store::research_compat::ResearchDedupeRunRow) -> DedupeRunOut {
    DedupeRunOut {
        id: row.id,
        protocol_version_id: row.protocol_version_id,
        config: row.config.clone(),
        config_hash: row.config_hash.clone(),
        candidate_count: row.candidate_count,
        cluster_count: row.cluster_count,
        created_by_kind: row.created_by_kind.clone(),
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

/// Record one dedupe pass over a protocol version: the configuration, its hash and the
/// candidate/cluster counts the clusters hold.
#[crate::action(
    name = "research.dedupe_run",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_dedupe_run(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DedupeRunIn,
) -> Result<HandlerOutput<DedupeRunOut>, ActionError> {
    let action = "research.dedupe_run";
    if !input.config.is_object() {
        return Err(invalid(
            "config",
            "invalid_value",
            "config is a JSON object",
        ));
    }
    let row = store::research_compat::dedupe_run_create_tx(
        &mut *tx,
        ctx.tenant,
        input.protocol_version_id,
        &input.config,
        &proposed_kind(&ctx.actor_kind),
        recorded_actor(ctx.actor_id),
    )
    .await
    .map_err(|error| compat_error(error, action))?;
    Ok(HandlerOutput::created(dedupe_run_view(&row)))
}

/// List a protocol version's dedupe runs, newest first.
#[crate::action(
    name = "research.dedupe_runs",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_dedupe_runs(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DedupeRunsIn,
) -> Result<DedupeRunsOut, ActionError> {
    let action = "research.dedupe_runs";
    let limit = input.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    let rows = store::research_compat::dedupe_run_list_tx(
        &mut *tx,
        ctx.tenant,
        input.protocol_version_id,
        limit,
    )
    .await
    .map_err(|error| compat_error(error, action))?;
    Ok(DedupeRunsOut {
        items: rows.iter().map(dedupe_run_view).collect(),
    })
}

/// `research.object_revise` input — supersede one accepted observation or claim with an accepted
/// successor through its human-only supersession gate.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObjectReviseIn {
    /// The accepted observation or claim to revise (superseded by `successor_id`).
    pub target_id: Uuid,
    /// The accepted successor object (the new revision).
    pub successor_id: Uuid,
    /// Optional rationale recorded in the gate meta.
    #[serde(default)]
    pub reason: Option<String>,
}

/// Revise one research object: supersede an accepted observation or claim with an accepted
/// successor. The target's kind is resolved from the id (observation first, then claim); the
/// call opens that kind's human-only supersession gate and writes nothing until the gate is
/// decided.
#[crate::action(
    name = "research.object_revise",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_object_revise(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ObjectReviseIn,
) -> Result<GateOut, ActionError> {
    let action = "research.object_revise";
    let reason = input.reason.unwrap_or_default().trim().to_owned();

    // An observation target first; a NotFound falls through to the claim kind.
    match store::research_observation::observation_get_tx(&mut *tx, ctx.tenant, input.target_id)
        .await
    {
        Ok(old) => {
            let (old, _successor) = store::research_observation::observation_supersede_check_tx(
                &mut *tx,
                ctx.tenant,
                old.id,
                input.successor_id,
            )
            .await
            .map_err(|error| observation_error(error, action))?;
            let target = format!("{OBSERVATION_TARGET_PREFIX}{}", old.id);
            let project_id =
                protocol_project_id_tx(&mut *tx, ctx.tenant, old.protocol_version_id, action)
                    .await?;
            let meta = json!({
                "target": target,
                "description": format!(
                    "Supersede accepted research observation {} with {}",
                    old.id, input.successor_id
                ),
                "object_kind": "observation",
                "observation_id": old.id,
                "successor_id": input.successor_id,
                "reason": reason,
            });
            return open_research_gate_tx(
                &mut *tx,
                &ctx,
                GATE_OBSERVATION_SUPERSEDE,
                target,
                project_id,
                meta,
                action,
            )
            .await;
        }
        Err(ResearchObservationStoreError::NotFound(_)) => {}
        Err(error) => return Err(observation_error(error, action)),
    }

    let old = match store::research_claim::claim_get_tx(&mut *tx, ctx.tenant, input.target_id).await
    {
        Ok(row) => row,
        Err(ResearchClaimStoreError::NotFound(_)) => {
            return Err(ActionError::resource_not_found(
                "such research observation or claim",
            ));
        }
        Err(error) => return Err(claim_error(error, action)),
    };
    let (old, _successor) = store::research_claim::claim_supersede_check_tx(
        &mut *tx,
        ctx.tenant,
        old.id,
        input.successor_id,
    )
    .await
    .map_err(|error| claim_error(error, action))?;
    let target = format!("{CLAIM_TARGET_PREFIX}{}", old.id);
    let project_id =
        protocol_project_id_tx(&mut *tx, ctx.tenant, old.protocol_version_id, action).await?;
    let meta = json!({
        "target": target,
        "description": format!(
            "Supersede accepted research claim {} with {}",
            old.id, input.successor_id
        ),
        "object_kind": "claim",
        "claim_id": old.id,
        "successor_id": input.successor_id,
        "reason": reason,
    });
    open_research_gate_tx(
        &mut *tx,
        &ctx,
        GATE_CLAIM_SUPERSEDE,
        target,
        project_id,
        meta,
        action,
    )
    .await
}

// ═════════════════════════════════════════════════════════════════════════════════════════
// R13-A — capability packs
// ═════════════════════════════════════════════════════════════════════════════════════════

// ── R13-A views ───────────────────────────────────────────────────────────────────────────

/// One installed capability pack (`research_pack`).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PackOut {
    /// Row id.
    pub id: Uuid,
    /// The tenant-scoped pack key.
    pub key: String,
    /// Display name.
    pub name: String,
    /// One-line description.
    pub description: String,
    /// The definition the pack was installed from.
    pub definition: Value,
    /// Who installed it.
    pub installed_by: Option<Uuid>,
    /// Installation instant.
    pub installed_at: DateTime<Utc>,
}

/// `research.pack_install` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PackInstallIn {
    /// The built-in capability-pack key to install.
    pub key: String,
}

/// `research.pack_install` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PackInstallOut {
    /// True when this call installed the pack; false when it was already installed.
    pub created: bool,
    /// The installed pack row.
    pub pack: PackOut,
}

/// `research.pack_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PackGetIn {
    /// The installed capability-pack key.
    pub key: String,
}

/// `research.pack_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PackListOut {
    /// The tenant's installed packs, newest first.
    pub packs: Vec<PackOut>,
}

fn pack_view(row: &store::research_pack::ResearchPackRow) -> PackOut {
    PackOut {
        id: row.id,
        key: row.key.clone(),
        name: row.name.clone(),
        description: row.description.clone(),
        definition: row.definition.clone(),
        installed_by: row.installed_by,
        installed_at: row.installed_at,
    }
}

/// Map every capability-pack store refusal to its code.
fn pack_error(error: store::research_pack::ResearchPackStoreError, action: &str) -> ActionError {
    use store::research_pack::ResearchPackStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound(what) => ActionError::resource_not_found(&format!("such {what}")),
        E::Invalid(detail) => invalid("research_pack", "invalid_value", detail),
    }
}

/// Install one built-in capability pack into the tenant, idempotently.
#[crate::action(
    name = "research.pack_install",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_pack_install(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PackInstallIn,
) -> Result<PackInstallOut, ActionError> {
    let action = "research.pack_install";
    let key = input.key.trim();
    if key.is_empty() {
        return Err(invalid("key", "required", "key must not be empty"));
    }
    if store::research_pack::research_pack_spec(key).is_none() {
        return Err(invalid(
            "key",
            "invalid_value",
            "key is not a known capability pack",
        ));
    }
    let (row, created) = store::research_pack::pack_install_tx(
        &mut *tx,
        ctx.tenant,
        key,
        recorded_actor(ctx.actor_id),
    )
    .await
    .map_err(|error| pack_error(error, action))?;
    Ok(PackInstallOut {
        created,
        pack: pack_view(&row),
    })
}

/// Read one installed capability pack by key.
#[crate::action(
    name = "research.pack_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_pack_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PackGetIn,
) -> Result<PackOut, ActionError> {
    let action = "research.pack_get";
    let key = input.key.trim();
    if key.is_empty() {
        return Err(invalid("key", "required", "key must not be empty"));
    }
    let row = store::research_pack::pack_get_tx(&mut *tx, ctx.tenant, key)
        .await
        .map_err(|error| pack_error(error, action))?;
    Ok(pack_view(&row))
}

/// List the tenant's installed capability packs, newest first.
#[crate::action(
    name = "research.pack_list",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_pack_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: crate::views::EmptyIn,
) -> Result<PackListOut, ActionError> {
    let action = "research.pack_list";
    let rows = store::research_pack::pack_list_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| pack_error(error, action))?;
    Ok(PackListOut {
        packs: rows.iter().map(pack_view).collect(),
    })
}

// ═════════════════════════════════════════════════════════════════════════════════════════
// R13-B — search execution loop
// ═════════════════════════════════════════════════════════════════════════════════════════

/// The most queries one search run executes (kept small so a run stays within the handler's
/// timeout budget when discovery is slow).
const SEARCH_RUN_MAX_QUERIES: usize = 25;
/// The most new `research_source` rows one search run registers.
const SEARCH_RUN_MAX_REGISTRATIONS: usize = 100;
/// The most candidates stored per query summary (a longer answer is truncated and flagged).
const SEARCH_RUN_MAX_CANDIDATES: usize = 200;

// ── R13-B views ───────────────────────────────────────────────────────────────────────────

/// `research.search_run` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchRunIn {
    /// The recorded search strategy to execute.
    pub strategy_id: Uuid,
    /// Results asked per adapter per query (1–100, default 20).
    #[serde(default)]
    pub limit: Option<i64>,
    /// Restrict the execution to these discovery adapters (absent: every enabled adapter).
    #[serde(default)]
    pub sources: Option<Vec<String>>,
    /// Register the returned works as `research_source` rows (default true; deduplicated by
    /// identifier, bounded to 100 new sources per run).
    #[serde(default)]
    pub register_sources: Option<bool>,
}

/// One executed search run, with its per-query result summaries.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SearchRunOut {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the run executed under.
    pub protocol_version_id: Uuid,
    /// The executed search strategy.
    pub strategy_id: Uuid,
    /// Run status (`completed`).
    pub status: String,
    /// Per-query result summaries: query text, hit_count, total, sources_queried,
    /// sources_failed, candidates and the resolved source ids.
    pub results: Value,
    /// Total hits reported by the discovery service across the queries.
    pub hit_count: i32,
    /// Distinct research sources resolved or registered by this run.
    pub source_count: i32,
    /// SHA-256 of the canonical execution request.
    pub input_hash: String,
    /// The executing actor.
    pub created_by: Option<Uuid>,
    /// Execution instant.
    pub created_at: DateTime<Utc>,
}

/// One executed search run without its per-query result payload (the list view).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SearchRunSummaryOut {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the run executed under.
    pub protocol_version_id: Uuid,
    /// The executed search strategy.
    pub strategy_id: Uuid,
    /// Run status (`completed`).
    pub status: String,
    /// Total hits reported by the discovery service across the queries.
    pub hit_count: i32,
    /// Distinct research sources resolved or registered by this run.
    pub source_count: i32,
    /// SHA-256 of the canonical execution request.
    pub input_hash: String,
    /// The executing actor.
    pub created_by: Option<Uuid>,
    /// Execution instant.
    pub created_at: DateTime<Utc>,
}

/// `research.search_run_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchRunGetIn {
    /// The executed run id.
    pub run_id: Uuid,
}

/// `research.search_runs` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchRunListIn {
    /// Narrow to one executed strategy.
    #[serde(default)]
    pub strategy_id: Option<Uuid>,
    /// Maximum rows (1–200, default 50).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.search_runs` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SearchRunListOut {
    /// The executed runs, newest first.
    pub runs: Vec<SearchRunSummaryOut>,
}

fn search_run_view(row: &store::research_search::ResearchSearchRunRow) -> SearchRunOut {
    SearchRunOut {
        id: row.id,
        project_id: row.project_id,
        protocol_version_id: row.protocol_version_id,
        strategy_id: row.strategy_id,
        status: row.status.clone(),
        results: row.results.clone(),
        hit_count: row.hit_count,
        source_count: row.source_count,
        input_hash: row.input_hash.clone(),
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

fn search_run_summary_view(
    row: &store::research_search::ResearchSearchRunRow,
) -> SearchRunSummaryOut {
    SearchRunSummaryOut {
        id: row.id,
        project_id: row.project_id,
        protocol_version_id: row.protocol_version_id,
        strategy_id: row.strategy_id,
        status: row.status.clone(),
        hit_count: row.hit_count,
        source_count: row.source_count,
        input_hash: row.input_hash.clone(),
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

fn search_run_error(
    error: store::research_search::ResearchSearchStoreError,
    action: &str,
) -> ActionError {
    use store::research_search::ResearchSearchStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound(what) => ActionError::resource_not_found(&format!("such {what}")),
        E::Invalid(detail) => invalid("research_search", "invalid_value", detail),
    }
}

/// One query of a recorded search strategy: its text and any per-query adapter override.
struct StrategyQuery {
    text: String,
    sources: Option<Vec<String>>,
}

fn parse_strategy_queries(value: &Value) -> Result<Vec<StrategyQuery>, ActionError> {
    let Some(items) = value.as_array() else {
        return Err(invalid(
            "queries",
            "invalid_value",
            "the strategy queries are a JSON array",
        ));
    };
    if items.is_empty() || items.len() > SEARCH_RUN_MAX_QUERIES {
        return Err(invalid(
            "queries",
            "invalid_value",
            format!("a strategy carries between 1 and {SEARCH_RUN_MAX_QUERIES} queries"),
        ));
    }
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        match item {
            Value::String(text) if !text.trim().is_empty() => out.push(StrategyQuery {
                text: text.trim().to_owned(),
                sources: None,
            }),
            Value::Object(map) => {
                let Some(text) = map
                    .get("query")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|text| !text.is_empty())
                else {
                    return Err(invalid(
                        "queries",
                        "invalid_value",
                        "a query object names a non-empty query string",
                    ));
                };
                let sources = match map.get("sources") {
                    Some(Value::Array(items)) => {
                        if items.is_empty() || items.len() > 20 {
                            return Err(invalid(
                                "sources",
                                "invalid_value",
                                "a query sources field names between 1 and 20 adapters",
                            ));
                        }
                        let mut names = Vec::new();
                        for entry in items {
                            let Some(name) = entry
                                .as_str()
                                .map(str::trim)
                                .filter(|name| !name.is_empty())
                            else {
                                return Err(invalid(
                                    "sources",
                                    "invalid_value",
                                    "a query source is a non-empty adapter name",
                                ));
                            };
                            names.push(name.to_owned());
                        }
                        Some(names)
                    }
                    Some(_) => {
                        return Err(invalid(
                            "sources",
                            "invalid_value",
                            "a query sources field is a JSON array of adapter names",
                        ));
                    }
                    None => None,
                };
                out.push(StrategyQuery {
                    text: text.to_owned(),
                    sources,
                });
            }
            _ => {
                return Err(invalid(
                    "queries",
                    "invalid_value",
                    "a query is a string or an object with a query string",
                ));
            }
        }
    }
    Ok(out)
}

/// One parsed identifier of a work returned by `discovery.search`.
struct WorkIdentifier {
    /// The `research_source.meta` key (`doi | pmid | arxiv | openalex | s2`).
    lookup_key: &'static str,
    /// The normalised identifier value.
    value: String,
    /// The canonical identifier spelling recorded as `meta.identifier`.
    lookup_id: String,
}

/// Every identifier of a `discovery.search` work, preferred first: the DOI, PMID, arXiv id,
/// OpenAlex id and Semantic Scholar id from `external_ids`, else the canonical work id
/// (`<scheme>:<value>`). A source-native id is not comparable across sources and is not
/// returned.
fn discovery_work_identifiers(work: &Value) -> Vec<WorkIdentifier> {
    let mut out = Vec::new();
    if let Some(external) = work.get("external_ids").and_then(Value::as_object) {
        for (key, prefix) in [
            ("doi", "doi:"),
            ("pmid", "pmid:"),
            ("arxiv", "arxiv:"),
            ("openalex", "openalex:"),
            ("s2", "s2:"),
        ] {
            if let Some(value) = external
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
            {
                out.push(WorkIdentifier {
                    lookup_key: key,
                    value: value.to_lowercase(),
                    lookup_id: format!("{prefix}{value}").to_lowercase(),
                });
            }
        }
    }
    if out.is_empty()
        && let Some(id) = work
            .get("id")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|id| !id.is_empty())
    {
        let lower = id.to_lowercase();
        for (prefix, lookup_key) in [
            ("doi:", "doi"),
            ("pmid:", "pmid"),
            ("arxiv:", "arxiv"),
            ("openalex:", "openalex"),
            ("s2:", "s2"),
        ] {
            if let Some(value) = lower
                .strip_prefix(prefix)
                .map(str::trim)
                .filter(|value| !value.is_empty())
            {
                out.push(WorkIdentifier {
                    lookup_key,
                    value: value.to_owned(),
                    lookup_id: lower.clone(),
                });
                break;
            }
        }
        if out.is_empty()
            && let Some(parsed) = parse_research_identifier(id)
            && parsed.kind != "url"
        {
            out.push(WorkIdentifier {
                lookup_key: parsed.kind,
                value: parsed.value,
                lookup_id: parsed.lookup_id,
            });
        }
    }
    out
}

fn discovery_work_authors(work: &Value) -> Value {
    let authors = work
        .get("authors")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    if item.is_string() {
                        item.as_str().map(|name| Value::String(name.to_owned()))
                    } else {
                        item.get("name")
                            .and_then(Value::as_str)
                            .map(|name| Value::String(name.to_owned()))
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    Value::Array(authors)
}

fn discovery_work_year(work: &Value) -> Option<i32> {
    work.get("year")
        .and_then(Value::as_i64)
        .filter(|year| (1000..=9999).contains(year))
        .map(|year| year as i32)
}

fn discovery_work_kind(identifier: &WorkIdentifier) -> &'static str {
    if identifier.lookup_key == "arxiv" {
        "preprint"
    } else {
        "journal_article"
    }
}

/// Execute one recorded search strategy against the federated discovery service, recording the
/// run and (by default) registering the returned works as deduplicated `research_source` rows.
#[crate::action(
    name = "research.search_run",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 240000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_search_run(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SearchRunIn,
) -> Result<HandlerOutput<SearchRunOut>, ActionError> {
    use std::collections::HashSet;
    let action = "research.search_run";
    let limit = input.limit.unwrap_or(20);
    if !(1..=100).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 100",
        ));
    }
    let explicit_sources = match input.sources {
        Some(sources) => {
            if sources.is_empty() || sources.len() > 20 {
                return Err(invalid(
                    "sources",
                    "invalid_value",
                    "sources names between 1 and 20 adapters",
                ));
            }
            let mut cleaned = Vec::with_capacity(sources.len());
            for name in sources {
                let name = name.trim();
                if name.is_empty() {
                    return Err(invalid(
                        "sources",
                        "invalid_value",
                        "a source name must not be empty",
                    ));
                }
                cleaned.push(name.to_owned());
            }
            Some(cleaned)
        }
        None => None,
    };
    let register_sources = input.register_sources.unwrap_or(true);

    let strategy =
        store::research_tooling::search_strategy_get_tx(&mut *tx, ctx.tenant, input.strategy_id)
            .await
            .map_err(|error| tooling_error(error, action))?;
    // R17-B: registering discovery works writes `research_source` rows of kind `journal_article`
    // / `preprint`, so those kinds must belong to the pinned profile's closed `source_kinds`
    // vocabulary when the strategy's protocol is pinned to a profile.
    let pinned_definition = pinned_definition_for_protocol_tx(
        &mut *tx,
        ctx.tenant,
        Some(strategy.protocol_version_id),
        action,
    )
    .await?;
    if register_sources && let Some(definition) = pinned_definition.as_ref() {
        for kind in ["journal_article", "preprint"] {
            if let Err(detail) = store::research_profile::check_source_kind(definition, kind) {
                return Err(invalid("register_sources", "invalid_value", detail));
            }
        }
    }
    // The strategy recorded is the strategy that runs: when the caller names no adapters, the
    // recorded databases restrict the search (capped at the discovery adapter limit).
    let global_sources = match &explicit_sources {
        Some(sources) => Some(sources.clone()),
        None => {
            let names: Vec<String> = strategy
                .databases
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| {
                            item.as_str()
                                .map(str::trim)
                                .filter(|name| !name.is_empty())
                                .map(str::to_owned)
                        })
                        .take(20)
                        .collect()
                })
                .unwrap_or_default();
            (!names.is_empty()).then_some(names)
        }
    };
    let queries = parse_strategy_queries(&strategy.queries)?;
    let year_min = strategy
        .date_from
        .and_then(|date| date.format("%Y").to_string().parse::<i32>().ok());
    let year_max = strategy
        .date_to
        .and_then(|date| date.format("%Y").to_string().parse::<i32>().ok());

    // R20 adversarial audit fix: the pinned profile's rights defaults frame every registered
    // source; a profile that forbids storing refuses the run before any discovery side effect.
    let rights: Value = match pinned_definition.as_ref() {
        Some(definition) => {
            let defaults = store::research_profile::profile_rights_snapshot(definition);
            let base: Value =
                serde_json::from_str(DEFAULT_SOURCE_RIGHTS).map_err(|_| ActionError::internal())?;
            store::research_rights::merge_rights_snapshot(&defaults, &base)
        }
        None => serde_json::from_str(DEFAULT_SOURCE_RIGHTS).map_err(|_| ActionError::internal())?,
    };
    if !store::research_rights::store_allowed(&rights) {
        return Err(rights_denied(format!(
            "{action}: the pinned profile's rights snapshot forbids storing discovered research sources (store: false)"
        )));
    }
    let created_by = recorded_actor(ctx.actor_id);
    let mut query_results = Vec::with_capacity(queries.len());
    let mut total_hits: i64 = 0;
    let mut registered: HashSet<Uuid> = HashSet::new();
    let mut new_registrations: usize = 0;

    for query in &queries {
        let mut invoke_input = json!({"query": query.text, "limit": limit});
        // An explicit `sources` restriction is always honoured: when the query also names
        // sources, the two are intersected; only without an explicit restriction do the query's
        // own sources override the strategy's databases.
        let sources: Option<Vec<String>> = match (&explicit_sources, query.sources.as_ref()) {
            (Some(explicit), Some(query_sources)) => {
                let narrowed: Vec<String> = query_sources
                    .iter()
                    .filter(|source| explicit.iter().any(|allowed| allowed == *source))
                    .cloned()
                    .collect();
                if narrowed.is_empty() {
                    return Err(invalid(
                        "sources",
                        "invalid_value",
                        format!(
                            "the query {:?} sources ({}) do not overlap the explicit sources \
                             restriction ({})",
                            query.text,
                            query_sources.join(", "),
                            explicit.join(", ")
                        ),
                    ));
                }
                Some(narrowed)
            }
            (Some(explicit), None) => Some(explicit.clone()),
            (None, Some(query_sources)) => Some(query_sources.clone()),
            (None, None) => global_sources.clone(),
        };
        if let Some(sources) = sources.filter(|sources| !sources.is_empty()) {
            invoke_input["sources"] = json!(sources);
        }
        if let Some(year_min) = year_min {
            invoke_input["year_min"] = json!(year_min);
        }
        if let Some(year_max) = year_max {
            invoke_input["year_max"] = json!(year_max);
        }
        let output = match invoke_tool_action(
            &ctx,
            "discovery.search",
            invoke_input,
            "the discovery service",
        )
        .await?
        {
            ToolInvoke::Ok(output) => output,
            // A 4xx refusal from discovery (an unknown adapter name, a bad year range) is the
            // caller's input, not a backend outage.
            ToolInvoke::Failed { status, reason } if (400..500).contains(&status) => {
                return Err(ActionError::new(422, "discovery_refused", reason));
            }
            // An unreachable, unconfigured or failing discovery backend is a typed
            // unavailable, never an empty success: nothing is recorded and no source registered.
            ToolInvoke::Unavailable(reason)
            | ToolInvoke::NotFound(reason)
            | ToolInvoke::Failed { reason, .. } => {
                return Err(ActionError::new(503, "discovery_unavailable", reason));
            }
        };
        let Some(works) = output.get("results").and_then(Value::as_array) else {
            return Err(ActionError::new(
                502,
                "discovery_failed",
                "the discovery service answered no results array",
            ));
        };
        let reported_total = output
            .get("total")
            .and_then(Value::as_i64)
            .filter(|total| *total >= 0)
            .unwrap_or(works.len() as i64);
        let sources_queried = output
            .get("sources_queried")
            .cloned()
            .unwrap_or_else(|| json!([]));
        let sources_failed = output
            .get("sources_failed")
            .cloned()
            .unwrap_or_else(|| json!([]));
        let mut candidates = Vec::with_capacity(works.len());
        let mut query_source_ids: Vec<String> = Vec::new();
        for work in works {
            let title = work
                .get("title")
                .and_then(Value::as_str)
                .map(str::trim)
                .unwrap_or("");
            let identifiers = discovery_work_identifiers(work);
            let Some(identifier) = identifiers.first() else {
                candidates.push(json!({
                    "identifier": work.get("id").cloned().unwrap_or(Value::Null),
                    "title": title,
                    "year": discovery_work_year(work),
                    "registered": false,
                    "source_id": Value::Null,
                    "deduped": false,
                }));
                continue;
            };
            let mut source_id: Option<Uuid> = None;
            let mut deduped = false;
            // Deduplicate against every identifier the work carries, not only the preferred one:
            // a work first registered from a pmid-only result is still the same source when a
            // later search returns it with a doi.
            for candidate_identifier in &identifiers {
                if let Some(existing) = store::research_source::source_find_by_identifier_tx(
                    &mut *tx,
                    ctx.tenant,
                    candidate_identifier.lookup_key,
                    &candidate_identifier.value,
                )
                .await
                .map_err(|error| source_error(error, action))?
                {
                    source_id = Some(existing.id);
                    deduped = true;
                    break;
                }
            }
            if source_id.is_none()
                && register_sources
                && !title.is_empty()
                && new_registrations < SEARCH_RUN_MAX_REGISTRATIONS
            {
                let mut meta = serde_json::Map::new();
                for candidate_identifier in &identifiers {
                    meta.insert(
                        candidate_identifier.lookup_key.to_owned(),
                        json!(candidate_identifier.value),
                    );
                }
                meta.insert("identifier".to_owned(), json!(identifier.lookup_id));
                if let Some(identifiers) = work
                    .get("external_ids")
                    .filter(|value| value.is_object())
                    .cloned()
                {
                    meta.insert("identifiers".to_owned(), identifiers);
                }
                let origin = json!({
                    "via": "discovery.search",
                    "strategy_id": strategy.id.to_string(),
                    "query": query.text,
                    "retrieved_at": Utc::now().to_rfc3339(),
                });
                let created = store::research_source::source_register_tx(
                    &mut *tx,
                    ctx.tenant,
                    &NewResearchSource {
                        kind: discovery_work_kind(identifier).to_owned(),
                        title: title.to_owned(),
                        authors: discovery_work_authors(work),
                        year: discovery_work_year(work),
                        meta: Value::Object(meta),
                        rights: rights.clone(),
                        origin,
                        source_id: None,
                        document_id: None,
                        created_by,
                        authority_level: None,
                    },
                )
                .await
                .map_err(|error| source_error(error, action))?;
                source_id = Some(created.id);
                new_registrations += 1;
            }
            if let Some(id) = source_id {
                registered.insert(id);
                let id_text = id.to_string();
                if !query_source_ids.contains(&id_text) {
                    query_source_ids.push(id_text);
                }
            }
            candidates.push(json!({
                "identifier": identifier.lookup_id,
                "title": title,
                "year": discovery_work_year(work),
                "registered": source_id.is_some(),
                "source_id": source_id,
                "deduped": deduped,
            }));
        }
        total_hits = total_hits.saturating_add(reported_total);
        let candidates_truncated = candidates.len() > SEARCH_RUN_MAX_CANDIDATES;
        if candidates_truncated {
            candidates.truncate(SEARCH_RUN_MAX_CANDIDATES);
        }
        query_results.push(json!({
            "query": query.text,
            "hit_count": works.len(),
            "total": reported_total,
            "sources_queried": sources_queried,
            "sources_failed": sources_failed,
            "candidates": candidates,
            "candidates_truncated": candidates_truncated,
            "source_ids": query_source_ids,
        }));
    }

    let input_hash = canonical_sha256(&json!({
        "strategy_id": strategy.id,
        "limit": limit,
        "sources": global_sources,
        "register_sources": register_sources,
    }));
    let row = store::research_search::search_run_create_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_search::NewSearchRun {
            project_id: strategy.project_id,
            protocol_version_id: strategy.protocol_version_id,
            strategy_id: strategy.id,
            results: Value::Array(query_results),
            hit_count: total_hits.min(i32::MAX as i64) as i32,
            source_count: registered.len().min(i32::MAX as usize) as i32,
            input_hash,
            created_by,
        },
    )
    .await
    .map_err(|error| search_run_error(error, action))?;
    Ok(HandlerOutput::created(search_run_view(&row)))
}

/// Read one executed search run with its per-query result summaries.
#[crate::action(
    name = "research.search_run_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_search_run_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SearchRunGetIn,
) -> Result<SearchRunOut, ActionError> {
    let action = "research.search_run_get";
    let row = store::research_search::search_run_get_tx(&mut *tx, ctx.tenant, input.run_id)
        .await
        .map_err(|error| search_run_error(error, action))?;
    Ok(search_run_view(&row))
}

/// List the tenant's executed search runs, newest first; optionally narrowed to one strategy.
#[crate::action(
    name = "research.search_runs",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_search_runs(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SearchRunListIn,
) -> Result<SearchRunListOut, ActionError> {
    let action = "research.search_runs";
    let limit = input.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    let rows =
        store::research_search::search_run_list_tx(&mut *tx, ctx.tenant, input.strategy_id, limit)
            .await
            .map_err(|error| search_run_error(error, action))?;
    Ok(SearchRunListOut {
        runs: rows.iter().map(search_run_summary_view).collect(),
    })
}

// ── R20-A — content-rights grants and the (action × use_basis) check ─────────────────────

fn rights_grant_error(
    error: store::research_rights::ResearchRightsError,
    action: &str,
) -> ActionError {
    use store::research_rights::ResearchRightsError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound(what) => ActionError::resource_not_found(&format!("such {what}")),
        E::Invalid(detail) => invalid("rights", "invalid_value", detail),
    }
}

/// `research.rights_set` input — record one append-only (action × use_basis) rights grant for a
/// tenant, a research source or an evidence row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RightsSetIn {
    /// `tenant | source | evidence` (default `tenant`).
    #[serde(default)]
    pub subject_kind: Option<String>,
    /// The research source or evidence id; absent for a tenant-wide grant.
    #[serde(default)]
    pub subject_id: Option<Uuid>,
    /// The action the grant is scoped to (`*` = every action; default `*`).
    #[serde(default)]
    pub action: Option<String>,
    /// One of `store | display | export | analysis_input | redistribute | provider_send |
    /// model_inference | translation`.
    pub use_basis: String,
    /// Whether the use is granted (`false` records an explicit refusal).
    pub allowed: bool,
    /// Territory codes the grant constrains the use to (empty = unconstrained).
    #[serde(default)]
    pub territory: Vec<String>,
    /// The attribution text the use must carry, when any.
    #[serde(default)]
    pub attribution: Option<String>,
    /// The grant's expiry (RFC 3339 timestamp, when any).
    #[serde(default)]
    pub expires_at: Option<String>,
    /// Whether the grant puts the subject in a link-only zone.
    #[serde(default)]
    pub link_only: Option<bool>,
    /// Free-text note.
    #[serde(default)]
    pub note: Option<String>,
}

/// One recorded rights grant row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RightsGrantOut {
    /// Row id.
    pub id: Uuid,
    /// `tenant | source | evidence`.
    pub subject_kind: String,
    /// The subject id; absent for a tenant-wide grant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_id: Option<Uuid>,
    /// The action the grant is scoped to (`*` = every action).
    pub action: String,
    /// The use basis.
    pub use_basis: String,
    /// Whether the use is granted.
    pub allowed: bool,
    /// Territory codes the grant constrains the use to.
    pub territory: Vec<String>,
    /// The attribution text the use must carry, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribution: Option<String>,
    /// The grant's expiry, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    /// Whether the grant puts the subject in a link-only zone.
    pub link_only: bool,
    /// Free-text note.
    pub note: String,
    /// The actor who recorded the grant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Uuid>,
    /// When it was recorded.
    pub created_at: String,
}

fn rights_grant_view(row: &store::research_rights::ResearchRightsGrantRow) -> RightsGrantOut {
    let territory = row
        .territory
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    RightsGrantOut {
        id: row.id,
        subject_kind: row.subject_kind.clone(),
        subject_id: row.subject_id,
        action: row.action.clone(),
        use_basis: row.use_basis.clone(),
        allowed: row.allowed,
        territory,
        attribution: row.attribution.clone(),
        expires_at: row.expires_at.map(|instant| instant.to_rfc3339()),
        link_only: row.link_only,
        note: row.note.clone(),
        created_by: row.created_by,
        created_at: row.created_at.to_rfc3339(),
    }
}

fn parse_rfc3339_field(field: &str, raw: &str) -> Result<DateTime<Utc>, ActionError> {
    DateTime::parse_from_rfc3339(raw.trim())
        .map(|instant| instant.with_timezone(&Utc))
        .map_err(|_| invalid(field, "invalid_value", "must be an RFC 3339 timestamp"))
}

/// Record an append-only (action × use_basis) content-rights grant for a tenant, a research
/// source or an evidence row. A changed grant is a new row; the latest row per (subject, action,
/// use_basis) wins, a subject row beats a tenant row and an exact action beats `*`.
#[crate::action(
    name = "research.rights_set",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_rights_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RightsSetIn,
) -> Result<RightsGrantOut, ActionError> {
    let action = "research.rights_set";
    let subject_kind = input.subject_kind.unwrap_or_else(|| "tenant".to_owned());
    let expires_at = match input.expires_at.as_deref() {
        Some(raw) => Some(parse_rfc3339_field("expires_at", raw)?),
        None => None,
    };
    let row = store::research_rights::grant_set_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_rights::NewResearchRightsGrant {
            subject_kind,
            subject_id: input.subject_id,
            action: input.action.unwrap_or_else(|| "*".to_owned()),
            use_basis: input.use_basis,
            allowed: input.allowed,
            territory: input.territory,
            attribution: input.attribution,
            expires_at,
            link_only: input.link_only.unwrap_or(false),
            note: input.note.unwrap_or_default(),
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| rights_grant_error(error, action))?;
    Ok(rights_grant_view(&row))
}

/// `research.rights_get` input — list the tenant's rights grants, optionally for one subject.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RightsGetIn {
    /// `tenant | source | evidence` (optional; narrows the list).
    #[serde(default)]
    pub subject_kind: Option<String>,
    /// The research source or evidence id (optional; narrows the list).
    #[serde(default)]
    pub subject_id: Option<Uuid>,
}

/// `research.rights_get` output — the grants newest first.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RightsGetOut {
    /// The recorded grants, newest first.
    pub grants: Vec<RightsGrantOut>,
}

/// List the tenant's recorded rights grants, newest first, optionally narrowed to one subject.
#[crate::action(
    name = "research.rights_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_rights_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RightsGetIn,
) -> Result<RightsGetOut, ActionError> {
    let action = "research.rights_get";
    if input.subject_id.is_some()
        && input
            .subject_kind
            .as_deref()
            .map(|kind| kind == "tenant")
            .unwrap_or(false)
    {
        return Err(invalid(
            "subject_id",
            "invalid_value",
            "a tenant grant has no subject_id",
        ));
    }
    let rows = store::research_rights::grant_list_tx(
        &mut *tx,
        ctx.tenant,
        input.subject_kind.as_deref(),
        input.subject_id,
    )
    .await
    .map_err(|error| rights_grant_error(error, action))?;
    Ok(RightsGetOut {
        grants: rows.iter().map(rights_grant_view).collect(),
    })
}

/// `research.rights_check` input — evaluate one (action × use_basis) use against a rights
/// snapshot and the stored grant rows of a subject (when one is named).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RightsCheckIn {
    /// `tenant | source | evidence` of the subject whose grants apply (optional).
    #[serde(default)]
    pub subject_kind: Option<String>,
    /// The research source or evidence id whose grants apply (optional).
    #[serde(default)]
    pub subject_id: Option<Uuid>,
    /// The rights snapshot to evaluate; defaults to the empty snapshot (no explicit denial).
    #[serde(default)]
    pub rights: Option<Value>,
    /// The action being evaluated (`*` by default).
    #[serde(default)]
    pub action: Option<String>,
    /// The use basis being evaluated.
    pub use_basis: String,
    /// The territory code of the use, when known.
    #[serde(default)]
    pub territory: Option<String>,
    /// The attribution text the caller will carry, when any.
    #[serde(default)]
    pub attribution: Option<String>,
    /// The instant to evaluate expiry against (RFC 3339; now when absent).
    #[serde(default)]
    pub at: Option<String>,
}

/// `research.rights_check` output — the verdict, its machine reason and the attribution /
/// link-only facts the caller needs.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RightsCheckOut {
    /// Whether the use is allowed.
    pub allowed: bool,
    /// The machine reason when refused (`denied | expired | territory | attribution_required |
    /// link_only | unknown_use_basis`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The action that was evaluated.
    pub action: String,
    /// The use basis that was evaluated.
    pub use_basis: String,
    /// Whether the snapshot or grant requires attribution for this use.
    pub attribution_required: bool,
    /// The attribution text recorded with the snapshot or grant, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribution: Option<String>,
    /// Whether the snapshot is in a link-only zone.
    pub link_only: bool,
}

/// Evaluate one (action × use_basis) use of a rights snapshot (overlaid with the stored grants
/// of the named subject): each use is allowed or refused on its own basis, with territory,
/// attribution, expiry and link-only honoured (R20-A).
#[crate::action(
    name = "research.rights_check",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_rights_check(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RightsCheckIn,
) -> Result<RightsCheckOut, ActionError> {
    let action = "research.rights_check";
    let check_action = input.action.unwrap_or_else(|| "*".to_owned());
    let at = match input.at.as_deref() {
        Some(raw) => Some(parse_rfc3339_field("at", raw)?),
        None => None,
    };
    let check = store::research_rights::UseCheck {
        territory: input.territory.as_deref(),
        attribution: input.attribution.as_deref(),
        at,
    };
    let snapshot = input.rights.unwrap_or_else(|| json!({}));
    let verdict = match input.subject_kind.as_deref() {
        Some(subject_kind) => {
            if subject_kind != "tenant" && input.subject_id.is_none() {
                return Err(invalid(
                    "subject_id",
                    "invalid_value",
                    "a source or evidence subject requires its id",
                ));
            }
            store::research_rights::evaluate_subject_use_tx(
                &mut *tx,
                ctx.tenant,
                subject_kind,
                input.subject_id,
                &snapshot,
                &check_action,
                &input.use_basis,
                &check,
            )
            .await
            .map_err(|error| rights_grant_error(error, action))?
        }
        None => {
            store::research_rights::evaluate_use(&snapshot, &check_action, &input.use_basis, &check)
        }
    };
    Ok(RightsCheckOut {
        allowed: verdict.allowed,
        reason: verdict.reason.map(str::to_owned),
        action: check_action,
        use_basis: verdict.use_basis,
        attribution_required: verdict.attribution_required,
        attribution: verdict.attribution,
        link_only: verdict.link_only,
    })
}

// ── R20-C — the analysis diagnostic decision (S3) ────────────────────────────────────────

/// `research.analysis_decide` input — record the human diagnostic decision on one analysis run.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AnalysisDecideIn {
    /// The analysis run diagnosed.
    pub run_id: Uuid,
    /// `unreviewed | accepted | rejected`.
    pub decision: String,
    /// Free-text note.
    #[serde(default)]
    pub note: Option<String>,
}

/// `research.analysis_decide` output — the recorded decision and the run's publishability.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct AnalysisDecideOut {
    /// Decision row id.
    pub id: Uuid,
    /// The analysis run diagnosed.
    pub run_id: Uuid,
    /// The decision recorded.
    pub decision: String,
    /// Free-text note.
    pub note: String,
    /// The person who recorded the decision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided_by: Option<Uuid>,
    /// When it was recorded.
    pub created_at: DateTime<Utc>,
    /// The run's `use_mode` (`exploratory | publication`).
    pub use_mode: String,
    /// Whether the run may now be compiled or published.
    pub publishable: bool,
}

/// Record the human diagnostic decision on one analysis run (`unreviewed | accepted |
/// rejected`; append-only, latest row wins, a rejected decision is terminal). An exploratory
/// run or a run whose decision is not accepted cannot be compiled or published (R20-C, S3).
#[crate::action(
    name = "research.analysis_decide",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_analysis_decide(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AnalysisDecideIn,
) -> Result<AnalysisDecideOut, ActionError> {
    let action = "research.analysis_decide";
    if ctx.actor_kind != "user" {
        return Err(ActionError::new(
            403,
            "diagnostic_requires_human",
            format!(
                "{action}: the diagnostic decision on an analysis run is a person's decision, not a {} principal's",
                ctx.actor_kind
            ),
        ));
    }
    let row = store::research_analysis::diagnostic_decision_record_tx(
        &mut *tx,
        ctx.tenant,
        input.run_id,
        &input.decision,
        input.note.as_deref().unwrap_or_default(),
        recorded_actor(ctx.actor_id),
    )
    .await
    .map_err(|error| analysis_error(error, action))?;
    let publishability =
        store::research_analysis::run_publishability_tx(&mut *tx, ctx.tenant, input.run_id)
            .await
            .map_err(|error| analysis_error(error, action))?;
    Ok(AnalysisDecideOut {
        id: row.id,
        run_id: row.run_id,
        decision: row.decision,
        note: row.note,
        decided_by: row.decided_by,
        created_at: row.created_at,
        use_mode: publishability.use_mode,
        publishable: publishability.publishable,
    })
}

// ── R20-D — withdraw and supersede a published output (S4) ───────────────────────────────

/// `research.output_withdraw` input — withdraw a published output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutputWithdrawIn {
    /// The published output to withdraw.
    pub output_id: Uuid,
    /// Why the output is withdrawn (recorded verbatim).
    #[serde(default)]
    pub reason: Option<String>,
}

/// `research.output_supersede` input — supersede a published output with a successor row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutputSupersedeIn {
    /// The published output being superseded.
    pub output_id: Uuid,
    /// The prepared or compiled successor output that replaces it.
    pub successor_id: Uuid,
    /// Why the output is superseded (recorded verbatim).
    #[serde(default)]
    pub reason: Option<String>,
}

/// `research.output_supersede` output — the superseded predecessor and the linked successor.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OutputSupersedeOut {
    /// The predecessor, now `superseded`.
    pub predecessor: OutputOut,
    /// The successor, now carrying `supersedes_id`.
    pub successor: OutputOut,
}

/// Withdraw a published output (`published -> withdrawn`, recording who and why). The state
/// moves only through this human action; a withdrawn output never moves again (R20-D, S4).
#[crate::action(
    name = "research.output_withdraw",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_output_withdraw(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OutputWithdrawIn,
) -> Result<OutputOut, ActionError> {
    let action = "research.output_withdraw";
    if ctx.actor_kind != "user" {
        return Err(ActionError::new(
            403,
            "output_withdrawal_requires_human",
            format!(
                "{action}: withdrawing a published output is a person's decision, not a {} principal's",
                ctx.actor_kind
            ),
        ));
    }
    let row = store::research_output::output_withdraw_tx(
        &mut *tx,
        ctx.tenant,
        input.output_id,
        recorded_actor(ctx.actor_id),
        input.reason.as_deref().unwrap_or_default(),
    )
    .await
    .map_err(|error| output_error(error, action))?;
    Ok(output_view(&row))
}

/// Supersede a published output with a successor row (`published -> superseded`, the successor
/// links back through `supersedes_id`, who and why recorded). The state moves only through
/// this human action (R20-D, S4).
#[crate::action(
    name = "research.output_supersede",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_output_supersede(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OutputSupersedeIn,
) -> Result<OutputSupersedeOut, ActionError> {
    let action = "research.output_supersede";
    if ctx.actor_kind != "user" {
        return Err(ActionError::new(
            403,
            "output_withdrawal_requires_human",
            format!(
                "{action}: superseding a published output is a person's decision, not a {} principal's",
                ctx.actor_kind
            ),
        ));
    }
    let (predecessor, successor) = store::research_output::output_supersede_tx(
        &mut *tx,
        ctx.tenant,
        input.output_id,
        input.successor_id,
        recorded_actor(ctx.actor_id),
        input.reason.as_deref().unwrap_or_default(),
    )
    .await
    .map_err(|error| output_error(error, action))?;
    Ok(OutputSupersedeOut {
        predecessor: output_view(&predecessor),
        successor: output_view(&successor),
    })
}

// ── R20-P — extraction acceptance and appraisal judgement gates ──────────────────────────

/// `research.extraction_accept` input — open the human-only gate to accept or reject one
/// extraction proposal.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExtractionAcceptIn {
    /// The extraction proposal to accept or reject.
    pub proposal_id: Uuid,
    /// `accepted | rejected`.
    pub decision: String,
    /// Free-text note recorded with the decision.
    #[serde(default)]
    pub note: Option<String>,
}

/// `research.appraisal_judge` input — open the human-only gate to judge one appraisal draft.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AppraisalJudgeIn {
    /// The appraisal draft to judge.
    pub draft_id: Uuid,
    /// `accepted | rejected`.
    pub decision: String,
    /// Free-text note recorded with the decision.
    #[serde(default)]
    pub note: Option<String>,
}

/// Open (or return the pending) human-only `research.extraction.accept` gate for one extraction
/// proposal. The gate's approval records the outcome; the seated approver is enforced when the
/// gate is decided (R20-P).
#[crate::action(
    name = "research.extraction_accept",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_extraction_accept(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ExtractionAcceptIn,
) -> Result<GateOut, ActionError> {
    let action = "research.extraction_accept";
    let decision = input.decision.trim();
    if !ACCEPTANCE_DECISIONS.contains(&decision) {
        return Err(invalid(
            "decision",
            "invalid_value",
            "decision is accepted or rejected",
        ));
    }
    let proposal = store::research_tooling::extraction_proposal_get_tx(
        &mut *tx,
        ctx.tenant,
        input.proposal_id,
    )
    .await
    .map_err(|error| tooling_error(error, action))?;
    let target = format!("{EXTRACTION_TARGET_PREFIX}{}", proposal.id);
    let meta = json!({
        "target": target,
        "description": format!(
            "Extraction acceptance ({decision}) for proposal {} (schema {})",
            proposal.id, proposal.schema_key
        ),
        "proposal_id": proposal.id,
        "decision": decision,
        "note": input.note.unwrap_or_default(),
    });
    open_research_gate_tx(
        &mut *tx,
        &ctx,
        GATE_EXTRACTION_ACCEPT,
        target,
        Some(proposal.project_id),
        meta,
        action,
    )
    .await
}

/// Open (or return the pending) human-only `research.appraisal.judge` gate for one appraisal
/// draft. The gate's approval records the judgement; the seated approver is enforced when the
/// gate is decided (R20-P).
#[crate::action(
    name = "research.appraisal_judge",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_appraisal_judge(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: AppraisalJudgeIn,
) -> Result<GateOut, ActionError> {
    let action = "research.appraisal_judge";
    let decision = input.decision.trim();
    if !ACCEPTANCE_DECISIONS.contains(&decision) {
        return Err(invalid(
            "decision",
            "invalid_value",
            "decision is accepted or rejected",
        ));
    }
    let draft =
        store::research_tooling::appraisal_draft_get_tx(&mut *tx, ctx.tenant, input.draft_id)
            .await
            .map_err(|error| tooling_error(error, action))?;
    let target = format!("{APPRAISAL_TARGET_PREFIX}{}", draft.id);
    let meta = json!({
        "target": target,
        "description": format!(
            "Appraisal judgement ({decision}) for draft {} ({})",
            draft.id, draft.framework
        ),
        "draft_id": draft.id,
        "decision": decision,
        "note": input.note.unwrap_or_default(),
    });
    open_research_gate_tx(
        &mut *tx,
        &ctx,
        GATE_APPRAISAL_JUDGE,
        target,
        Some(draft.project_id),
        meta,
        action,
    )
    .await
}

// ── R20-Q — contradiction reporting and Chain-of-Verification ─────────────────────────────

/// `research.contradictions` input — report the conflicting claim pairs of one protocol
/// version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ContradictionsIn {
    /// The protocol version whose accepted claims are compared.
    pub protocol_version_id: Uuid,
    /// Maximum pairs returned (default 50, at most 200).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// One reported contradiction between two accepted claims.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContradictionPairOut {
    /// The evidence row both claims cite.
    pub evidence_id: Uuid,
    /// The claim whose evidence link supports the row.
    pub supporting_claim_id: Uuid,
    /// The claim whose evidence link refutes the row.
    pub refuting_claim_id: Uuid,
    /// The supporting claim's statement.
    pub supporting_statement: String,
    /// The refuting claim's statement.
    pub refuting_statement: String,
    /// The supporting claim's content hash.
    pub supporting_hash: String,
    /// The refuting claim's content hash.
    pub refuting_hash: String,
}

/// `research.contradictions` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ContradictionsOut {
    /// The conflicting claim pairs, ordered by evidence id then claim ids.
    pub pairs: Vec<ContradictionPairOut>,
}

/// Report the accepted claims that support and refute the same evidence row (R20-Q, S17).
#[crate::action(
    name = "research.contradictions",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_contradictions(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ContradictionsIn,
) -> Result<ContradictionsOut, ActionError> {
    let action = "research.contradictions";
    let limit = input.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    let version_exists: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM research_protocol_version WHERE tenant_id = $1 AND id = $2",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(input.protocol_version_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    if version_exists.is_none() {
        return Err(ActionError::resource_not_found(
            "such research protocol version",
        ));
    }
    let pairs = store::research_claim::contradictions_tx(
        &mut *tx,
        ctx.tenant,
        input.protocol_version_id,
        limit,
    )
    .await
    .map_err(|error| claim_error(error, action))?;
    Ok(ContradictionsOut {
        pairs: pairs
            .into_iter()
            .map(|pair| ContradictionPairOut {
                evidence_id: pair.evidence_id,
                supporting_claim_id: pair.supporting_claim_id,
                refuting_claim_id: pair.refuting_claim_id,
                supporting_statement: pair.supporting_statement,
                refuting_statement: pair.refuting_statement,
                supporting_hash: pair.supporting_hash,
                refuting_hash: pair.refuting_hash,
            })
            .collect(),
    })
}

/// `research.verification_run` input — record one Chain-of-Verification pass.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct VerificationRunIn {
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the pass belongs to.
    pub protocol_version_id: Uuid,
    /// `[{question, answer, locators}]` (at least one item, at most 200).
    pub items: Value,
    /// The evidence ids the pass read (at most 500; duplicates collapse).
    #[serde(default)]
    pub evidence_ids: Vec<Uuid>,
}

/// `research.verification_run` output — the recorded pass with its pinned evidence set hash.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct VerificationRunOut {
    /// Run id.
    pub run_id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the pass belongs to.
    pub protocol_version_id: Uuid,
    /// `[{question, answer, locators}]`.
    pub items: Value,
    /// The pinned evidence ids (sorted, deduplicated).
    pub evidence_ids: Vec<Uuid>,
    /// The canonical hash of the pinned evidence set.
    pub evidence_set_hash: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// Record a Chain-of-Verification pass: questions, answers and locators over a hash-pinned
/// evidence set (R20-Q, S17).
#[crate::action(
    name = "research.verification_run",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_verification_run(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: VerificationRunIn,
) -> Result<VerificationRunOut, ActionError> {
    let action = "research.verification_run";
    let row = store::research_claim::verification_run_create_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_claim::NewVerificationRun {
            project_id: input.project_id,
            protocol_version_id: input.protocol_version_id,
            items: input.items,
            evidence_ids: input.evidence_ids,
            created_by_kind: proposed_kind(&ctx.actor_kind),
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| claim_error(error, action))?;
    Ok(VerificationRunOut {
        run_id: row.id,
        project_id: row.project_id,
        protocol_version_id: row.protocol_version_id,
        items: row.items,
        evidence_ids: row.evidence_ids,
        evidence_set_hash: row.evidence_set_hash,
        created_at: row.created_at,
    })
}

// ── R20-R — the released canonical-hash profile ──────────────────────────────────────────

/// `research.hash_profile_get` input (no arguments).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HashProfileGetIn {}

/// One conformance fixture of the canonical-hash profile.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HashFixtureOut {
    /// Fixture name.
    pub name: String,
    /// The exact canonical JSON of the fixture value.
    pub canonical: String,
    /// The SHA-256 of the canonical JSON.
    pub sha256: String,
}

/// `research.hash_profile_get` output — the released canonical JSON/hash profile.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HashProfileGetOut {
    /// The profile id (`conveyor.research.canonical_hash`).
    pub id: String,
    /// The profile version.
    pub version: u32,
    /// The digest algorithm (`sha256`).
    pub algorithm: String,
    /// The canonicalisation the profile pins.
    pub canonicalisation: String,
    /// What the profile is pinned in.
    pub pins: Vec<String>,
    /// The canonical hash of the profile definition itself.
    pub profile_hash: String,
    /// The conformance fixtures.
    pub fixtures: Vec<HashFixtureOut>,
}

/// Read the released canonical-hash profile: identity, version, canonicalisation, pins and
/// conformance fixtures (R20-R, `@verify=R20.18`).
#[crate::action(
    name = "research.hash_profile_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_hash_profile_get(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    _input: HashProfileGetIn,
) -> Result<HashProfileGetOut, ActionError> {
    let fixtures = store::research_hash_profile::fixtures()
        .into_iter()
        .map(|fixture| HashFixtureOut {
            name: fixture.name.to_owned(),
            canonical: fixture.canonical.to_owned(),
            sha256: fixture.sha256.to_owned(),
        })
        .collect();
    Ok(HashProfileGetOut {
        id: store::research_hash_profile::PROFILE_ID.to_owned(),
        version: store::research_hash_profile::PROFILE_VERSION,
        algorithm: store::research_hash_profile::HASH_ALGORITHM.to_owned(),
        canonicalisation: store::research_hash_profile::CANONICALISATION.to_owned(),
        pins: store::research_hash_profile::PROFILE_PINS
            .iter()
            .map(|pin| (*pin).to_owned())
            .collect(),
        profile_hash: store::research_hash_profile::profile_hash(),
        fixtures,
    })
}

/// `research.hash_profile_verify` input — verify a value under the released hash profile.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HashProfileVerifyIn {
    /// The value to canonicalise and hash.
    pub value: Value,
    /// The profile id to verify against (default the released profile).
    #[serde(default)]
    pub profile_id: Option<String>,
    /// The profile version to verify against (default the released version).
    #[serde(default)]
    pub profile_version: Option<u32>,
    /// The expected hash to compare against, when any.
    #[serde(default)]
    pub expected_hash: Option<String>,
}

/// `research.hash_profile_verify` output — the verified hash and conformance result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct HashProfileVerifyOut {
    /// The profile id verified against.
    pub profile_id: String,
    /// The profile version verified against.
    pub profile_version: u32,
    /// The SHA-256 of the canonical JSON of the value.
    pub sha256: String,
    /// The expected hash supplied, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_hash: Option<String>,
    /// Whether the computed hash equals the expected hash (true when none was supplied).
    pub matches: bool,
    /// The conformance fixtures checked.
    pub conformance_fixtures: usize,
    /// True when the profile is known, the fixtures pass and the hash matches.
    pub verified: bool,
}

/// Verify a value under the released canonical-hash profile: the named profile id/version must
/// be the released one, the conformance fixtures must pass, and the recomputed SHA-256 must
/// equal `expected_hash` when supplied (R20-R, `@verify=R20.18`).
#[crate::action(
    name = "research.hash_profile_verify",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_hash_profile_verify(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: HashProfileVerifyIn,
) -> Result<HashProfileVerifyOut, ActionError> {
    let profile_id = input
        .profile_id
        .unwrap_or_else(|| store::research_hash_profile::PROFILE_ID.to_owned());
    let profile_version = input
        .profile_version
        .unwrap_or(store::research_hash_profile::PROFILE_VERSION);
    let verification = store::research_hash_profile::verify(
        &input.value,
        &profile_id,
        profile_version,
        input.expected_hash.as_deref(),
    )
    .map_err(|detail| invalid("profile", "invalid_value", detail))?;
    Ok(HashProfileVerifyOut {
        profile_id: verification.profile_id,
        profile_version: verification.profile_version,
        sha256: verification.sha256,
        expected_hash: verification.expected_hash,
        matches: verification.matches,
        conformance_fixtures: verification.conformance_fixtures,
        verified: verification.verified,
    })
}

// ── R20-M — field-level provenance and typed absence/completeness claims ──────────────────

/// `research.provenance_set` input — record where one field of an observation, claim or
/// evidence row came from (`R20-M`, S13).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProvenanceSetIn {
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the provenance is recorded under.
    pub protocol_version_id: Uuid,
    /// `observation | claim | evidence`.
    pub target_kind: String,
    /// The target row id.
    pub target_id: Uuid,
    /// The JSON pointer of the field (RFC 6901; empty for the whole record).
    #[serde(default)]
    pub field_path: Option<String>,
    /// `present | absent`.
    pub presence: String,
    /// The typed absence reason, required iff `presence = absent`.
    #[serde(default)]
    pub absence_reason: Option<String>,
    /// `complete | partial | unknown` (default `unknown`).
    #[serde(default)]
    pub completeness: Option<String>,
    /// The evidence row supporting the field or its absence, when named.
    #[serde(default)]
    pub evidence_id: Option<Uuid>,
    /// The locator inside the evidence (a JSON object, default `{}`).
    #[serde(default)]
    pub locator: Option<Value>,
    /// Free note.
    #[serde(default)]
    pub note: Option<String>,
}

/// One field-provenance row as the actions return it (`R20-M`).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct FieldProvenanceOut {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the provenance was recorded under.
    pub protocol_version_id: Uuid,
    /// `observation | claim | evidence`.
    pub target_kind: String,
    /// The target row id.
    pub target_id: Uuid,
    /// The JSON pointer of the field.
    pub field_path: String,
    /// `present | absent`.
    pub presence: String,
    /// The typed absence reason, when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub absence_reason: Option<String>,
    /// `complete | partial | unknown`.
    pub completeness: String,
    /// The supporting evidence row, when named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_id: Option<Uuid>,
    /// The locator inside the evidence.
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

fn field_provenance_view(
    row: &store::research_evidence::ResearchFieldProvenanceRow,
) -> FieldProvenanceOut {
    FieldProvenanceOut {
        id: row.id,
        project_id: row.project_id,
        protocol_version_id: row.protocol_version_id,
        target_kind: row.target_kind.clone(),
        target_id: row.target_id,
        field_path: row.field_path.clone(),
        presence: row.presence.clone(),
        absence_reason: row.absence_reason.clone(),
        completeness: row.completeness.clone(),
        evidence_id: row.evidence_id,
        locator: row.locator.clone(),
        note: row.note.clone(),
        created_by: row.created_by,
        created_by_kind: row.created_by_kind.clone(),
        created_at: row.created_at,
    }
}

/// Record one field-provenance row: the JSON pointer, its presence or typed absence, the
/// completeness claim and the supporting evidence/locator (`R20-M`, `@verify=R20.13`).
#[crate::action(
    name = "research.provenance_set",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_provenance_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProvenanceSetIn,
) -> Result<HandlerOutput<FieldProvenanceOut>, ActionError> {
    let action = "research.provenance_set";
    let completeness = input
        .completeness
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("unknown")
        .to_owned();
    if !store::research_evidence::COMPLETENESS_CLAIMS.contains(&completeness.as_str()) {
        return Err(invalid(
            "completeness",
            "invalid_value",
            format!(
                "completeness is one of {}",
                store::research_evidence::COMPLETENESS_CLAIMS.join(", ")
            ),
        ));
    }
    let locator = input.locator.unwrap_or_else(|| json!({}));
    if !locator.is_object() {
        return Err(invalid(
            "locator",
            "invalid_value",
            "locator must be a JSON object",
        ));
    }
    let row = store::research_evidence::field_provenance_set_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_evidence::NewFieldProvenance {
            project_id: input.project_id,
            protocol_version_id: input.protocol_version_id,
            target_kind: input.target_kind.trim().to_owned(),
            target_id: input.target_id,
            field_path: input.field_path.unwrap_or_default().trim().to_owned(),
            presence: input.presence.trim().to_owned(),
            absence_reason: input
                .absence_reason
                .as_deref()
                .map(str::trim)
                .filter(|reason| !reason.is_empty())
                .map(str::to_owned),
            completeness,
            evidence_id: input.evidence_id,
            locator,
            note: input.note.unwrap_or_default(),
            created_by: recorded_actor(ctx.actor_id),
            created_by_kind: proposed_kind(&ctx.actor_kind),
        },
    )
    .await
    .map_err(|error| evidence_error(error, action))?;
    Ok(HandlerOutput::created(field_provenance_view(&row)))
}

/// `research.provenance_get` input — read one provenance row by id or the rows of one target.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProvenanceGetIn {
    /// One provenance row id, when reading a single row.
    #[serde(default)]
    pub provenance_id: Option<Uuid>,
    /// `observation | claim | evidence` (required unless `provenance_id` is given).
    #[serde(default)]
    pub target_kind: Option<String>,
    /// The target row id (required unless `provenance_id` is given).
    #[serde(default)]
    pub target_id: Option<Uuid>,
    /// Narrow the target's rows to one JSON pointer.
    #[serde(default)]
    pub field_path: Option<String>,
    /// Maximum rows (1–200, default 50).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.provenance_get` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProvenanceGetOut {
    /// The matching field-provenance rows, newest first.
    pub rows: Vec<FieldProvenanceOut>,
}

/// Read field-provenance rows: one row by id, or the rows of one target (`R20-M`,
/// `@verify=R20.13`).
#[crate::action(
    name = "research.provenance_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_provenance_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProvenanceGetIn,
) -> Result<ProvenanceGetOut, ActionError> {
    let action = "research.provenance_get";
    if let Some(provenance_id) = input.provenance_id {
        if input.target_kind.is_some() || input.target_id.is_some() {
            return Err(invalid(
                "provenance_id",
                "invalid_value",
                "supply provenance_id or a target (target_kind and target_id), not both",
            ));
        }
        let row =
            store::research_evidence::field_provenance_get_tx(&mut *tx, ctx.tenant, provenance_id)
                .await
                .map_err(|error| evidence_error(error, action))?
                .ok_or_else(|| ActionError::resource_not_found("such field provenance row"))?;
        return Ok(ProvenanceGetOut {
            rows: vec![field_provenance_view(&row)],
        });
    }
    let (Some(target_kind), Some(target_id)) = (input.target_kind, input.target_id) else {
        return Err(invalid(
            "target_id",
            "required",
            "supply provenance_id or both target_kind and target_id",
        ));
    };
    let limit = input.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    let rows = store::research_evidence::field_provenance_list_tx(
        &mut *tx,
        ctx.tenant,
        target_kind.trim(),
        target_id,
        input.field_path.as_deref().map(str::trim),
        limit,
    )
    .await
    .map_err(|error| evidence_error(error, action))?;
    Ok(ProvenanceGetOut {
        rows: rows.iter().map(field_provenance_view).collect(),
    })
}

// ── R20-G — ResearchObject study grouping ────────────────────────────────────────────────

/// `research.object_create` input — create one study grouping (`R20-G`, S7).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObjectCreateIn {
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version of the project's protocol.
    pub protocol_version_id: Uuid,
    /// The study title.
    pub title: String,
    /// Free description.
    #[serde(default)]
    pub description: Option<String>,
    /// Free metadata (a JSON object).
    #[serde(default)]
    pub meta: Option<Value>,
}

/// One member of a research object.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ObjectMemberOut {
    /// Row id.
    pub id: Uuid,
    /// The object the member belongs to.
    pub object_id: Uuid,
    /// `primary | included`.
    pub role: String,
    /// The member document, when the member is a document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// The member bibliographic source, when the member is a source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub research_source_id: Option<Uuid>,
    /// The member evidence row, when the member is an evidence row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_id: Option<Uuid>,
    /// Free note.
    pub note: String,
    /// Who added the member.
    pub created_by: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// One research object with its members, as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ObjectOut {
    /// Row id.
    pub id: Uuid,
    /// The owning project.
    pub project_id: Uuid,
    /// The protocol version the grouping is anchored to.
    pub protocol_version_id: Uuid,
    /// The study title.
    pub title: String,
    /// Free description.
    pub description: String,
    /// Free metadata (a JSON object).
    pub meta: Value,
    /// Who created it.
    pub created_by: Option<Uuid>,
    /// `user | agent | service`.
    pub created_by_kind: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// The members (primary first).
    pub members: Vec<ObjectMemberOut>,
}

/// `research.object_create` output — the created research object.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ObjectCreateOut {
    /// The created research object.
    pub object: ObjectOut,
}

/// `research.object_add` input — add one cited report to a study grouping.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObjectAddIn {
    /// The research object.
    pub object_id: Uuid,
    /// `primary | included` (included-only membership).
    pub role: String,
    /// The member document, when the member is a document.
    #[serde(default)]
    pub document_id: Option<Uuid>,
    /// The member bibliographic source, when the member is a source.
    #[serde(default)]
    pub research_source_id: Option<Uuid>,
    /// The member evidence row, when the member is an evidence row.
    #[serde(default)]
    pub evidence_id: Option<Uuid>,
    /// Free note.
    #[serde(default)]
    pub note: Option<String>,
}

/// `research.object_add` output — the added member.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ObjectAddOut {
    /// The added member.
    pub member: ObjectMemberOut,
}

/// `research.object_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObjectGetIn {
    /// The research object to read.
    pub object_id: Uuid,
}

/// `research.object_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ObjectListIn {
    /// Narrow to one project.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// Maximum objects (1–200, default 50).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// `research.object_list` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ObjectListOut {
    /// The matching research objects, newest first.
    pub objects: Vec<ObjectOut>,
}

fn object_member_view(row: &store::research_object::ResearchObjectMemberRow) -> ObjectMemberOut {
    ObjectMemberOut {
        id: row.id,
        object_id: row.object_id,
        role: row.role.clone(),
        document_id: row.document_id,
        research_source_id: row.research_source_id,
        evidence_id: row.evidence_id,
        note: row.note.clone(),
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

fn object_view(row: &store::research_object::ResearchObjectViewRow) -> ObjectOut {
    let members: Vec<ObjectMemberOut> =
        serde_json::from_value(row.members.clone()).unwrap_or_default();
    ObjectOut {
        id: row.id,
        project_id: row.project_id,
        protocol_version_id: row.protocol_version_id,
        title: row.title.clone(),
        description: row.description.clone(),
        meta: row.meta.clone(),
        created_by: row.created_by,
        created_by_kind: row.created_by_kind.clone(),
        created_at: row.created_at,
        members,
    }
}

fn object_error(
    error: store::research_object::ResearchObjectStoreError,
    action: &str,
) -> ActionError {
    use store::research_object::ResearchObjectStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound(what) => ActionError::resource_not_found(&format!("such {what}")),
        E::Invalid(detail) => invalid("object", "invalid_value", detail),
        E::PrimaryExists => ActionError::new(
            409,
            "object_primary_exists",
            "the research object already has its primary report",
        ),
        E::MemberExists => ActionError::new(
            409,
            "object_member_exists",
            "the report is already a member of the research object",
        ),
    }
}

/// Create one `ResearchObject` study grouping (`R20-G`, `@verify=R20.7`).
#[crate::action(
    name = "research.object_create",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_object_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ObjectCreateIn,
) -> Result<HandlerOutput<ObjectCreateOut>, ActionError> {
    let action = "research.object_create";
    let meta = json_object_or_empty(input.meta, "meta")?;
    let row = store::research_object::object_create_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_object::NewResearchObject {
            project_id: input.project_id,
            protocol_version_id: input.protocol_version_id,
            title: input.title,
            description: input.description.unwrap_or_default(),
            meta,
            created_by: recorded_actor(ctx.actor_id),
            created_by_kind: proposed_kind(&ctx.actor_kind),
        },
    )
    .await
    .map_err(|error| object_error(error, action))?;
    let members: Vec<ObjectMemberOut> = Vec::new();
    Ok(HandlerOutput::created(ObjectCreateOut {
        object: ObjectOut {
            id: row.id,
            project_id: row.project_id,
            protocol_version_id: row.protocol_version_id,
            title: row.title,
            description: row.description,
            meta: row.meta,
            created_by: row.created_by,
            created_by_kind: row.created_by_kind,
            created_at: row.created_at,
            members,
        },
    }))
}

/// Add one cited report (document, source or evidence row) to a `ResearchObject` (`R20-G`,
/// `@verify=R20.7`).
#[crate::action(
    name = "research.object_add",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_object_add(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ObjectAddIn,
) -> Result<HandlerOutput<ObjectAddOut>, ActionError> {
    let action = "research.object_add";
    let row = store::research_object::object_add_member_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_object::NewObjectMember {
            object_id: input.object_id,
            role: input.role.trim().to_owned(),
            document_id: input.document_id,
            research_source_id: input.research_source_id,
            evidence_id: input.evidence_id,
            note: input.note.unwrap_or_default(),
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| object_error(error, action))?;
    Ok(HandlerOutput::created(ObjectAddOut {
        member: object_member_view(&row),
    }))
}

/// Read one `ResearchObject` with its members (`R20-G`, `@verify=R20.7`).
#[crate::action(
    name = "research.object_get",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_object_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ObjectGetIn,
) -> Result<ObjectOut, ActionError> {
    let action = "research.object_get";
    let row = store::research_object::object_get_tx(&mut *tx, ctx.tenant, input.object_id)
        .await
        .map_err(|error| object_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such research object"))?;
    Ok(object_view(&row))
}

/// List the tenant's `ResearchObject` study groupings (`R20-G`, `@verify=R20.7`).
#[crate::action(
    name = "research.object_list",
    version = 1,
    kind = "internal",
    scopes = ["research:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_object_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ObjectListIn,
) -> Result<ObjectListOut, ActionError> {
    let action = "research.object_list";
    let limit = input.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(invalid(
            "limit",
            "invalid_value",
            "limit is between 1 and 200",
        ));
    }
    let rows =
        store::research_object::object_list_tx(&mut *tx, ctx.tenant, input.project_id, limit)
            .await
            .map_err(|error| object_error(error, action))?;
    Ok(ObjectListOut {
        objects: rows.iter().map(object_view).collect(),
    })
}

// ── R20-K — source surveillance check ─────────────────────────────────────────────────────

/// `research.surveillance_check` input — record one surveillance observation of a source
/// (`R20-K`, S11). The check reports change and never auto-withdraws on a 404.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SurveillanceCheckIn {
    /// The surveillance-checked research source.
    pub research_source_id: Uuid,
    /// `unchanged | changed | gone | unreachable`.
    pub outcome: String,
    /// The HTTP status seen (for example 404 for a gone source), when a request was made.
    #[serde(default)]
    pub http_status: Option<i32>,
    /// The ETag seen, when any.
    #[serde(default)]
    pub etag: Option<String>,
    /// The Last-Modified value seen, when any.
    #[serde(default)]
    pub last_modified: Option<String>,
    /// The content hash seen (lowercase sha256), when computed.
    #[serde(default)]
    pub content_hash: Option<String>,
    /// Free detail.
    #[serde(default)]
    pub detail: Option<String>,
}

/// `research.surveillance_check` output — the recorded check. `withdrawn` is always `false`:
/// the check reports change and never auto-withdraws the source or its evidence.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct SurveillanceCheckOut {
    /// Row id.
    pub id: Uuid,
    /// The surveillance-checked research source.
    pub research_source_id: Uuid,
    /// `unchanged | changed | gone | unreachable`.
    pub outcome: String,
    /// Whether the check detected a change.
    pub change_detected: bool,
    /// Always `false`: the check never auto-withdraws (a withdrawal is a separate human act).
    pub withdrawn: bool,
    /// The HTTP status seen, when a request was made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub http_status: Option<i32>,
    /// The ETag seen, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    /// The Last-Modified value seen, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<String>,
    /// The content hash seen, when computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_hash: Option<String>,
    /// The latest content hash of the same source recorded before this check, when any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_hash: Option<String>,
    /// Free detail.
    pub detail: String,
    /// When the check ran.
    pub checked_at: DateTime<Utc>,
}

/// Record one surveillance check on a registered source: the outcome and any detected change
/// are reported as an append-only fact and the source is never auto-withdrawn — a `gone` (404)
/// or `unreachable` outcome reports the change only (`R20-K`, `@verify=R20.11`).
#[crate::action(
    name = "research.surveillance_check",
    version = 1,
    kind = "internal",
    scopes = ["research:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn research_surveillance_check(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SurveillanceCheckIn,
) -> Result<HandlerOutput<SurveillanceCheckOut>, ActionError> {
    let action = "research.surveillance_check";
    let outcome = input.outcome.trim();
    if !store::research_source::SURVEILLANCE_OUTCOMES.contains(&outcome) {
        return Err(invalid(
            "outcome",
            "invalid_value",
            format!(
                "outcome is one of {}",
                store::research_source::SURVEILLANCE_OUTCOMES.join(", ")
            ),
        ));
    }
    let row = store::research_source::surveillance_check_record_tx(
        &mut *tx,
        ctx.tenant,
        &store::research_source::NewSurveillanceCheck {
            research_source_id: input.research_source_id,
            outcome: outcome.to_owned(),
            http_status: input.http_status,
            etag: input.etag,
            last_modified: input.last_modified,
            content_hash: input.content_hash,
            detail: input.detail.unwrap_or_default(),
            checked_by: recorded_actor(ctx.actor_id),
            checked_by_kind: proposed_kind(&ctx.actor_kind),
        },
    )
    .await
    .map_err(|error| source_error(error, action))?;
    Ok(HandlerOutput::created(SurveillanceCheckOut {
        id: row.id,
        research_source_id: row.research_source_id,
        outcome: row.outcome,
        change_detected: row.change_detected,
        withdrawn: false,
        http_status: row.http_status,
        etag: row.etag,
        last_modified: row.last_modified,
        content_hash: row.content_hash,
        previous_hash: row.previous_hash,
        detail: row.detail,
        checked_at: row.checked_at,
    }))
}
