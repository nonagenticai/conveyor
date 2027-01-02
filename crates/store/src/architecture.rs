//! The TOGAF ADM store: the artefact repository, the tailored profile, the board, the four
//! contract kinds, the phase gates, compliance reviews and waivers, maturity and skills
//! (SPEC_V2 §8.1, §10.3, D63; T9, issue #81).
//!
//! The rules this module enforces, not merely stores:
//!
//! - an approved artefact is immutable: an update is refused and a supersede writes a new
//!   version that cites the old one, so the approved body never changes;
//! - only a board-adopted profile governs a phase advance, and its requirement sets are read
//!   together with the standard's `artifact_type.mandatory` rows: an absent, empty or malformed
//!   set refuses the gate rather than satisfying it;
//! - a phase advances only when every mandatory artefact is approved, the phase's contract is
//!   live, every earlier phase is accepted, Phase G carries the delivery contract and its
//!   compliance review (with a waiver when the verdict is non-conformant), and (for H) exactly
//!   one typed outcome is recorded — and a refusal writes nothing;
//! - one compliance level per delivery contract: a second level is a conflict, not an edit;
//! - a waiver without an accepting owner or a reassessment date is refused;
//! - a maturity assessment covers all nine dimensions, a skills assessment all seven
//!   categories, each exactly once.

use crate::artifact_type_extent::validate_chart_extent;
use crate::trace_link::{NewTraceLink, TraceLinkStoreError, insert_trace_link_if_absent_tx};
use chrono::{DateTime, NaiveDate, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::architecture as vocab;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// Why an architecture write or read failed.
#[derive(Debug, thiserror::Error)]
pub enum ArchitectureStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The row moved underneath the caller.
    #[error("the {0} moved; the caller's version is stale")]
    Stale(&'static str),
    /// A rule of the capability refused the write.
    #[error(transparent)]
    Illegal(#[from] ArchitectureRule),
    /// A uniqueness rule refused the write.
    #[error("the {what} conflicts: {why}")]
    Conflict {
        /// The row kind.
        what: &'static str,
        /// Why.
        why: &'static str,
    },
    /// A meeting the board sitting delegates to refused the write.
    #[error(transparent)]
    Meeting(#[from] crate::meetings::MeetingStoreError),
}

/// The capability's refusal vocabulary.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ArchitectureRule {
    /// An approved artefact cannot be edited; supersede it instead.
    #[error("an approved artefact is immutable; supersede it with a new version")]
    ApprovedImmutable,
    /// An artefact cannot be approved without the metadata and content its kind requires.
    #[error("the {kind} artefact is incomplete: missing {missing}")]
    ArtifactIncomplete {
        /// `catalog`, `matrix`, `diagram` or `principles_catalog`.
        kind: String,
        /// The missing field(s).
        missing: String,
    },
    /// A phase is missing a mandatory approved artefact.
    #[error("the phase is missing the mandatory approved artefact {0:?}")]
    MissingMandatory(String),
    /// The phase's contract is not live.
    #[error("the phase's contract {0:?} is not live")]
    ContractNotLive(String),
    /// The project has no live governing contract at its design gate.
    #[error("the delivery project has no live architecture contract")]
    DesignContractMissing,
    /// The project has no live Statement of Intent at its Phase-G gate.
    #[error("the delivery project has no live statement_of_intent contract for Phase G")]
    StatementOfIntentMissing,
    /// The phase is not the next one.
    #[error("phase {requested:?} cannot follow {current:?}")]
    PhaseOutOfOrder {
        /// The phase the project is on.
        current: String,
        /// The requested phase.
        requested: String,
    },
    /// A phase-H review has no typed outcome.
    #[error("the phase-H review has no recorded change or kata outcome")]
    OutcomeRequired,
    /// The phase-H outcome is not recorded on the project's live delivery contract.
    #[error("the phase-H outcome is not recorded on the project's live delivery contract")]
    OutcomeNotOnDeliveryContract,
    /// The outcome names a change that is not an approved change row of the project.
    #[error("the outcome's change {0} is not an approved change row of this project")]
    OutcomeNotApproved(Uuid),
    /// A phase-H outcome names exactly one change or kata, with only that kind's keys.
    #[error("the {kind} phase-H outcome may not carry {key:?}; it names exactly one outcome")]
    OutcomeShape {
        /// The declared kind.
        kind: String,
        /// The key that does not belong to it.
        key: String,
    },
    /// The project already records its one phase-H outcome.
    #[error("the project already records its one phase-H outcome")]
    OutcomeAlreadyRecorded,
    /// The score set is not the standard's full set.
    #[error("the {what} assessment is missing or repeats {value:?}")]
    AssessmentIncomplete {
        /// `maturity` or `skills`.
        what: &'static str,
        /// The missing or repeated key.
        value: String,
    },
    /// A score is outside 0–5.
    #[error("the score {0} is outside 0–5")]
    ScoreOutOfRange(i32),
    /// A skills assessment names no `job_key`; the position must be a `job_catalogue` row.
    #[error("the skills assessment needs a job_key naming a job_catalogue position")]
    SkillJobKeyRequired,
    /// The `job_key` is not a `job_catalogue` position in this tenant.
    #[error("the job_key {0:?} is not a job_catalogue position in this tenant")]
    SkillJobKeyUnknown(String),
    /// The recorded role does not match the catalogued position.
    #[error("the role {role:?} does not match the job_catalogue position {job_key:?} ({title:?})")]
    SkillRoleMismatch {
        /// The role the caller recorded.
        role: String,
        /// The catalogue job key it named.
        job_key: String,
        /// The catalogue job's title.
        title: String,
    },
    /// A duplicate maturity group is removed only against an identical retained group.
    #[error(
        "the maturity group is not a duplicate: it must carry all nine dimensions and share its \
         stage and every score with another group in this tenant"
    )]
    AssessmentNotDuplicate,
    /// A waiver has no owner or no reassessment date.
    #[error("a waiver needs an accepting owner and a reassessment date")]
    WaiverNeedsOwnerAndDate,
    /// The tenant has no ADM profile to gate against.
    #[error(
        "the tenant has no ADM profile for this key; tailor and adopt one before advancing a phase"
    )]
    NoProfile,
    /// The profile's requirement map is not the standard's shape.
    #[error("the ADM profile is invalid: {0}")]
    ProfileInvalid(String),
    /// Only a board-adopted profile governs a phase advance.
    #[error("the ADM profile is not board-adopted; adopt it before it governs a phase")]
    ProfileNotAdopted,
    /// Adoption cites no approved architecture-board decision about this profile.
    #[error("adoption needs an approved architecture-board decision that names this profile")]
    BoardDecisionRequired,
    /// An approved principles catalogue needs an approved architecture-board decision naming it.
    #[error("approval needs an approved architecture-board decision that names this artefact")]
    ArtifactBoardDecisionRequired,
    /// A phase advance needs an approved `architecture.phases_advance` gate for this project
    /// and phase.
    #[error(
        "a phase advance needs an approved approval at gate architecture.phases_advance for this project and phase"
    )]
    PhaseAdvanceApprovalRequired,
    /// Phase G's live delivery contract has no compliance review.
    #[error("Phase G needs a compliance review of the live delivery contract")]
    ComplianceReviewMissing,
    /// An artefact cannot be approved without its standard type.
    #[error("an artefact is approved only when it names its standard type")]
    ArtifactTypeRequired,
    /// A diagram's chart extent is invalid or attached to a non-diagram artifact type.
    #[error("{0}")]
    ChartExtentInvalid(String),
    /// A model-backed artefact names a model with no published revision in this tenant.
    #[error("the artefact's model {model} has no published revision in this tenant")]
    ArtifactModelUnpublished {
        /// The model id the artefact named.
        model: String,
    },
    /// A model-backed artefact names a graph hash that is not its model's published revision.
    #[error(
        "the artefact's meta.graph_hash {graph_hash:?} is not the model's published content_hash \
         {published_hash:?}"
    )]
    ArtifactModelStale {
        /// The hash the artefact named.
        graph_hash: String,
        /// The model's currently published `content_hash`.
        published_hash: String,
    },
    /// A model-backed artefact names a view that is not a view of its model in this tenant's
    /// published revision.
    #[error(
        "the artefact's view {view} is not a view of model {model} in this tenant's published \
         revision"
    )]
    ArtifactViewMismatch {
        /// The view id the artefact named.
        view: String,
        /// The model id the artefact named.
        model: String,
    },
    /// A mandatory approved artefact is bound to a model revision that is no longer published.
    #[error(
        "the approved artefact {artifact_id} is bound to model {model_id} at graph hash \
         {graph_hash:?}, which is no longer the published revision{current}"
    )]
    ArtifactModelSuperseded {
        /// The artefact that blocks the phase.
        artifact_id: Uuid,
        /// The model it binds.
        model_id: String,
        /// The graph hash recorded on the artefact.
        graph_hash: String,
        /// What the model's published revision is now, when it has one.
        current: String,
    },
    /// A contract cannot be approved without a declared enacting action.
    #[error(
        "a contract is approved only when it declares at least one architecture.* enacting action"
    )]
    EnactingActionRequired,
    /// The Phase-G review is non-conformant and no waiver covers it.
    #[error("a non-conformant Phase-G review needs an active, unexpired waiver")]
    ComplianceWaiverMissing,
    /// A kata outcome names neither a candidate nor an approved deferral.
    #[error("a kata outcome names its kata_candidate_id, or an approved deferral")]
    KataCandidateRequired,
    /// The named kata candidate is not a kata run of this project.
    #[error("the outcome's kata candidate {0} is not a kata.open run of this project")]
    KataCandidateNotFound(Uuid),
    /// The deferral's approval is not an approved decision about this project.
    #[error("the kata deferral {0} is not an approved decision of this project")]
    KataDeferralNotApproved(Uuid),
    /// An iteration kind outside `development | transition | governance` (0138).
    #[error("unknown architecture iteration kind {kind:?}")]
    IterationKindUnknown {
        /// The caller's value.
        kind: String,
    },
    /// An iteration ordinal below 1.
    #[error("an architecture iteration ordinal starts at 1")]
    IterationOrdinalInvalid,
    /// A contract request lacks required metadata (purpose, scope or review_date): refused 422.
    #[error("the contract request is missing {0}; purpose, scope and review_date are required")]
    ContractMetadataMissing(&'static str),
    /// A focus outside `core | light | informal` (0138).
    #[error("unknown architecture iteration focus {focus:?}")]
    FocusUnknown {
        /// The caller's value.
        focus: String,
    },
    /// A mandatory artefact type cannot be marked `informal`: the focus never weakens the gate.
    #[error("the mandatory artefact type {artifact_type:?} cannot be informal")]
    MandatoryFocusInformal {
        /// The artefact type's stable key.
        artifact_type: String,
    },
    /// A closed waiver cannot be renewed or closed again.
    #[error("the waiver is already closed")]
    WaiverClosed,
    /// A waiver reassessment date must be in the future.
    #[error("a waiver reassessment date must be in the future")]
    WaiverReassessmentNotFuture,
    /// A waiver close needs closure evidence.
    #[error("a closed waiver needs closure evidence")]
    WaiverClosureEvidenceRequired,
    /// Only the waiver's accepting owner may close or renew it.
    #[error("only the waiver's accepting owner may close or renew it")]
    WaiverOwnerRequired,
    /// The closer must be distinct from the review's reviewer who granted the waiver.
    #[error("the waiver close must be by an actor distinct from the review's reviewer")]
    WaiverCloserNotDistinct,
    /// A draft governance body is activated only by its own approved board decision.
    #[error(
        "a draft governance body is convened only by its own approved board decision; use architecture.board_decide"
    )]
    BodyActivationRequiresBoardDecision,
    /// A commissioned body's charter, members and decision limits are changed through the
    /// board's commissioning path, not a direct patch.
    #[error(
        "an active governance body's charter, members or decision limits are not editable through governance.bodies_update"
    )]
    ActiveBodyEditRefused,
    /// An artefact names a document that is not published, or a contract that is not approved.
    #[error(
        "the {kind} artefact names {source_kind} {id}, which is {state}; an artefact is approved only on a published document and an approved contract"
    )]
    ArtifactSourceUnpublished {
        /// The artefact kind.
        kind: String,
        /// `document` or `contract`.
        source_kind: &'static str,
        /// The named row.
        id: Uuid,
        /// The state the row is in.
        state: String,
    },
    /// A phase whose gate is satisfied has no accepted node yet.
    #[error("the phase {phase:?} node is {status}")]
    PhaseNotAccepted {
        /// The phase.
        phase: String,
        /// The node's status.
        status: String,
    },
    /// A maturity assessment rests on a phase the gate refuses.
    #[error(
        "the maturity assessment rests on phase {phase:?} of project {project_id}, which the phase gate refuses: {reason}"
    )]
    MaturityClaimRefused {
        /// The project.
        project_id: Uuid,
        /// The phase.
        phase: String,
        /// The gate's own refusal.
        reason: String,
    },
    /// The assessment's `evidence.rests_on` cannot be read.
    #[error("evidence.rests_on is a list of {{project_id, phase_code}}: {0}")]
    MaturityBasisInvalid(String),
    /// A Preliminary principles catalogue contradicts the PF-1 v5 snapshot.
    #[error("the principles catalogue contradicts the PF-1 v5 snapshot: {detail}")]
    PrinciplesCatalogMismatch {
        /// The named defect (keys, count or snapshot hash).
        detail: String,
    },
    /// A Preliminary phase advance is missing the principle derivation or realization evidence.
    #[error("the Preliminary principles evidence is missing {missing}")]
    PrinciplesEvidenceMissing {
        /// The missing mandatory evidence keys.
        missing: String,
    },
}

/// An artefact row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ArtifactRecord {
    /// Row id.
    pub id: Uuid,
    /// Owning project, if any.
    pub project_id: Option<Uuid>,
    /// The standard type, if any.
    pub artifact_type_id: Option<Uuid>,
    /// ADM phase.
    pub phase_code: String,
    /// Plateau.
    pub plateau: String,
    /// catalog | matrix | diagram | principles_catalog.
    pub artifact_kind: String,
    /// Title.
    pub title: String,
    /// draft | in_review | approved | superseded | archived.
    pub status: String,
    /// The artefact's own version (bumped by a supersede).
    pub artifact_version: i64,
    /// Author.
    pub author_id: Option<Uuid>,
    /// Authored at.
    pub authored_at: Option<DateTime<Utc>>,
    /// Reviewer.
    pub reviewer_id: Option<Uuid>,
    /// Reviewed at.
    pub reviewed_at: Option<DateTime<Utc>>,
    /// The related change initiative or project.
    pub change_initiative: String,
    /// Why it exists.
    pub purpose: String,
    /// Stakeholders.
    pub stakeholders: Value,
    /// Scope.
    pub scope: String,
    /// The published document.
    pub document_id: Option<Uuid>,
    /// The contract it sits under.
    pub contract_id: Option<Uuid>,
    /// The artefact this version supersedes.
    pub supersedes_id: Option<Uuid>,
    /// The artefact that supersedes this one.
    pub superseded_by_id: Option<Uuid>,
    /// Type-specific metadata (uid/name/use, axes, viewpoint).
    pub meta: Value,
    /// The If-Match version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// One catalog item or matrix cell.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct EntryRecord {
    /// Row id.
    pub id: Uuid,
    /// The artefact.
    pub artifact_id: Uuid,
    /// First axis.
    pub axis_a: String,
    /// Second axis (empty for a catalog).
    pub axis_b: String,
    /// The cell's value.
    pub value: Value,
    /// Display order.
    pub position: i32,
    /// The row version.
    pub version: i64,
}

/// One artefact-to-artefact edge.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ArtifactLinkRecord {
    /// Row id.
    pub id: Uuid,
    /// From.
    pub from_artifact_id: Uuid,
    /// To.
    pub to_artifact_id: Uuid,
    /// derivation | realization | reuse | dependency.
    pub kind: String,
    /// The row version.
    pub version: i64,
}

/// The seeded artefact standard's row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ArtifactTypeRecord {
    /// Row id.
    pub id: Uuid,
    /// Stable key.
    pub key: String,
    /// Display name.
    pub name: String,
    /// catalog | matrix | diagram | principles_catalog.
    pub artifact_kind: String,
    /// ADM phase.
    pub phase_code: String,
    /// Plateau.
    pub plateau: String,
    /// Whether the standard marks it mandatory.
    pub mandatory: bool,
    /// Display order.
    pub position: i32,
    /// TOGAF chart core/extension extent of a diagram; `None` for non-diagrams and for
    /// diagrams the committed TOGAF chart does not classify.
    pub chart_extent: Option<String>,
}

/// The tenant's tailored ADM.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ProfileRecord {
    /// Row id.
    pub id: Uuid,
    /// Stable key.
    pub key: String,
    /// Display name.
    pub name: String,
    /// The phase set.
    pub phase_set: Value,
    /// `phase → plateau → [artifact_type keys]`.
    pub artifact_requirements: Value,
    /// `phase → contract kind`.
    pub contract_kinds: Value,
    /// draft | adopted | retired.
    pub status: String,
    /// When adopted.
    pub adopted_at: Option<DateTime<Utc>>,
    /// The board decision.
    pub board_decision_id: Option<Uuid>,
    /// The If-Match version.
    pub version: i64,
}

/// A governance body.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct GovernanceBodyRecord {
    /// Row id.
    pub id: Uuid,
    /// architecture_board | design_board | other.
    pub kind: String,
    /// Stable key.
    pub key: String,
    /// Display name.
    pub name: String,
    /// The charter.
    pub charter: String,
    /// The commissioning authority.
    pub commissioning_authority: String,
    /// Decision limits.
    pub decision_limits: Value,
    /// Members.
    pub members: Value,
    /// The forum type this body's sittings use; NULL falls back to the body's own key.
    pub meeting_type_key: Option<String>,
    /// draft | active | retired.
    pub status: String,
    /// The If-Match version.
    pub version: i64,
}

/// An architecture contract.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ContractRecord {
    /// Row id.
    pub id: Uuid,
    /// The governing project.
    pub project_id: Uuid,
    /// The four kinds.
    pub kind: String,
    /// The ADM phase it closes.
    pub phase_code: String,
    /// Title.
    pub title: String,
    /// The contract body.
    pub body: Value,
    /// Why the contract exists; required on a new request.
    pub purpose: Option<String>,
    /// What the contract covers; required on a new request.
    pub scope: Option<String>,
    /// When the contract is reviewed; required on a new request.
    pub review_date: Option<NaiveDate>,
    /// The `architecture.*` actions the contract declares it enacts.
    pub enacting_actions: Vec<String>,
    /// Why a superseded contract has no successor, when it is terminal.
    pub terminal_reason: Option<String>,
    /// draft | live | superseded.
    pub status: String,
    /// The approving gate.
    pub approval_id: Option<Uuid>,
    /// Who approved it.
    pub approved_by: Option<Uuid>,
    /// When.
    pub approved_at: Option<DateTime<Utc>>,
    /// Who requested it; `None` on a contract that predates the column.
    pub requested_by: Option<Uuid>,
    /// Supersedes.
    pub supersedes_id: Option<Uuid>,
    /// Superseded by.
    pub superseded_by_id: Option<Uuid>,
    /// The If-Match version.
    pub version: i64,
}

/// One compliance review.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ReviewRecord {
    /// Row id.
    pub id: Uuid,
    /// The delivery project.
    pub project_id: Uuid,
    /// The governing contract.
    pub contract_id: Uuid,
    /// The one level.
    pub level: String,
    /// Findings.
    pub findings: Value,
    /// Evidence refs.
    pub evidence: Value,
    /// For phase H: `{ "kind": "change" | "kata", ... }`.
    pub outcome: Option<Value>,
    /// Who reviewed.
    pub reviewed_by: Uuid,
    /// When.
    pub reviewed_at: DateTime<Utc>,
    /// The If-Match version.
    pub version: i64,
}

/// A time-boxed accepted deviation.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct WaiverRecord {
    /// Row id.
    pub id: Uuid,
    /// The review it attaches to.
    pub review_id: Uuid,
    /// The accepting asset owner.
    pub owner_user_id: Uuid,
    /// Why.
    pub reason: String,
    /// Additional cost.
    pub cost_impact: String,
    /// Additional risk.
    pub risk_impact: String,
    /// The reassessment date.
    pub reassessment_at: DateTime<Utc>,
    /// active | expired | closed.
    pub status: String,
    /// The evidence recorded when the waiver was closed.
    pub closure_evidence: Option<Value>,
    /// Who closed the waiver.
    pub closed_by: Option<Uuid>,
    /// When the waiver was closed.
    pub closed_at: Option<DateTime<Utc>>,
    /// The If-Match version.
    pub version: i64,
}

/// The seeded runtime role that owns the maturity and skills assessments (#3154 P2).
pub const ASSESSMENT_OWNER_ROLE: &str = "architect";

/// One maturity dimension's score.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct MaturityRecord {
    /// Row id.
    pub id: Uuid,
    /// The assessment group.
    pub assessment_id: Uuid,
    /// The stage.
    pub stage: String,
    /// The dimension.
    pub dimension: String,
    /// 0–5.
    pub score: i32,
    /// When measured.
    pub assessed_at: DateTime<Utc>,
    /// Evidence.
    pub evidence: Value,
    /// The seeded runtime role that owns the assessment.
    pub owner_role: String,
}

/// One skills category's proficiency.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SkillRecord {
    /// Row id.
    pub id: Uuid,
    /// The assessment group.
    pub assessment_id: Uuid,
    /// The role.
    pub role: String,
    /// The job key.
    pub job_key: String,
    /// The category.
    pub category: String,
    /// 0–5.
    pub proficiency: i32,
    /// When measured.
    pub assessed_at: DateTime<Utc>,
    /// Evidence.
    pub evidence: Value,
    /// The seeded runtime role that owns the assessment.
    pub owner_role: String,
}

/// What a phase advance returns.
#[derive(Clone, Debug)]
pub struct PhaseAdvance {
    /// The phase that closed.
    pub closed_phase: String,
    /// The phase now open, if any.
    pub next_phase: Option<String>,
    /// The approved artefact ids the gate resolved.
    pub artifact_ids: Vec<Uuid>,
    /// The live contract that closed it, if one was required.
    pub contract_id: Option<Uuid>,
    /// The compliance review that evidenced the phase, for a review-gated phase (G/H).
    pub review_id: Option<Uuid>,
}

const ARTIFACT_COLUMNS: &str = "id, project_id, artifact_type_id, phase_code, plateau, \
    artifact_kind, title, status, artifact_version, author_id, authored_at, reviewer_id, \
    reviewed_at, change_initiative, purpose, stakeholders, scope, document_id, contract_id, \
    supersedes_id, superseded_by_id, meta, version, created_at, updated_at";
const ENTRY_COLUMNS: &str = "id, artifact_id, axis_a, axis_b, value, position, version";
const LINK_COLUMNS: &str = "id, from_artifact_id, to_artifact_id, kind, version";
const TYPE_COLUMNS: &str =
    "id, key, name, artifact_kind, phase_code, plateau, mandatory, position, chart_extent";
const PROFILE_COLUMNS: &str = "id, key, name, phase_set, artifact_requirements, contract_kinds, \
    status, adopted_at, board_decision_id, version";
const BODY_COLUMNS: &str = "id, kind, key, name, charter, commissioning_authority, \
    decision_limits, members, meeting_type_key, status, version";
const CONTRACT_COLUMNS: &str = "id, project_id, kind, phase_code, title, body, purpose, scope, \
    review_date, enacting_actions, terminal_reason, status, approval_id, approved_by, \
    approved_at, requested_by, supersedes_id, superseded_by_id, version";
const REVIEW_COLUMNS: &str = "id, project_id, contract_id, level, findings, evidence, outcome, \
    reviewed_by, reviewed_at, version";
const WAIVER_COLUMNS: &str = "id, review_id, owner_user_id, reason, cost_impact, risk_impact, \
    reassessment_at, status, closure_evidence, closed_by, closed_at, version";
const MATURITY_COLUMNS: &str = "id, assessment_id, stage, dimension, score, assessed_at, evidence, \
    owner_role";
const SKILL_COLUMNS: &str = "id, assessment_id, role, job_key, category, proficiency, \
    assessed_at, evidence, owner_role";

/// One entry supplied by a create/update.
#[derive(Clone, Debug)]
pub struct NewEntry {
    /// First axis.
    pub axis_a: String,
    /// Second axis (empty for a catalog).
    pub axis_b: String,
    /// The cell's value.
    pub value: Value,
    /// Display order.
    pub position: i32,
}

/// A new artefact.
#[derive(Clone, Debug)]
pub struct NewArtifact {
    /// The owning project.
    pub project_id: Option<Uuid>,
    /// The standard type.
    pub artifact_type_id: Option<Uuid>,
    /// ADM phase.
    pub phase_code: String,
    /// Plateau.
    pub plateau: String,
    /// catalog | matrix | diagram | principles_catalog.
    pub artifact_kind: String,
    /// Title.
    pub title: String,
    /// The related change initiative.
    pub change_initiative: Option<String>,
    /// Why it exists.
    pub purpose: Option<String>,
    /// Stakeholders.
    pub stakeholders: Option<Value>,
    /// Scope.
    pub scope: Option<String>,
    /// The published document.
    pub document_id: Option<Uuid>,
    /// The contract it sits under.
    pub contract_id: Option<Uuid>,
    /// Type-specific metadata.
    pub meta: Option<Value>,
    /// The author.
    pub author_id: Option<Uuid>,
}

/// The fields an update may change.
#[derive(Clone, Debug, Default)]
pub struct ArtifactPatch {
    /// Title.
    pub title: Option<String>,
    /// The standard type that binds the row to its catalogue key. A v1 row may carry none;
    /// a rework binds it here, and the phase and close gates resolve the row by this binding.
    pub artifact_type_id: Option<Uuid>,
    /// The related change initiative.
    pub change_initiative: Option<String>,
    /// Why it exists.
    pub purpose: Option<String>,
    /// Stakeholders.
    pub stakeholders: Option<Value>,
    /// Scope.
    pub scope: Option<String>,
    /// The document.
    pub document_id: Option<Uuid>,
    /// The contract.
    pub contract_id: Option<Uuid>,
    /// Type-specific metadata.
    pub meta: Option<Value>,
    /// Replacement entries; `None` leaves them untouched.
    pub entries: Option<Vec<NewEntry>>,
    /// Whether `entries` is the artefact's full set. When true the stored entries the payload
    /// does not name are deleted in the same transaction (a replace); false keeps the upsert
    /// contract, where an omitted entry is left untouched.
    pub replace_entries: bool,
}

/// One starter artefact-standard row: `(key, name, artifact_kind, phase_code, plateau,
/// mandatory, chart_extent)`.
type StandardSeedRow<'a> = (
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    bool,
    Option<&'a str>,
);

/// Insert the starter artefact standard if the tenant has none; returns rows inserted.
pub async fn seed_standard_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<u64, ArchitectureStoreError> {
    let rows: [StandardSeedRow<'_>; 64] = [
        (
            "principles_catalog",
            "Principles Catalog",
            "principles_catalog",
            "preliminary",
            "psa",
            true,
            None,
        ),
        (
            "principle_derivation",
            "Principle Derivation Diagram",
            "diagram",
            "preliminary",
            "psa",
            true,
            None,
        ),
        (
            "principle_realization",
            "Principle Realization Diagram",
            "diagram",
            "preliminary",
            "psa",
            true,
            None,
        ),
        (
            "stakeholder_map",
            "Stakeholder Map",
            "matrix",
            "a",
            "psa",
            true,
            None,
        ),
        (
            "driver_goal_objective",
            "Driver/Goal/Objective Catalog",
            "catalog",
            "a",
            "psa",
            true,
            None,
        ),
        (
            "requirements_catalog",
            "Requirements Catalog",
            "catalog",
            "a",
            "psa",
            true,
            None,
        ),
        (
            "solution_concept",
            "Solution Concept Diagram",
            "diagram",
            "a",
            "psa",
            true,
            Some("core"),
        ),
        (
            "business_capability_map",
            "Business Capability Map",
            "diagram",
            "b",
            "hld",
            true,
            Some("core"),
        ),
        (
            "data_entity_catalog",
            "Data Entity/Data Component Catalog",
            "catalog",
            "c",
            "hld",
            true,
            None,
        ),
        (
            "technology_standards",
            "Technology Standards Catalog",
            "catalog",
            "d",
            "hld",
            true,
            None,
        ),
        // E–H: the adopted profile names these phases and their contract kinds; the standard
        // must supply their types or a phase requirement can never resolve. Delivery projects
        // are held to Preliminary, A–D and the Phase-G review; the programme (architecture)
        // track also carries E–H (owner decision 2026-11-24, migration 0102).
        (
            "gap_analysis",
            "Gap Analysis Matrix",
            "matrix",
            "e",
            "hld",
            true,
            None,
        ),
        (
            "candidate_solutions",
            "Candidate Solutions Catalog",
            "catalog",
            "e",
            "hld",
            true,
            None,
        ),
        (
            "project_context_diagram",
            "Project Context Diagram",
            "diagram",
            "e",
            "hld",
            true,
            Some("core"),
        ),
        (
            "benefits_diagram",
            "Benefits Diagram",
            "diagram",
            "e",
            "hld",
            true,
            Some("core"),
        ),
        (
            "implementation_migration_plan",
            "Implementation and Migration Plan",
            "catalog",
            "f",
            "hld",
            true,
            None,
        ),
        (
            "compliance_review",
            "Phase-G Compliance Review",
            "catalog",
            "g",
            "hld",
            true,
            None,
        ),
        (
            "architecture_change_request",
            "Architecture Change Request",
            "catalog",
            "h",
            "hld",
            true,
            None,
        ),
        (
            "architecture_requirement",
            "Architecture Requirement",
            "catalog",
            "h",
            "hld",
            true,
            None,
        ),
        // SPEC_V2 §8.1's Phase C data/application set (#1090). Seeded non-mandatory first: the
        // prepared profile v4 names them, and the rows flip to mandatory only once the rework
        // evidence exists. The positions continue 0102's ordering (10-17) without moving a row.
        (
            "data_entity_business_function",
            "Data Entity/Business Function Matrix",
            "matrix",
            "c",
            "hld",
            false,
            None,
        ),
        (
            "application_data",
            "Application/Data Matrix",
            "matrix",
            "c",
            "hld",
            false,
            None,
        ),
        (
            "conceptual_data",
            "Conceptual Data Diagram",
            "diagram",
            "c",
            "hld",
            false,
            Some("core"),
        ),
        (
            "logical_data",
            "Logical Data Diagram",
            "diagram",
            "c",
            "hld",
            false,
            Some("core"),
        ),
        (
            "data_dissemination",
            "Data Dissemination Diagram",
            "diagram",
            "c",
            "hld",
            false,
            Some("core"),
        ),
        (
            "application_portfolio",
            "Application Portfolio Catalog",
            "catalog",
            "c",
            "hld",
            false,
            None,
        ),
        (
            "interface_catalog",
            "Interface Catalog",
            "catalog",
            "c",
            "hld",
            false,
            None,
        ),
        (
            "application_organization",
            "Application/Organization Matrix",
            "matrix",
            "c",
            "hld",
            false,
            None,
        ),
        (
            "role_application",
            "Role/Application Matrix",
            "matrix",
            "c",
            "hld",
            false,
            None,
        ),
        (
            "application_function",
            "Application/Function Matrix",
            "matrix",
            "c",
            "hld",
            false,
            None,
        ),
        (
            "application_interaction",
            "Application Interaction Matrix",
            "matrix",
            "c",
            "hld",
            false,
            None,
        ),
        (
            "application_communication",
            "Application Communication Diagram",
            "diagram",
            "c",
            "hld",
            false,
            Some("core"),
        ),
        (
            "application_use_case",
            "Application Use Case Diagram",
            "diagram",
            "c",
            "hld",
            false,
            Some("core"),
        ),
        (
            "process_application_realization",
            "Process/Application Realization Diagram",
            "diagram",
            "c",
            "hld",
            false,
            Some("extension"),
        ),
        (
            "application_migration",
            "Application Migration Diagram",
            "diagram",
            "c",
            "hld",
            false,
            Some("extension"),
        ),
        (
            "software_distribution",
            "Software Distribution Diagram",
            "diagram",
            "c",
            "hld",
            false,
            Some("extension"),
        ),
        // SPEC_V2 §8.1's Phase B notation types (migration 0118): the UML business use case and
        // the BPMN process flow. Seeded non-mandatory so no live phase gate grows; the Board may
        // name them in a later profile, and a later migration may flip them to mandatory.
        (
            "business_use_case",
            "Business Use Case Diagram",
            "diagram",
            "b",
            "hld",
            false,
            Some("extension"),
        ),
        (
            "process_flow",
            "Process Flow Diagram",
            "diagram",
            "b",
            "hld",
            false,
            Some("extension"),
        ),
        // SPEC_V2 §8.1's UML class and sequence diagram types (migration 0168, conveyor#2014):
        // the profile already permits both families, but no standard row carried them, so a
        // project could not bind a class or sequence model. Seeded non-mandatory at C/HLD so no
        // live phase gate grows; positions 36-37 continue the Phase B set's 34-35 (0118).
        (
            "class_diagram",
            "Class Diagram",
            "diagram",
            "c",
            "hld",
            false,
            None,
        ),
        (
            "sequence_diagram",
            "Sequence Diagram",
            "diagram",
            "c",
            "hld",
            false,
            None,
        ),
        // conveyor#3111 (WP-14, BA1.3): the three missing Phase B Business-layer artefact types
        // (migration 0282). Seeded non-mandatory so no live phase gate grows; a Board-adopted
        // profile may name them (P-BA-08, owner-decided 2026-12-19).
        (
            "business_footprint",
            "Business Footprint Diagram",
            "diagram",
            "b",
            "hld",
            false,
            Some("core"),
        ),
        (
            "functional_decomposition",
            "Functional Decomposition Diagram",
            "diagram",
            "b",
            "hld",
            false,
            Some("core"),
        ),
        (
            "value_stream_stages",
            "Value Stream Stages Diagram",
            "diagram",
            "b",
            "hld",
            false,
            None,
        ),
        // ADM-D-GAP-01 / ADM-D-GAP-02 closed (migration 0285, session 18 2026-12-22): the Phase D
        // Technology Architecture artefact types named by SPEC_V2 §8.1. Seeded non-mandatory at
        // D/HLD so no live phase gate grows (the standard's convention carries no `sd` plateau row;
        // plateau-plan.md's SD grouping is a tailoring choice for the Board's profile); positions
        // 41-46 continue the seeded standard without moving a row.
        (
            "technology_portfolio",
            "Technology Portfolio Catalog",
            "catalog",
            "d",
            "hld",
            false,
            None,
        ),
        (
            "application_technology_matrix",
            "Application/Technology Matrix",
            "matrix",
            "d",
            "hld",
            false,
            None,
        ),
        (
            "system_technology_matrix",
            "System/Technology Matrix",
            "matrix",
            "d",
            "hld",
            false,
            None,
        ),
        (
            "platform_decomposition",
            "Platform Decomposition Diagram",
            "diagram",
            "d",
            "hld",
            false,
            Some("core"),
        ),
        (
            "processing",
            "Processing Diagram",
            "diagram",
            "d",
            "hld",
            false,
            Some("extension"),
        ),
        (
            "environments_locations",
            "Environments and Locations Diagram",
            "diagram",
            "d",
            "hld",
            false,
            Some("core"),
        ),
        // WP-2 / WP-3 seeds (migration 0286, 2026-12-23): the two remaining UML 2.5.1 diagram
        // families (component and package) at C/HLD, non-mandatory, chart extent unclassified;
        // positions 47-48 continue the seeded standard without moving a row.
        (
            "component_diagram",
            "Component Diagram",
            "diagram",
            "c",
            "hld",
            false,
            None,
        ),
        (
            "package_diagram",
            "Package Diagram",
            "diagram",
            "c",
            "hld",
            false,
            None,
        ),
        // The thirteen ArchiMate 3.2 standard viewpoints recorded as GAP by the viewpoint
        // catalogue (registry ids; migration 0286). Seeded non-mandatory, chart extent NULL, with
        // the standard's layer-to-TOGAF-phase convention: Strategy/Motivation (a/psa),
        // Business (b/hld), Application (c/hld), Technology (d/hld) and the cross-layer
        // `layered` view (preliminary/psa). Positions 49-61.
        (
            "organization",
            "Organization",
            "diagram",
            "b",
            "hld",
            false,
            None,
        ),
        (
            "business_process_cooperation",
            "Business Process Cooperation",
            "diagram",
            "b",
            "hld",
            false,
            None,
        ),
        ("product", "Product", "diagram", "b", "hld", false, None),
        (
            "application_cooperation",
            "Application Cooperation",
            "diagram",
            "c",
            "hld",
            false,
            None,
        ),
        (
            "application_structure",
            "Application Structure",
            "diagram",
            "c",
            "hld",
            false,
            None,
        ),
        (
            "application_usage",
            "Application Usage",
            "diagram",
            "c",
            "hld",
            false,
            None,
        ),
        (
            "service_realization",
            "Service Realization",
            "diagram",
            "c",
            "hld",
            false,
            None,
        ),
        ("physical", "Physical", "diagram", "d", "hld", false, None),
        (
            "requirements_realization",
            "Requirements Realization",
            "diagram",
            "a",
            "psa",
            false,
            None,
        ),
        ("strategy", "Strategy", "diagram", "a", "psa", false, None),
        (
            "outcome_realization",
            "Outcome Realization",
            "diagram",
            "a",
            "psa",
            false,
            None,
        ),
        (
            "resource",
            "Resource Map",
            "diagram",
            "a",
            "psa",
            false,
            None,
        ),
        (
            "layered",
            "Layered",
            "diagram",
            "preliminary",
            "psa",
            false,
            None,
        ),
        // ADM-P-GAP-04 / ADM-P-GAP-05 — OWNER DECISION 2026-12-23 (migration 0286): the
        // Preliminary terminology register and architecture capability project plan standard
        // keys. Seeded non-mandatory catalog rows at Preliminary/PSA; positions 62-63.
        (
            "terminology_register",
            "Terminology Register",
            "catalog",
            "preliminary",
            "psa",
            false,
            None,
        ),
        (
            "project_plan",
            "Architecture Capability Project Plan",
            "catalog",
            "preliminary",
            "psa",
            false,
            None,
        ),
    ];
    let mut inserted = 0_u64;
    for (position, (key, name, kind, phase, plateau, mandatory, chart_extent)) in
        rows.iter().enumerate()
    {
        let result = sqlx::query(
            "INSERT INTO artifact_type
                (tenant_id, key, name, artifact_kind, phase_code, plateau, mandatory, position,
                 chart_extent)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
             ON CONFLICT (tenant_id, key, phase_code, plateau) DO NOTHING",
        )
        .bind(tenant.as_uuid())
        .bind(key)
        .bind(name)
        .bind(kind)
        .bind(phase)
        .bind(plateau)
        .bind(mandatory)
        .bind(position as i32)
        .bind(*chart_extent)
        .execute(&mut *conn)
        .await?;
        inserted += result.rows_affected();
    }
    Ok(inserted)
}

/// A reusable artefact type to create (#2089 P1.1).
#[derive(Clone, Debug)]
pub struct NewArtifactType {
    /// Stable key.
    pub key: String,
    /// Display name.
    pub name: String,
    /// catalog | matrix | diagram | principles_catalog.
    pub artifact_kind: String,
    /// ADM phase.
    pub phase_code: String,
    /// Plateau.
    pub plateau: String,
    /// Whether the standard marks it mandatory.
    pub mandatory: bool,
    /// Display order.
    pub position: i32,
    /// TOGAF chart core/extension extent; only a `diagram` may carry `core` or `extension`.
    pub chart_extent: Option<String>,
}

/// Create one `artifact_type` row.
///
/// The key is the reusable identity a profile requirement resolves against, so a key the tenant
/// already holds at any phase/plateau is refused rather than shadowed by a silent second row.
pub async fn create_type_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewArtifactType,
) -> Result<ArtifactTypeRecord, ArchitectureStoreError> {
    validate_chart_extent(&new.artifact_kind, new.chart_extent.as_deref())
        .map_err(|error| ArchitectureRule::ChartExtentInvalid(error.to_string()))?;
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM artifact_type WHERE tenant_id = $1 AND key = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(new.key.trim())
    .fetch_one(&mut *conn)
    .await?;
    if exists {
        return Err(ArchitectureStoreError::Conflict {
            what: "artifact_type",
            why: "the key is already held by an artefact type of this tenant",
        });
    }
    let sql = format!(
        "INSERT INTO artifact_type
             (tenant_id, key, name, artifact_kind, phase_code, plateau, mandatory, position, chart_extent)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING {TYPE_COLUMNS}"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.key.trim())
        .bind(new.name.trim())
        .bind(&new.artifact_kind)
        .bind(&new.phase_code)
        .bind(&new.plateau)
        .bind(new.mandatory)
        .bind(new.position)
        .bind(new.chart_extent.as_deref())
        .fetch_one(&mut *conn)
        .await?)
}

/// List the seeded standard.
pub async fn list_standard_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<ArtifactTypeRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {TYPE_COLUMNS} FROM artifact_type
          WHERE tenant_id = $1 ORDER BY phase_code, plateau, position, key"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await?)
}

// ── architecture iterations and their focus matrix (#1593) ──────────────────────────────

/// The guide's iteration kinds (slide 22).
const ITERATION_KINDS: [&str; 3] = ["development", "transition", "governance"];
/// The guide's per-artefact focus levels.
const FOCUS_LEVELS: [&str; 3] = ["core", "light", "informal"];

const ITERATION_COLUMNS: &str =
    "id, project_id, kind, ordinal, title, version, created_at, updated_at";

/// One architecture iteration.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct IterationRecord {
    /// Row id.
    pub id: Uuid,
    /// The project the iteration belongs to.
    pub project_id: Uuid,
    /// `development | transition | governance`.
    pub kind: String,
    /// The round number within the kind, from 1.
    pub ordinal: i32,
    /// A display title; empty when absent.
    pub title: String,
    /// The optimistic-concurrency version.
    pub version: i64,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

/// The fields a new iteration carries.
#[derive(Clone, Debug)]
pub struct NewIteration {
    /// The project.
    pub project_id: Uuid,
    /// `development | transition | governance`.
    pub kind: String,
    /// The round number, from 1.
    pub ordinal: i32,
    /// A display title.
    pub title: String,
}

/// Create one iteration; a duplicate (project, kind, ordinal) is the store's `409`.
pub async fn create_iteration_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewIteration,
) -> Result<IterationRecord, ArchitectureStoreError> {
    if !ITERATION_KINDS.contains(&new.kind.as_str()) {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::IterationKindUnknown {
                kind: new.kind.clone(),
            },
        ));
    }
    if new.ordinal < 1 {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::IterationOrdinalInvalid,
        ));
    }
    let project_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM project WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(new.project_id)
    .fetch_one(&mut *conn)
    .await?;
    if !project_exists {
        return Err(ArchitectureStoreError::NotFound("project"));
    }
    let sql = format!(
        "INSERT INTO architecture_iteration (tenant_id, project_id, kind, ordinal, title)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING {ITERATION_COLUMNS}"
    );
    let row: IterationRecord = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.project_id)
        .bind(&new.kind)
        .bind(new.ordinal)
        .bind(new.title.trim())
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// List a project's iterations in kind/ordinal order.
pub async fn list_iterations_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<IterationRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {ITERATION_COLUMNS} FROM architecture_iteration
          WHERE tenant_id = $1 AND project_id = $2
          ORDER BY kind, ordinal"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// Read one iteration.
pub async fn get_iteration_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<IterationRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {ITERATION_COLUMNS} FROM architecture_iteration
          WHERE tenant_id = $1 AND id = $2"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// One artefact type of the iteration's focus matrix; `focus` is `None` for a blank cell.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct IterationFocusRecord {
    /// The artefact type id.
    pub artifact_type_id: Uuid,
    /// The artefact type's stable key.
    pub artifact_type_key: String,
    /// `core | light | informal`, or `None` when the matrix leaves the cell blank.
    pub focus: Option<String>,
    /// Whether the standard marks the artefact type mandatory.
    pub mandatory: bool,
}

/// The iteration's focus over every artefact type of the tenant's standard.
pub async fn list_iteration_focus_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    iteration_id: Uuid,
) -> Result<Vec<IterationFocusRecord>, ArchitectureStoreError> {
    let sql = "SELECT t.id AS artifact_type_id, t.key AS artifact_type_key, t.mandatory, f.focus
                 FROM artifact_type t
                 LEFT JOIN architecture_iteration_focus f
                   ON f.tenant_id = t.tenant_id AND f.artifact_type_id = t.id
                  AND f.iteration_id = $2
                WHERE t.tenant_id = $1
                ORDER BY t.phase_code, t.plateau, t.position, t.key";
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(iteration_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// Set one cell of the focus matrix.
///
/// A mandatory artefact type cannot be `informal`: the focus is an additional tailoring layer,
/// never a way to weaken the phase gate that `mandatory_sets_tx` enforces.
pub async fn set_iteration_focus_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    iteration_id: Uuid,
    artifact_type_id: Uuid,
    focus: &str,
) -> Result<(), ArchitectureStoreError> {
    if !FOCUS_LEVELS.contains(&focus) {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::FocusUnknown {
                focus: focus.to_owned(),
            },
        ));
    }
    let iteration_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM architecture_iteration WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(iteration_id)
    .fetch_one(&mut *conn)
    .await?;
    if !iteration_exists {
        return Err(ArchitectureStoreError::NotFound("architecture iteration"));
    }
    let artifact: Option<(String, bool)> =
        sqlx::query_as("SELECT key, mandatory FROM artifact_type WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(artifact_type_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some((key, mandatory)) = artifact else {
        return Err(ArchitectureStoreError::NotFound("artifact type"));
    };
    if mandatory && focus == "informal" {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::MandatoryFocusInformal { artifact_type: key },
        ));
    }
    sqlx::query(
        "INSERT INTO architecture_iteration_focus
             (tenant_id, iteration_id, artifact_type_id, focus)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (tenant_id, iteration_id, artifact_type_id)
         DO UPDATE SET focus = EXCLUDED.focus,
                       version = architecture_iteration_focus.version + 1,
                       updated_at = now()",
    )
    .bind(tenant.as_uuid())
    .bind(iteration_id)
    .bind(artifact_type_id)
    .bind(focus)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Clear one cell of the focus matrix; a missing row is a `404`.
pub async fn clear_iteration_focus_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    iteration_id: Uuid,
    artifact_type_id: Uuid,
) -> Result<(), ArchitectureStoreError> {
    let removed = sqlx::query(
        "DELETE FROM architecture_iteration_focus
          WHERE tenant_id = $1 AND iteration_id = $2 AND artifact_type_id = $3",
    )
    .bind(tenant.as_uuid())
    .bind(iteration_id)
    .bind(artifact_type_id)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if removed == 0 {
        return Err(ArchitectureStoreError::NotFound("iteration focus"));
    }
    Ok(())
}

async fn insert_entries_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    artifact_id: Uuid,
    entries: &[NewEntry],
) -> Result<(), ArchitectureStoreError> {
    for entry in entries {
        if entry.axis_a.trim().is_empty() {
            return Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::MissingMandatory("entry axis_a".to_owned()),
            ));
        }
        sqlx::query(
            "INSERT INTO architecture_artifact_entry
                (tenant_id, artifact_id, axis_a, axis_b, value, position)
             VALUES ($1, $2, $3, $4, $5, $6)
             ON CONFLICT (tenant_id, artifact_id, axis_a, axis_b)
             DO UPDATE SET value = EXCLUDED.value, position = EXCLUDED.position,
                           version = architecture_artifact_entry.version + 1, updated_at = now()",
        )
        .bind(tenant.as_uuid())
        .bind(artifact_id)
        .bind(entry.axis_a.trim())
        .bind(entry.axis_b.trim())
        .bind(&entry.value)
        .bind(entry.position)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// The model's currently published revision: `(revision_id, content_hash)` in this tenant.
///
/// A model with no published revision (never published, or only a draft import) resolves to
/// `None`, exactly as a missing model does.
async fn published_model_revision_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    model_id: Uuid,
) -> Result<Option<(Uuid, String)>, ArchitectureStoreError> {
    let row: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT r.id, r.content_hash
           FROM model m
           JOIN revision r ON r.tenant_id = m.tenant_id AND r.id = m.published_revision_id
          WHERE m.tenant_id = $1 AND m.id = $2
            AND r.entity_type = 'model' AND r.entity_id = m.id
            AND r.status = 'published'",
    )
    .bind(tenant.as_uuid())
    .bind(model_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row)
}

/// Validate an artefact's `meta.model_id` / `meta.view_id` / `meta.graph_hash` binding.
///
/// An artefact that names no model is a legacy unbacked row and stays valid (C-U3.4). A bound
/// artefact must name a model with a published revision of this tenant (`artifact_model_unpublished`),
/// a view of that model in the published revision (`artifact_view_mismatch`) and that revision's
/// `graph_hash` (`artifact_model_stale`).
pub async fn validate_artifact_model_binding_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    meta: &Value,
) -> Result<(), ArchitectureStoreError> {
    let Some(object) = meta.as_object() else {
        return Ok(());
    };
    let model_raw = match object.get("model_id") {
        None | Some(Value::Null) => return Ok(()),
        Some(Value::String(raw)) => raw.trim(),
        Some(other) => {
            return Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::ArtifactModelUnpublished {
                    model: other.to_string(),
                },
            ));
        }
    };
    if model_raw.is_empty() {
        return Ok(());
    }
    let model_id = Uuid::parse_str(model_raw).map_err(|_| {
        ArchitectureStoreError::Illegal(ArchitectureRule::ArtifactModelUnpublished {
            model: model_raw.to_owned(),
        })
    })?;
    let Some((_, published_hash)) =
        published_model_revision_tx(&mut *conn, tenant, model_id).await?
    else {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::ArtifactModelUnpublished {
                model: model_raw.to_owned(),
            },
        ));
    };
    let view_raw = object
        .get("view_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    let view_ok: bool = match Uuid::parse_str(view_raw) {
        Ok(view_id) => {
            sqlx::query_scalar(
                "SELECT EXISTS (
                    SELECT 1
                      FROM model_view v
                      JOIN model m ON m.tenant_id = v.tenant_id AND m.id = v.model_id
                      JOIN revision r ON r.tenant_id = m.tenant_id AND r.id = m.published_revision_id
                     WHERE v.tenant_id = $1 AND v.id = $2 AND v.model_id = $3
                       AND r.entity_type = 'model' AND r.entity_id = m.id
                       AND r.status = 'published'
                       AND EXISTS (
                           SELECT 1
                             FROM jsonb_array_elements(
                                      COALESCE(r.content->'views', '[]'::jsonb)
                                  ) AS vw(elem)
                            WHERE vw.elem->>'id' = $4
                       )
                )",
            )
            .bind(tenant.as_uuid())
            .bind(view_id)
            .bind(model_id)
            .bind(view_id.to_string())
            .fetch_one(&mut *conn)
            .await?
        }
        Err(_) => false,
    };
    if !view_ok {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::ArtifactViewMismatch {
                view: view_raw.to_owned(),
                model: model_raw.to_owned(),
            },
        ));
    }
    let graph_hash = object
        .get("graph_hash")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    if graph_hash != published_hash {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::ArtifactModelStale {
                graph_hash: graph_hash.to_owned(),
                published_hash,
            },
        ));
    }
    Ok(())
}

/// The model binding `architecture.artifacts_get` reports for one artefact's `meta`.
///
/// An artefact that names no `meta.model_id` is reported as the literal `"unbacked"`, never
/// guessed from another field. A bound artefact reports its stored `model_id`, `view_id` and
/// `graph_hash` plus the current publication state (`published`, `stale` or `unpublished`) and
/// the published revision that state resolves to.
pub async fn artifact_model_binding_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    meta: &Value,
) -> Result<Value, ArchitectureStoreError> {
    let Some(model_raw) = meta
        .get("model_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|model| !model.is_empty())
    else {
        return Ok(Value::String("unbacked".to_owned()));
    };
    let mut binding = json!({
        "model_id": model_raw,
        "view_id": meta.get("view_id").cloned().unwrap_or(Value::Null),
        "graph_hash": meta.get("graph_hash").cloned().unwrap_or(Value::Null),
        "state": "unpublished",
        "revision_id": Value::Null,
        "content_hash": Value::Null,
    });
    if let Ok(model_id) = Uuid::parse_str(model_raw)
        && let Some((revision_id, content_hash)) =
            published_model_revision_tx(&mut *conn, tenant, model_id).await?
    {
        let state = if meta.get("graph_hash").and_then(Value::as_str) == Some(content_hash.as_str())
        {
            "published"
        } else {
            "stale"
        };
        binding["state"] = Value::String(state.to_owned());
        binding["revision_id"] = Value::String(revision_id.to_string());
        binding["content_hash"] = Value::String(content_hash);
    }
    Ok(binding)
}

/// Refuse a phase whose mandatory approved artefact binds a model no longer at its graph hash.
async fn assert_bound_models_current_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    artifacts: &[(Uuid, Value)],
) -> Result<(), ArchitectureStoreError> {
    for (artifact_id, meta) in artifacts {
        let Some(model_raw) = meta
            .get("model_id")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|model| !model.is_empty())
        else {
            continue;
        };
        let graph_hash = meta
            .get("graph_hash")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("");
        let published = match Uuid::parse_str(model_raw) {
            Ok(model_id) => published_model_revision_tx(&mut *conn, tenant, model_id).await?,
            Err(_) => None,
        };
        let current_ok = published
            .as_ref()
            .is_some_and(|(_, hash)| !graph_hash.is_empty() && hash == graph_hash);
        if current_ok {
            continue;
        }
        let current = match published {
            Some((_, hash)) => format!(" (the published content_hash is now {hash})"),
            None => " (the model has no published revision)".to_owned(),
        };
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::ArtifactModelSuperseded {
                artifact_id: *artifact_id,
                model_id: model_raw.to_owned(),
                graph_hash: graph_hash.to_owned(),
                current,
            },
        ));
    }
    Ok(())
}

/// Create an artefact and its entries.
pub async fn create_artifact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewArtifact,
    entries: &[NewEntry],
) -> Result<ArtifactRecord, ArchitectureStoreError> {
    vocab::require_phase(&new.phase_code).map_err(|_| {
        ArchitectureStoreError::Illegal(ArchitectureRule::MissingMandatory(format!(
            "phase {}",
            new.phase_code
        )))
    })?;
    vocab::require_plateau(&new.plateau).map_err(|_| {
        ArchitectureStoreError::Illegal(ArchitectureRule::MissingMandatory(format!(
            "plateau {}",
            new.plateau
        )))
    })?;
    vocab::require_artifact_kind(&new.artifact_kind).map_err(|_| {
        ArchitectureStoreError::Illegal(ArchitectureRule::MissingMandatory(format!(
            "artefact kind {}",
            new.artifact_kind
        )))
    })?;
    if let Some(meta) = &new.meta {
        validate_artifact_model_binding_tx(&mut *conn, tenant, meta).await?;
    }
    let sql = format!(
        "INSERT INTO architecture_artifact
            (tenant_id, project_id, artifact_type_id, phase_code, plateau, artifact_kind,
             title, change_initiative, purpose, stakeholders, scope, document_id, contract_id,
             meta, author_id, authored_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, now())
         RETURNING {ARTIFACT_COLUMNS}"
    );
    let record: ArtifactRecord = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.project_id)
        .bind(new.artifact_type_id)
        .bind(&new.phase_code)
        .bind(&new.plateau)
        .bind(&new.artifact_kind)
        .bind(new.title.trim())
        .bind(new.change_initiative.clone().unwrap_or_default())
        .bind(new.purpose.clone().unwrap_or_default())
        .bind(new.stakeholders.clone().unwrap_or_else(|| json!([])))
        .bind(new.scope.clone().unwrap_or_default())
        .bind(new.document_id)
        .bind(new.contract_id)
        .bind(new.meta.as_ref().map_or_else(
            || json!({}),
            |meta| crate::approval::with_recorded_approval(meta, None),
        ))
        .bind(new.author_id)
        .fetch_one(&mut *conn)
        .await?;
    insert_entries_tx(&mut *conn, tenant, record.id, entries).await?;
    Ok(record)
}

/// Read one artefact.
pub async fn get_artifact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ArtifactRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {ARTIFACT_COLUMNS} FROM architecture_artifact WHERE tenant_id = $1 AND id = $2"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// List artefacts, optionally filtered.
pub async fn list_artifacts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    phase_code: Option<&str>,
    plateau: Option<&str>,
) -> Result<Vec<ArtifactRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {ARTIFACT_COLUMNS} FROM architecture_artifact
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR project_id = $2)
            AND ($3::text IS NULL OR phase_code = $3)
            AND ($4::text IS NULL OR plateau = $4)
          ORDER BY created_at DESC, id DESC"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(phase_code)
        .bind(plateau)
        .fetch_all(&mut *conn)
        .await?)
}

/// List an artefact's entries.
pub async fn list_entries_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    artifact_id: Uuid,
) -> Result<Vec<EntryRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {ENTRY_COLUMNS} FROM architecture_artifact_entry
          WHERE tenant_id = $1 AND artifact_id = $2 ORDER BY position, axis_a, axis_b"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(artifact_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// List the edges touching an artefact, both directions, so the inspector can show what it
/// derives from, realises, reuses and depends on — and what derives from it.
pub async fn list_links_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    artifact_id: Uuid,
) -> Result<Vec<ArtifactLinkRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {LINK_COLUMNS} FROM architecture_artifact_link
          WHERE tenant_id = $1 AND (from_artifact_id = $2 OR to_artifact_id = $2)
          ORDER BY kind, id"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(artifact_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// Edit a draft artefact; an approved row is refused.
pub async fn update_artifact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    patch: &ArtifactPatch,
) -> Result<ArtifactRecord, ArchitectureStoreError> {
    let current = get_artifact_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ArchitectureStoreError::NotFound("architecture artefact"))?;
    if current.version != expected {
        return Err(ArchitectureStoreError::Stale("architecture artefact"));
    }
    if current.status != "draft" && current.status != "in_review" {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::ApprovedImmutable,
        ));
    }
    if let Some(meta) = &patch.meta {
        validate_artifact_model_binding_tx(&mut *conn, tenant, meta).await?;
    }
    let sql = format!(
        "UPDATE architecture_artifact SET
            title = coalesce($4, title),
            artifact_type_id = coalesce($12, artifact_type_id),
            change_initiative = coalesce($5, change_initiative),
            purpose = coalesce($6, purpose),
            stakeholders = coalesce($7, stakeholders),
            scope = coalesce($8, scope),
            document_id = coalesce($9, document_id),
            contract_id = coalesce($10, contract_id),
            meta = coalesce($11, meta),
            version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {ARTIFACT_COLUMNS}"
    );
    let record: Option<ArtifactRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected)
        .bind(patch.title.as_deref().map(str::trim))
        .bind(&patch.change_initiative)
        .bind(&patch.purpose)
        .bind(&patch.stakeholders)
        .bind(&patch.scope)
        .bind(patch.document_id)
        .bind(patch.contract_id)
        .bind(
            patch
                .meta
                .as_ref()
                .map(|meta| crate::approval::with_recorded_approval(meta, Some(&current.meta))),
        )
        .bind(patch.artifact_type_id)
        .fetch_optional(&mut *conn)
        .await?;
    let record = record.ok_or(ArchitectureStoreError::Stale("architecture artefact"))?;
    if let Some(entries) = &patch.entries {
        if patch.replace_entries {
            // The keyed upsert cannot remove an entry the payload no longer draws, and a
            // supersede carries the predecessor's rows onto the new draft (PR #1646), so a
            // changed `axis_b` survives every update (measured: #1736). A replace is the
            // caller's statement that the payload is the full set; the stored rows go first,
            // in this transaction.
            sqlx::query(
                "DELETE FROM architecture_artifact_entry WHERE tenant_id = $1 AND artifact_id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(id)
            .execute(&mut *conn)
            .await?;
        }
        insert_entries_tx(&mut *conn, tenant, id, entries).await?;
    }
    Ok(record)
}

/// Whether a stored stakeholders value carries no stakeholder at all.
fn stakeholders_blank(stakeholders: &Value) -> bool {
    match stakeholders {
        Value::Null => true,
        Value::Bool(flag) => !*flag,
        Value::String(text) => text.trim().is_empty(),
        Value::Array(items) => items.iter().all(stakeholders_blank),
        Value::Object(map) => map.values().all(stakeholders_blank),
        _ => false,
    }
}

/// Refuse an artefact whose metadata or kind-required content it does not carry.
///
/// Every artefact carries the mandatory metadata of `artifact-taxonomy-and-metadata.md` §4:
/// `change_initiative`, `purpose`, `stakeholders` and `scope`. A diagram is a document plus a
/// viewpoint (SPEC_V2 §8.1); a catalog, principles catalog or matrix is a published document or
/// contract plus its entries. Approval is the gate that makes the row evidence, so an empty row
/// cannot become evidence. Whatever document or contract the row names must itself be published
/// or approved (#3152).
async fn ensure_artifact_complete_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    record: &ArtifactRecord,
) -> Result<(), ArchitectureStoreError> {
    let mut absent: Vec<&str> = Vec::new();
    if record.change_initiative.trim().is_empty() {
        absent.push("change_initiative");
    }
    if record.purpose.trim().is_empty() {
        absent.push("purpose");
    }
    if stakeholders_blank(&record.stakeholders) {
        absent.push("stakeholders");
    }
    if record.scope.trim().is_empty() {
        absent.push("scope");
    }
    if !absent.is_empty() {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::ArtifactIncomplete {
                kind: record.artifact_kind.clone(),
                missing: absent.join(", "),
            },
        ));
    }
    match record.artifact_kind.as_str() {
        "diagram" => {
            if record.document_id.is_none() {
                return Err(ArchitectureStoreError::Illegal(
                    ArchitectureRule::ArtifactIncomplete {
                        kind: record.artifact_kind.clone(),
                        missing: "document_id".to_owned(),
                    },
                ));
            }
            let viewpoint = record
                .meta
                .get("viewpoint")
                .and_then(Value::as_str)
                .map(str::trim)
                .is_some_and(|viewpoint| !viewpoint.is_empty());
            if !viewpoint {
                return Err(ArchitectureStoreError::Illegal(
                    ArchitectureRule::ArtifactIncomplete {
                        kind: record.artifact_kind.clone(),
                        missing: "meta.viewpoint".to_owned(),
                    },
                ));
            }
        }
        "catalog" | "principles_catalog" | "matrix" => {
            if record.document_id.is_none() && record.contract_id.is_none() {
                return Err(ArchitectureStoreError::Illegal(
                    ArchitectureRule::ArtifactIncomplete {
                        kind: record.artifact_kind.clone(),
                        missing: "document_id or contract_id".to_owned(),
                    },
                ));
            }
            let entries: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM architecture_artifact_entry
                  WHERE tenant_id = $1 AND artifact_id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(record.id)
            .fetch_one(&mut *conn)
            .await?;
            if entries == 0 {
                return Err(ArchitectureStoreError::Illegal(
                    ArchitectureRule::ArtifactIncomplete {
                        kind: record.artifact_kind.clone(),
                        missing: "entries".to_owned(),
                    },
                ));
            }
        }
        _ => {}
    }
    ensure_artifact_sources_published_tx(conn, tenant, record).await
}

/// Refuse an artefact that names an unpublished document or a contract that is not live.
///
/// A document is published when `published_at` is set and its row is active, the same rule the
/// closure and output reads use; a contract is approved when it is `live`. Only the act of
/// approving reads this: a row that is approved already stays approved.
async fn ensure_artifact_sources_published_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    record: &ArtifactRecord,
) -> Result<(), ArchitectureStoreError> {
    let refuse = |source_kind: &'static str, id: Uuid, state: String| {
        ArchitectureStoreError::Illegal(ArchitectureRule::ArtifactSourceUnpublished {
            kind: record.artifact_kind.clone(),
            source_kind,
            id,
            state,
        })
    };
    if let Some(id) = record.document_id {
        let document: Option<(String, bool)> = sqlx::query_as(
            "SELECT status, published_at IS NOT NULL FROM document
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
        match document {
            Some((status, true)) if status == "active" => {}
            Some((status, _)) if status != "active" => {
                return Err(refuse("document", id, status));
            }
            Some(_) => return Err(refuse("document", id, "not published".to_owned())),
            None => return Err(refuse("document", id, "not in this tenant".to_owned())),
        }
    }
    if let Some(id) = record.contract_id {
        let status: Option<String> = sqlx::query_scalar(
            "SELECT status FROM architecture_contract WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
        match status.as_deref() {
            Some("live") => {}
            Some("draft") => return Err(refuse("contract", id, "not approved".to_owned())),
            Some(other) => return Err(refuse("contract", id, other.to_owned())),
            None => return Err(refuse("contract", id, "not in this tenant".to_owned())),
        }
    }
    Ok(())
}

/// Approve an artefact.
pub async fn approve_artifact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    reviewer: Uuid,
    board_decision_id: Option<Uuid>,
) -> Result<ArtifactRecord, ArchitectureStoreError> {
    let current = get_artifact_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ArchitectureStoreError::NotFound("architecture artefact"))?;
    if current.status != "draft" && current.status != "in_review" {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::ApprovedImmutable,
        ));
    }
    if current.version != expected {
        return Err(ArchitectureStoreError::Stale("architecture artefact"));
    }
    // An approved artefact is a claim about the standard's type; an untyped row cannot say
    // which mandatory requirement it satisfies (conveyor#1575, P2).
    if current.artifact_type_id.is_none() {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::ArtifactTypeRequired,
        ));
    }
    // The standard type is what the phase gate resolves, so a principles-catalogue type is a
    // principles catalogue whatever `artifact_kind` the row carries. Such an artefact needs an
    // approved, subject-bound architecture-board decision; a cited decision must be that exact
    // decision, never a decision about another artefact. Other kinds validate a decision only
    // when the caller cites one.
    let type_key: Option<String> = match current.artifact_type_id {
        Some(type_id) => {
            sqlx::query_scalar("SELECT key FROM artifact_type WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(type_id)
                .fetch_optional(&mut *conn)
                .await?
        }
        None => None,
    };
    let is_principles_catalog = current.artifact_kind == "principles_catalog"
        || type_key.as_deref() == Some("principles_catalog");
    if is_principles_catalog || board_decision_id.is_some() {
        let valid = approved_subject_board_decision_tx(
            &mut *conn,
            tenant,
            "artifact",
            current.id,
            board_decision_id,
        )
        .await?
        .is_some();
        if !valid {
            return Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::ArtifactBoardDecisionRequired,
            ));
        }
    }
    ensure_artifact_complete_tx(&mut *conn, tenant, &current).await?;
    let sql = format!(
        "UPDATE architecture_artifact
            SET status = 'approved', reviewer_id = $4, reviewed_at = now(),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
            AND status IN ('draft', 'in_review')
          RETURNING {ARTIFACT_COLUMNS}"
    );
    let record: Option<ArtifactRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected)
        .bind(reviewer)
        .fetch_optional(&mut *conn)
        .await?;
    record.ok_or_else(|| ArchitectureStoreError::Illegal(ArchitectureRule::ApprovedImmutable))
}

/// Supersede an artefact with a new draft version; the approved body is unchanged.
///
/// AS-06 svc-06.4: the successor links the predecessor by pinned id (`supersedes_id`) and the
/// predecessor row and version are unchanged — a supersede must never mutate the predecessor
/// (`status`, `superseded_by_id`, `version`). Retirement of a legacy row is
/// [`retire_artifact_tx`]'s job.
///
/// The new draft carries the source's `architecture_artifact_entry` rows in the same
/// transaction (#1628), so a catalogue, principles catalogue or matrix stays complete for its
/// approve. The source row is locked `FOR UPDATE` and its `expected` version checked under the
/// lock, so a concurrent `update_artifact_tx` or second supersede moves the version and the
/// caller gets [`ArchitectureStoreError::Stale`] with nothing written.
pub async fn supersede_artifact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    author: Option<Uuid>,
) -> Result<ArtifactRecord, ArchitectureStoreError> {
    let current = get_artifact_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ArchitectureStoreError::NotFound("architecture artefact"))?;
    if current.version != expected {
        return Err(ArchitectureStoreError::Stale("architecture artefact"));
    }
    if current.status == "superseded" || current.status == "archived" {
        return Err(ArchitectureStoreError::Conflict {
            what: "architecture artefact",
            why: "it is already superseded or archived",
        });
    }
    // A repeat supersede is refused while the predecessor row stays untouched: a successor that
    // already names this predecessor is the durable record that the source was superseded.
    let already: bool = sqlx::query_scalar(
        "SELECT EXISTS(
             SELECT 1 FROM architecture_artifact
              WHERE tenant_id = $1 AND supersedes_id = $2
         )",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    if already {
        return Err(ArchitectureStoreError::Conflict {
            what: "architecture artefact",
            why: "it is already superseded",
        });
    }
    // The expected version is the guard: lock the source row and confirm it did not move since
    // the read. A concurrent edit blocks here and, once committed, its bumped version fails the
    // comparison; the caller gets `Stale` and its transaction rolls back — no draft, no lost cell.
    let locked: Option<i64> = sqlx::query_scalar(
        "SELECT version FROM architecture_artifact
          WHERE tenant_id = $1 AND id = $2
          FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    if locked != Some(expected) {
        return Err(ArchitectureStoreError::Stale("architecture artefact"));
    }
    let sql = format!(
        "INSERT INTO architecture_artifact
            (tenant_id, project_id, artifact_type_id, phase_code, plateau, artifact_kind,
             title, change_initiative, purpose, stakeholders, scope, document_id, contract_id,
             meta, author_id, authored_at, artifact_version, supersedes_id)
         SELECT tenant_id, project_id, artifact_type_id, phase_code, plateau, artifact_kind,
                title, change_initiative, purpose, stakeholders, scope, document_id, contract_id,
                meta - 'approval', $3, now(), artifact_version + 1, id
           FROM architecture_artifact WHERE tenant_id = $1 AND id = $2
         RETURNING {ARTIFACT_COLUMNS}"
    );
    let record: ArtifactRecord = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(author)
        .fetch_one(&mut *conn)
        .await?;
    // A supersede carries the artefact's body (#1628): a catalog, principles catalog or matrix
    // is its entries, and the approve refuses an empty one. The copy is in this transaction, so
    // a failure leaves the source approved and no bodyless draft behind. A new artefact has no
    // entries, so the insert is idempotent by construction.
    sqlx::query(
        "INSERT INTO architecture_artifact_entry
            (tenant_id, artifact_id, axis_a, axis_b, value, position)
         SELECT tenant_id, $3, axis_a, axis_b, value, position
           FROM architecture_artifact_entry
          WHERE tenant_id = $1 AND artifact_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(record.id)
    .execute(&mut *conn)
    .await?;
    Ok(record)
}

/// Retire an approved artefact against an existing, approved, typed replacement.
///
/// A legacy row may carry no `artifact_type_id` at all. A supersede copies the row's type into
/// the new draft, so it can never bind the legacy row to the standard type it should have had.
/// Retirement closes the legacy row against the typed row that already exists: one guarded
/// UPDATE, no new row, and `artifact_type_id` is left exactly as it was. The replacement must
/// be an approved, typed artefact of the same tenant and, where both rows name a project, of
/// the same project — a retirement may not point one project's history at another's evidence.
pub async fn retire_artifact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    replacement_id: Uuid,
    reason: Option<&str>,
    actor: Uuid,
) -> Result<ArtifactRecord, ArchitectureStoreError> {
    let current = get_artifact_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ArchitectureStoreError::NotFound("architecture artefact"))?;
    if current.version != expected {
        return Err(ArchitectureStoreError::Stale("architecture artefact"));
    }
    if current.status == "superseded" || current.status == "archived" {
        return Err(ArchitectureStoreError::Conflict {
            what: "architecture artefact",
            why: "it is already superseded or archived",
        });
    }
    if replacement_id == id {
        return Err(ArchitectureStoreError::Conflict {
            what: "architecture artefact replacement",
            why: "an artefact cannot be retired against itself",
        });
    }
    let replacement = get_artifact_tx(&mut *conn, tenant, replacement_id)
        .await?
        .ok_or(ArchitectureStoreError::Conflict {
            what: "architecture artefact replacement",
            why: "the replacement does not exist in this tenant",
        })?;
    if replacement.artifact_type_id.is_none() {
        return Err(ArchitectureStoreError::Conflict {
            what: "architecture artefact replacement",
            why: "the replacement names no standard type",
        });
    }
    if replacement.status != "approved" {
        return Err(ArchitectureStoreError::Conflict {
            what: "architecture artefact replacement",
            why: "the replacement is not approved",
        });
    }
    if let (Some(target_project), Some(replacement_project)) =
        (current.project_id, replacement.project_id)
        && target_project != replacement_project
    {
        return Err(ArchitectureStoreError::Conflict {
            what: "architecture artefact replacement",
            why: "the replacement belongs to another project",
        });
    }
    let sql = format!(
        "UPDATE architecture_artifact
            SET status = 'superseded',
                superseded_by_id = $4,
                meta = meta || jsonb_build_object(
                    'retirement',
                    jsonb_build_object('reason', $5::text, 'by', $6::text, 'at', now())),
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3 AND status = 'approved'
          RETURNING {ARTIFACT_COLUMNS}"
    );
    let record: Option<ArtifactRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected)
        .bind(replacement_id)
        .bind(reason)
        .bind(actor)
        .fetch_optional(&mut *conn)
        .await?;
    record.ok_or(ArchitectureStoreError::Stale("architecture artefact"))
}

/// Hard-delete a duplicate artefact row; its entries and links cascade.
///
/// This is the delete half of delete-or-supersede: a row that is evidence of a decision is kept,
/// usually as `superseded` through [`supersede_artifact_tx`], while a row that duplicates it and
/// carries no such decision is removed outright. The two self-referential foreign keys
/// (`supersedes_id`, `superseded_by_id`) are not `ON DELETE CASCADE`, so a row that names this one
/// has its pointer cleared in the same transaction rather than blocking the delete. The expected
/// version guards the write exactly as the other artefact writes do.
pub async fn delete_artifact_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
) -> Result<ArtifactRecord, ArchitectureStoreError> {
    let current = get_artifact_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ArchitectureStoreError::NotFound("architecture artefact"))?;
    if current.version != expected {
        return Err(ArchitectureStoreError::Stale("architecture artefact"));
    }
    sqlx::query(
        "UPDATE architecture_artifact
            SET supersedes_id = NULL, updated_at = now()
          WHERE tenant_id = $1 AND supersedes_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE architecture_artifact
            SET superseded_by_id = NULL, updated_at = now()
          WHERE tenant_id = $1 AND superseded_by_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .execute(&mut *conn)
    .await?;
    let deleted = sqlx::query(
        "DELETE FROM architecture_artifact
          WHERE tenant_id = $1 AND id = $2 AND version = $3",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(expected)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if deleted == 0 {
        return Err(ArchitectureStoreError::Stale("architecture artefact"));
    }
    Ok(current)
}

/// Link two artefacts.
pub async fn link_artifacts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    from: Uuid,
    to: Uuid,
    kind: &str,
) -> Result<ArtifactLinkRecord, ArchitectureStoreError> {
    vocab::require_link_kind(kind).map_err(|_| {
        ArchitectureStoreError::Illegal(ArchitectureRule::MissingMandatory(format!(
            "link kind {kind}"
        )))
    })?;
    if from == to {
        return Err(ArchitectureStoreError::Conflict {
            what: "architecture artefact link",
            why: "an artefact cannot link to itself",
        });
    }
    // Both ends must be artefacts of this tenant AND of the same project: a link that crosses a
    // project boundary would let one project's repository cite another project's evidence. The
    // INSERT ... SELECT is the check and the write in one statement — zero joined rows writes
    // nothing. A NULL project joins nothing: an artefact without a project has no project to
    // share.
    let sql = format!(
        "INSERT INTO architecture_artifact_link
            (tenant_id, from_artifact_id, to_artifact_id, kind)
         SELECT $1, f.id, t.id, $4
           FROM architecture_artifact f
           JOIN architecture_artifact t
             ON t.tenant_id = f.tenant_id AND t.id = $3
          WHERE f.tenant_id = $1 AND f.id = $2 AND f.project_id = t.project_id
         ON CONFLICT (tenant_id, from_artifact_id, to_artifact_id, kind) DO NOTHING
         RETURNING {LINK_COLUMNS}"
    );
    let inserted: Option<ArtifactLinkRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(from)
        .bind(to)
        .bind(kind)
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(record) = inserted {
        return Ok(record);
    }
    // Nothing was inserted: either the idempotent replay of an existing edge, or the two ends
    // are not in one project. Read the edge under the SAME project join, so a legacy
    // cross-project row is refused rather than replayed.
    let sql = format!(
        "SELECT {LINK_COLUMNS} FROM architecture_artifact_link l
          WHERE l.tenant_id = $1 AND l.from_artifact_id = $2 AND l.to_artifact_id = $3
            AND l.kind = $4
            AND EXISTS (
                SELECT 1 FROM architecture_artifact f
                  JOIN architecture_artifact t
                    ON t.tenant_id = f.tenant_id AND t.id = $3
                 WHERE f.tenant_id = $1 AND f.id = $2 AND f.project_id = t.project_id)"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(from)
        .bind(to)
        .bind(kind)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ArchitectureStoreError::Conflict {
            what: "architecture artefact link",
            why: "both artefacts must belong to the same project of this tenant",
        })
}

/// Search the repository for reuse.
pub async fn search_repository_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    query: Option<&str>,
    plateau: Option<&str>,
    kind: Option<&str>,
) -> Result<Vec<ArtifactRecord>, ArchitectureStoreError> {
    // The repository answers what an artefact reuses, not only what matches the text: an
    // artefact reached by a `reuse` edge from a match is returned too, across phases and
    // plateaus. A search confined to the query's own plateau would hide exactly the enterprise
    // artefact a solution artefact was built to reuse (D1's reuse scenario). A link, like the
    // repository's other edges, stays inside one project (`link_artifacts_tx`).
    let sql = format!(
        "WITH matched AS (
            SELECT id FROM architecture_artifact
             WHERE tenant_id = $1
               AND status IN ('approved', 'in_review')
               AND ($2::text IS NULL OR title ILIKE '%' || $2 || '%'
                    OR purpose ILIKE '%' || $2 || '%'
                    OR meta::text ILIKE '%' || $2 || '%')
               AND ($3::text IS NULL OR plateau = $3)
               AND ($4::text IS NULL OR artifact_kind = $4)
         ), reused AS (
            SELECT l.to_artifact_id AS id FROM architecture_artifact_link l
             WHERE l.tenant_id = $1 AND l.kind = 'reuse'
               AND l.from_artifact_id IN (SELECT id FROM matched)
         )
         SELECT {ARTIFACT_COLUMNS} FROM architecture_artifact a
          WHERE a.tenant_id = $1
            AND a.status IN ('approved', 'in_review')
            AND (a.id IN (SELECT id FROM matched) OR a.id IN (SELECT id FROM reused))
          ORDER BY a.artifact_version DESC, a.created_at DESC LIMIT 100"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(query)
        .bind(plateau)
        .bind(kind)
        .fetch_all(&mut *conn)
        .await?)
}

/// A new tailored profile.
#[derive(Clone, Debug)]
pub struct NewProfile {
    /// Stable key.
    pub key: String,
    /// Display name.
    pub name: String,
    /// The phase set.
    pub phase_set: Value,
    /// `phase → plateau → [artifact_type keys]`.
    pub artifact_requirements: Value,
    /// `phase → contract kind`.
    pub contract_kinds: Value,
}

/// Read the tenant's profile: a named one, else the adopted one, else the newest.
///
/// A named draft is returned for reading (the tailoring UI needs it); `advance_phase_tx` then
/// refuses it, because only an adopted profile governs a gate.
pub async fn get_profile_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: Option<&str>,
) -> Result<Option<ProfileRecord>, ArchitectureStoreError> {
    // No named key: use the same adopted-profile tie-break as the gate and snapshot; fall back
    // to the newest profile only when nothing is adopted yet (so the UI can read a draft).
    if key.is_none()
        && let Some(adopted) = get_adopted_profile_tx(&mut *conn, tenant).await?
    {
        return Ok(Some(adopted));
    }
    let sql = format!(
        "SELECT {PROFILE_COLUMNS} FROM adm_profile
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR key = $2)
          ORDER BY updated_at DESC LIMIT 1"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(key)
        .fetch_optional(&mut *conn)
        .await?)
}

/// The ONE default adopted-profile tie-break shared by `get_adopted_profile_tx` and the
/// snapshot's `phase_progress`.
///
/// Multiple adopted profiles are permitted: the schema is unique on `(tenant_id, key)` only,
/// and a caller may name a specific adopted profile with `profile_key` (a tenant can hold
/// tailored profiles for different projects/tracks). When no key is named, the most recently
/// adopted wins, then the higher version, then the higher id; the Rust comparator in
/// `snapshot::phase_progress` uses the same tuple.
pub(crate) const ADOPTED_PROFILE_ORDER: &str = "adopted_at DESC NULLS LAST, version DESC, id DESC";

/// The Rust comparator tuple matching [`ADOPTED_PROFILE_ORDER`]: newest `adopted_at` wins
/// (`None` sorts below any timestamp, like `NULLS LAST` on a DESC order), then higher version,
/// then higher id.
pub(crate) fn adopted_profile_rank(
    adopted_at: Option<DateTime<Utc>>,
    version: i64,
    id: &str,
) -> (Option<DateTime<Utc>>, i64, String) {
    (adopted_at, version, id.to_owned())
}

/// The tenant's adopted profile, if one exists.
///
/// The phase gate reads this, never the newest draft: a draft is a proposal, not an authority
/// (v1-p81-1). Multiple adopted profiles are allowed; see [`ADOPTED_PROFILE_ORDER`].
pub async fn get_adopted_profile_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Option<ProfileRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {PROFILE_COLUMNS} FROM adm_profile
          WHERE tenant_id = $1 AND status = 'adopted'
          ORDER BY {ADOPTED_PROFILE_ORDER} LIMIT 1"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_optional(&mut *conn)
        .await?)
}

/// Create or replace a DRAFT profile by key.
///
/// An adopted profile is immutable: re-tailoring it would weaken every gate it governs without
/// a board decision, so the upsert refuses (the tenant tailors a new key and adopts that).
pub async fn upsert_profile_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewProfile,
) -> Result<ProfileRecord, ArchitectureStoreError> {
    if new.key.trim().is_empty() || new.name.trim().is_empty() {
        return Err(ArchitectureStoreError::Conflict {
            what: "adm profile",
            why: "a key and a name are required",
        });
    }
    // An adopted profile is the board's authority; it is not rewritten in place (v1-p81-3).
    let existing: Option<String> =
        sqlx::query_scalar("SELECT status FROM adm_profile WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(new.key.trim())
            .fetch_optional(&mut *conn)
            .await?;
    if existing.as_deref() == Some("adopted") {
        return Err(ArchitectureStoreError::Conflict {
            what: "adm profile",
            why: "an adopted profile is immutable; adopt a new draft version instead",
        });
    }
    let sql = format!(
        "INSERT INTO adm_profile
            (tenant_id, key, name, phase_set, artifact_requirements, contract_kinds)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (tenant_id, key) DO UPDATE SET
            name = EXCLUDED.name,
            phase_set = EXCLUDED.phase_set,
            artifact_requirements = EXCLUDED.artifact_requirements,
            contract_kinds = EXCLUDED.contract_kinds,
            version = adm_profile.version + 1,
            updated_at = now()
          WHERE adm_profile.status = 'draft'
         RETURNING {PROFILE_COLUMNS}"
    );
    let written: Option<ProfileRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.key.trim())
        .bind(new.name.trim())
        .bind(&new.phase_set)
        .bind(&new.artifact_requirements)
        .bind(&new.contract_kinds)
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(record) = written {
        return Ok(record);
    }
    // The upsert wrote nothing: the key is taken by a profile this path may not change. Name the
    // reason from the row itself, so "retired" and "adopted" are not one message.
    let status: Option<String> =
        sqlx::query_scalar("SELECT status FROM adm_profile WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(new.key.trim())
            .fetch_optional(&mut *conn)
            .await?;
    let why = match status.as_deref() {
        Some("adopted") => "an adopted profile is immutable; tailor a new key and adopt that",
        Some("retired") => "it is retired",
        _ => "it changed while it was being tailored; re-read it and retry",
    };
    Err(ArchitectureStoreError::Conflict {
        what: "adm profile",
        why,
    })
}

/// True when a JSON value carries content (not null, empty, or blank).
fn json_value_non_empty(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
        Value::String(text) => !text.trim().is_empty(),
        Value::Bool(flag) => *flag,
        Value::Number(_) => true,
    }
}

/// The charter fields an architecture board stub is missing; empty when the board is whole.
pub(crate) fn governance_body_stub_fields(body: &GovernanceBodyRecord) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if body.charter.trim().is_empty() {
        missing.push("charter");
    }
    if body.commissioning_authority.trim().is_empty() {
        missing.push("commissioning_authority");
    }
    if !json_value_non_empty(&body.members) {
        missing.push("members");
    }
    if !json_value_non_empty(&body.decision_limits) {
        missing.push("decision_limits");
    }
    missing
}

/// Every active architecture board that is still a stub (missing charter, commissioning
/// authority, members or decision limits), with the missing fields.
pub async fn active_architecture_board_problems_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<(Uuid, String, Vec<String>)>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {BODY_COLUMNS} FROM governance_body
          WHERE tenant_id = $1 AND kind = 'architecture_board' AND status = 'active'
          ORDER BY key"
    );
    let boards: Vec<GovernanceBodyRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await?;
    Ok(boards
        .into_iter()
        .filter_map(|body| {
            let missing = governance_body_stub_fields(&body);
            if missing.is_empty() {
                None
            } else {
                Some((
                    body.id,
                    body.key,
                    missing.into_iter().map(str::to_owned).collect(),
                ))
            }
        })
        .collect())
}

/// The approved architecture-board decision about one subject, if any.
///
/// The decision must be an approved `architecture_board` approval whose `meta.subject_kind` and
/// `meta.subject_id` name the subject, recorded by an active, non-stub architecture board.
/// `approval_id` pins one exact decision when the caller cites it.
pub async fn approved_subject_board_decision_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: &str,
    subject_id: Uuid,
    approval_id: Option<Uuid>,
) -> Result<Option<Uuid>, ArchitectureStoreError> {
    let sql = "SELECT a.id
          FROM approval a
          JOIN governance_body g
            ON g.tenant_id = a.tenant_id
           AND g.id::text = a.meta->>'body_id'
         WHERE a.tenant_id = $1
           AND a.gate = 'architecture_board'
           AND a.kind = 'architecture_board'
           AND a.status = 'approved'
           AND a.meta->>'subject_kind' = $2
           AND a.meta->>'subject_id' = $3
           AND g.kind = 'architecture_board'
           AND g.status = 'active'
           AND btrim(g.charter) <> ''
           AND btrim(g.commissioning_authority) <> ''
           AND g.members NOT IN ('[]'::jsonb, '{}'::jsonb, 'null'::jsonb, '\"\"'::jsonb)
           AND NOT (jsonb_typeof(g.members) = 'string' AND btrim(g.members #>> '{}') = '')
           AND NOT (jsonb_typeof(g.members) = 'boolean' AND (g.members #>> '{}') = 'false')
           AND g.decision_limits NOT IN ('[]'::jsonb, '{}'::jsonb, 'null'::jsonb, '\"\"'::jsonb)
           AND NOT (jsonb_typeof(g.decision_limits) = 'string'
                    AND btrim(g.decision_limits #>> '{}') = '')
           AND NOT (jsonb_typeof(g.decision_limits) = 'boolean'
                    AND (g.decision_limits #>> '{}') = 'false')
           AND ($4::uuid IS NULL OR a.id = $4)
         ORDER BY a.created_at DESC, a.id DESC
         LIMIT 1";
    let id: Option<Uuid> = sqlx::query_scalar(sql)
        .bind(tenant.as_uuid())
        .bind(subject_kind)
        .bind(subject_id.to_string())
        .bind(approval_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(id)
}

/// Approved `principles_catalog` artefacts that carry no approved architecture-board decision
/// naming them (subject_kind `artifact`, subject_id the artefact).
pub async fn principles_catalogs_missing_board_decision_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<Uuid>, ArchitectureStoreError> {
    let rows: Vec<Uuid> = sqlx::query_scalar(
        "SELECT a.id
           FROM architecture_artifact a
           LEFT JOIN artifact_type t
             ON t.tenant_id = a.tenant_id AND t.id = a.artifact_type_id
          WHERE a.tenant_id = $1
            AND (a.artifact_kind = 'principles_catalog' OR t.key = 'principles_catalog')
            AND a.status = 'approved'
            AND NOT EXISTS (
                SELECT 1
                  FROM approval ap
                  JOIN governance_body g
                    ON g.tenant_id = ap.tenant_id
                   AND g.id::text = ap.meta->>'body_id'
                 WHERE ap.tenant_id = a.tenant_id
                   AND ap.gate = 'architecture_board'
                   AND ap.kind = 'architecture_board'
                   AND ap.status = 'approved'
                   AND ap.meta->>'subject_kind' = 'artifact'
                   AND ap.meta->>'subject_id' = a.id::text
                   AND g.kind = 'architecture_board'
                   AND g.status = 'active'
                   AND btrim(g.charter) <> ''
                   AND btrim(g.commissioning_authority) <> ''
                   AND g.members NOT IN ('[]'::jsonb, '{}'::jsonb, 'null'::jsonb, '\"\"'::jsonb)
                   AND NOT (jsonb_typeof(g.members) = 'string'
                            AND btrim(g.members #>> '{}') = '')
                   AND NOT (jsonb_typeof(g.members) = 'boolean'
                            AND (g.members #>> '{}') = 'false')
                   AND g.decision_limits NOT IN ('[]'::jsonb, '{}'::jsonb, 'null'::jsonb, '\"\"'::jsonb)
                   AND NOT (jsonb_typeof(g.decision_limits) = 'string'
                            AND btrim(g.decision_limits #>> '{}') = '')
                   AND NOT (jsonb_typeof(g.decision_limits) = 'boolean'
                            AND (g.decision_limits #>> '{}') = 'false')
            )
          ORDER BY a.id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows)
}

/// Adopt a profile; the board decision is required, and it must be about this profile.
pub async fn adopt_profile_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    board_decision_id: Uuid,
) -> Result<ProfileRecord, ArchitectureStoreError> {
    // The adoption cites a real board decision about THIS profile: approved, recorded under
    // the architecture board gate, naming this profile as its subject, and recorded by an
    // active non-stub architecture board (v1-p81-3; #3137 P2).
    let valid = approved_subject_board_decision_tx(
        &mut *conn,
        tenant,
        "adm_profile",
        id,
        Some(board_decision_id),
    )
    .await?
    .is_some();
    if !valid {
        return Err(ArchitectureStoreError::Conflict {
            what: "adm profile",
            why: "adoption needs an approved architecture-board decision about this profile",
        });
    }
    let sql = format!(
        "UPDATE adm_profile
            SET status = 'adopted', adopted_at = now(), board_decision_id = $4,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3 AND status = 'draft'
         RETURNING {PROFILE_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected)
        .bind(board_decision_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ArchitectureStoreError::Stale("adm profile"))
}

/// A new governance body.
#[derive(Clone, Debug)]
pub struct NewBody {
    /// architecture_board | design_board | other.
    pub kind: String,
    /// Stable key.
    pub key: String,
    /// Display name.
    pub name: String,
    /// The charter.
    pub charter: String,
    /// The commissioning authority.
    pub commissioning_authority: String,
    /// Decision limits.
    pub decision_limits: Value,
    /// Members.
    pub members: Value,
    /// The forum type this body's sittings use; the body's key when omitted.
    pub meeting_type_key: Option<String>,
}

/// The fields a governance body update may change.
#[derive(Clone, Debug, Default)]
pub struct BodyPatch {
    /// Display name.
    pub name: Option<String>,
    /// The charter.
    pub charter: Option<String>,
    /// The commissioning authority.
    pub commissioning_authority: Option<String>,
    /// Decision limits.
    pub decision_limits: Option<Value>,
    /// Members.
    pub members: Option<Value>,
    /// The forum type the body's sittings use.
    pub meeting_type_key: Option<String>,
    /// draft | active | retired.
    pub status: Option<String>,
}

/// Update a governance body under `If-Match`.
pub async fn update_body_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    patch: &BodyPatch,
) -> Result<GovernanceBodyRecord, ArchitectureStoreError> {
    let name = patch.name.as_deref().map(str::trim);
    if name.is_some_and(str::is_empty) {
        return Err(ArchitectureStoreError::Conflict {
            what: "governance body",
            why: "the name cannot be blank",
        });
    }
    let current = get_body_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ArchitectureStoreError::NotFound("governance body"))?;
    if current.version != expected {
        return Err(ArchitectureStoreError::Stale("governance body"));
    }
    // Board commissioning is a recorded decision, not a field patch: a draft body becomes
    // active only through `decide_board_tx` (its own approved board decision, subject_kind
    // `board`), which is the one writer of `governance_body.status = 'active'`.
    if patch.status.as_deref() == Some("active") && current.status != "active" {
        return Err(ArchitectureRule::BodyActivationRequiresBoardDecision.into());
    }
    // Once commissioned, the membership, charter and decision limits are the authority the
    // board was convened under; changing them behind the board's back is refused.
    if current.status == "active"
        && (patch.charter.is_some() || patch.members.is_some() || patch.decision_limits.is_some())
    {
        return Err(ArchitectureRule::ActiveBodyEditRefused.into());
    }
    let sql = format!(
        "UPDATE governance_body SET
            name = COALESCE($4, name),
            charter = COALESCE($5, charter),
            commissioning_authority = COALESCE($6, commissioning_authority),
            decision_limits = COALESCE($7, decision_limits),
            members = COALESCE($8, members),
            meeting_type_key = COALESCE($9, meeting_type_key),
            status = COALESCE($10, status),
            version = version + 1,
            updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {BODY_COLUMNS}"
    );
    let row: Option<GovernanceBodyRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected)
        .bind(name)
        .bind(patch.charter.as_deref())
        .bind(patch.commissioning_authority.as_deref())
        .bind(&patch.decision_limits)
        .bind(&patch.members)
        .bind(patch.meeting_type_key.as_deref())
        .bind(patch.status.as_deref())
        .fetch_optional(&mut *conn)
        .await?;
    match row {
        Some(record) => Ok(record),
        None => {
            if get_body_tx(&mut *conn, tenant, id).await?.is_some() {
                Err(ArchitectureStoreError::Stale("governance body"))
            } else {
                Err(ArchitectureStoreError::NotFound("governance body"))
            }
        }
    }
}

/// Create a governance body.
pub async fn create_body_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewBody,
) -> Result<GovernanceBodyRecord, ArchitectureStoreError> {
    let sql = format!(
        "INSERT INTO governance_body
            (tenant_id, kind, key, name, charter, commissioning_authority, decision_limits, members)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {BODY_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&new.kind)
        .bind(new.key.trim())
        .bind(new.name.trim())
        .bind(&new.charter)
        .bind(&new.commissioning_authority)
        .bind(&new.decision_limits)
        .bind(&new.members)
        .fetch_one(&mut *conn)
        .await
        .map_err(ArchitectureStoreError::Database)
}

/// Open a governance body: create it, or return the row that already holds its key.
///
/// The Board is a row, not a convention: `architecture.board_decide` needs a body id, and the
/// profile's adoption cites a board decision. A second open with the same key is not an error
/// and does not overwrite the charter — it returns the body as commissioned.
pub async fn open_body_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewBody,
) -> Result<GovernanceBodyRecord, ArchitectureStoreError> {
    if !matches!(
        new.kind.as_str(),
        "architecture_board" | "design_board" | "other"
    ) {
        return Err(ArchitectureStoreError::Conflict {
            what: "governance body",
            why: "the kind must be architecture_board, design_board or other",
        });
    }
    if new.key.trim().is_empty() || new.name.trim().is_empty() {
        return Err(ArchitectureStoreError::Conflict {
            what: "governance body",
            why: "the key and the name are required",
        });
    }
    let sql = format!(
        "INSERT INTO governance_body
            (tenant_id, kind, key, name, charter, commissioning_authority, decision_limits,
             members, meeting_type_key)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         ON CONFLICT (tenant_id, key) DO NOTHING
         RETURNING {BODY_COLUMNS}"
    );
    let inserted: Option<GovernanceBodyRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&new.kind)
        .bind(new.key.trim())
        .bind(new.name.trim())
        .bind(&new.charter)
        .bind(&new.commissioning_authority)
        .bind(&new.decision_limits)
        .bind(&new.members)
        .bind(&new.meeting_type_key)
        .fetch_optional(&mut *conn)
        .await?;
    match inserted {
        Some(row) => Ok(row),
        None => get_body_by_key_tx(&mut *conn, tenant, new.key.trim())
            .await?
            .ok_or(ArchitectureStoreError::Conflict {
                what: "governance body",
                why: "the key is held by a row this tenant cannot read",
            }),
    }
}

/// Read a governance body by its stable key.
pub async fn get_body_by_key_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    key: &str,
) -> Result<Option<GovernanceBodyRecord>, ArchitectureStoreError> {
    let sql =
        format!("SELECT {BODY_COLUMNS} FROM governance_body WHERE tenant_id = $1 AND key = $2");
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(key)
        .fetch_optional(&mut *conn)
        .await?)
}

/// List the governance bodies, optionally one kind, by key.
pub async fn list_bodies_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: Option<&str>,
) -> Result<Vec<GovernanceBodyRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {BODY_COLUMNS} FROM governance_body
          WHERE tenant_id = $1 AND ($2::text IS NULL OR kind = $2)
          ORDER BY kind, key"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(kind)
        .fetch_all(&mut *conn)
        .await?)
}

/// A board sitting: the approval the seats decide and the meeting they decide it in.
#[derive(Clone, Copy, Debug)]
pub struct BoardSitting {
    /// The meeting card's row.
    pub meeting_id: Uuid,
    /// The pending approval the agenda item decides.
    pub approval_id: Uuid,
}

/// The subject tables a board decision can name.
fn board_subject_table(kind: &str) -> Option<&'static str> {
    match kind {
        "contract" => Some("architecture_contract"),
        "artifact" => Some("architecture_artifact"),
        "adm_profile" => Some("adm_profile"),
        "waiver" => Some("architecture_waiver"),
        // A high-risk waiver is decided before the waiver exists, so its board decision names
        // the compliance review the waiver would attach to (conveyor#1213).
        "compliance_review" => Some("architecture_compliance_review"),
        // A published model revision is decided by its content hash (C-U3.6, R-06).
        "model" => Some("model"),
        _ => None,
    }
}

/// Open (or resume) the board's sitting over one subject: a pending approval, a live meeting
/// with the body's standing type, and the approval as its deciding agenda item. Idempotent:
/// an existing pending approval on a scheduled or live sitting is returned unchanged.
// The caller's transaction, tenant and actor plus the five subject/sitting fields; grouping
// them would only move the tuple.
#[allow(clippy::too_many_arguments)]
pub async fn open_board_sitting_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    actor: crate::meetings::MeetingActor<'_>,
    body_id: Uuid,
    subject_kind: &str,
    subject_id: Uuid,
    list_id: Uuid,
    evidence: &Value,
) -> Result<BoardSitting, ArchitectureStoreError> {
    let body = get_body_tx(&mut *conn, tenant, body_id)
        .await?
        .ok_or(ArchitectureStoreError::NotFound("governance body"))?;
    if body.status != "active" {
        return Err(ArchitectureStoreError::Conflict {
            what: "governance body",
            why: "the body is not active; approve it before it can sit",
        });
    }
    // v1-p81-4: an active row that is still a stub (empty charter, commissioning authority,
    // members or decision limits) is a placeholder, not a commissioned board, and cannot sit.
    if !governance_body_stub_fields(&body).is_empty() {
        return Err(ArchitectureStoreError::Conflict {
            what: "governance body",
            why: "the body is a stub; a charter, commissioning authority, members and decision limits must be non-empty before it can sit",
        });
    }
    let table = board_subject_table(subject_kind).ok_or(ArchitectureStoreError::Conflict {
        what: "board decision",
        why: "the subject kind must be contract, artifact, adm_profile, compliance_review, waiver or model",
    })?;
    let exists: bool = sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT EXISTS (SELECT 1 FROM {table} WHERE tenant_id = $1 AND id = $2)"
    )))
    .bind(tenant.as_uuid())
    .bind(subject_id)
    .fetch_one(&mut *conn)
    .await?;
    if !exists {
        return Err(ArchitectureStoreError::NotFound("board decision subject"));
    }
    let meeting_type_key = body
        .meeting_type_key
        .clone()
        .filter(|key| !key.trim().is_empty())
        .unwrap_or_else(|| body.key.clone());

    let existing: Option<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT a.id, i.meeting_id
           FROM approval a
           JOIN meeting_agenda_item i
             ON i.tenant_id = a.tenant_id AND i.resolved_kind = 'approval'
            AND i.resolved_id = a.id
           JOIN meeting m ON m.tenant_id = i.tenant_id AND m.id = i.meeting_id
          WHERE a.tenant_id = $1 AND a.status = 'pending'
            AND a.gate = 'architecture_board'
            AND a.meta ->> 'body_id' = $2
            AND a.meta ->> 'subject_kind' = $3
            AND a.meta ->> 'subject_id' = $4
            AND m.status IN ('scheduled', 'live')
          ORDER BY m.created_at DESC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(body.id.to_string())
    .bind(subject_kind)
    .bind(subject_id.to_string())
    .fetch_optional(&mut *conn)
    .await?;
    if let Some((approval_id, meeting_id)) = existing {
        return Ok(BoardSitting {
            meeting_id,
            approval_id,
        });
    }

    let approval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval
            (tenant_id, gate, kind, status, required_decisions, requested_by, meta)
         VALUES ($1, 'architecture_board', 'architecture_board', 'pending', 1, $2, $3)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(actor.id)
    .bind(json!({
        "body_id": body.id,
        "evidence": evidence,
        "subject_kind": subject_kind,
        "subject_id": subject_id,
    }))
    .fetch_one(&mut *conn)
    .await?;

    let existing_meeting: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM meeting
          WHERE tenant_id = $1 AND convener_governance_body_id = $2
            AND status IN ('scheduled', 'live')
          ORDER BY created_at DESC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(body.id)
    .fetch_optional(&mut *conn)
    .await?;
    let meeting_id = match existing_meeting {
        Some(id) => id,
        None => {
            let title = format!("{} sitting", body.name);
            let new = crate::meetings::NewMeeting {
                meeting_type_key: &meeting_type_key,
                policy: None,
                title: &title,
                description: "A board sitting over its subject decisions.",
                list_id,
                board_id: None,
                convener_kind: "governance_body",
                convener_id: body.id,
                cadence_slot: None,
            };
            let meeting = crate::meetings::schedule_tx(&mut *conn, tenant, actor, &new).await?;
            crate::meetings::open_tx(&mut *conn, tenant, meeting.id, None).await?;
            meeting.id
        }
    };
    crate::meetings::agenda_add_tx(
        &mut *conn,
        tenant,
        meeting_id,
        &crate::meetings::NewAgendaItem {
            resolved_kind: "approval",
            resolved_id: approval_id,
            participating_departments: &[],
            evidence_refs: evidence,
        },
    )
    .await?;
    Ok(BoardSitting {
        meeting_id,
        approval_id,
    })
}

/// Decide the sitting's item through T19's arithmetic; the meeting must be the body's.
pub async fn decide_board_sitting_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    body_id: Uuid,
    meeting_id: Uuid,
    agenda_item_id: Uuid,
) -> Result<crate::meetings::CloseItemResult, ArchitectureStoreError> {
    let convener: Option<Option<Uuid>> = sqlx::query_scalar(
        "SELECT convener_governance_body_id FROM meeting WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(meeting_id)
    .fetch_optional(&mut *conn)
    .await?;
    match convener {
        None => return Err(ArchitectureStoreError::NotFound("meeting")),
        Some(Some(id)) if id == body_id => {}
        Some(_) => {
            return Err(ArchitectureStoreError::Conflict {
                what: "meeting",
                why: "the sitting was not convened by this body",
            });
        }
    }
    // v1-p81-4: a sitting decides only for an active, commissioned board; a retired or stub
    // body cannot close its sitting's items.
    let body = get_body_tx(&mut *conn, tenant, body_id)
        .await?
        .ok_or(ArchitectureStoreError::NotFound("governance body"))?;
    if body.status != "active" || !governance_body_stub_fields(&body).is_empty() {
        return Err(ArchitectureStoreError::Conflict {
            what: "governance body",
            why: "a sitting decision needs an active, commissioned board (non-empty charter, commissioning authority, members and decision limits)",
        });
    }
    Ok(
        crate::meetings::close_item_tx(&mut *conn, tenant, meeting_id, agenda_item_id, None)
            .await?,
    )
}

/// Read a governance body.
pub async fn get_body_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<GovernanceBodyRecord>, ArchitectureStoreError> {
    let sql =
        format!("SELECT {BODY_COLUMNS} FROM governance_body WHERE tenant_id = $1 AND id = $2");
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// Who took a board decision and under what authority.
#[derive(Clone, Copy, Debug)]
pub struct BoardDecider<'a> {
    /// The deciding actor.
    pub decided_by: Uuid,
    /// `human | agent | rule` — derived from the authenticated principal.
    pub decided_by_kind: &'a str,
    /// The published standing delegation the act cites, when it is a delegated rule decision.
    pub delegation_ref: Option<Uuid>,
}

/// What a board decision is about.
#[derive(Clone, Copy, Debug, Default)]
pub struct BoardSubject<'a> {
    /// `board | contract | artifact | adm_profile | waiver | compliance_review | model`.
    pub kind: Option<&'a str>,
    /// The subject's id; absent for a decision about the board itself.
    pub id: Option<Uuid>,
}

/// Record a board decision; the approval row is the decision's durable record.
pub async fn decide_board_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    body_id: Uuid,
    decision: &str,
    mut evidence: Value,
    subject: BoardSubject<'_>,
    decider: BoardDecider<'_>,
) -> Result<Uuid, ArchitectureStoreError> {
    if decision != "approved" && decision != "rejected" {
        return Err(ArchitectureStoreError::Conflict {
            what: "board decision",
            why: "the decision must be approved or rejected",
        });
    }
    let BoardSubject {
        kind: subject_kind,
        id: subject_id,
    } = subject;
    let subject_kind = match subject_kind {
        Some(kind)
            if matches!(
                kind,
                "board"
                    | "contract"
                    | "artifact"
                    | "adm_profile"
                    | "waiver"
                    | "compliance_review"
                    | "model"
            ) =>
        {
            Some(kind)
        }
        Some(_other) => {
            return Err(ArchitectureStoreError::Conflict {
                what: "board decision",
                why: "the subject kind must be board, contract, artifact, adm_profile, compliance_review, waiver or model",
            });
        }
        None => None,
    };
    match (subject_kind, subject_id) {
        (Some("board"), Some(_)) => {
            return Err(ArchitectureStoreError::Conflict {
                what: "board decision",
                why: "a decision about the board itself takes no subject id",
            });
        }
        (Some("board"), None) | (None, None) => {}
        (Some(_), None) | (None, Some(_)) => {
            return Err(ArchitectureStoreError::Conflict {
                what: "board decision",
                why: "a subject decision needs both subject_kind and subject_id",
            });
        }
        _ => {}
    }
    let body = get_body_tx(&mut *conn, tenant, body_id)
        .await?
        .ok_or(ArchitectureStoreError::NotFound("governance body"))?;
    // A body decides only once it is active. The one thing a draft body may do is decide about
    // itself — its own approval is how it is convened, and a recorded rejection leaves it draft.
    // Every other decision on a draft body would let a body that was never commissioned approve
    // the commission that produced it.
    let self_decision = subject_kind == Some("board");
    let self_approval = self_decision && decision == "approved";
    if body.status != "active" && !self_decision {
        return Err(ArchitectureStoreError::Conflict {
            what: "board decision",
            why: "the governance body is not active; only its own approval convenes a draft board",
        });
    }
    // An empty charter, authority, membership or decision-limit set is a placeholder, not a
    // convened board: a body of ANY kind that cannot name what it was commissioned for cannot
    // commission itself, and an active body that is still a stub cannot decide a subject (#3137 P2).
    if !governance_body_stub_fields(&body).is_empty() {
        return Err(ArchitectureStoreError::Conflict {
            what: "board decision",
            why: if self_approval {
                "a board approval needs a charter, a commissioning authority, members and decision limits"
            } else {
                "a board decision cannot cite a stub board; the charter, commissioning authority, members and decision limits must be non-empty"
            },
        });
    }
    // A subject that does not exist would make the decision unreferenceable; refuse it here.
    if let (Some(kind), Some(subject)) = (subject_kind, subject_id) {
        let table = board_subject_table(kind)
            .unwrap_or_else(|| unreachable!("subject_kind was validated above"));
        let exists: bool = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT EXISTS (SELECT 1 FROM {table} WHERE tenant_id = $1 AND id = $2)"
        )))
        .bind(tenant.as_uuid())
        .bind(subject)
        .fetch_one(&mut *conn)
        .await?;
        if !exists {
            return Err(ArchitectureStoreError::NotFound("board decision subject"));
        }
    }
    // A model is decided at its published revision, and the decision evidence names that
    // revision's content_hash (C-U3.6, R-06). A model with only draft revisions is refused: the
    // Board cannot decide a graph that was never published.
    if subject_kind == Some("model")
        && let Some(model_id) = subject_id
    {
        let Some((revision_id, content_hash)) =
            published_model_revision_tx(&mut *conn, tenant, model_id).await?
        else {
            return Err(ArchitectureStoreError::Conflict {
                what: "board decision",
                why: "a model decision needs a published model revision",
            });
        };
        if !evidence.is_object() {
            evidence = json!({});
        }
        if let Some(object) = evidence.as_object_mut() {
            object.insert("model_id".to_owned(), Value::String(model_id.to_string()));
            object.insert(
                "revision_id".to_owned(),
                Value::String(revision_id.to_string()),
            );
            object.insert("content_hash".to_owned(), Value::String(content_hash));
        }
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval
            (tenant_id, gate, kind, status, required_decisions, requested_by, meta)
         VALUES ($1, 'architecture_board', 'architecture_board', $2, 1, $3, $4)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(decision)
    .bind(decider.decided_by)
    .bind(json!({
        "body_id": body_id,
        "evidence": evidence,
        "subject_kind": subject_kind,
        "subject_id": subject_id,
    }))
    .fetch_one(&mut *conn)
    .await?;
    // A delegated act is a recorded decision, not only an approval row: the approver, the
    // derived kind (`rule` for the delegated service principal) and the standing delegation
    // the act cites are written in the same transaction as the approval and decision. This is
    // the type `approvals.decide` writes; a delegated board act must leave a typed record of
    // who decided it and under what authority.
    if let Some(delegation_ref) = decider.delegation_ref {
        sqlx::query(
            "INSERT INTO approval_decision
                (tenant_id, approval_id, approver_id, decision, decided_by_kind, via)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(decider.decided_by)
        .bind(if decision == "approved" {
            "approve"
        } else {
            "reject"
        })
        .bind(decider.decided_by_kind)
        .bind(json!({
            "channel": "internal",
            "delegation_ref": delegation_ref.to_string(),
        }))
        .execute(&mut *conn)
        .await?;
    }
    // A board convened by its own decision is active from that decision. Nothing writes the
    // status directly: this is the one writer, and it writes what the decision says.
    if subject_kind == Some("board") && decision == "approved" {
        sqlx::query(
            "UPDATE governance_body
                SET status = 'active', version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = $2 AND status = 'draft'",
        )
        .bind(tenant.as_uuid())
        .bind(body_id)
        .execute(&mut *conn)
        .await?;
    }
    Ok(id)
}

/// A new contract.
#[derive(Clone, Debug)]
pub struct NewContract {
    /// The governing project.
    pub project_id: Uuid,
    /// The kind.
    pub kind: String,
    /// The phase it closes.
    pub phase_code: String,
    /// Title.
    pub title: String,
    /// The body.
    pub body: Value,
    /// Why the contract exists (AS-06.3 metadata; required).
    pub purpose: String,
    /// What the contract covers (AS-06.3 metadata; required).
    pub scope: String,
    /// When the contract is reviewed (AS-06.3 metadata; required).
    pub review_date: NaiveDate,
    /// The actor that requested it; the approver must be a different actor.
    pub requested_by: Uuid,
    /// The contract it replaces, if any.
    pub supersedes_id: Option<Uuid>,
}

/// Request a contract (draft); a supersede retires the old version in the same write.
pub async fn request_contract_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewContract,
) -> Result<ContractRecord, ArchitectureStoreError> {
    vocab::require_contract_kind(&new.kind).map_err(|_| {
        ArchitectureStoreError::Illegal(ArchitectureRule::MissingMandatory(format!(
            "contract kind {}",
            new.kind
        )))
    })?;
    vocab::require_phase(&new.phase_code).map_err(|_| {
        ArchitectureStoreError::Illegal(ArchitectureRule::MissingMandatory(format!(
            "phase {}",
            new.phase_code
        )))
    })?;
    // AS-06.3: purpose, scope and review_date are required metadata; an incomplete request is
    // refused 422 (the caller maps ContractMetadataMissing) before any row is written.
    let purpose = new.purpose.trim();
    if purpose.is_empty() {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::ContractMetadataMissing("purpose"),
        ));
    }
    let scope = new.scope.trim();
    if scope.is_empty() {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::ContractMetadataMissing("scope"),
        ));
    }
    if let Some(old) = new.supersedes_id {
        // A supersede is a revision OF THE SAME PROJECT's instrument, of the same kind and for
        // the same phase. Refused before the retirement runs, so a foreign citation writes
        // neither the retirement nor the replacement — the two-row chain can never straddle a
        // project boundary, and a phase never loses its live contract to another phase's.
        let previous: Option<(Uuid, String, String)> = sqlx::query_as(
            "SELECT project_id, kind, phase_code FROM architecture_contract
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(old)
        .fetch_optional(&mut *conn)
        .await?;
        match previous {
            None => return Err(ArchitectureStoreError::NotFound("architecture contract")),
            Some((project, _, _)) if project != new.project_id => {
                return Err(ArchitectureStoreError::Conflict {
                    what: "architecture contract",
                    why: "a superseded contract must govern the same project as its replacement",
                });
            }
            Some((_, kind, phase)) if kind != new.kind || phase != new.phase_code => {
                return Err(ArchitectureStoreError::Conflict {
                    what: "architecture contract",
                    why: "a superseded contract must have the same kind and phase as its replacement",
                });
            }
            Some(_) => {}
        }
        sqlx::query(
            "UPDATE architecture_contract
                SET status = 'superseded', version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = $2 AND status IN ('draft', 'live')",
        )
        .bind(tenant.as_uuid())
        .bind(old)
        .execute(&mut *conn)
        .await?;
    }
    // The declaration is authored in the contract body; the typed column is the projection the
    // approve validates, so an untyped JSON blob cannot pass as a declared action set
    // (conveyor#1575, P3).
    let enacting_actions: Vec<String> = new
        .body
        .get("enacting_actions")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let sql = format!(
        "INSERT INTO architecture_contract
            (tenant_id, project_id, kind, phase_code, title, body, purpose, scope, review_date,
             supersedes_id, requested_by, enacting_actions)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
         RETURNING {CONTRACT_COLUMNS}"
    );
    let record: ContractRecord = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.project_id)
        .bind(&new.kind)
        .bind(&new.phase_code)
        .bind(new.title.trim())
        .bind(&new.body)
        .bind(purpose)
        .bind(scope)
        .bind(new.review_date)
        .bind(new.supersedes_id)
        .bind(new.requested_by)
        .bind(&enacting_actions)
        .fetch_one(&mut *conn)
        .await
        .map_err(ArchitectureStoreError::Database)?;
    // The chain is two-way: the retired row names its successor, so "what replaced this
    // contract" is a read, not a search. The successor already names its predecessor above.
    if let Some(old) = new.supersedes_id {
        sqlx::query(
            "UPDATE architecture_contract
                SET superseded_by_id = $3, updated_at = now()
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(old)
        .bind(record.id)
        .execute(&mut *conn)
        .await?;
    }
    Ok(record)
}

/// Approve a draft contract into `live`; an existing live sibling must be superseded first.
pub async fn approve_contract_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    approved_by: Uuid,
    approval_id: Option<Uuid>,
) -> Result<ContractRecord, ArchitectureStoreError> {
    let current = get_contract_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ArchitectureStoreError::NotFound("architecture contract"))?;
    if current.version != expected {
        return Err(ArchitectureStoreError::Stale("architecture contract"));
    }
    if current.status != "draft" {
        return Err(ArchitectureStoreError::Conflict {
            what: "architecture contract",
            why: "only a draft contract can be approved",
        });
    }
    // A contract is the vocabulary of the actions it enacts; an approval without one is a
    // contract that promises nothing (conveyor#1575, P3).
    if current.enacting_actions.is_empty() {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::EnactingActionRequired,
        ));
    }
    let live: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM architecture_contract
             WHERE tenant_id = $1 AND project_id = $2 AND kind = $3 AND phase_code = $4
               AND status = 'live' AND id <> $5
        )",
    )
    .bind(tenant.as_uuid())
    .bind(current.project_id)
    .bind(&current.kind)
    .bind(&current.phase_code)
    .bind(id)
    .fetch_one(&mut *conn)
    .await?;
    if live {
        return Err(ArchitectureStoreError::Conflict {
            what: "architecture contract",
            why: "a live contract of this kind exists; supersede it first",
        });
    }
    // A cited board decision must actually be about this contract, recorded by a body that is
    // still active: the body is resolved from the approval's own meta, not trusted from the
    // caller, and a decision by a retired board cannot approve a live contract.
    if let Some(approval_id) = approval_id {
        let valid = approved_subject_board_decision_tx(
            &mut *conn,
            tenant,
            "contract",
            id,
            Some(approval_id),
        )
        .await?
        .is_some();
        if !valid {
            return Err(ArchitectureStoreError::Conflict {
                what: "architecture contract",
                why: "the cited board decision does not approve this contract",
            });
        }
    }
    let sql = format!(
        "UPDATE architecture_contract
            SET status = 'live', approved_by = $4, approved_at = now(),
                approval_id = COALESCE($5, approval_id),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3 AND status = 'draft'
         RETURNING {CONTRACT_COLUMNS}"
    );
    let record: ContractRecord = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected)
        .bind(approved_by)
        .bind(approval_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ArchitectureStoreError::Stale("architecture contract"))?;
    // The four-kind contract chain is also a trace edge (#3153 P2): when a live predecessor in
    // the chain exists, approval records `predecessor -> approved contract` deterministically.
    // The insert tolerates an existing edge so a repeated/replayed approval never duplicates it.
    if let Some(predecessor_kind) = contract_predecessor_kind(&record.kind) {
        let predecessor: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM architecture_contract
              WHERE tenant_id = $1 AND project_id = $2 AND kind = $3 AND status = 'live'
                AND id <> $4
              ORDER BY approved_at DESC NULLS LAST, id DESC LIMIT 1",
        )
        .bind(tenant.as_uuid())
        .bind(record.project_id)
        .bind(predecessor_kind)
        .bind(record.id)
        .fetch_optional(&mut *conn)
        .await?;
        if let Some(predecessor_id) = predecessor {
            let _ = insert_trace_link_if_absent_tx(
                &mut *conn,
                tenant,
                &NewTraceLink {
                    from_type: "architecture_contract".to_owned(),
                    from_id: predecessor_id,
                    to_type: "architecture_contract".to_owned(),
                    to_id: record.id,
                    kind: "derives".to_owned(),
                    meta: json!({
                        "chain": "contract",
                        "from_kind": predecessor_kind,
                        "to_kind": record.kind.as_str(),
                    }),
                },
            )
            .await
            .map_err(|error| match error {
                TraceLinkStoreError::Database(error) => ArchitectureStoreError::Database(error),
                _ => ArchitectureStoreError::Conflict {
                    what: "architecture contract trace link",
                    why: "the contract chain trace link could not be written",
                },
            })?;
        }
    }
    Ok(record)
}

/// The kind that precedes `kind` in the four-kind contract chain
/// (`request_for_architecture` -> `statement_of_architecture_work` -> `delivery_contract` ->
/// `statement_of_intent`); `None` for the first kind and for an unknown kind.
fn contract_predecessor_kind(kind: &str) -> Option<&'static str> {
    match kind {
        "statement_of_architecture_work" => Some("request_for_architecture"),
        "delivery_contract" => Some("statement_of_architecture_work"),
        "statement_of_intent" => Some("delivery_contract"),
        _ => None,
    }
}

/// Supersede a live or draft contract.
pub async fn supersede_contract_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
) -> Result<ContractRecord, ArchitectureStoreError> {
    let sql = format!(
        "UPDATE architecture_contract
            SET status = 'superseded', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3 AND status IN ('draft', 'live')
         RETURNING {CONTRACT_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ArchitectureStoreError::Stale("architecture contract"))
}

/// Read a contract.
pub async fn get_contract_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ContractRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {CONTRACT_COLUMNS} FROM architecture_contract
          WHERE tenant_id = $1 AND id = $2"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// List a project's contracts.
pub async fn list_contracts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
) -> Result<Vec<ContractRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {CONTRACT_COLUMNS} FROM architecture_contract
          WHERE tenant_id = $1 AND ($2::uuid IS NULL OR project_id = $2)
          ORDER BY created_at DESC, id DESC"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// Materialise the phase WBS nodes for an architecture-governed project.
///
/// Each phase exists exactly once: an existing row is matched by its case-insensitive
/// `meta.phase_code` or its legacy `Phase <code>` title, its meta is normalised to the lowercase
/// phase code on write, and no duplicate is inserted. New rows carry the lowercase
/// `meta.phase_code` and title `Phase <code>`.
pub async fn materialise_phases_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    phases: &[String],
) -> Result<Vec<Uuid>, ArchitectureStoreError> {
    let mut existing: Vec<(Uuid, Value, String)> = sqlx::query_as(
        "SELECT id, meta, title FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase'
          ORDER BY position, created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut ids = Vec::with_capacity(phases.len());
    for (position, raw_phase) in phases.iter().enumerate() {
        let phase = raw_phase.trim().to_ascii_lowercase();
        if !vocab::is_phase(&phase) {
            continue;
        }
        let title = format!("Phase {phase}");
        let found = existing.iter().position(|(_, meta, existing_title)| {
            // A valid `meta.phase_code` is authoritative; the legacy title is the fallback only
            // when the meta carries no valid phase code, the same rule phase_progress reads.
            let meta_phase = meta.get("phase_code");
            match meta_phase
                .and_then(Value::as_str)
                .map(|code| code.trim().to_ascii_lowercase())
                .filter(|code| vocab::is_phase(code))
            {
                Some(code) => code == phase,
                None => existing_title.trim().eq_ignore_ascii_case(&title),
            }
        });
        if let Some(index) = found {
            let (id, meta, _) = &existing[index];
            let id = *id;
            let meta = meta.clone();
            let current = meta
                .get("phase_code")
                .and_then(Value::as_str)
                .map(str::trim)
                .unwrap_or("");
            if current != phase {
                let updated = match &meta {
                    Value::Object(map) => {
                        let mut map = map.clone();
                        map.insert("phase_code".to_owned(), Value::String(phase.clone()));
                        Value::Object(map)
                    }
                    _ => json!({ "phase_code": phase.clone() }),
                };
                sqlx::query(
                    "UPDATE wbs_node
                        SET meta = $3, version = version + 1, updated_at = now()
                      WHERE tenant_id = $1 AND id = $2",
                )
                .bind(tenant.as_uuid())
                .bind(id)
                .bind(updated)
                .execute(&mut *conn)
                .await?;
                let (_, row_meta, row_title) = &mut existing[index];
                *row_meta = json!({ "phase_code": phase });
                row_title.clone_from(&title);
                ids.push(id);
            }
            continue;
        }
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO wbs_node
                (tenant_id, project_id, position, kind, title, status, meta)
             VALUES ($1, $2, $3, 'phase', $4, 'open', $5)
             RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(position as i64)
        .bind(&title)
        .bind(json!({ "phase_code": phase.clone() }))
        .fetch_one(&mut *conn)
        .await?;
        ids.push(id);
        existing.push((id, json!({ "phase_code": phase }), title));
    }
    Ok(ids)
}

/// Materialise the ADM's nine phase nodes (Preliminary, then A-H) on an architecture project.
///
/// `projects.create` and `pm.charter` call this through
/// `materialise_adm_phases_for_project_tx` for `project_type_code = "architecture"` and for any
/// project declaring `meta.adm_phase`; a project that is neither gets none.
pub async fn materialise_adm_phases_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<Uuid>, ArchitectureStoreError> {
    let phases: Vec<String> = vocab::PHASES
        .iter()
        .map(|phase| (*phase).to_owned())
        .collect();
    materialise_phases_tx(conn, tenant, project_id, &phases).await
}

/// Reconcile the ADM phase nodes for every architecture-governed project in the tenant:
/// `project_type_code = 'architecture'` or a valid `meta.adm_phase`. Idempotent; returns each
/// governed project and the ids of nodes inserted/normalised by this run (empty when current).
/// This is the backfill path for existing declared projects; it writes nothing until called.
pub async fn reconcile_adm_phases_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<(Uuid, Vec<Uuid>)>, ArchitectureStoreError> {
    let projects: Vec<(Uuid, Option<String>, Value)> = sqlx::query_as(
        "SELECT id, project_type_code, meta FROM project
          WHERE tenant_id = $1
          ORDER BY id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    let mut reconciled = Vec::new();
    for (project_id, project_type_code, meta) in projects {
        let declared = meta
            .get("adm_phase")
            .and_then(Value::as_str)
            .map(|phase| phase.trim().to_ascii_lowercase());
        let governed = project_type_code.as_deref() == Some("architecture")
            || declared.as_deref().is_some_and(vocab::is_phase);
        if !governed {
            continue;
        }
        let ids = materialise_adm_phases_tx(&mut *conn, tenant, project_id).await?;
        reconciled.push((project_id, ids));
    }
    Ok(reconciled)
}

/// True when a phase node status is not the terminal accepted state; such a node still blocks
/// both the snapshot's evidence for later phases and `advance_phase_tx`'s next phase.
pub(crate) fn phase_node_status_blocks(status: &str) -> bool {
    status != "accepted"
}

/// The earliest ADM phase before `phase` whose node exists and is not accepted.
pub(crate) fn earlier_unaccepted_phase<'a>(
    phase: &str,
    statuses: &'a [(String, String)],
) -> Option<&'a str> {
    let index = vocab::phase_index(phase)?;
    vocab::PHASES[..index].iter().find_map(|earlier| {
        statuses
            .iter()
            .find(|(code, status)| {
                code.as_str() == *earlier && phase_node_status_blocks(status.as_str())
            })
            .map(|(code, _)| code.as_str())
    })
}

/// The first phase node (in stored WBS order) that is not accepted.
pub(crate) fn first_unaccepted_phase(statuses: &[(String, String)]) -> Option<&str> {
    statuses
        .iter()
        .find(|(_, status)| phase_node_status_blocks(status.as_str()))
        .map(|(code, _)| code.as_str())
}

/// Materialise the nine ADM phase nodes when the project is architecture-governed: its type is
/// `architecture`, or it declares `meta.adm_phase` (matched case-insensitively).
pub async fn materialise_adm_phases_for_project_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    project_type_code: Option<&str>,
    meta: &Value,
) -> Result<Vec<Uuid>, ArchitectureStoreError> {
    let declared = meta
        .get("adm_phase")
        .and_then(Value::as_str)
        .map(|phase| phase.trim().to_ascii_lowercase());
    let governed = project_type_code == Some("architecture")
        || declared.as_deref().is_some_and(vocab::is_phase);
    if !governed {
        return Ok(Vec::new());
    }
    materialise_adm_phases_tx(conn, tenant, project_id).await
}

/// One artefact-type row as the phase gate reads it.
#[derive(Clone, Debug)]
pub(crate) struct GateArtifactType {
    /// The stable type key.
    pub key: String,
    /// The phase the type belongs to.
    pub phase_code: String,
    /// The plateau the type belongs to.
    pub plateau: String,
    /// Whether the standard marks it mandatory.
    pub mandatory: bool,
}

/// One `architecture_artifact_entry` row as the principles check reads it.
#[derive(Clone, Debug)]
pub(crate) struct GateArtifactEntry {
    /// First axis (the principle id in a catalogue).
    pub axis_a: String,
    /// Second axis (the principle short name in a catalogue).
    pub axis_b: String,
    /// The entry's cell value.
    pub value: Value,
}

/// One artefact row as the phase gate reads it.
#[derive(Clone, Debug)]
pub(crate) struct GateArtifact {
    /// Row id.
    pub id: String,
    /// Owning project.
    pub project_id: Option<String>,
    /// ADM phase.
    pub phase_code: String,
    /// Lifecycle status.
    pub status: String,
    /// The standard type's key, when the row names its type.
    pub type_key: Option<String>,
    /// Type-specific metadata, for the advance's model-binding check.
    pub meta: Value,
    /// The row this version supersedes.
    pub supersedes_id: Option<String>,
    /// The row that supersedes this version.
    pub superseded_by_id: Option<String>,
    /// When the row was created (newest-wins tie-break for a Preliminary catalogue).
    pub created_at: Option<DateTime<Utc>>,
    /// The catalogue/matrix entries, loaded for the Preliminary principles check.
    pub entries: Vec<GateArtifactEntry>,
}

/// One contract row as the phase gate reads it.
#[derive(Clone, Debug)]
pub(crate) struct GateContract {
    /// Row id.
    pub id: String,
    /// Owning project.
    pub project_id: String,
    /// Contract kind.
    pub kind: String,
    /// ADM phase.
    pub phase_code: String,
    /// draft | live | superseded.
    pub status: String,
    /// When approved.
    pub approved_at: Option<DateTime<Utc>>,
    /// When created.
    pub created_at: Option<DateTime<Utc>>,
}

/// One compliance review row as the phase gate reads it.
#[derive(Clone, Debug)]
pub(crate) struct GateReview {
    /// Row id.
    pub id: String,
    /// The project.
    pub project_id: String,
    /// The contract.
    pub contract_id: String,
    /// The one compliance level.
    pub level: String,
    /// Whether a phase-H outcome is recorded.
    pub has_outcome: bool,
    /// When reviewed.
    pub reviewed_at: Option<DateTime<Utc>>,
}

/// One waiver row as the phase gate reads it.
#[derive(Clone, Debug)]
pub(crate) struct GateWaiver {
    /// The review the waiver attaches to.
    pub review_id: String,
    /// True when the waiver is active and unexpired.
    pub active: bool,
}

/// The adopted profile as the phase gate reads it.
#[derive(Clone, Debug)]
pub(crate) struct GateProfile {
    /// `phase -> plateau -> [artifact_type keys]` (or `phase -> [keys]`).
    pub artifact_requirements: Value,
    /// `phase -> contract kind`.
    pub contract_kinds: Value,
}

/// What the phase gate resolved when the phase is satisfied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GateSatisfied {
    /// The approved artefact ids that satisfy the phase.
    pub artifact_ids: Vec<String>,
    /// The live contract the gate resolved, if any.
    pub contract_id: Option<String>,
    /// The compliance review the gate resolved, if any.
    pub review_id: Option<String>,
}

/// Why the phase gate refuses a phase.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum GateRefusal {
    /// The tenant has neither an adopted profile nor a standard.
    ProfileMissing,
    /// The profile's requirement map is malformed.
    ProfileInvalid(String),
    /// A mandatory approved artefact is missing.
    MissingMandatory(String),
    /// A required contract is not live.
    ContractNotLive(String),
    /// No live delivery contract exists at Phase G.
    DesignContractMissing,
    /// The delivery contract has no compliance review.
    ComplianceReviewMissing,
    /// A non-conformant or irrelevant review has no active waiver.
    ComplianceWaiverMissing,
    /// No live statement of intent exists for Phase G.
    StatementOfIntentMissing,
    /// Phase H has no typed outcome.
    OutcomeRequired,
    /// Phase H's outcome is not on the live delivery contract.
    OutcomeNotOnDeliveryContract,
    /// More than one phase-H outcome exists.
    OutcomeDuplicate,
    /// A Preliminary principles catalogue contradicts the PF-1 v5 snapshot.
    PrinciplesCatalogMismatch(String),
    /// Preliminary principle evidence (derivation/realization) is missing.
    PrinciplesEvidenceMissing(String),
}

impl GateRefusal {
    /// The action error code the refusal maps to (`architecture_*`).
    pub(crate) fn code(&self) -> &'static str {
        match self {
            GateRefusal::ProfileMissing => "architecture_profile_missing",
            GateRefusal::ProfileInvalid(_) => "architecture_profile_invalid",
            GateRefusal::MissingMandatory(_) => "architecture_artifact_missing",
            GateRefusal::ContractNotLive(_) => "architecture_contract_not_live",
            GateRefusal::DesignContractMissing => "architecture_contract_missing",
            GateRefusal::ComplianceReviewMissing => "architecture_review_missing",
            GateRefusal::ComplianceWaiverMissing => "architecture_review_non_conformant",
            GateRefusal::StatementOfIntentMissing => "architecture_soi_missing",
            GateRefusal::OutcomeRequired => "architecture_outcome_required",
            GateRefusal::OutcomeNotOnDeliveryContract => {
                "architecture_outcome_not_on_delivery_contract"
            }
            GateRefusal::OutcomeDuplicate => "conflict",
            GateRefusal::PrinciplesCatalogMismatch(_) => "architecture_principles_catalog_mismatch",
            GateRefusal::PrinciplesEvidenceMissing(_) => "architecture_principles_evidence_missing",
        }
    }

    /// The human-readable detail of the refusal.
    pub(crate) fn detail(&self) -> String {
        match self {
            GateRefusal::ProfileMissing => {
                "the tenant has no ADM profile for this key; tailor and adopt one before advancing a phase".to_owned()
            }
            GateRefusal::ProfileInvalid(detail) => detail.clone(),
            GateRefusal::MissingMandatory(detail) => {
                format!("the phase is missing the mandatory approved artefact {detail:?}")
            }
            GateRefusal::ContractNotLive(detail) => {
                format!("the phase's contract {detail:?} is not live")
            }
            GateRefusal::DesignContractMissing => {
                "the delivery project has no live architecture contract".to_owned()
            }
            GateRefusal::ComplianceReviewMissing => {
                "Phase G needs a compliance review of the live delivery contract".to_owned()
            }
            GateRefusal::ComplianceWaiverMissing => {
                "a non-conformant Phase-G review needs an active, unexpired waiver".to_owned()
            }
            GateRefusal::StatementOfIntentMissing => {
                "the delivery project has no live statement_of_intent contract for Phase G".to_owned()
            }
            GateRefusal::OutcomeRequired => {
                "the phase-H review has no recorded change or kata outcome".to_owned()
            }
            GateRefusal::OutcomeNotOnDeliveryContract => {
                "the phase-H outcome is not recorded on the project's live delivery contract".to_owned()
            }
            GateRefusal::OutcomeDuplicate => {
                "exactly one outcome review may govern a project".to_owned()
            }
            GateRefusal::PrinciplesCatalogMismatch(detail) => detail.clone(),
            GateRefusal::PrinciplesEvidenceMissing(missing) => {
                format!("the Preliminary principles evidence is missing {missing}")
            }
        }
    }
}

/// Map a shared gate refusal onto the store error vocabulary.
fn gate_refusal_error(refusal: GateRefusal) -> ArchitectureStoreError {
    match refusal {
        GateRefusal::ProfileMissing => ArchitectureRule::NoProfile.into(),
        GateRefusal::ProfileInvalid(detail) => ArchitectureRule::ProfileInvalid(detail).into(),
        GateRefusal::MissingMandatory(detail) => ArchitectureRule::MissingMandatory(detail).into(),
        GateRefusal::ContractNotLive(detail) => ArchitectureRule::ContractNotLive(detail).into(),
        GateRefusal::DesignContractMissing => ArchitectureRule::DesignContractMissing.into(),
        GateRefusal::ComplianceReviewMissing => ArchitectureRule::ComplianceReviewMissing.into(),
        GateRefusal::ComplianceWaiverMissing => ArchitectureRule::ComplianceWaiverMissing.into(),
        GateRefusal::StatementOfIntentMissing => ArchitectureRule::StatementOfIntentMissing.into(),
        GateRefusal::OutcomeRequired => ArchitectureRule::OutcomeRequired.into(),
        GateRefusal::OutcomeNotOnDeliveryContract => {
            ArchitectureRule::OutcomeNotOnDeliveryContract.into()
        }
        GateRefusal::OutcomeDuplicate => ArchitectureStoreError::Conflict {
            what: "phase-H outcome",
            why: "exactly one outcome review may govern a project",
        },
        GateRefusal::PrinciplesCatalogMismatch(detail) => {
            ArchitectureRule::PrinciplesCatalogMismatch { detail }.into()
        }
        GateRefusal::PrinciplesEvidenceMissing(missing) => {
            ArchitectureRule::PrinciplesEvidenceMissing { missing }.into()
        }
    }
}

/// Read one set entry's artifact_type keys: non-empty strings, deduplicated in order.
fn gate_profile_keys(items: &[Value], phase: &str) -> Result<Vec<String>, GateRefusal> {
    let mut keys: Vec<String> = Vec::with_capacity(items.len());
    for item in items {
        let key = item
            .as_str()
            .filter(|key| !key.trim().is_empty())
            .ok_or_else(|| {
                GateRefusal::ProfileInvalid(format!(
                    "phase {phase}'s artefact requirements must be artifact_type keys"
                ))
            })?;
        if !keys.iter().any(|seen| seen.as_str() == key) {
            keys.push(key.to_owned());
        }
    }
    Ok(keys)
}

/// The alternative approved sets that satisfy one phase's gate.
///
/// The ONE rule both `advance_phase_tx` and the snapshot's `phase_progress` read: the profile
/// supplies the sets (one per plateau, or one bare array); the standard's
/// `artifact_type.mandatory` rows for the phase join EVERY set, so a profile cannot subtract
/// them. An absent, empty or malformed entry is refused, never treated as satisfied.
pub(crate) fn gate_mandatory_sets(
    phase: &str,
    profile: Option<&GateProfile>,
    standard: &[GateArtifactType],
) -> Result<Vec<Vec<String>>, GateRefusal> {
    if profile.is_none() && standard.is_empty() {
        return Err(GateRefusal::ProfileMissing);
    }
    if let Some(profile) = profile
        && !matches!(
            profile.artifact_requirements,
            Value::Null | Value::Object(_)
        )
    {
        return Err(GateRefusal::ProfileInvalid(
            "artifact_requirements must be an object keyed by phase".to_owned(),
        ));
    }
    let requirement = profile
        .and_then(|profile| profile.artifact_requirements.get(phase))
        .filter(|value| !value.is_null());
    let mut sets: Vec<Vec<String>> = match requirement {
        Some(entry) => match entry {
            Value::Array(items) => {
                let set = gate_profile_keys(items, phase)?;
                if set.is_empty() {
                    return Err(GateRefusal::MissingMandatory(format!(
                        "{phase}: the profile names an empty requirement set"
                    )));
                }
                vec![set]
            }
            Value::Object(plateaus) if !plateaus.is_empty() => {
                let mut sets = Vec::with_capacity(plateaus.len());
                for (plateau, items) in plateaus {
                    if !vocab::is_plateau(plateau) {
                        return Err(GateRefusal::ProfileInvalid(format!(
                            "phase {phase}'s plateau {plateau:?} is not one of the standard's plateaus"
                        )));
                    }
                    let Value::Array(items) = items else {
                        return Err(GateRefusal::ProfileInvalid(format!(
                            "phase {phase}'s plateau {plateau} must be an array of artifact_type keys"
                        )));
                    };
                    let set = gate_profile_keys(items, phase)?;
                    if set.is_empty() {
                        return Err(GateRefusal::MissingMandatory(format!(
                            "{phase}: the profile names an empty requirement set"
                        )));
                    }
                    sets.push(set);
                }
                sets
            }
            Value::Object(_) => {
                return Err(GateRefusal::MissingMandatory(format!(
                    "{phase}: the profile names no requirement set"
                )));
            }
            _ => {
                return Err(GateRefusal::ProfileInvalid(format!(
                    "phase {phase}'s requirements must be an array or a plateau map"
                )));
            }
        },
        None => {
            let mut by_plateau: std::collections::BTreeMap<String, Vec<String>> =
                std::collections::BTreeMap::new();
            for row in standard {
                if row.phase_code == phase && row.mandatory {
                    by_plateau
                        .entry(row.plateau.clone())
                        .or_default()
                        .push(row.key.clone());
                }
            }
            by_plateau.into_values().collect()
        }
    };
    if sets.is_empty() {
        // A phase with no standard mandatory rows and no profile entry has nothing to prove it
        // was done; the advance refuses it as a missing mandatory artefact.
        return Err(GateRefusal::MissingMandatory(String::new()));
    }
    for key in sets.iter().flatten() {
        if !standard
            .iter()
            .any(|known| known.key.as_str() == key.as_str())
        {
            return Err(GateRefusal::ProfileInvalid(format!(
                "{key:?} is not an artifact_type of this tenant"
            )));
        }
    }
    let mandatory: Vec<&str> = standard
        .iter()
        .filter(|row| row.mandatory && row.phase_code == phase)
        .map(|row| row.key.as_str())
        .collect();
    for set in &mut sets {
        for key in &mandatory {
            if !set.iter().any(|seen| seen.as_str() == *key) {
                set.push((*key).to_owned());
            }
        }
    }
    Ok(sets)
}

/// Whether `candidate` is the later live delivery contract under the gate's ordering
/// (`approved_at DESC NULLS LAST, id DESC`).
fn delivery_contract_is_later_than(candidate: &GateContract, current: &GateContract) -> bool {
    match (&candidate.approved_at, &current.approved_at) {
        (Some(a), Some(b)) => a > b || (a == b && candidate.id > current.id),
        (Some(_), None) => true,
        (None, Some(_)) => false,
        (None, None) => candidate.id > current.id,
    }
}

/// The contract created most recently, for naming the contract that is not live.
fn latest_contract<'a>(
    contracts: &'a [GateContract],
    project_id: &str,
) -> Option<&'a GateContract> {
    let mut latest: Option<&GateContract> = None;
    for contract in contracts.iter().filter(|c| c.project_id == project_id) {
        let replace = match latest {
            None => true,
            Some(current) => match (&contract.created_at, &current.created_at) {
                (Some(a), Some(b)) => a > b || (a == b && contract.id > current.id),
                (Some(_), None) => true,
                (None, Some(_)) => false,
                (None, None) => contract.id > current.id,
            },
        };
        if replace {
            latest = Some(contract);
        }
    }
    latest
}

/// The Phase-G design gate over loaded rows: a live delivery contract, its one compliance
/// review, an active unexpired waiver when the verdict is non_conformant or irrelevant, and a
/// live statement of intent.
pub(crate) fn evaluate_design_gate_g(
    project_id: &str,
    contracts: &[GateContract],
    reviews: &[GateReview],
    waivers: &[GateWaiver],
) -> Result<(String, String), GateRefusal> {
    let mut delivery: Option<&GateContract> = None;
    for contract in contracts.iter().filter(|c| {
        c.project_id == project_id && c.kind == "delivery_contract" && c.status == "live"
    }) {
        let replace =
            delivery.is_none_or(|current| delivery_contract_is_later_than(contract, current));
        if replace {
            delivery = Some(contract);
        }
    }
    let Some(contract) = delivery else {
        return match latest_contract(contracts, project_id) {
            Some(other) => Err(GateRefusal::ContractNotLive(format!(
                "{} is {}",
                other.kind, other.status
            ))),
            None => Err(GateRefusal::DesignContractMissing),
        };
    };
    let mut review: Option<&GateReview> = None;
    for candidate in reviews.iter().filter(|r| r.contract_id == contract.id) {
        let replace = match review {
            None => true,
            Some(current) => match (&candidate.reviewed_at, &current.reviewed_at) {
                (Some(a), Some(b)) => a > b || (a == b && candidate.id > current.id),
                (Some(_), None) => true,
                (None, Some(_)) => false,
                (None, None) => candidate.id > current.id,
            },
        };
        if replace {
            review = Some(candidate);
        }
    }
    let Some(review) = review else {
        return Err(GateRefusal::ComplianceReviewMissing);
    };
    if matches!(review.level.as_str(), "non_conformant" | "irrelevant")
        && !waivers
            .iter()
            .any(|waiver| waiver.active && waiver.review_id == review.id)
    {
        return Err(GateRefusal::ComplianceWaiverMissing);
    }
    let has_soi = contracts.iter().any(|c| {
        c.project_id == project_id && c.kind == "statement_of_intent" && c.status == "live"
    });
    if !has_soi {
        return Err(GateRefusal::StatementOfIntentMissing);
    }
    Ok((contract.id.clone(), review.id.clone()))
}

/// Evaluate one phase gate from rows. This is the ONE phase-gate rule: `advance_phase_tx`
/// loads the database rows into these structures, and the snapshot's `phase_progress` maps its
/// already-loaded JSON rows into the same structures, so the cell and the advance cannot
/// disagree.
#[allow(clippy::too_many_arguments)]
pub(crate) fn evaluate_phase_gate(
    phase: &str,
    project_id: &str,
    profile: Option<&GateProfile>,
    standard: &[GateArtifactType],
    artifacts: &[GateArtifact],
    contracts: &[GateContract],
    reviews: &[GateReview],
    waivers: &[GateWaiver],
) -> Result<GateSatisfied, GateRefusal> {
    let sets = gate_mandatory_sets(phase, profile, standard)?;
    let mut artifact_ids: Option<Vec<String>> = None;
    let mut first_missing: Option<String> = None;
    for set in &sets {
        let mut ids = Vec::with_capacity(set.len());
        let mut missing = None;
        for key in set {
            let found = artifacts
                .iter()
                .filter(|artifact| {
                    artifact.project_id.as_deref() == Some(project_id)
                        && artifact.phase_code == phase
                        && artifact.status == "approved"
                        && artifact.type_key.as_deref() == Some(key.as_str())
                })
                // The same rows reach the gate in different order from the advance and from the
                // snapshot; resolving by id makes both name the same artefact.
                .min_by(|left, right| left.id.cmp(&right.id));
            match found {
                Some(artifact) => ids.push(artifact.id.clone()),
                None => {
                    missing = Some(key.clone());
                    break;
                }
            }
        }
        match missing {
            None => {
                artifact_ids = Some(ids);
                break;
            }
            Some(key) => {
                first_missing.get_or_insert(key);
            }
        }
    }
    let artifact_ids = artifact_ids
        .ok_or_else(|| GateRefusal::MissingMandatory(first_missing.unwrap_or_default()))?;
    let mut contract_id: Option<String> = None;
    let mut review_id: Option<String> = None;
    let rule = vocab::phase_rule(phase);
    // Phase G is the design gate for every delivery project, whatever its track. The gate runs
    // BEFORE the profile's required-kind check, so a missing or unlive SoI refuses as
    // StatementOfIntentMissing (`architecture_soi_missing`), not as ContractNotLive.
    if rule.is_some_and(|rule| rule.closes_on_design_gate) {
        let (contract, review) = evaluate_design_gate_g(project_id, contracts, reviews, waivers)?;
        contract_id = Some(contract);
        review_id = Some(review);
    }
    let required_kind = profile
        .and_then(|profile| profile.contract_kinds.get(phase))
        .and_then(|value| match value {
            Value::String(kind) if kind != "none" => Some(kind.clone()),
            _ => None,
        });
    if let Some(kind) = required_kind {
        let live = contracts.iter().find(|c| {
            c.project_id == project_id
                && c.kind == kind
                && c.phase_code == phase
                && c.status == "live"
        });
        match live {
            Some(contract) => {
                contract_id.get_or_insert_with(|| contract.id.clone());
            }
            None => return Err(GateRefusal::ContractNotLive(kind)),
        }
    }
    if rule.is_some_and(|rule| rule.closes_on_typed_outcome) {
        let mut outcomes: Vec<(&GateReview, &GateContract)> = Vec::new();
        for review in reviews
            .iter()
            .filter(|r| r.project_id == project_id && r.has_outcome)
        {
            if let Some(contract) = contracts
                .iter()
                .find(|c| c.id == review.contract_id && c.project_id == review.project_id)
            {
                outcomes.push((review, contract));
            }
        }
        match outcomes.as_slice() {
            [] => return Err(GateRefusal::OutcomeRequired),
            [(review, contract)]
                if contract.status == "live" && contract.kind == "delivery_contract" =>
            {
                review_id = Some(review.id.clone());
            }
            [_] => return Err(GateRefusal::OutcomeNotOnDeliveryContract),
            _ => return Err(GateRefusal::OutcomeDuplicate),
        }
    }
    Ok(GateSatisfied {
        artifact_ids,
        contract_id,
        review_id,
    })
}

/// The row `load_gate_artifacts_tx` reads from `architecture_artifact` with its type key.
#[derive(sqlx::FromRow)]
struct GateArtifactRow {
    id: Uuid,
    project_id: Option<Uuid>,
    phase_code: String,
    status: String,
    type_key: Option<String>,
    meta: Value,
    supersedes_id: Option<Uuid>,
    superseded_by_id: Option<Uuid>,
    created_at: DateTime<Utc>,
}

/// Load the artefact rows the gate reads for one project. Ordered by `created_at, id` so the
/// gate and the Preliminary principles check see one deterministic order.
async fn load_gate_artifacts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<GateArtifact>, ArchitectureStoreError> {
    let rows: Vec<GateArtifactRow> = sqlx::query_as(
        "SELECT a.id, a.project_id, a.phase_code, a.status, t.key AS type_key, a.meta,
                a.supersedes_id, a.superseded_by_id, a.created_at
           FROM architecture_artifact a
           LEFT JOIN artifact_type t
             ON t.id = a.artifact_type_id AND t.tenant_id = a.tenant_id
          WHERE a.tenant_id = $1 AND a.project_id = $2
          ORDER BY a.created_at, a.id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| GateArtifact {
            id: row.id.to_string(),
            project_id: row.project_id.map(|id| id.to_string()),
            phase_code: row.phase_code,
            status: row.status,
            type_key: row.type_key,
            meta: row.meta,
            supersedes_id: row.supersedes_id.map(|id| id.to_string()),
            superseded_by_id: row.superseded_by_id.map(|id| id.to_string()),
            created_at: Some(row.created_at),
            entries: Vec::new(),
        })
        .collect())
}

/// The row tuple `load_gate_contracts_tx` reads from `architecture_contract`.
type GateContractRow = (
    Uuid,
    Uuid,
    String,
    String,
    String,
    Option<DateTime<Utc>>,
    DateTime<Utc>,
);

/// Load the contract rows the gate reads for one project.
async fn load_gate_contracts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<GateContract>, ArchitectureStoreError> {
    let rows: Vec<GateContractRow> = sqlx::query_as(
        "SELECT id, project_id, kind, phase_code, status, approved_at, created_at
           FROM architecture_contract
          WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, project_id, kind, phase_code, status, approved_at, created_at)| GateContract {
                id: id.to_string(),
                project_id: project_id.to_string(),
                kind,
                phase_code,
                status,
                approved_at,
                created_at: Some(created_at),
            },
        )
        .collect())
}

/// Load the compliance review rows the gate reads for one project.
async fn load_gate_reviews_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<GateReview>, ArchitectureStoreError> {
    let rows: Vec<(Uuid, Uuid, Uuid, String, bool, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, project_id, contract_id, level, (outcome IS NOT NULL), reviewed_at
           FROM architecture_compliance_review
          WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, project_id, contract_id, level, has_outcome, reviewed_at)| GateReview {
                id: id.to_string(),
                project_id: project_id.to_string(),
                contract_id: contract_id.to_string(),
                level,
                has_outcome,
                reviewed_at: Some(reviewed_at),
            },
        )
        .collect())
}

/// Load the active unexpired waiver rows the gate reads for one project's reviews.
async fn load_gate_waivers_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<GateWaiver>, ArchitectureStoreError> {
    let rows: Vec<Uuid> = sqlx::query_scalar(
        "SELECT w.review_id
           FROM architecture_waiver w
           JOIN architecture_compliance_review r
             ON r.tenant_id = w.tenant_id AND r.id = w.review_id
          WHERE w.tenant_id = $1 AND r.project_id = $2
            AND w.status = 'active' AND w.reassessment_at > now()",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|review_id| GateWaiver {
            review_id: review_id.to_string(),
            active: true,
        })
        .collect())
}

/// Map the store's standard rows into the gate's flat vocabulary.
fn gate_standard(standard: &[ArtifactTypeRecord]) -> Vec<GateArtifactType> {
    standard
        .iter()
        .map(|row| GateArtifactType {
            key: row.key.clone(),
            phase_code: row.phase_code.clone(),
            plateau: row.plateau.clone(),
            mandatory: row.mandatory,
        })
        .collect()
}

/// Map a profile record into the gate's flat vocabulary.
fn gate_profile(profile: &ProfileRecord) -> GateProfile {
    GateProfile {
        artifact_requirements: profile.artifact_requirements.clone(),
        contract_kinds: profile.contract_kinds.clone(),
    }
}

/// Whether one approval row authorises a phase advance for this project and phase: approved at
/// gate `architecture.phases_advance`, scoped to the project (row project_id or
/// `meta.proposed_input.project_id`) and naming the phase in `meta.proposed_input.phase_code`.
fn phase_advance_approval_matches(
    approval_project: Option<&str>,
    meta: &Value,
    project_text: &str,
    phase: &str,
) -> bool {
    if approval_project.is_some_and(|id| id != project_text) {
        return false;
    }
    let Some(proposed) = meta.get("proposed_input").and_then(Value::as_object) else {
        return false;
    };
    let phase_matches = proposed
        .get("phase_code")
        .and_then(Value::as_str)
        .map(|code| code.trim().eq_ignore_ascii_case(phase))
        .unwrap_or(false);
    let proposed_project = proposed.get("project_id").and_then(Value::as_str);
    let approval_project_matches = approval_project == Some(project_text);
    let proposed_project_matches = proposed_project.is_some_and(|id| id == project_text);
    // An approval must name this project wherever it names a project at all; a row scoped to
    // the project may omit the proposed input's project_id, but it may not name another one.
    let project_matches = approval_project_matches || proposed_project_matches;
    let conflict =
        approval_project_matches && proposed_project.is_some_and(|id| id != project_text);
    phase_matches && project_matches && !conflict
}

/// Validate the approval a phase advance names: an approved approval at gate
/// `architecture.phases_advance` for this project and phase. A named approval must itself
/// match; when no id is named (e.g. an MCP call, which carries no call-level approval id), the
/// newest approved matching approval for the project and phase is resolved.
async fn require_phase_advance_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    phase: &str,
    approval_id: Option<Uuid>,
) -> Result<Uuid, ArchitectureStoreError> {
    let refused =
        || ArchitectureStoreError::Illegal(ArchitectureRule::PhaseAdvanceApprovalRequired);
    let project_text = project_id.to_string();
    if let Some(approval_id) = approval_id {
        let row: Option<(String, String, Option<String>, Value)> = sqlx::query_as(
            "SELECT status, gate, project_id::text, meta
               FROM approval WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(approval_id)
        .fetch_optional(&mut *conn)
        .await?;
        let Some((status, gate, approval_project, meta)) = row else {
            return Err(refused());
        };
        if status != "approved"
            || gate != "architecture.phases_advance"
            || !phase_advance_approval_matches(
                approval_project.as_deref(),
                &meta,
                &project_text,
                phase,
            )
        {
            return Err(refused());
        }
        return Ok(approval_id);
    }
    let rows: Vec<(Uuid, Option<String>, Value)> = sqlx::query_as(
        "SELECT id, project_id::text, meta FROM approval
          WHERE tenant_id = $1 AND gate = 'architecture.phases_advance' AND status = 'approved'
          ORDER BY created_at DESC, id DESC",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    rows.into_iter()
        .find(|(_, approval_project, meta)| {
            phase_advance_approval_matches(approval_project.as_deref(), meta, &project_text, phase)
        })
        .map(|(id, _, _)| id)
        .ok_or_else(refused)
}

/// The PF-1 v5 principles catalogue snapshot (`docs/architecture/principles/catalogue.v5.json`),
/// embedded so the Preliminary phase gate validates the approved catalogue against the same
/// committed snapshot `scripts/ci/check-principles.py` checks.
const PRINCIPLES_V5_SNAPSHOT: &str =
    include_str!("../../../docs/architecture/principles/catalogue.v5.json");

/// The expected principles from the committed snapshot: the entry ids `AP-01…AP-33` in order,
/// the snapshot hash, and each snapshot entry used for content verification when a catalogue
/// carries no `meta.snapshot_sha256`.
struct PrinciplesSnapshot {
    ids: Vec<String>,
    snapshot_sha256: String,
    entries: Vec<Value>,
}

fn principles_snapshot() -> Result<&'static PrinciplesSnapshot, GateRefusal> {
    static PARSED: std::sync::OnceLock<Result<PrinciplesSnapshot, ()>> = std::sync::OnceLock::new();
    match PARSED.get_or_init(|| {
        let value: Value = serde_json::from_str(PRINCIPLES_V5_SNAPSHOT).map_err(|_| ())?;
        let entries = value
            .get("entries")
            .and_then(Value::as_array)
            .ok_or(())?
            .clone();
        let ids = entries
            .iter()
            .map(|entry| entry.get("id").and_then(Value::as_str).map(str::to_owned))
            .collect::<Option<Vec<String>>>()
            .ok_or(())?;
        let snapshot_sha256 = value
            .get("snapshot_sha256")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or(())?;
        if ids.is_empty() || snapshot_sha256.is_empty() || ids.len() != entries.len() {
            return Err(());
        }
        Ok(PrinciplesSnapshot {
            ids,
            snapshot_sha256,
            entries,
        })
    }) {
        Ok(snapshot) => Ok(snapshot),
        Err(_) => Err(GateRefusal::PrinciplesCatalogMismatch(
            "the embedded PF-1 v5 snapshot is unreadable".to_owned(),
        )),
    }
}

/// Compare the entries of a catalogue with no `meta.snapshot_sha256` to the snapshot's entries.
/// The three normative catalogue fields are required to match; any other snapshot field the row
/// carries must match too. Returns the first named mismatch.
fn principles_entries_content_mismatch(
    catalog: &GateArtifact,
    snapshot: &PrinciplesSnapshot,
) -> Option<String> {
    for (index, entry) in catalog.entries.iter().enumerate() {
        let Some(ap) = snapshot.ids.get(index).map(String::as_str) else {
            continue;
        };
        let Some(expected) = snapshot.entries.get(index) else {
            continue;
        };
        let Some(value) = entry.value.as_object() else {
            return Some(format!(
                "the principles_catalog {} entries content mismatches the snapshot at {ap}: the entry value is not an object",
                catalog.id
            ));
        };
        for field in ["statement", "rationale", "implications"] {
            let want = expected.get(field).and_then(Value::as_str).unwrap_or("");
            match value.get(field).and_then(Value::as_str) {
                Some(got) if got == want => {}
                Some(got) => {
                    return Some(format!(
                        "the principles_catalog {} entries content mismatches the snapshot at {ap}: field {field:?} is {got:?}, the snapshot has {want:?}",
                        catalog.id
                    ));
                }
                None => {
                    return Some(format!(
                        "the principles_catalog {} entries content mismatches the snapshot at {ap}: field {field:?} is missing",
                        catalog.id
                    ));
                }
            }
        }
        let want_short = expected
            .get("short_name")
            .and_then(Value::as_str)
            .unwrap_or("");
        if entry.axis_b.trim() != want_short {
            return Some(format!(
                "the principles_catalog {} entries content mismatches the snapshot at {ap}: field \"axis_b\" is {:?}, the snapshot short_name is {want_short:?}",
                catalog.id,
                entry.axis_b.trim()
            ));
        }
        for field in ["short_name", "enforcement", "category", "origin"] {
            if value
                .get(field)
                .is_some_and(|got| expected.get(field).is_some_and(|want| got != want))
            {
                return Some(format!(
                    "the principles_catalog {} entries content mismatches the snapshot at {ap}: field {field:?} differs",
                    catalog.id
                ));
            }
        }
    }
    None
}

/// The ONE Preliminary principles rule, shared by `advance_phase_tx` and the snapshot's
/// `phase_progress` (the same rows and entries in both). A Preliminary advance selects the
/// newest approved, non-superseded `principles_catalog` for the project (ordered by
/// `created_at, id`; a row named as `supersedes_id` by another row or carrying
/// `superseded_by_id` is excluded). Its 33 `AP-01…AP-33` keys must match the embedded PF-1 v5
/// snapshot; a pinned `meta.snapshot_sha256` must equal the snapshot hash, and the entry content
/// is always verified against the snapshot entries. Both approved
/// `principle_derivation` and `principle_realization` artefacts must exist. A tenant with no
/// approved principles catalogue falls through to the ordinary missing-mandatory refusal.
pub(crate) fn preliminary_principles_check(
    project_id: &str,
    artifacts: &[GateArtifact],
) -> Result<(), GateRefusal> {
    let mut candidates: Vec<&GateArtifact> = artifacts
        .iter()
        .filter(|artifact| {
            artifact.project_id.as_deref() == Some(project_id)
                && artifact.phase_code.eq_ignore_ascii_case("preliminary")
                && artifact.type_key.as_deref() == Some("principles_catalog")
        })
        .collect();
    candidates.sort_by(|left, right| {
        (left.created_at, left.id.as_str()).cmp(&(right.created_at, right.id.as_str()))
    });
    let superseded_ids: std::collections::HashSet<String> = artifacts
        .iter()
        .filter(|artifact| artifact.project_id.as_deref() == Some(project_id))
        .filter_map(|artifact| artifact.supersedes_id.clone())
        .collect();
    let mut live: Vec<&GateArtifact> = candidates
        .iter()
        .copied()
        .filter(|artifact| {
            artifact.status == "approved"
                && artifact.superseded_by_id.is_none()
                && !superseded_ids.contains(&artifact.id)
        })
        .collect();
    if live.is_empty() {
        // Deterministic: the newest approved (superseded) catalogue is named.
        if let Some(old) = candidates
            .iter()
            .rev()
            .copied()
            .find(|artifact| artifact.status == "approved")
        {
            return Err(GateRefusal::PrinciplesCatalogMismatch(format!(
                "the approved principles_catalog {} is superseded; no live approved principles_catalog exists for the project",
                old.id
            )));
        }
        return Ok(());
    }
    // Deterministic newest: created_at DESC, id DESC (the same tie-break as `row_is_later`).
    live.sort_by(|left, right| {
        (left.created_at, left.id.as_str()).cmp(&(right.created_at, right.id.as_str()))
    });
    let Some(catalog) = live.last().copied() else {
        return Ok(());
    };
    let snapshot = principles_snapshot()?;
    let keys: Vec<String> = catalog
        .entries
        .iter()
        .map(|entry| entry.axis_a.trim().to_owned())
        .collect();
    if keys.len() != snapshot.ids.len() {
        return Err(GateRefusal::PrinciplesCatalogMismatch(format!(
            "the principles_catalog {} carries {} entries; the PF-1 v5 snapshot has {} entries AP-01…AP-33",
            catalog.id,
            keys.len(),
            snapshot.ids.len()
        )));
    }
    if keys != snapshot.ids {
        let missing: Vec<&str> = snapshot
            .ids
            .iter()
            .filter(|want| !keys.contains(*want))
            .map(String::as_str)
            .collect();
        let unexpected: Vec<&str> = keys
            .iter()
            .filter(|seen| !snapshot.ids.contains(*seen))
            .map(String::as_str)
            .collect();
        let detail = if missing.is_empty() && unexpected.is_empty() {
            format!(
                "the principles_catalog {} keys are not the snapshot's AP-01…AP-33 order: {keys:?}",
                catalog.id
            )
        } else {
            format!(
                "the principles_catalog {} keys mismatch the snapshot: missing {missing:?}, unexpected {unexpected:?}",
                catalog.id
            )
        };
        return Err(GateRefusal::PrinciplesCatalogMismatch(detail));
    }
    match catalog.meta.get("snapshot_sha256") {
        None | Some(Value::Null) => {}
        Some(Value::String(raw)) if raw.trim().is_empty() => {
            return Err(GateRefusal::PrinciplesCatalogMismatch(format!(
                "the principles_catalog {} names an empty meta.snapshot_sha256; the PF-1 v5 snapshot hash is {}",
                catalog.id, snapshot.snapshot_sha256
            )));
        }
        Some(Value::String(raw)) => {
            let recorded = raw.trim();
            if recorded != snapshot.snapshot_sha256 {
                return Err(GateRefusal::PrinciplesCatalogMismatch(format!(
                    "the principles_catalog {} snapshot_sha256 {recorded:?} mismatches the PF-1 v5 snapshot hash {}",
                    catalog.id, snapshot.snapshot_sha256
                )));
            }
        }
        Some(_) => {
            return Err(GateRefusal::PrinciplesCatalogMismatch(format!(
                "the principles_catalog {} meta.snapshot_sha256 is not a string; the PF-1 v5 snapshot hash is {}",
                catalog.id, snapshot.snapshot_sha256
            )));
        }
    }
    // The entries content is always verified against the snapshot too: a pinned correct hash
    // does not make tampered entries acceptable.
    if let Some(detail) = principles_entries_content_mismatch(catalog, snapshot) {
        return Err(GateRefusal::PrinciplesCatalogMismatch(detail));
    }
    let mut missing_evidence: Vec<&str> = Vec::new();
    for key in ["principle_derivation", "principle_realization"] {
        let present = artifacts.iter().any(|artifact| {
            artifact.project_id.as_deref() == Some(project_id)
                && artifact.phase_code.eq_ignore_ascii_case("preliminary")
                && artifact.status == "approved"
                && artifact.type_key.as_deref() == Some(key)
        });
        if !present {
            missing_evidence.push(key);
        }
    }
    if !missing_evidence.is_empty() {
        return Err(GateRefusal::PrinciplesEvidenceMissing(
            missing_evidence.join(", "),
        ));
    }
    Ok(())
}

/// Load the entries of the project's Preliminary principles catalogues before running the
/// shared Preliminary principles check on the advance path.
async fn load_preliminary_catalog_entries_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    artifacts: &mut [GateArtifact],
) -> Result<(), ArchitectureStoreError> {
    for artifact in artifacts.iter_mut() {
        if artifact.phase_code.eq_ignore_ascii_case("preliminary")
            && artifact.type_key.as_deref() == Some("principles_catalog")
        {
            let Ok(id) = Uuid::parse_str(&artifact.id) else {
                continue;
            };
            let entries = list_entries_tx(&mut *conn, tenant, id).await?;
            artifact.entries = entries
                .into_iter()
                .map(|entry| GateArtifactEntry {
                    axis_a: entry.axis_a,
                    axis_b: entry.axis_b,
                    value: entry.value,
                })
                .collect();
        }
    }
    Ok(())
}

/// Advance-path wrapper: load the catalogue entries and apply the shared Preliminary principles
/// rule, mapping its refusal onto the store error vocabulary.
async fn validate_preliminary_principles_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: &str,
    artifacts: &mut [GateArtifact],
) -> Result<(), ArchitectureStoreError> {
    load_preliminary_catalog_entries_tx(&mut *conn, tenant, artifacts).await?;
    preliminary_principles_check(project_id, artifacts).map_err(gate_refusal_error)
}

/// The project's ADM phase nodes as `(id, phase, status)`, in tree order.
async fn load_phase_nodes_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<(Uuid, String, String)>, ArchitectureStoreError> {
    let raw_nodes: Vec<(Uuid, Option<String>, String, String)> = sqlx::query_as(
        "SELECT id, meta->>'phase_code', status, title FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'phase'
          ORDER BY position, created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await?;
    // Match the phase case-insensitively by meta.phase_code, falling back to a legacy
    // `Phase <code>` title, the same rule materialise_phases_tx uses.
    Ok(raw_nodes
        .into_iter()
        .filter_map(|(id, code, status, title)| {
            let phase = code
                .map(|code| code.trim().to_ascii_lowercase())
                .filter(|code| vocab::is_phase(code))
                .or_else(|| {
                    let lower = title.trim().to_ascii_lowercase();
                    let code = lower.strip_prefix("phase ")?.trim().to_owned();
                    vocab::is_phase(&code).then_some(code)
                })?;
            Some((id, phase, status))
        })
        .collect())
}

/// The artefact ids a satisfied gate resolved.
fn gate_artifact_ids(satisfied: &GateSatisfied) -> Vec<Uuid> {
    satisfied
        .artifact_ids
        .iter()
        .filter_map(|raw| Uuid::parse_str(raw).ok())
        .collect()
}

/// Evaluate one phase's gate over the stored rows, or return its refusal. The phase advance and
/// a maturity claim both read this, so a claim cannot rest on what the advance would refuse.
async fn satisfied_phase_gate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    phase: &str,
    profile: Option<&ProfileRecord>,
) -> Result<GateSatisfied, ArchitectureStoreError> {
    // The ONE gate rule (shared with the snapshot's `phase_progress`): the profile's mandatory
    // sets joined with the standard's mandatory rows, the profile's live contract kind, the
    // Phase-G design gate, and the Phase-H exactly-one outcome.
    let standard_records = list_standard_tx(&mut *conn, tenant).await?;
    let standard = gate_standard(&standard_records);
    let profile_view = profile.map(gate_profile);
    let mut artifacts = load_gate_artifacts_tx(&mut *conn, tenant, project_id).await?;
    let project_text = project_id.to_string();
    if phase == "preliminary" {
        validate_preliminary_principles_tx(&mut *conn, tenant, &project_text, &mut artifacts)
            .await?;
    }
    let contracts = load_gate_contracts_tx(&mut *conn, tenant, project_id).await?;
    let reviews = load_gate_reviews_tx(&mut *conn, tenant, project_id).await?;
    let waivers = load_gate_waivers_tx(&mut *conn, tenant, project_id).await?;
    let satisfied = evaluate_phase_gate(
        phase,
        &project_text,
        profile_view.as_ref(),
        &standard,
        &artifacts,
        &contracts,
        &reviews,
        &waivers,
    )
    .map_err(gate_refusal_error)?;
    let resolved_artifacts: Vec<(Uuid, Value)> = gate_artifact_ids(&satisfied)
        .into_iter()
        .map(|id| {
            let meta = artifacts
                .iter()
                .find(|artifact| artifact.id == id.to_string())
                .map(|artifact| artifact.meta.clone())
                .unwrap_or(Value::Null);
            (id, meta)
        })
        .collect();
    // A mandatory approved artefact bound to a model whose published revision has moved past the
    // graph hash it names is stale: the phase does not advance until the artefact is re-bound
    // (C-U3.5). An unbacked legacy artefact carries no model_id and is not refused.
    assert_bound_models_current_tx(&mut *conn, tenant, &resolved_artifacts).await?;
    Ok(satisfied)
}

/// Refuse a phase the snapshot would not report as `evidenced`: its gate refuses, its node is
/// not accepted, or an earlier node is not.
async fn assert_phase_evidenced_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    phase: &str,
) -> Result<(), ArchitectureStoreError> {
    let profile = get_adopted_profile_tx(&mut *conn, tenant).await?;
    satisfied_phase_gate_tx(&mut *conn, tenant, project_id, phase, profile.as_ref()).await?;
    let statuses: Vec<(String, String)> = load_phase_nodes_tx(&mut *conn, tenant, project_id)
        .await?
        .into_iter()
        .map(|(_, phase, status)| (phase, status))
        .collect();
    if let Some((_, status)) = statuses
        .iter()
        .find(|(code, status)| code == phase && phase_node_status_blocks(status))
    {
        return Err(ArchitectureRule::PhaseNotAccepted {
            phase: phase.to_owned(),
            status: status.clone(),
        }
        .into());
    }
    if let Some(current) = earlier_unaccepted_phase(phase, &statuses) {
        return Err(ArchitectureRule::PhaseOutOfOrder {
            current: current.to_owned(),
            requested: phase.to_owned(),
        }
        .into());
    }
    Ok(())
}

/// Advance an architecture project's current phase when the gate is satisfied.
#[allow(clippy::too_many_arguments)]
pub async fn advance_phase_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    requested: &str,
    profile_key: Option<&str>,
    approval_id: Option<Uuid>,
) -> Result<PhaseAdvance, ArchitectureStoreError> {
    let phase_key = requested.trim().to_ascii_lowercase();
    let requested = phase_key.as_str();
    vocab::require_phase(requested).map_err(|_| {
        ArchitectureStoreError::Illegal(ArchitectureRule::MissingMandatory(format!(
            "phase {requested}"
        )))
    })?;
    // Phase advance is itself a gated act: an approved approval at gate
    // `architecture.phases_advance` for this project and phase (named on the call, or resolved
    // to the newest matching approved approval when the transport carries no call-level id).
    let approval_id =
        require_phase_advance_approval_tx(&mut *conn, tenant, project_id, requested, approval_id)
            .await?;
    // The gate reads an ADOPTED profile. A caller may not name a draft (v1-p81-1).
    let profile = match profile_key {
        Some(key) => {
            let profile = get_profile_tx(&mut *conn, tenant, Some(key))
                .await?
                .ok_or(ArchitectureStoreError::Illegal(ArchitectureRule::NoProfile))?;
            if profile.status != "adopted" {
                return Err(ArchitectureStoreError::Illegal(
                    ArchitectureRule::ProfileNotAdopted,
                ));
            }
            Some(profile)
        }
        None => get_adopted_profile_tx(&mut *conn, tenant).await?,
    };
    let nodes = load_phase_nodes_tx(&mut *conn, tenant, project_id).await?;
    if nodes.is_empty() {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::PhaseOutOfOrder {
                current: "none".to_owned(),
                requested: requested.to_owned(),
            },
        ));
    }
    let statuses: Vec<(String, String)> = nodes
        .iter()
        .map(|(_, phase, status)| (phase.clone(), status.clone()))
        .collect();
    let (node_id, _current, status) = nodes
        .iter()
        .find(|(_, phase, _)| phase == requested)
        .cloned()
        .ok_or_else(|| {
            ArchitectureStoreError::Illegal(ArchitectureRule::PhaseOutOfOrder {
                current: first_unaccepted_phase(&statuses)
                    .map(str::to_owned)
                    .unwrap_or_else(|| "h".to_owned()),
                requested: requested.to_owned(),
            })
        })?;
    // The same rule the snapshot reads (`earlier_unaccepted_phase`): any earlier phase node
    // that is not accepted (open OR cancelled) blocks a later phase's advance, and only an open
    // requested node can be accepted by this call.
    if let Some(current) = earlier_unaccepted_phase(requested, &statuses) {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::PhaseOutOfOrder {
                current: current.to_owned(),
                requested: requested.to_owned(),
            },
        ));
    }
    if status != "open" {
        return Err(ArchitectureStoreError::Conflict {
            what: "phase node",
            why: "only an open phase node can advance",
        });
    }
    let satisfied =
        satisfied_phase_gate_tx(&mut *conn, tenant, project_id, requested, profile.as_ref())
            .await?;
    let artifact_ids = gate_artifact_ids(&satisfied);
    let contract_id = satisfied
        .contract_id
        .as_deref()
        .and_then(|raw| Uuid::parse_str(raw).ok());
    let review_id = satisfied
        .review_id
        .as_deref()
        .and_then(|raw| Uuid::parse_str(raw).ok());
    let evidence = json!({
        "artifacts": artifact_ids.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "contract": contract_id.map(|id| id.to_string()),
        "compliance_review": review_id.map(|id| id.to_string()),
        "approval": approval_id.to_string(),
    });
    // $3, not $4: three binds are supplied, and Postgres refuses a gap in the parameter list.
    sqlx::query(
        "UPDATE wbs_node
            SET status = 'accepted', evidence = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'open'",
    )
    .bind(tenant.as_uuid())
    .bind(node_id)
    .bind(evidence)
    .execute(&mut *conn)
    .await?;
    Ok(PhaseAdvance {
        closed_phase: requested.to_owned(),
        next_phase: vocab::next_phase(requested).map(str::to_owned),
        artifact_ids,
        contract_id,
        review_id,
    })
}

/// A new compliance review.
#[derive(Clone, Debug)]
pub struct NewReview {
    /// The delivery project.
    pub project_id: Uuid,
    /// The governing contract.
    pub contract_id: Uuid,
    /// The one level.
    pub level: String,
    /// Findings.
    pub findings: Value,
    /// Evidence refs.
    pub evidence: Value,
    /// Phase H's one typed outcome.
    pub outcome: Option<Value>,
    /// Who reviewed.
    pub reviewed_by: Uuid,
}

/// Record the one compliance level a delivery contract gets.
pub async fn record_review_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewReview,
) -> Result<ReviewRecord, ArchitectureStoreError> {
    vocab::require_compliance_level(&new.level).map_err(|_| {
        ArchitectureStoreError::Illegal(ArchitectureRule::MissingMandatory(format!(
            "compliance level {}",
            new.level
        )))
    })?;
    let contract = get_contract_tx(&mut *conn, tenant, new.contract_id)
        .await?
        .ok_or(ArchitectureStoreError::NotFound("architecture contract"))?;
    if contract.project_id != new.project_id {
        return Err(ArchitectureStoreError::Conflict {
            what: "compliance review",
            why: "the contract does not govern that project",
        });
    }
    if let Some(outcome) = &new.outcome {
        // The rule table owns the outcome's shape: one kind, and only that kind's keys. A
        // change that also carries a kata (or any other key) is a second outcome, refused.
        let Some(object) = outcome.as_object() else {
            return Err(ArchitectureStoreError::Conflict {
                what: "phase-H outcome",
                why: "the outcome is an object naming exactly one change or kata",
            });
        };
        let kind = object.get("kind").and_then(Value::as_str).unwrap_or("");
        let Some(allowed) = vocab::outcome_keys(kind) else {
            return Err(ArchitectureStoreError::Conflict {
                what: "phase-H outcome",
                why: "the outcome kind must be change or kata",
            });
        };
        if let Some(key) = object.keys().find(|key| !allowed.contains(&key.as_str())) {
            return Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::OutcomeShape {
                    kind: kind.to_owned(),
                    key: key.as_str().to_owned(),
                },
            ));
        }
        if kind == "change" {
            let change_id = outcome
                .get("change_id")
                .and_then(Value::as_str)
                .and_then(|value| Uuid::parse_str(value).ok())
                .ok_or(ArchitectureStoreError::Conflict {
                    what: "phase-H outcome",
                    why: "a change outcome names its change_id",
                })?;
            let present: bool = sqlx::query_scalar(
                "SELECT EXISTS (
                    SELECT 1 FROM project_register_item
                     WHERE tenant_id = $1 AND id = $2 AND project_id = $3 AND kind = 'change'
                )",
            )
            .bind(tenant.as_uuid())
            .bind(change_id)
            .bind(new.project_id)
            .fetch_one(&mut *conn)
            .await?;
            if !present {
                return Err(ArchitectureStoreError::Illegal(
                    ArchitectureRule::OutcomeNotApproved(change_id),
                ));
            }
        }
        if kind == "kata" {
            // A kata outcome is a typed candidate, not a label: it names a live `kata.open` run
            // of THIS project, or an approved deferral that says why the kata waits. A bare
            // `{"kind": "kata"}` would leave the improvement loop with nothing to measure.
            match outcome
                .get("kata_candidate_id")
                .and_then(Value::as_str)
                .filter(|value| !value.trim().is_empty())
            {
                Some(raw) => {
                    let candidate =
                        Uuid::parse_str(raw).map_err(|_| ArchitectureStoreError::Conflict {
                            what: "phase-H outcome",
                            why: "a kata outcome's kata_candidate_id is not a uuid",
                        })?;
                    let present: bool = sqlx::query_scalar(
                        "SELECT EXISTS (
                            SELECT 1 FROM run r
                              JOIN process p
                                ON p.tenant_id = r.tenant_id AND p.id = r.process_id
                             WHERE r.tenant_id = $1 AND r.id = $2 AND r.project_id = $3
                               AND p.key = 'kata.open'
                        )",
                    )
                    .bind(tenant.as_uuid())
                    .bind(candidate)
                    .bind(new.project_id)
                    .fetch_one(&mut *conn)
                    .await?;
                    if !present {
                        return Err(ArchitectureStoreError::Illegal(
                            ArchitectureRule::KataCandidateNotFound(candidate),
                        ));
                    }
                }
                None => {
                    let Some(deferral) = outcome.get("deferral") else {
                        return Err(ArchitectureStoreError::Illegal(
                            ArchitectureRule::KataCandidateRequired,
                        ));
                    };
                    let stated = deferral
                        .get("reason")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .is_some_and(|reason| !reason.is_empty());
                    if !stated {
                        return Err(ArchitectureStoreError::Conflict {
                            what: "phase-H outcome",
                            why: "a kata deferral is an object naming its approval_id and reason",
                        });
                    }
                    let approval_id = deferral
                        .get("approval_id")
                        .and_then(Value::as_str)
                        .and_then(|raw| Uuid::parse_str(raw).ok())
                        .ok_or(ArchitectureStoreError::Conflict {
                            what: "phase-H outcome",
                            why: "a kata deferral names its approval_id",
                        })?;
                    let approved: bool = sqlx::query_scalar(
                        "SELECT EXISTS (
                            SELECT 1 FROM approval
                             WHERE tenant_id = $1 AND id = $2 AND project_id = $3
                               AND status = 'approved'
                        )",
                    )
                    .bind(tenant.as_uuid())
                    .bind(approval_id)
                    .bind(new.project_id)
                    .fetch_one(&mut *conn)
                    .await?;
                    // The deferral names any approval of the project, so its decisions are read.
                    if !approved
                        || !crate::approval::rests_on_admissible_decisions_tx(
                            &mut *conn,
                            tenant,
                            approval_id,
                        )
                        .await?
                    {
                        return Err(ArchitectureStoreError::Illegal(
                            ArchitectureRule::KataDeferralNotApproved(approval_id),
                        ));
                    }
                }
            }
        }
        // One project, one outcome. The kind's own checks run first, so a malformed or
        // unapproved second outcome is refused for its defect; a well-formed second outcome is
        // refused by name here, before the table's partial unique index
        // (`architecture_compliance_review_one_outcome`) turns it into a raw database error.
        let recorded: bool = sqlx::query_scalar(
            "SELECT EXISTS (
                SELECT 1 FROM architecture_compliance_review
                 WHERE tenant_id = $1 AND project_id = $2 AND outcome IS NOT NULL
            )",
        )
        .bind(tenant.as_uuid())
        .bind(new.project_id)
        .fetch_one(&mut *conn)
        .await?;
        if recorded {
            return Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::OutcomeAlreadyRecorded,
            ));
        }
    }
    let sql = format!(
        "INSERT INTO architecture_compliance_review
            (tenant_id, project_id, contract_id, level, findings, evidence, outcome, reviewed_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         ON CONFLICT (tenant_id, project_id, contract_id) DO NOTHING
         RETURNING {REVIEW_COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.project_id)
        .bind(new.contract_id)
        .bind(&new.level)
        .bind(&new.findings)
        .bind(&new.evidence)
        .bind(&new.outcome)
        .bind(new.reviewed_by)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ArchitectureStoreError::Conflict {
            what: "compliance review",
            why: "this delivery contract already records its one level",
        })
}

/// A new waiver.
#[derive(Clone, Debug)]
pub struct NewWaiver {
    /// The review.
    pub review_id: Uuid,
    /// The accepting asset owner.
    pub owner_user_id: Option<Uuid>,
    /// Why.
    pub reason: String,
    /// Additional cost.
    pub cost_impact: String,
    /// Additional risk.
    pub risk_impact: String,
    /// The reassessment date.
    pub reassessment_at: Option<DateTime<Utc>>,
}

/// Grant a time-boxed waiver; an owner and a date are mandatory.
pub async fn waive_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewWaiver,
) -> Result<WaiverRecord, ArchitectureStoreError> {
    let (Some(owner), Some(at)) = (new.owner_user_id, new.reassessment_at) else {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::WaiverNeedsOwnerAndDate,
        ));
    };
    if new.reason.trim().is_empty() {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::WaiverNeedsOwnerAndDate,
        ));
    }
    let Some(reviewer_user_id) = review_reviewer_tx(&mut *conn, tenant, new.review_id).await?
    else {
        return Err(ArchitectureStoreError::NotFound("compliance review"));
    };
    let sql = format!(
        "INSERT INTO architecture_waiver
            (tenant_id, review_id, owner_user_id, reason, cost_impact, risk_impact, reassessment_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {WAIVER_COLUMNS}"
    );
    let record: WaiverRecord = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.review_id)
        .bind(owner)
        .bind(new.reason.trim())
        .bind(&new.cost_impact)
        .bind(&new.risk_impact)
        .bind(at)
        .fetch_one(&mut *conn)
        .await
        .map_err(ArchitectureStoreError::Database)?;
    // Plan: the waiver grant schedules the review calendar at the waiver's reassessment date.
    upsert_review_calendar_tx(
        &mut *conn,
        tenant,
        record.id,
        record.reassessment_at,
        "plan",
        "per_reassessment",
        record.owner_user_id,
        Some(reviewer_user_id),
        "scheduled",
    )
    .await?;
    // Do: recording the accepted waiver activates the scheduled review-calendar entry.
    upsert_review_calendar_tx(
        &mut *conn,
        tenant,
        record.id,
        record.reassessment_at,
        "do",
        "per_reassessment",
        record.owner_user_id,
        Some(reviewer_user_id),
        "active",
    )
    .await?;
    Ok(record)
}

/// One waiver with the project it governs and its status computed at read time.
///
/// The stored `status` is only ever `active | expired | closed`; a row whose reassessment date
/// has passed reads `expired` even before any job writes that back, and one inside the expiring
/// window reads `expiring` so the governance log names it before it lapses.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct WaiverListRecord {
    /// Row id.
    pub id: Uuid,
    /// The review it attaches to.
    pub review_id: Uuid,
    /// The project the review governs.
    pub project_id: Uuid,
    /// The accepting asset owner.
    pub owner_user_id: Uuid,
    /// Why.
    pub reason: String,
    /// Additional cost.
    pub cost_impact: String,
    /// Additional risk.
    pub risk_impact: String,
    /// The reassessment date.
    pub reassessment_at: DateTime<Utc>,
    /// active | expiring | expired | closed, computed at read.
    pub status: String,
    /// The evidence recorded when the waiver was closed.
    pub closure_evidence: Option<Value>,
    /// Who closed the waiver.
    pub closed_by: Option<Uuid>,
    /// When the waiver was closed.
    pub closed_at: Option<DateTime<Utc>>,
    /// The If-Match version.
    pub version: i64,
}

/// Every waiver of a project (through its compliance reviews) or of one review, with the
/// temporal status computed at read: `active`, `expiring` (inside the 30-day window), `expired`
/// or `closed`. A lapsed waiver is returned, never hidden.
pub async fn list_waivers_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    review_id: Option<Uuid>,
) -> Result<Vec<WaiverListRecord>, ArchitectureStoreError> {
    let sql = "SELECT w.id, w.review_id, r.project_id, w.owner_user_id, w.reason, w.cost_impact, \
                      w.risk_impact, w.reassessment_at, \
                      CASE \
                        WHEN w.status = 'closed' THEN 'closed' \
                        WHEN w.reassessment_at <= now() THEN 'expired' \
                        WHEN w.reassessment_at <= now() + interval '30 days' THEN 'expiring' \
                        ELSE 'active' \
                      END AS status, \
                      w.closure_evidence, w.closed_by, w.closed_at, w.version \
                 FROM architecture_waiver w \
                 JOIN architecture_compliance_review r \
                   ON r.tenant_id = w.tenant_id AND r.id = w.review_id \
                WHERE w.tenant_id = $1 \
                  AND ($2::uuid IS NULL OR r.project_id = $2) \
                  AND ($3::uuid IS NULL OR w.review_id = $3) \
                ORDER BY w.reassessment_at ASC, w.id";
    Ok(sqlx::query_as::<_, WaiverListRecord>(sql)
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(review_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// Read one waiver by id.
pub async fn get_waiver_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<WaiverRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {WAIVER_COLUMNS} FROM architecture_waiver WHERE tenant_id = $1 AND id = $2"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// Renew a waiver with a new future reassessment date under `If-Match`.
pub async fn renew_waiver_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    reassessment_at: DateTime<Utc>,
    actor_id: Uuid,
) -> Result<WaiverRecord, ArchitectureStoreError> {
    let current = get_waiver_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ArchitectureStoreError::NotFound("architecture waiver"))?;
    if current.status == "closed" {
        return Err(ArchitectureRule::WaiverClosed.into());
    }
    if current.version != expected {
        return Err(ArchitectureStoreError::Stale("architecture waiver"));
    }
    if actor_id != current.owner_user_id {
        return Err(ArchitectureRule::WaiverOwnerRequired.into());
    }
    if reassessment_at <= Utc::now() {
        return Err(ArchitectureRule::WaiverReassessmentNotFuture.into());
    }
    let reviewer_user_id = review_reviewer_tx(&mut *conn, tenant, current.review_id).await?;
    let sql = format!(
        "UPDATE architecture_waiver
            SET reassessment_at = $4, status = 'active', version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {WAIVER_COLUMNS}"
    );
    let row: Option<WaiverRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected)
        .bind(reassessment_at)
        .fetch_optional(&mut *conn)
        .await?;
    let record = row.ok_or(ArchitectureStoreError::Stale("architecture waiver"))?;
    // Check: renewal is the reassessment decision and moves the calendar to the new date.
    upsert_review_calendar_tx(
        &mut *conn,
        tenant,
        record.id,
        record.reassessment_at,
        "check",
        "per_reassessment",
        record.owner_user_id,
        reviewer_user_id,
        "active",
    )
    .await?;
    Ok(record)
}

/// Close a waiver with evidence under `If-Match`.
pub async fn close_waiver_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected: i64,
    evidence: &Value,
    closed_by: Uuid,
) -> Result<WaiverRecord, ArchitectureStoreError> {
    let current = get_waiver_tx(&mut *conn, tenant, id)
        .await?
        .ok_or(ArchitectureStoreError::NotFound("architecture waiver"))?;
    if current.status == "closed" {
        return Err(ArchitectureRule::WaiverClosed.into());
    }
    if current.version != expected {
        return Err(ArchitectureStoreError::Stale("architecture waiver"));
    }
    if closed_by != current.owner_user_id {
        return Err(ArchitectureRule::WaiverOwnerRequired.into());
    }
    // The accepted waiver owner may also be the contract's requester; the distinctness rule is
    // against the reviewer who granted the waiver, not the contract requester.
    let review = get_review_tx(&mut *conn, tenant, current.review_id).await?;
    if let Some(review) = &review
        && review.reviewed_by == closed_by
    {
        return Err(ArchitectureRule::WaiverCloserNotDistinct.into());
    }
    let reviewer_user_id = review.as_ref().map(|review| review.reviewed_by);
    let present = match evidence {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::String(text) => !text.trim().is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
        Value::Number(_) => true,
    };
    if !present {
        return Err(ArchitectureRule::WaiverClosureEvidenceRequired.into());
    }
    let sql = format!(
        "UPDATE architecture_waiver
            SET status = 'closed', closure_evidence = $4, closed_by = $5, closed_at = now(),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $3
          RETURNING {WAIVER_COLUMNS}"
    );
    let row: Option<WaiverRecord> = sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(expected)
        .bind(evidence)
        .bind(closed_by)
        .fetch_optional(&mut *conn)
        .await?;
    let record = row.ok_or(ArchitectureStoreError::Stale("architecture waiver"))?;
    // Act: closure completes the waiver's review-calendar entry.
    upsert_review_calendar_tx(
        &mut *conn,
        tenant,
        record.id,
        record.reassessment_at,
        "act",
        "per_reassessment",
        record.owner_user_id,
        reviewer_user_id,
        "completed",
    )
    .await?;
    Ok(record)
}

/// The reviewer who granted a compliance review (the waiver's distinct closing authority).
async fn review_reviewer_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    review_id: Uuid,
) -> Result<Option<Uuid>, ArchitectureStoreError> {
    Ok(sqlx::query_scalar(
        "SELECT reviewed_by FROM architecture_compliance_review
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(review_id)
    .fetch_optional(&mut *conn)
    .await?)
}

/// Record or advance a waiver's PDCA review-calendar row (one row per waiver).
///
/// The lifecycle owns the stage: `waive_tx` records `plan` (the scheduled calendar) and then
/// advances to `do` (the active accepted waiver), `renew_waiver_tx` advances to `check` with
/// the renewed reassessment date, and `close_waiver_tx` advances to `act` as `completed`.
#[allow(clippy::too_many_arguments)]
async fn upsert_review_calendar_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    waiver_id: Uuid,
    next_review_at: DateTime<Utc>,
    pdca_stage: &str,
    cadence: &str,
    owner_user_id: Uuid,
    reviewer_user_id: Option<Uuid>,
    status: &str,
) -> Result<(), ArchitectureStoreError> {
    sqlx::query(
        "INSERT INTO architecture_review_calendar
             (tenant_id, waiver_id, next_review_at, pdca_stage, cadence,
              owner_user_id, reviewer_user_id, status)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         ON CONFLICT (tenant_id, waiver_id) DO UPDATE
            SET next_review_at = EXCLUDED.next_review_at,
                pdca_stage = EXCLUDED.pdca_stage,
                cadence = EXCLUDED.cadence,
                owner_user_id = EXCLUDED.owner_user_id,
                reviewer_user_id = EXCLUDED.reviewer_user_id,
                status = EXCLUDED.status,
                version = architecture_review_calendar.version + 1,
                updated_at = now()",
    )
    .bind(tenant.as_uuid())
    .bind(waiver_id)
    .bind(next_review_at)
    .bind(pdca_stage)
    .bind(cadence)
    .bind(owner_user_id)
    .bind(reviewer_user_id)
    .bind(status)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// One waiver/PDCA review-calendar row with the review and project it governs.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ReviewCalendarRecord {
    /// Row id.
    pub id: Uuid,
    /// The waiver it schedules.
    pub waiver_id: Uuid,
    /// The compliance review behind the waiver.
    pub review_id: Uuid,
    /// The project the review governs.
    pub project_id: Uuid,
    /// The next scheduled review.
    pub next_review_at: DateTime<Utc>,
    /// plan | do | check | act.
    pub pdca_stage: String,
    /// The review cadence.
    pub cadence: String,
    /// The accepting asset owner.
    pub owner_user_id: Uuid,
    /// The reviewer who granted the waiver, when recorded.
    pub reviewer_user_id: Option<Uuid>,
    /// scheduled | active | completed | cancelled.
    pub status: String,
    /// The waiver's reason (the calendar entry's title).
    pub reason: String,
    /// The If-Match version.
    pub version: i64,
}

/// The tenant's waiver/PDCA review calendar, optionally scoped to a project or programme.
///
/// Tenant-scoped: every read filters `tenant_id` under the table's FORCE RLS policy, and a
/// lapsed or completed row is returned, never hidden.
pub async fn list_review_calendar_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    programme_id: Option<Uuid>,
) -> Result<Vec<ReviewCalendarRecord>, ArchitectureStoreError> {
    let sql = "SELECT c.id, c.waiver_id, w.review_id, r.project_id, c.next_review_at, \
                      c.pdca_stage, c.cadence, c.owner_user_id, c.reviewer_user_id, \
                      c.status, w.reason, c.version \
                 FROM architecture_review_calendar c \
                 JOIN architecture_waiver w \
                   ON w.tenant_id = c.tenant_id AND w.id = c.waiver_id \
                 JOIN architecture_compliance_review r \
                   ON r.tenant_id = w.tenant_id AND r.id = w.review_id \
                 JOIN project p \
                   ON p.tenant_id = r.tenant_id AND p.id = r.project_id \
                WHERE c.tenant_id = $1 \
                  AND ($2::uuid IS NULL OR r.project_id = $2) \
                  AND ($3::uuid IS NULL OR p.programme_id = $3) \
                ORDER BY c.next_review_at ASC, c.id";
    Ok(sqlx::query_as::<_, ReviewCalendarRecord>(sql)
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(programme_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// The project's live delivery contract, if it has one.
///
/// The close gate reads this row, not the project's prose: a delivery project closes only
/// against a contract the board approved, and the contract's `approved_by` is the independent
/// authority the close cites.
pub async fn live_delivery_contract_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Option<ContractRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {CONTRACT_COLUMNS} FROM architecture_contract
          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'delivery_contract'
            AND status = 'live'
          ORDER BY approved_at DESC NULLS LAST, id DESC LIMIT 1"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// The one compliance review a delivery contract carries (the Phase-G judgement).
pub async fn review_for_contract_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    contract_id: Uuid,
) -> Result<Option<ReviewRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {REVIEW_COLUMNS} FROM architecture_compliance_review
          WHERE tenant_id = $1 AND contract_id = $2 LIMIT 1"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(contract_id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// Every compliance review of a project, or exactly the one a contract carries.
///
/// The promotion replay reads the review it already wrote through this: the table is unique per
/// `(tenant, project, contract)`, so a second `reviews_record` is refused rather than repeated,
/// and a replay needs a way to see the row and skip.
pub async fn list_reviews_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Option<Uuid>,
    contract_id: Option<Uuid>,
) -> Result<Vec<ReviewRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {REVIEW_COLUMNS} FROM architecture_compliance_review
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR project_id = $2)
            AND ($3::uuid IS NULL OR contract_id = $3)
          ORDER BY contract_id, reviewed_at DESC"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(contract_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// Read one compliance review by id; the waiver path needs its contract, reviewer and evidence.
pub async fn get_review_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ReviewRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {REVIEW_COLUMNS} FROM architecture_compliance_review
          WHERE tenant_id = $1 AND id = $2"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// An active, unexpired waiver on a review. A waiver is the only way a non-conformant
/// compliance level may still close; its reassessment date is the forcing function.
pub async fn active_waiver_for_review_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    review_id: Uuid,
) -> Result<Option<WaiverRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {WAIVER_COLUMNS} FROM architecture_waiver
          WHERE tenant_id = $1 AND review_id = $2 AND status = 'active'
            AND reassessment_at > now()
          ORDER BY reassessment_at DESC LIMIT 1"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(review_id)
        .fetch_optional(&mut *conn)
        .await?)
}

fn require_scores(
    what: &'static str,
    expected: &[&str],
    scores: &[(String, i32)],
) -> Result<(), ArchitectureStoreError> {
    for (key, score) in scores {
        if !(0..=5).contains(score) {
            return Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::ScoreOutOfRange(*score),
            ));
        }
        if !expected.contains(&key.as_str()) {
            return Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::AssessmentIncomplete {
                    what,
                    value: key.clone(),
                },
            ));
        }
    }
    for key in expected {
        if !scores.iter().any(|(k, _)| k == key) {
            return Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::AssessmentIncomplete {
                    what,
                    value: (*key).to_owned(),
                },
            ));
        }
    }
    Ok(())
}

/// What a maturity assessment claims, judged by the phase gate (#3137).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaturityClaim {
    /// `evidenced` or `not-evidenced`, the words of a phase cell.
    pub state: &'static str,
    /// Why it is not evidenced.
    pub refusal: Option<&'static str>,
    /// The refusal in words.
    pub refusal_detail: Option<String>,
}

impl MaturityClaim {
    /// The gate accepts every phase the assessment rests on.
    pub(crate) fn evidenced() -> Self {
        Self {
            state: "evidenced",
            refusal: None,
            refusal_detail: None,
        }
    }

    /// The assessment names no phase, so its scores are a judgement and no evidenced claim.
    pub(crate) fn without_basis(detail: &str) -> Self {
        Self {
            state: "not-evidenced",
            refusal: Some("architecture_maturity_basis_missing"),
            refusal_detail: Some(detail.to_owned()),
        }
    }

    /// The gate refuses a phase the assessment rests on.
    pub(crate) fn refused(detail: String) -> Self {
        Self {
            state: "not-evidenced",
            refusal: Some("architecture_maturity_claim_refused"),
            refusal_detail: Some(detail),
        }
    }
}

/// The detail of an assessment that names no phase.
pub(crate) const MATURITY_BASIS_MISSING: &str =
    "the assessment names no phase in evidence.rests_on, so no gate accepts it";

/// The `(project, phase)` pairs an assessment rests on: `evidence.rests_on`, a list of
/// `{project_id, phase_code}`. An absent key names none.
pub(crate) fn maturity_basis(evidence: &Value) -> Result<Vec<(Uuid, String)>, ArchitectureRule> {
    let invalid = |detail: &str| ArchitectureRule::MaturityBasisInvalid(detail.to_owned());
    let items = match evidence.get("rests_on") {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(items)) => items,
        Some(_) => return Err(invalid("it is not a list")),
    };
    items
        .iter()
        .map(|item| {
            let project = item
                .get("project_id")
                .and_then(Value::as_str)
                .and_then(|raw| Uuid::parse_str(raw).ok())
                .ok_or_else(|| invalid("an item has no project_id that is a uuid"))?;
            let phase = item
                .get("phase_code")
                .and_then(Value::as_str)
                .map(|code| code.trim().to_ascii_lowercase())
                .filter(|code| vocab::is_phase(code))
                .ok_or_else(|| invalid("an item has no ADM phase_code"))?;
            Ok((project, phase))
        })
        .collect()
}

/// Refuse an assessment that rests on a phase the gate refuses.
async fn assert_maturity_basis_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    basis: Vec<(Uuid, String)>,
) -> Result<(), ArchitectureStoreError> {
    for (project_id, phase) in basis {
        match assert_phase_evidenced_tx(&mut *conn, tenant, project_id, &phase).await {
            Ok(()) => {}
            Err(ArchitectureStoreError::Database(error)) => return Err(error.into()),
            Err(refusal) => {
                return Err(ArchitectureRule::MaturityClaimRefused {
                    project_id,
                    phase,
                    reason: refusal.to_string(),
                }
                .into());
            }
        }
    }
    Ok(())
}

/// Judge a recorded assessment against the gate as it stands now: a phase that was accepted
/// when the assessment was written and is refused today no longer carries the claim.
pub async fn maturity_claim_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    evidence: &Value,
) -> Result<MaturityClaim, ArchitectureStoreError> {
    let basis = match maturity_basis(evidence) {
        Ok(basis) if basis.is_empty() => {
            return Ok(MaturityClaim::without_basis(MATURITY_BASIS_MISSING));
        }
        Ok(basis) => basis,
        Err(rule) => return Ok(MaturityClaim::without_basis(&rule.to_string())),
    };
    match assert_maturity_basis_tx(&mut *conn, tenant, basis).await {
        Ok(()) => Ok(MaturityClaim::evidenced()),
        Err(ArchitectureStoreError::Illegal(rule)) => Ok(MaturityClaim::refused(rule.to_string())),
        Err(error) => Err(error),
    }
}

/// Record all nine maturity dimensions for one stage.
///
/// An assessment that names the phases it rests on is refused while the gate refuses one of
/// them (#3137). One that names none is stored, and reported as not evidenced.
pub async fn assess_maturity_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    assessment_id: Uuid,
    stage: &str,
    scores: &[(String, i32)],
    evidence: Value,
) -> Result<Vec<MaturityRecord>, ArchitectureStoreError> {
    require_scores("maturity", &vocab::MATURITY_DIMENSIONS, scores)?;
    assert_maturity_basis_tx(&mut *conn, tenant, maturity_basis(&evidence)?).await?;
    let mut rows = Vec::with_capacity(scores.len());
    for (dimension, score) in scores {
        let sql = format!(
            "INSERT INTO architecture_maturity
                (tenant_id, assessment_id, stage, dimension, score, evidence, owner_role)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (tenant_id, assessment_id, dimension) DO NOTHING
             RETURNING {MATURITY_COLUMNS}"
        );
        let row: Option<MaturityRecord> = sqlx::query_as(AssertSqlSafe(sql))
            .bind(tenant.as_uuid())
            .bind(assessment_id)
            .bind(stage.trim())
            .bind(dimension)
            .bind(score)
            .bind(&evidence)
            .bind(ASSESSMENT_OWNER_ROLE)
            .fetch_optional(&mut *conn)
            .await?;
        if let Some(row) = row {
            rows.push(row);
        }
    }
    Ok(rows)
}

/// Record all seven skills categories for one role.
///
/// The role and job key must resolve to a `job_catalogue` position in the caller's tenant: the
/// job key is required (trimmed), the position must exist, and the trimmed role must equal its
/// `job_key` or its title (both case-insensitively). A mismatch is refused before any row is
/// written (#3154 P2). The stored role is the trimmed value.
pub async fn assess_skills_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    assessment_id: Uuid,
    role: &str,
    job_key: &str,
    scores: &[(String, i32)],
    evidence: Value,
) -> Result<Vec<SkillRecord>, ArchitectureStoreError> {
    require_scores("skills", &vocab::SKILL_CATEGORIES, scores)?;
    let job_key = job_key.trim();
    if job_key.is_empty() {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::SkillJobKeyRequired,
        ));
    }
    let catalogue: Option<(String, String)> = sqlx::query_as(
        "SELECT job_key, title FROM job_catalogue
          WHERE tenant_id = $1 AND job_key = $2",
    )
    .bind(tenant.as_uuid())
    .bind(job_key)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((catalogue_key, title)) = catalogue else {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::SkillJobKeyUnknown(job_key.to_owned()),
        ));
    };
    let role = role.trim();
    if !role.eq_ignore_ascii_case(catalogue_key.as_str())
        && !role.eq_ignore_ascii_case(title.as_str())
    {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::SkillRoleMismatch {
                role: role.to_owned(),
                job_key: catalogue_key,
                title,
            },
        ));
    }
    let mut rows = Vec::with_capacity(scores.len());
    for (category, proficiency) in scores {
        let sql = format!(
            "INSERT INTO architecture_skill_assessment
                (tenant_id, assessment_id, role, job_key, category, proficiency, evidence,
                 owner_role)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             ON CONFLICT (tenant_id, assessment_id, role, category) DO NOTHING
             RETURNING {SKILL_COLUMNS}"
        );
        let row: Option<SkillRecord> = sqlx::query_as(AssertSqlSafe(sql))
            .bind(tenant.as_uuid())
            .bind(assessment_id)
            .bind(role)
            .bind(job_key)
            .bind(category)
            .bind(proficiency)
            .bind(&evidence)
            .bind(ASSESSMENT_OWNER_ROLE)
            .fetch_optional(&mut *conn)
            .await?;
        if let Some(row) = row {
            rows.push(row);
        }
    }
    Ok(rows)
}

/// Remove one maturity assessment group when an identical group is retained (#3154 P1, ART.16).
///
/// The duplicate is removed only when the group carries all nine dimensions and another group in
/// the same tenant carries the same stage and the same set of dimension scores. A group with no
/// identical twin is the only copy and the removal is refused rather than deleting evidence.
/// Returns the retained assessment group's id.
pub async fn remove_duplicate_assessment_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    assessment_id: Uuid,
) -> Result<Uuid, ArchitectureStoreError> {
    let target: Vec<(String, i32)> = sqlx::query_as(
        "SELECT dimension, score FROM architecture_maturity
          WHERE tenant_id = $1 AND assessment_id = $2
          ORDER BY dimension",
    )
    .bind(tenant.as_uuid())
    .bind(assessment_id)
    .fetch_all(&mut *conn)
    .await?;
    if target.is_empty() {
        return Err(ArchitectureStoreError::NotFound("maturity assessment"));
    }
    if target.len() != vocab::MATURITY_DIMENSIONS.len() {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::AssessmentNotDuplicate,
        ));
    }
    let stage: String = sqlx::query_scalar(
        "SELECT stage FROM architecture_maturity
          WHERE tenant_id = $1 AND assessment_id = $2
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(assessment_id)
    .fetch_one(&mut *conn)
    .await?;
    let candidates: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT assessment_id FROM architecture_maturity
          WHERE tenant_id = $1 AND assessment_id <> $2 AND stage = $3
          ORDER BY assessment_id",
    )
    .bind(tenant.as_uuid())
    .bind(assessment_id)
    .bind(stage.as_str())
    .fetch_all(&mut *conn)
    .await?;
    let mut retained: Option<Uuid> = None;
    for candidate in candidates {
        let rows: Vec<(String, i32)> = sqlx::query_as(
            "SELECT dimension, score FROM architecture_maturity
              WHERE tenant_id = $1 AND assessment_id = $2
              ORDER BY dimension",
        )
        .bind(tenant.as_uuid())
        .bind(candidate)
        .fetch_all(&mut *conn)
        .await?;
        if rows == target {
            retained = Some(candidate);
            break;
        }
    }
    let Some(retained) = retained else {
        return Err(ArchitectureStoreError::Illegal(
            ArchitectureRule::AssessmentNotDuplicate,
        ));
    };
    sqlx::query("DELETE FROM architecture_maturity WHERE tenant_id = $1 AND assessment_id = $2")
        .bind(tenant.as_uuid())
        .bind(assessment_id)
        .execute(&mut *conn)
        .await?;
    Ok(retained)
}

/// List the maturity rows, newest assessment first; optionally one group or one stage.
pub async fn list_maturity_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    assessment_id: Option<Uuid>,
    stage: Option<&str>,
) -> Result<Vec<MaturityRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {MATURITY_COLUMNS} FROM architecture_maturity
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR assessment_id = $2)
            AND ($3::text IS NULL OR stage = $3)
          ORDER BY assessed_at DESC, assessment_id, dimension"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(assessment_id)
        .bind(stage)
        .fetch_all(&mut *conn)
        .await?)
}

/// List the skills rows, newest assessment first, then role and category.
pub async fn list_skills_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    assessment_id: Option<Uuid>,
    role: Option<&str>,
) -> Result<Vec<SkillRecord>, ArchitectureStoreError> {
    let sql = format!(
        "SELECT {SKILL_COLUMNS} FROM architecture_skill_assessment
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR assessment_id = $2)
            AND ($3::text IS NULL OR role = $3)
          ORDER BY assessed_at DESC, role, category"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(assessment_id)
        .bind(role)
        .fetch_all(&mut *conn)
        .await?)
}

/// One dated milestone of a maturity plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedMilestone {
    /// What is reached.
    pub title: String,
    /// The day it is due.
    pub target_date: NaiveDate,
}

/// Record the maturity development plan as WBS milestones under the capability's project.
///
/// Every milestone carries its date in `meta.target_date`. Recording the same title for the same
/// assessment again writes no second milestone: it dates one that was recorded without a date,
/// and refuses another date for one that has it (#3154).
pub async fn plan_maturity_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    assessment_id: Option<Uuid>,
    milestones: &[PlannedMilestone],
) -> Result<Vec<Uuid>, ArchitectureStoreError> {
    if let Some(id) = assessment_id {
        // The baseline the plan answers is ONE dated nine-dimension assessment.
        let dimensions: i64 = sqlx::query_scalar(
            "SELECT count(DISTINCT dimension) FROM architecture_maturity
              WHERE tenant_id = $1 AND assessment_id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
        if dimensions == 0 {
            return Err(ArchitectureStoreError::NotFound("maturity assessment"));
        }
        if dimensions != vocab::MATURITY_DIMENSIONS.len() as i64 {
            return Err(ArchitectureStoreError::Illegal(
                ArchitectureRule::AssessmentIncomplete {
                    what: "maturity",
                    value: "a plan needs all nine assessed dimensions".to_owned(),
                },
            ));
        }
    }
    let mut ids = Vec::with_capacity(milestones.len());
    for (position, milestone) in milestones.iter().enumerate() {
        let title = milestone.title.trim();
        if title.is_empty() {
            continue;
        }
        let target_date = milestone.target_date.to_string();
        if let Some(assessment) = assessment_id {
            let recorded: Option<(Uuid, Option<String>)> = sqlx::query_as(
                "SELECT id, meta->>'target_date' FROM wbs_node
                  WHERE tenant_id = $1 AND project_id = $2 AND kind = 'milestone'
                    AND meta->>'assessment_id' = $3 AND title = $4
                  ORDER BY created_at, id LIMIT 1
                  FOR UPDATE",
            )
            .bind(tenant.as_uuid())
            .bind(project_id)
            .bind(assessment.to_string())
            .bind(title)
            .fetch_optional(&mut *conn)
            .await?;
            if let Some((id, dated)) = recorded {
                match dated {
                    Some(date) if date == target_date => {}
                    Some(_) => {
                        return Err(ArchitectureStoreError::Conflict {
                            what: "maturity milestone",
                            why: "it is already recorded with another target date",
                        });
                    }
                    None => {
                        sqlx::query(
                            "UPDATE wbs_node
                                SET meta = meta || jsonb_build_object('target_date', $3::text),
                                    version = version + 1, updated_at = now()
                              WHERE tenant_id = $1 AND id = $2",
                        )
                        .bind(tenant.as_uuid())
                        .bind(id)
                        .bind(&target_date)
                        .execute(&mut *conn)
                        .await?;
                    }
                }
                ids.push(id);
                continue;
            }
        }
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO wbs_node
                (tenant_id, project_id, position, kind, title, status, meta)
             VALUES ($1, $2, $3, 'milestone', $4, 'open', $5)
             RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(project_id)
        .bind(position as i64)
        .bind(title)
        .bind(match assessment_id {
            Some(id) => json!({ "assessment_id": id.to_string(), "target_date": target_date }),
            None => json!({ "target_date": target_date }),
        })
        .fetch_one(&mut *conn)
        .await?;
        ids.push(id);
    }
    Ok(ids)
}

/// The Phase-G design gate: a live delivery contract, its compliance review, and — when the
/// verdict is `non_conformant` or `irrelevant` — an active unexpired waiver.
///
/// No project track is exempt: this is the one gate both `architecture.phases_advance(g)` and
/// the PM's `design` gate read, and it evaluates the SAME shared rule as the snapshot's
/// `phase_progress` (`evaluate_design_gate_g`). A contract that is not live (draft or
/// superseded) is refused by NAME, not by absence: the caller has to know whether to approve the
/// draft or request a replacement, and "no live contract" alone cannot say which.
pub async fn assert_phase_g_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<ContractRecord, ArchitectureStoreError> {
    let contracts = load_gate_contracts_tx(&mut *conn, tenant, project_id).await?;
    let reviews = load_gate_reviews_tx(&mut *conn, tenant, project_id).await?;
    let waivers = load_gate_waivers_tx(&mut *conn, tenant, project_id).await?;
    let project_text = project_id.to_string();
    let (contract_id, _review_id) =
        evaluate_design_gate_g(&project_text, &contracts, &reviews, &waivers)
            .map_err(gate_refusal_error)?;
    let contract_id = Uuid::parse_str(&contract_id)
        .map_err(|_| ArchitectureStoreError::NotFound("architecture contract"))?;
    get_contract_tx(&mut *conn, tenant, contract_id)
        .await?
        .ok_or(ArchitectureStoreError::NotFound("architecture contract"))
}
