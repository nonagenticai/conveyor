//! R4 of the research capability (`docs/plans/research-capability/README.md` §4.3 item 4,
//! §4.5; PLAN.md § R4; tracking issue #3423): the PRISMA screening kernel.
//!
//! The screening unit is one `research_source` record being screened by one reviewer seat
//! (`position`) at one stage (`title_abstract | full_text`) in one round under one locked
//! `research_protocol_version`. The tables are tenant-scoped with forced RLS and every query
//! binds `tenant_id` explicitly.
//!
//! * **Assignment** — [`assignment_assign_tx`] creates (or returns) the unique assignment row
//!   for one seat/item/stage/round. Screening requires a locked protocol version and refuses
//!   once a completion result exists (`ScreeningFrozen`).
//! * **Decision** — [`decision_decide_tx`] writes one append-only decision row. A human actor
//!   must hold the assigned seat (`position.holder_user_id = actor`, status open/active). A
//!   machine actor may write only an `exclude` decision and only under an active
//!   `research_screening_policy` covering the protocol (`HumanRequired` / `AutoExclusionDisabled`
//!   otherwise), naming the policy on the row. A correction is a new row naming the current
//!   leaf in `supersedes_decision_id` (enforced under the assignment row lock).
//! * **Conflict** — [`decision_decide_tx`] reconciles the item's current decisions after each
//!   write: two seats disagreeing opens one conflict row per item/stage/round; a later
//!   agreement flips an open/unblinded conflict to `resolved_consensus`. A round whose conflict
//!   is adjudicated is final (`RoundAdjudicated`).
//! * **Unblinding and adjudication** — [`conflict_unblind_tx`] records the disclosure of the
//!   item's decisions to one adjudicator seat that is not a reviewer seat of the item (and is
//!   held by the actor); [`conflict_adjudicate_tx`] writes the single adjudication of that
//!   conflict, which settles the item's round.
//! * **Flow** — [`flow_tx`] derives PRISMA counts from the rows on every call (nothing is
//!   stored except the completion snapshot) and returns them with their canonical content
//!   hash. The identity `records_identified = duplicates_removed + records_screened +
//!   not_yet_screened` holds by construction.
//! * **Completion** — [`screen_complete_check_tx`] refuses while an assignment is undecided or
//!   a conflict is open; [`apply_screening_complete_tx`] (called inside `approvals.decide`'s
//!   transaction for the human-only `research.screening.complete` gate) recomputes the flow
//!   and writes the one immutable `research_screening_result` row, which freezes the protocol
//!   version's screening.
//! * **Policy** — [`policy_set_tx`] upserts the draft/active/revoked auto-exclusion policy
//!   for a protocol (or the tenant default); activating validates every required field
//!   (`PolicyIncomplete`). Absent or inactive is off.
//! * **Score** — [`score_propose_tx`] appends a proposal-only prioritisation score; it never
//!   touches a decision.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

/// Why a research screening read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum ResearchScreeningStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The caller named a value the screening model refuses (`screening_invalid`).
    #[error("screening_invalid: {0}")]
    Invalid(&'static str),
    /// Screening runs under a locked protocol version only.
    #[error("protocol_version_not_locked: the protocol version is {0}, not locked")]
    ProtocolNotLocked(String),
    /// The protocol version's screening is already complete and frozen.
    #[error("screening_frozen: the protocol version's screening is complete")]
    ScreeningFrozen,
    /// The assignment was withdrawn.
    #[error("assignment_withdrawn: the screening assignment is withdrawn")]
    AssignmentWithdrawn,
    /// The acting member does not hold the named seat.
    #[error("seat_not_held: the actor does not hold the seat {0}")]
    SeatNotHeld(Uuid),
    /// A decision already exists for this assignment; a correction supersedes it.
    #[error("decision_exists: the assignment already has decision {0}")]
    DecisionExists(Uuid),
    /// `supersedes_decision_id` must name the current leaf decision.
    #[error("decision_leaf_mismatch: supersedes_decision_id must name the current decision {0:?}")]
    DecisionLeafMismatch(Option<Uuid>),
    /// A machine actor cannot write this decision.
    #[error("screening_human_required: a machine actor cannot write a {0} decision")]
    HumanRequired(String),
    /// No active auto-exclusion policy covers the protocol.
    #[error("auto_exclusion_disabled: no active screening policy covers this protocol")]
    AutoExclusionDisabled,
    /// The conflict is not in the state the act needs.
    #[error("conflict_not_open: the conflict is {0}")]
    ConflictNotOpen(String),
    /// Unblinding requires an open conflict.
    #[error("conflict_not_unblinded: the conflict is {0}, not unblinded")]
    ConflictNotUnblinded(String),
    /// The adjudicating seat is not the seat the conflict was unblinded to.
    #[error("adjudicator_not_unblinded: the adjudicator seat is not the unblinded seat")]
    AdjudicatorNotUnblinded,
    /// The adjudicator seat is one of the item's reviewer seats.
    #[error("adjudication_same_seat: the adjudicator seat reviewed the item")]
    AdjudicationSameSeat,
    /// The conflict is already adjudicated.
    #[error("conflict_adjudicated: the conflict is already adjudicated")]
    ConflictAdjudicated,
    /// The item's round is adjudicated and final.
    #[error("round_adjudicated: the item's round is adjudicated and final")]
    RoundAdjudicated,
    /// The auto-exclusion policy is missing a required field.
    #[error("screening_policy_incomplete: {0}")]
    PolicyIncomplete(&'static str),
    /// The auto-exclusion policy refuses: the observed false-exclusion rate or count reached
    /// the policy's declared error threshold.
    #[error("screening_policy_threshold_exceeded: {0}")]
    PolicyThresholdExceeded(String),
    /// The auto-exclusion policy refuses: the monitoring stopping rule is reached.
    #[error("screening_policy_stopping_rule_reached: {0}")]
    PolicyStoppingRuleReached(String),
    /// Completion refused: unresolved conflicts remain.
    #[error("screening_conflicts_open: {0} conflict(s) are unresolved")]
    ConflictOpen(i64),
    /// Completion refused: assignments have no decision.
    #[error("screening_assignments_pending: {0} assignment(s) have no decision")]
    AssignmentsPending(i64),
    /// The protocol version's screening is already complete.
    #[error("screening_already_complete: the protocol version's screening is already complete")]
    ResultExists,
}

// ── rows ─────────────────────────────────────────────────────────────────────────────────

/// One `research_screening_policy` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchScreeningPolicyRow {
    /// Row id.
    pub id: Uuid,
    /// The protocol the policy is scoped to (`None` = the tenant default).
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
    /// Who created the policy.
    pub created_by: Option<Uuid>,
    /// Who last activated it.
    pub activated_by: Option<Uuid>,
    /// When it was last activated.
    pub activated_at: Option<DateTime<Utc>>,
    /// Who revoked it.
    pub revoked_by: Option<Uuid>,
    /// When it was revoked.
    pub revoked_at: Option<DateTime<Utc>>,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

const POLICY_COLUMNS: &str = "id, protocol_id, status, validation_set, error_thresholds, \
                              monitoring, verification_policy, reversible_audit, created_by, \
                              activated_by, activated_at, revoked_by, revoked_at, version, \
                              created_at, updated_at";

/// One `research_screening_assignment` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchScreeningAssignmentRow {
    /// Row id.
    pub id: Uuid,
    /// The protocol version the assignment is under.
    pub protocol_version_id: Uuid,
    /// The research source being screened.
    pub source_id: Uuid,
    /// `title_abstract | full_text`.
    pub stage: String,
    /// The screening round (1-based).
    pub round_number: i32,
    /// The reviewer seat.
    pub reviewer_position_id: Uuid,
    /// `assigned | completed | withdrawn`.
    pub status: String,
    /// Who assigned it.
    pub assigned_by: Option<Uuid>,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

const ASSIGNMENT_COLUMNS: &str = "id, protocol_version_id, source_id, stage, round_number, \
                                  reviewer_position_id, status, assigned_by, version, created_at, \
                                  updated_at";

/// One `research_screening_decision` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchScreeningDecisionRow {
    /// Row id.
    pub id: Uuid,
    /// The assignment the decision belongs to.
    pub assignment_id: Uuid,
    /// The protocol version.
    pub protocol_version_id: Uuid,
    /// The research source.
    pub source_id: Uuid,
    /// `title_abstract | full_text`.
    pub stage: String,
    /// The screening round.
    pub round_number: i32,
    /// The reviewer seat the decision was made for.
    pub reviewer_position_id: Uuid,
    /// `include | exclude | maybe | uncertain`.
    pub decision: String,
    /// The exclusion reason code (required on an exclude).
    pub reason_code: String,
    /// Free rationale.
    pub rationale: String,
    /// The acting member.
    pub decided_by_user_id: Option<Uuid>,
    /// `user | agent | service`.
    pub decided_by_kind: String,
    /// The active auto-exclusion policy that authorised a machine exclusion.
    pub screening_policy_id: Option<Uuid>,
    /// The current leaf decision this row supersedes, when it is a correction.
    pub supersedes_decision_id: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

const DECISION_COLUMNS: &str = "id, assignment_id, protocol_version_id, source_id, stage, \
                                round_number, reviewer_position_id, decision, reason_code, \
                                rationale, decided_by_user_id, decided_by_kind, \
                                screening_policy_id, supersedes_decision_id, created_at";

/// One `research_screening_conflict` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchScreeningConflictRow {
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
    /// When the conflict was unblinded.
    pub unblinded_at: Option<DateTime<Utc>>,
    /// Who unblinded it.
    pub unblinded_by: Option<Uuid>,
    /// The seat the decisions were disclosed to (the adjudicator seat).
    pub unblinded_by_position_id: Option<Uuid>,
    /// Why the conflict was unblinded.
    pub unblinding_reason: String,
    /// When the conflict was resolved.
    pub resolved_at: Option<DateTime<Utc>>,
    /// The seat that closed it (the adjudicator seat).
    pub closed_by_position_id: Option<Uuid>,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

const CONFLICT_COLUMNS: &str = "id, protocol_version_id, source_id, stage, round_number, status, \
                                opened_at, unblinded_at, unblinded_by, unblinded_by_position_id, \
                                unblinding_reason, resolved_at, closed_by_position_id, version, \
                                updated_at";

/// One `research_screening_adjudication` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchScreeningAdjudicationRow {
    /// Row id.
    pub id: Uuid,
    /// The conflict adjudicated.
    pub conflict_id: Uuid,
    /// `include | exclude | maybe | uncertain`.
    pub decision: String,
    /// The exclusion reason code (required on an exclude).
    pub reason_code: String,
    /// The required rationale.
    pub rationale: String,
    /// The adjudicator seat.
    pub adjudicator_position_id: Uuid,
    /// The acting member who decided.
    pub decided_by_user_id: Uuid,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

const ADJUDICATION_COLUMNS: &str = "id, conflict_id, decision, reason_code, rationale, \
                                    adjudicator_position_id, decided_by_user_id, created_at";

/// One `research_screening_score` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchScreeningScoreRow {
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
    /// The proposal score, 0..=1.
    pub score: f64,
    /// Optional priority rank (1 = highest).
    pub rank: Option<i32>,
    /// The scorer (model or tool identity).
    pub scorer: String,
    /// Free rationale.
    pub rationale: String,
    /// The features the score was computed from.
    pub features: Value,
    /// The proposing actor.
    pub proposed_by: Option<Uuid>,
    /// `user | agent | service`.
    pub proposed_by_kind: String,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

const SCORE_COLUMNS: &str = "id, protocol_version_id, source_id, stage, round_number, \
                             score::float8 AS score, rank, scorer, rationale, features, \
                             proposed_by, proposed_by_kind, created_at";

/// One `research_screening_result` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ResearchScreeningResultRow {
    /// Row id.
    pub id: Uuid,
    /// The protocol version the snapshot completes.
    pub protocol_version_id: Uuid,
    /// The computed PRISMA flow counts.
    pub flow: Value,
    /// SHA-256 of the canonical flow counts.
    pub content_hash: String,
    /// The approval that completed the screening.
    pub approval_id: Uuid,
    /// The human decider.
    pub decided_by: Option<Uuid>,
    /// When the completion was applied.
    pub decided_at: DateTime<Utc>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

const RESULT_COLUMNS: &str =
    "id, protocol_version_id, flow, content_hash, approval_id, decided_by, decided_at, created_at";

// ── inputs ────────────────────────────────────────────────────────────────────────────────

/// One screening assignment to create (or return when it exists).
#[derive(Clone, Debug)]
pub struct NewScreeningAssignment {
    /// The locked protocol version.
    pub protocol_version_id: Uuid,
    /// The research source being screened.
    pub source_id: Uuid,
    /// `title_abstract | full_text`.
    pub stage: String,
    /// The screening round.
    pub round_number: i32,
    /// The reviewer seat.
    pub reviewer_position_id: Uuid,
    /// The assigning actor.
    pub assigned_by: Option<Uuid>,
}

/// One screening decision to write.
#[derive(Clone, Debug)]
pub struct NewScreeningDecision {
    /// The assignment being decided.
    pub assignment_id: Uuid,
    /// `include | exclude | maybe | uncertain`.
    pub decision: String,
    /// The exclusion reason code.
    pub reason_code: String,
    /// Free rationale.
    pub rationale: String,
    /// The acting member.
    pub decided_by_user_id: Option<Uuid>,
    /// `user | agent | service`.
    pub decided_by_kind: String,
    /// The current leaf decision this row corrects, when it is a correction.
    pub supersedes_decision_id: Option<Uuid>,
}

/// One conflict unblinding.
#[derive(Clone, Debug)]
pub struct NewScreeningUnblind {
    /// The conflict to unblind.
    pub conflict_id: Uuid,
    /// The seat the decisions are disclosed to (the future adjudicator seat).
    pub adjudicator_position_id: Uuid,
    /// The acting member.
    pub actor: Option<Uuid>,
    /// Why the conflict is unblinded.
    pub reason: String,
}

/// One conflict adjudication.
#[derive(Clone, Debug)]
pub struct NewScreeningAdjudication {
    /// The unblinded conflict.
    pub conflict_id: Uuid,
    /// The unblinded adjudicator seat.
    pub adjudicator_position_id: Uuid,
    /// `include | exclude | maybe | uncertain`.
    pub decision: String,
    /// The exclusion reason code.
    pub reason_code: String,
    /// The required rationale.
    pub rationale: String,
    /// The acting member.
    pub decided_by_user_id: Uuid,
}

/// One auto-exclusion policy upsert.
#[derive(Clone, Debug)]
pub struct NewScreeningPolicy {
    /// The protocol the policy is scoped to (`None` = the tenant default).
    pub protocol_id: Option<Uuid>,
    /// `draft | active | revoked`.
    pub status: String,
    /// Replacement validation set (`None` keeps the existing value).
    pub validation_set: Option<Value>,
    /// Replacement error thresholds (`None` keeps the existing value).
    pub error_thresholds: Option<Value>,
    /// Replacement monitoring (`None` keeps the existing value).
    pub monitoring: Option<Value>,
    /// Replacement verification policy (`None` keeps the existing value).
    pub verification_policy: Option<Value>,
    /// Replacement reversible-audit flag (`None` keeps the existing value).
    pub reversible_audit: Option<bool>,
    /// The acting member.
    pub actor: Option<Uuid>,
}

/// One proposal-only prioritisation score.
#[derive(Clone, Debug)]
pub struct NewScreeningScore {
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
    /// Optional priority rank (1 = highest).
    pub rank: Option<i32>,
    /// The scorer (model or tool identity).
    pub scorer: String,
    /// Free rationale.
    pub rationale: String,
    /// The features the score was computed from (a JSON object).
    pub features: Value,
    /// The proposing actor.
    pub proposed_by: Option<Uuid>,
    /// `user | agent | service`.
    pub proposed_by_kind: String,
}

/// The derived PRISMA flow of one protocol version.
#[derive(Clone, Debug)]
pub struct ScreeningFlow {
    /// The counts document.
    pub counts: Value,
    /// SHA-256 of the canonical counts document.
    pub content_hash: String,
}

const STAGES: [&str; 2] = ["title_abstract", "full_text"];
const DECISIONS: [&str; 4] = ["include", "exclude", "maybe", "uncertain"];
const MAX_ROUND_NUMBER: i32 = 1000;
const POLICY_STATUSES: [&str; 3] = ["draft", "active", "revoked"];

fn valid_stage(stage: &str) -> bool {
    STAGES.contains(&stage)
}

// ── helpers ───────────────────────────────────────────────────────────────────────────────

async fn require_protocol_version_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
) -> Result<crate::research_protocol::ResearchProtocolVersionRow, ResearchScreeningStoreError> {
    crate::research_protocol::protocol_version_get_tx(&mut *conn, tenant, protocol_version_id)
        .await
        .map_err(|error| match error {
            crate::research_protocol::ResearchProtocolStoreError::Database(db) => {
                ResearchScreeningStoreError::Database(db)
            }
            crate::research_protocol::ResearchProtocolStoreError::NotFound(_) => {
                ResearchScreeningStoreError::NotFound("research protocol version")
            }
            _ => ResearchScreeningStoreError::Invalid("the protocol version could not be read"),
        })
}

async fn require_locked_protocol_version_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
) -> Result<crate::research_protocol::ResearchProtocolVersionRow, ResearchScreeningStoreError> {
    let version = require_protocol_version_tx(&mut *conn, tenant, protocol_version_id).await?;
    if version.status != "locked" {
        return Err(ResearchScreeningStoreError::ProtocolNotLocked(
            version.status,
        ));
    }
    Ok(version)
}

/// Whether the actor holds the seat (a seated, open or active position).
pub async fn position_held_by_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Uuid,
    actor: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    let Some(actor) = actor else {
        return Ok(false);
    };
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM position p
              WHERE p.tenant_id = $1 AND p.id = $2
                AND p.holder_user_id = $3 AND p.status IN ('open', 'active')
         )",
    )
    .bind(tenant.as_uuid())
    .bind(position_id)
    .bind(actor)
    .fetch_one(&mut *conn)
    .await
}

async fn result_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM research_screening_result
              WHERE tenant_id = $1 AND protocol_version_id = $2
         )",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_one(&mut *conn)
    .await
}

// ── assignment ────────────────────────────────────────────────────────────────────────────

/// Assign (or return the existing) screening assignment for one seat/item/stage/round.
pub async fn assignment_assign_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewScreeningAssignment,
) -> Result<ResearchScreeningAssignmentRow, ResearchScreeningStoreError> {
    if !valid_stage(&input.stage) {
        return Err(ResearchScreeningStoreError::Invalid(
            "stage is title_abstract or full_text",
        ));
    }
    if !(1..=MAX_ROUND_NUMBER).contains(&input.round_number) {
        return Err(ResearchScreeningStoreError::Invalid(
            "round_number is between 1 and 1000",
        ));
    }
    require_locked_protocol_version_tx(&mut *conn, tenant, input.protocol_version_id).await?;
    if result_exists_tx(&mut *conn, tenant, input.protocol_version_id).await? {
        return Err(ResearchScreeningStoreError::ScreeningFrozen);
    }
    let source_exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM research_source WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(input.source_id)
            .fetch_optional(&mut *conn)
            .await?;
    if source_exists.is_none() {
        return Err(ResearchScreeningStoreError::NotFound("research source"));
    }
    let position_exists: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM position
          WHERE tenant_id = $1 AND id = $2 AND status IN ('open', 'active')",
    )
    .bind(tenant.as_uuid())
    .bind(input.reviewer_position_id)
    .fetch_optional(&mut *conn)
    .await?;
    if position_exists.is_none() {
        return Err(ResearchScreeningStoreError::NotFound("position"));
    }
    let sql = format!(
        "INSERT INTO research_screening_assignment
             (tenant_id, protocol_version_id, source_id, stage, round_number,
              reviewer_position_id, assigned_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT (tenant_id, protocol_version_id, source_id, stage, round_number,
                      reviewer_position_id)
         DO UPDATE SET version = research_screening_assignment.version
         RETURNING {ASSIGNMENT_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.protocol_version_id)
        .bind(input.source_id)
        .bind(&input.stage)
        .bind(input.round_number)
        .bind(input.reviewer_position_id)
        .bind(input.assigned_by)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one assignment by id.
pub async fn assignment_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    assignment_id: Uuid,
) -> Result<ResearchScreeningAssignmentRow, ResearchScreeningStoreError> {
    let sql = format!(
        "SELECT {ASSIGNMENT_COLUMNS} FROM research_screening_assignment
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(assignment_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchScreeningStoreError::NotFound(
            "research screening assignment",
        ))
}

// ── decisions ─────────────────────────────────────────────────────────────────────────────

/// The current leaf decision of one assignment, when one exists.
pub async fn decision_current_leaf_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    assignment_id: Uuid,
) -> Result<Option<ResearchScreeningDecisionRow>, ResearchScreeningStoreError> {
    let sql = format!(
        "SELECT {DECISION_COLUMNS} FROM research_screening_decision d
          WHERE d.tenant_id = $1 AND d.assignment_id = $2
            AND NOT EXISTS (
                SELECT 1 FROM research_screening_decision s
                 WHERE s.tenant_id = d.tenant_id AND s.supersedes_decision_id = d.id
            )
          ORDER BY d.created_at DESC, d.id DESC
          LIMIT 1"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(assignment_id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// The current (leaf) decisions for one item at one stage and round, ordered by seat.
async fn item_current_decisions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    source_id: Uuid,
    stage: &str,
    round_number: i32,
) -> Result<Vec<ResearchScreeningDecisionRow>, ResearchScreeningStoreError> {
    let sql = format!(
        "SELECT {DECISION_COLUMNS} FROM research_screening_decision d
          WHERE d.tenant_id = $1 AND d.protocol_version_id = $2 AND d.source_id = $3
            AND d.stage = $4 AND d.round_number = $5
            AND NOT EXISTS (
                SELECT 1 FROM research_screening_decision s
                 WHERE s.tenant_id = d.tenant_id AND s.supersedes_decision_id = d.id
            )
          ORDER BY d.created_at, d.id"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(source_id)
        .bind(stage)
        .bind(round_number)
        .fetch_all(&mut *conn)
        .await?)
}

async fn reviewer_seats_for_item_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    source_id: Uuid,
    stage: &str,
    round_number: i32,
) -> Result<BTreeSet<Uuid>, ResearchScreeningStoreError> {
    // Every seat reviewer of the item: the assignments for the item's stage and round as well
    // as the seats that recorded a decision — an assigned seat that has not decided yet is
    // still a reviewer seat and cannot unblind or adjudicate its own item (R20 audit fix).
    let rows: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT reviewer_position_id FROM (
             SELECT a.reviewer_position_id
               FROM research_screening_assignment a
              WHERE a.tenant_id = $1 AND a.protocol_version_id = $2 AND a.source_id = $3
                AND a.stage = $4 AND a.round_number = $5
             UNION
             SELECT d.reviewer_position_id
               FROM research_screening_decision d
              WHERE d.tenant_id = $1 AND d.protocol_version_id = $2 AND d.source_id = $3
                AND d.stage = $4 AND d.round_number = $5
                AND NOT EXISTS (
                    SELECT 1 FROM research_screening_decision s
                     WHERE s.tenant_id = d.tenant_id AND s.supersedes_decision_id = d.id
                )
         ) seats",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .bind(source_id)
    .bind(stage)
    .bind(round_number)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().map(|(seat,)| seat).collect())
}

async fn round_adjudicated_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    source_id: Uuid,
    stage: &str,
    round_number: i32,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM research_screening_conflict c
               JOIN research_screening_adjudication a
                 ON a.tenant_id = c.tenant_id AND a.conflict_id = c.id
              WHERE c.tenant_id = $1 AND c.protocol_version_id = $2
                AND c.source_id = $3 AND c.stage = $4 AND c.round_number = $5
         )",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .bind(source_id)
    .bind(stage)
    .bind(round_number)
    .fetch_one(&mut *conn)
    .await
}

async fn current_conflict_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    source_id: Uuid,
    stage: &str,
    round_number: i32,
    for_update: bool,
) -> Result<Option<ResearchScreeningConflictRow>, ResearchScreeningStoreError> {
    let sql = format!(
        "SELECT {CONFLICT_COLUMNS} FROM research_screening_conflict
          WHERE tenant_id = $1 AND protocol_version_id = $2 AND source_id = $3
            AND stage = $4 AND round_number = $5{}",
        if for_update { " FOR UPDATE" } else { "" }
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(source_id)
        .bind(stage)
        .bind(round_number)
        .fetch_optional(&mut *conn)
        .await?)
}

/// Reconcile the conflict row of one item/stage/round with its current decisions: two seats
/// disagreeing opens (or re-opens) a conflict; full agreement flips an open/unblinded conflict
/// to `resolved_consensus`. An adjudicated conflict is final and untouched.
async fn reconcile_conflict_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    source_id: Uuid,
    stage: &str,
    round_number: i32,
) -> Result<(), ResearchScreeningStoreError> {
    // Serialise the check-then-insert per item/stage/round: two concurrent first decisions on
    // one item both see no conflict row before insert, so one would lose the unique insert.
    let lock_key = format!(
        "research_screening_conflict:{}:{}:{}:{}:{}",
        tenant.as_uuid(),
        protocol_version_id,
        source_id,
        stage,
        round_number
    );
    // `execute`, not `query_scalar`: the function returns `void`, which has no Rust decoder.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(lock_key)
        .execute(&mut *conn)
        .await?;
    let decisions = item_current_decisions_tx(
        &mut *conn,
        tenant,
        protocol_version_id,
        source_id,
        stage,
        round_number,
    )
    .await?;
    let dispositions: BTreeSet<&str> = decisions.iter().map(|d| d.decision.as_str()).collect();
    let disagreeing = dispositions.len() > 1;
    let existing = current_conflict_tx(
        &mut *conn,
        tenant,
        protocol_version_id,
        source_id,
        stage,
        round_number,
        true,
    )
    .await?;
    match (disagreeing, existing) {
        (true, None) => {
            sqlx::query(
                "INSERT INTO research_screening_conflict
                     (tenant_id, protocol_version_id, source_id, stage, round_number)
                 VALUES ($1, $2, $3, $4, $5)",
            )
            .bind(tenant.as_uuid())
            .bind(protocol_version_id)
            .bind(source_id)
            .bind(stage)
            .bind(round_number)
            .execute(&mut *conn)
            .await?;
        }
        (true, Some(conflict)) if conflict.status == "resolved_consensus" => {
            // A re-opened conflict starts fresh: clear the prior disclosure/adjudication
            // record so it can be unblinded to an adjudicator again.
            sqlx::query(
                "UPDATE research_screening_conflict
                    SET status = 'open', resolved_at = NULL,
                        unblinded_at = NULL, unblinded_by = NULL,
                        unblinded_by_position_id = NULL, unblinding_reason = '',
                        version = version + 1, updated_at = now()
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(conflict.id)
            .execute(&mut *conn)
            .await?;
        }
        (false, Some(conflict)) if conflict.status == "open" || conflict.status == "unblinded" => {
            sqlx::query(
                "UPDATE research_screening_conflict
                    SET status = 'resolved_consensus', resolved_at = now(),
                        version = version + 1, updated_at = now()
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(conflict.id)
            .execute(&mut *conn)
            .await?;
        }
        _ => {}
    }
    Ok(())
}

/// Refuse a non-empty reason code outside the locked protocol version's
/// `screening.exclusion_reasons` vocabulary — shared by decisions and adjudications (R19-A).
fn check_exclusion_reason_vocabulary(
    version: &crate::research_protocol::ResearchProtocolVersionRow,
    reason_code: &str,
) -> Result<(), ResearchScreeningStoreError> {
    if !reason_code.is_empty()
        && let Some(reasons) = version
            .definition
            .get("screening")
            .and_then(|screening| screening.get("exclusion_reasons"))
            .and_then(Value::as_array)
        && !reasons.is_empty()
        && !reasons
            .iter()
            .any(|reason| reason.as_str() == Some(reason_code))
    {
        return Err(ResearchScreeningStoreError::Invalid(
            "reason_code is not in the protocol's exclusion_reasons vocabulary",
        ));
    }
    Ok(())
}

/// Write one screening decision for an assignment.
///
/// Requires a locked protocol version, an un-withdrawn assignment, no completion result and no
/// adjudicated round. A human actor must hold the assigned seat; a machine actor may write only
/// an `exclude` decision under an active policy covering the protocol. The row is append-only:
/// a correction names the current leaf in `supersedes_decision_id`.
/// Serialise screening mutations on one protocol version row: decisions, unblinding,
/// adjudication, completion and dedupe resolution all take this lock, so the completion
/// freeze and an adjudication cannot race a concurrent write (R20 adversarial audit fix).
pub(crate) async fn lock_protocol_version_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "SELECT id FROM research_protocol_version WHERE tenant_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(())
}

pub async fn decision_decide_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewScreeningDecision,
) -> Result<ResearchScreeningDecisionRow, ResearchScreeningStoreError> {
    if !DECISIONS.contains(&input.decision.as_str()) {
        return Err(ResearchScreeningStoreError::Invalid(
            "decision is include, exclude, maybe or uncertain",
        ));
    }
    let reason_code = input.reason_code.trim().to_owned();
    if input.decision == "exclude" && reason_code.is_empty() {
        return Err(ResearchScreeningStoreError::Invalid(
            "an exclude decision requires a reason_code",
        ));
    }
    if !(input.decided_by_kind == "user"
        || input.decided_by_kind == "agent"
        || input.decided_by_kind == "service")
    {
        return Err(ResearchScreeningStoreError::Invalid(
            "decided_by_kind is user, agent or service",
        ));
    }
    let assignment_sql = format!(
        "SELECT {ASSIGNMENT_COLUMNS} FROM research_screening_assignment
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let assignment =
        sqlx::query_as::<_, ResearchScreeningAssignmentRow>(sqlx::AssertSqlSafe(assignment_sql))
            .bind(tenant.as_uuid())
            .bind(input.assignment_id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or(ResearchScreeningStoreError::NotFound(
                "research screening assignment",
            ))?;
    let version =
        require_locked_protocol_version_tx(&mut *conn, tenant, assignment.protocol_version_id)
            .await?;
    lock_protocol_version_tx(&mut *conn, tenant, assignment.protocol_version_id).await?;
    if result_exists_tx(&mut *conn, tenant, assignment.protocol_version_id).await? {
        return Err(ResearchScreeningStoreError::ScreeningFrozen);
    }
    if assignment.status == "withdrawn" {
        return Err(ResearchScreeningStoreError::AssignmentWithdrawn);
    }
    if round_adjudicated_tx(
        &mut *conn,
        tenant,
        assignment.protocol_version_id,
        assignment.source_id,
        &assignment.stage,
        assignment.round_number,
    )
    .await?
    {
        return Err(ResearchScreeningStoreError::RoundAdjudicated);
    }
    // The protocol's exclusion-reason vocabulary applies to every decision — a human seat and a
    // machine exclusion under an active policy alike.
    check_exclusion_reason_vocabulary(&version, &reason_code)?;
    let current = decision_current_leaf_tx(&mut *conn, tenant, assignment.id).await?;
    let screening_policy_id: Option<Uuid> = if input.decided_by_kind == "user" {
        let Some(actor) = input.decided_by_user_id else {
            return Err(ResearchScreeningStoreError::Invalid(
                "a human decision names the acting member",
            ));
        };
        if !position_held_by_tx(
            &mut *conn,
            tenant,
            assignment.reviewer_position_id,
            Some(actor),
        )
        .await?
        {
            return Err(ResearchScreeningStoreError::SeatNotHeld(
                assignment.reviewer_position_id,
            ));
        }
        None
    } else {
        if input.decision != "exclude" {
            return Err(ResearchScreeningStoreError::HumanRequired(
                input.decision.clone(),
            ));
        }
        // A machine exclusion may correct only its own machine leaf: it can never supersede
        // a human screening decision (either the current leaf or the named superseded row).
        if current
            .as_ref()
            .is_some_and(|leaf| leaf.decided_by_kind == "user")
        {
            return Err(ResearchScreeningStoreError::HumanRequired(
                "exclude superseding a human".to_owned(),
            ));
        }
        if let Some(named) = input.supersedes_decision_id {
            let superseded_human: Option<bool> = sqlx::query_scalar(
                "SELECT decided_by_kind = 'user'
                   FROM research_screening_decision
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(named)
            .fetch_optional(&mut *conn)
            .await?;
            if superseded_human == Some(true) {
                return Err(ResearchScreeningStoreError::HumanRequired(
                    "exclude superseding a human".to_owned(),
                ));
            }
        }
        let policy = active_policy_for_protocol_tx(&mut *conn, tenant, version.protocol_id)
            .await?
            .ok_or(ResearchScreeningStoreError::AutoExclusionDisabled)?;
        enforce_auto_exclusion_policy_tx(&mut *conn, tenant, &version, &policy).await?;
        Some(policy.id)
    };
    match (input.supersedes_decision_id, current) {
        (Some(named), Some(leaf)) if named == leaf.id => {}
        (Some(_), other) => {
            return Err(ResearchScreeningStoreError::DecisionLeafMismatch(
                other.map(|row| row.id),
            ));
        }
        (None, Some(leaf)) => {
            return Err(ResearchScreeningStoreError::DecisionExists(leaf.id));
        }
        (None, None) => {}
    }
    let sql = format!(
        "INSERT INTO research_screening_decision
             (tenant_id, assignment_id, protocol_version_id, source_id, stage, round_number,
              reviewer_position_id, decision, reason_code, rationale, decided_by_user_id,
              decided_by_kind, screening_policy_id, supersedes_decision_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
         RETURNING {DECISION_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(assignment.id)
        .bind(assignment.protocol_version_id)
        .bind(assignment.source_id)
        .bind(&assignment.stage)
        .bind(assignment.round_number)
        .bind(assignment.reviewer_position_id)
        .bind(&input.decision)
        .bind(&reason_code)
        .bind(input.rationale.trim())
        .bind(input.decided_by_user_id)
        .bind(&input.decided_by_kind)
        .bind(screening_policy_id)
        .bind(input.supersedes_decision_id)
        .fetch_one(&mut *conn)
        .await?;
    sqlx::query(
        "UPDATE research_screening_assignment
            SET status = 'completed', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(assignment.id)
    .execute(&mut *conn)
    .await?;
    reconcile_conflict_tx(
        &mut *conn,
        tenant,
        assignment.protocol_version_id,
        assignment.source_id,
        &assignment.stage,
        assignment.round_number,
    )
    .await?;
    Ok(row)
}

/// The current (leaf) decisions of one protocol version, optionally narrowed by source/stage.
pub async fn decisions_current_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    source_id: Option<Uuid>,
    stage: Option<&str>,
) -> Result<Vec<ResearchScreeningDecisionRow>, ResearchScreeningStoreError> {
    let sql = format!(
        "SELECT {DECISION_COLUMNS} FROM research_screening_decision d
          WHERE d.tenant_id = $1 AND d.protocol_version_id = $2
            AND ($3::uuid IS NULL OR d.source_id = $3)
            AND ($4::text IS NULL OR d.stage = $4)
            AND NOT EXISTS (
                SELECT 1 FROM research_screening_decision s
                 WHERE s.tenant_id = d.tenant_id AND s.supersedes_decision_id = d.id
            )
          ORDER BY d.created_at, d.id"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(source_id)
        .bind(stage)
        .fetch_all(&mut *conn)
        .await?)
}

// ── conflicts ─────────────────────────────────────────────────────────────────────────────

/// List the conflicts of a protocol version, oldest first, optionally narrowed by status.
pub async fn conflict_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    status: Option<&str>,
) -> Result<Vec<ResearchScreeningConflictRow>, ResearchScreeningStoreError> {
    let sql = format!(
        "SELECT {CONFLICT_COLUMNS} FROM research_screening_conflict
          WHERE tenant_id = $1 AND protocol_version_id = $2
            AND ($3::text IS NULL OR status = $3)
          ORDER BY opened_at, id"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(status)
        .fetch_all(&mut *conn)
        .await?)
}

/// Read one conflict by id.
pub async fn conflict_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conflict_id: Uuid,
) -> Result<ResearchScreeningConflictRow, ResearchScreeningStoreError> {
    let sql = format!(
        "SELECT {CONFLICT_COLUMNS} FROM research_screening_conflict
          WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(conflict_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ResearchScreeningStoreError::NotFound(
            "research screening conflict",
        ))
}

/// Unblind one conflict to one adjudicator seat that is not a reviewer seat of the item.
pub async fn conflict_unblind_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewScreeningUnblind,
) -> Result<ResearchScreeningConflictRow, ResearchScreeningStoreError> {
    let reason = input.reason.trim();
    if reason.is_empty() {
        return Err(ResearchScreeningStoreError::Invalid(
            "an unblinding requires a reason",
        ));
    }
    // Take the protocol-version lock before the conflict row lock: every screening mutation
    // serialises on that one row, so adjudication/unblinding cannot race completion or a
    // concurrent decision (R20 adversarial audit fix).
    let conflict_read_sql = format!(
        "SELECT {CONFLICT_COLUMNS} FROM research_screening_conflict
          WHERE tenant_id = $1 AND id = $2"
    );
    let conflict_read =
        sqlx::query_as::<_, ResearchScreeningConflictRow>(sqlx::AssertSqlSafe(conflict_read_sql))
            .bind(tenant.as_uuid())
            .bind(input.conflict_id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or(ResearchScreeningStoreError::NotFound(
                "research screening conflict",
            ))?;
    lock_protocol_version_tx(&mut *conn, tenant, conflict_read.protocol_version_id).await?;
    let conflict_sql = format!(
        "SELECT {CONFLICT_COLUMNS} FROM research_screening_conflict
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let conflict =
        sqlx::query_as::<_, ResearchScreeningConflictRow>(sqlx::AssertSqlSafe(conflict_sql))
            .bind(tenant.as_uuid())
            .bind(input.conflict_id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or(ResearchScreeningStoreError::NotFound(
                "research screening conflict",
            ))?;
    if conflict.status == "adjudicated" {
        return Err(ResearchScreeningStoreError::ConflictAdjudicated);
    }
    if conflict.status == "unblinded" {
        if conflict.unblinded_by_position_id == Some(input.adjudicator_position_id) {
            // R19-A: the idempotent path returns the unblinded conflict view; it must not
            // disclose it to a caller who neither performed the unblinding nor still holds
            // the seat it was unblinded to.
            if conflict.unblinded_by != input.actor
                || !position_held_by_tx(
                    &mut *conn,
                    tenant,
                    input.adjudicator_position_id,
                    input.actor,
                )
                .await?
            {
                return Err(ResearchScreeningStoreError::SeatNotHeld(
                    input.adjudicator_position_id,
                ));
            }
            return Ok(conflict);
        }
        return Err(ResearchScreeningStoreError::ConflictNotOpen(
            conflict.status,
        ));
    }
    if conflict.status != "open" {
        return Err(ResearchScreeningStoreError::ConflictNotOpen(
            conflict.status,
        ));
    }
    if result_exists_tx(&mut *conn, tenant, conflict.protocol_version_id).await? {
        return Err(ResearchScreeningStoreError::ScreeningFrozen);
    }
    if !position_held_by_tx(
        &mut *conn,
        tenant,
        input.adjudicator_position_id,
        input.actor,
    )
    .await?
    {
        return Err(ResearchScreeningStoreError::SeatNotHeld(
            input.adjudicator_position_id,
        ));
    }
    let seats = reviewer_seats_for_item_tx(
        &mut *conn,
        tenant,
        conflict.protocol_version_id,
        conflict.source_id,
        &conflict.stage,
        conflict.round_number,
    )
    .await?;
    if seats.contains(&input.adjudicator_position_id) {
        return Err(ResearchScreeningStoreError::AdjudicationSameSeat);
    }
    let sql = format!(
        "UPDATE research_screening_conflict
            SET status = 'unblinded', unblinded_at = now(), unblinded_by = $3,
                unblinded_by_position_id = $4, unblinding_reason = $5,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {CONFLICT_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(conflict.id)
        .bind(input.actor)
        .bind(input.adjudicator_position_id)
        .bind(reason)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Adjudicate one unblinded conflict of an item; the adjudicator seat must be the seat the
/// conflict was unblinded to, held by the actor, and not a reviewer seat of the item.
pub async fn conflict_adjudicate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewScreeningAdjudication,
) -> Result<
    (
        ResearchScreeningConflictRow,
        ResearchScreeningAdjudicationRow,
    ),
    ResearchScreeningStoreError,
> {
    if !DECISIONS.contains(&input.decision.as_str()) {
        return Err(ResearchScreeningStoreError::Invalid(
            "decision is include, exclude, maybe or uncertain",
        ));
    }
    let reason_code = input.reason_code.trim().to_owned();
    if input.decision == "exclude" && reason_code.is_empty() {
        return Err(ResearchScreeningStoreError::Invalid(
            "an exclude adjudication requires a reason_code",
        ));
    }
    let rationale = input.rationale.trim();
    if rationale.is_empty() {
        return Err(ResearchScreeningStoreError::Invalid(
            "an adjudication requires a rationale",
        ));
    }
    // Take the protocol-version lock before the conflict row lock: every screening mutation
    // serialises on that one row, so adjudication/unblinding cannot race completion or a
    // concurrent decision (R20 adversarial audit fix).
    let conflict_read_sql = format!(
        "SELECT {CONFLICT_COLUMNS} FROM research_screening_conflict
          WHERE tenant_id = $1 AND id = $2"
    );
    let conflict_read =
        sqlx::query_as::<_, ResearchScreeningConflictRow>(sqlx::AssertSqlSafe(conflict_read_sql))
            .bind(tenant.as_uuid())
            .bind(input.conflict_id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or(ResearchScreeningStoreError::NotFound(
                "research screening conflict",
            ))?;
    lock_protocol_version_tx(&mut *conn, tenant, conflict_read.protocol_version_id).await?;
    let conflict_sql = format!(
        "SELECT {CONFLICT_COLUMNS} FROM research_screening_conflict
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let conflict =
        sqlx::query_as::<_, ResearchScreeningConflictRow>(sqlx::AssertSqlSafe(conflict_sql))
            .bind(tenant.as_uuid())
            .bind(input.conflict_id)
            .fetch_optional(&mut *conn)
            .await?
            .ok_or(ResearchScreeningStoreError::NotFound(
                "research screening conflict",
            ))?;
    if conflict.status == "adjudicated" {
        return Err(ResearchScreeningStoreError::ConflictAdjudicated);
    }
    if conflict.status != "unblinded" {
        return Err(ResearchScreeningStoreError::ConflictNotUnblinded(
            conflict.status,
        ));
    }
    if conflict.unblinded_by_position_id != Some(input.adjudicator_position_id) {
        return Err(ResearchScreeningStoreError::AdjudicatorNotUnblinded);
    }
    let version =
        require_protocol_version_tx(&mut *conn, tenant, conflict.protocol_version_id).await?;
    check_exclusion_reason_vocabulary(&version, &reason_code)?;
    if result_exists_tx(&mut *conn, tenant, conflict.protocol_version_id).await? {
        return Err(ResearchScreeningStoreError::ScreeningFrozen);
    }
    if !position_held_by_tx(
        &mut *conn,
        tenant,
        input.adjudicator_position_id,
        Some(input.decided_by_user_id),
    )
    .await?
    {
        return Err(ResearchScreeningStoreError::SeatNotHeld(
            input.adjudicator_position_id,
        ));
    }
    let seats = reviewer_seats_for_item_tx(
        &mut *conn,
        tenant,
        conflict.protocol_version_id,
        conflict.source_id,
        &conflict.stage,
        conflict.round_number,
    )
    .await?;
    if seats.contains(&input.adjudicator_position_id) {
        return Err(ResearchScreeningStoreError::AdjudicationSameSeat);
    }
    let adjudication_sql = format!(
        "INSERT INTO research_screening_adjudication
             (tenant_id, conflict_id, decision, reason_code, rationale, adjudicator_position_id,
              decided_by_user_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {ADJUDICATION_COLUMNS}"
    );
    let adjudication = sqlx::query_as(sqlx::AssertSqlSafe(adjudication_sql))
        .bind(tenant.as_uuid())
        .bind(conflict.id)
        .bind(&input.decision)
        .bind(&reason_code)
        .bind(rationale)
        .bind(input.adjudicator_position_id)
        .bind(input.decided_by_user_id)
        .fetch_one(&mut *conn)
        .await?;
    let update_sql = format!(
        "UPDATE research_screening_conflict
            SET status = 'adjudicated', resolved_at = now(), closed_by_position_id = $3,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2
         RETURNING {CONFLICT_COLUMNS}"
    );
    let conflict = sqlx::query_as(sqlx::AssertSqlSafe(update_sql))
        .bind(tenant.as_uuid())
        .bind(conflict.id)
        .bind(input.adjudicator_position_id)
        .fetch_one(&mut *conn)
        .await?;
    Ok((conflict, adjudication))
}

/// Read the adjudication of one conflict, when it is adjudicated.
pub async fn adjudication_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conflict_id: Uuid,
) -> Result<Option<ResearchScreeningAdjudicationRow>, ResearchScreeningStoreError> {
    let sql = format!(
        "SELECT {ADJUDICATION_COLUMNS} FROM research_screening_adjudication
          WHERE tenant_id = $1 AND conflict_id = $2"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(conflict_id)
        .fetch_optional(&mut *conn)
        .await?)
}

// ── auto-exclusion policy ─────────────────────────────────────────────────────────────────

fn non_empty_str(value: &Value, key: &str) -> bool {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .is_some_and(|text| !text.is_empty())
}

fn validate_policy_fields(
    validation_set: &Value,
    error_thresholds: &Value,
    monitoring: &Value,
    verification_policy: &Value,
    reversible_audit: bool,
) -> Result<(), &'static str> {
    if !validation_set.is_object() || !non_empty_str(validation_set, "set_id") {
        return Err("validation_set must carry a non-empty set_id");
    }
    match validation_set.get("size").and_then(Value::as_i64) {
        Some(size) if size >= 1 => {}
        _ => return Err("validation_set.size must be a positive integer"),
    }
    if !error_thresholds.is_object()
        || !error_thresholds
            .get("max_false_exclusion_rate")
            .and_then(Value::as_f64)
            .is_some_and(|rate| (0.0..=1.0).contains(&rate))
    {
        return Err("error_thresholds.max_false_exclusion_rate must be a number between 0 and 1");
    }
    if !monitoring.is_object() || !non_empty_str(monitoring, "stopping_rule") {
        return Err("monitoring must carry a non-empty stopping_rule");
    }
    if !verification_policy.is_object()
        || !verification_policy
            .get("sample_rate")
            .and_then(Value::as_f64)
            .is_some_and(|rate| rate > 0.0 && rate <= 1.0)
    {
        return Err("verification_policy.sample_rate must be a number in (0, 1]");
    }
    if let Some(value) = validation_set.get("corpus_version_id")
        && value
            .as_str()
            .and_then(|raw| Uuid::parse_str(raw).ok())
            .is_none()
    {
        return Err("validation_set.corpus_version_id must name a sealed research corpus version");
    }
    if let Some(value) = error_thresholds.get("max_false_exclusions")
        && value.as_i64().is_none_or(|count| count < 0)
    {
        return Err("error_thresholds.max_false_exclusions must be a non-negative integer");
    }
    if let Some(value) = monitoring.get("max_machine_exclusions")
        && value.as_i64().is_none_or(|count| count < 1)
    {
        return Err("monitoring.max_machine_exclusions must be a positive integer");
    }
    if !reversible_audit {
        return Err("reversible_audit must be true to enable auto-exclusion");
    }
    Ok(())
}

/// Enforce the active auto-exclusion policy before a machine exclusion is recorded.
///
/// * **Stopping rule** — `monitoring.max_machine_exclusions`: refuse once that many machine
///   exclusions are already recorded on the protocol version.
/// * **Error thresholds** — `error_thresholds.max_false_exclusions` and
///   `error_thresholds.max_false_exclusion_rate`: a machine exclusion that a later human
///   decision on the same assignment overrode is a false exclusion; refuse once the declared
///   count or the observed rate (`false_exclusions / machine_exclusions`) reaches the
///   threshold.
///
/// The limits are tenant configuration; a policy that declares no numeric limit is not
/// stopped here.
async fn enforce_auto_exclusion_policy_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    version: &crate::research_protocol::ResearchProtocolVersionRow,
    policy: &ResearchScreeningPolicyRow,
) -> Result<(), ResearchScreeningStoreError> {
    let machine_exclusions: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM research_screening_decision
          WHERE tenant_id = $1 AND protocol_version_id = $2
            AND decided_by_kind <> 'user' AND decision = 'exclude'",
    )
    .bind(tenant.as_uuid())
    .bind(version.id)
    .fetch_one(&mut *conn)
    .await?;
    if let Some(limit) = policy
        .monitoring
        .get("max_machine_exclusions")
        .and_then(Value::as_i64)
        && machine_exclusions >= limit
    {
        return Err(ResearchScreeningStoreError::PolicyStoppingRuleReached(
            format!(
                "the monitoring stopping rule (max_machine_exclusions = {limit}) is reached: \
                 {machine_exclusions} machine exclusion(s) are already recorded"
            ),
        ));
    }
    let false_exclusions: i64 = sqlx::query_scalar(
        "SELECT count(DISTINCT a.id)
           FROM research_screening_assignment a
          WHERE a.tenant_id = $1 AND a.protocol_version_id = $2
            AND EXISTS (SELECT 1 FROM research_screening_decision d
                         WHERE d.tenant_id = a.tenant_id AND d.assignment_id = a.id
                           AND d.decided_by_kind <> 'user' AND d.decision = 'exclude')
            AND EXISTS (SELECT 1 FROM research_screening_decision h
                         WHERE h.tenant_id = a.tenant_id AND h.assignment_id = a.id
                           AND h.decided_by_kind = 'user' AND h.decision <> 'exclude')",
    )
    .bind(tenant.as_uuid())
    .bind(version.id)
    .fetch_one(&mut *conn)
    .await?;
    if let Some(limit) = policy
        .error_thresholds
        .get("max_false_exclusions")
        .and_then(Value::as_i64)
        && false_exclusions >= limit
    {
        return Err(ResearchScreeningStoreError::PolicyThresholdExceeded(
            format!(
                "the error threshold (max_false_exclusions = {limit}) is reached: \
             {false_exclusions} machine exclusion(s) were overridden by a human decision"
            ),
        ));
    }
    if let Some(rate) = policy
        .error_thresholds
        .get("max_false_exclusion_rate")
        .and_then(Value::as_f64)
        && machine_exclusions > 0
    {
        let observed = false_exclusions as f64 / machine_exclusions as f64;
        if observed > rate {
            return Err(ResearchScreeningStoreError::PolicyThresholdExceeded(
                format!(
                    "the observed false-exclusion rate {observed:.4} exceeds the policy threshold \
                 {rate:.4} ({false_exclusions} of {machine_exclusions} machine exclusions were \
                 overridden by a human decision)"
                ),
            ));
        }
    }
    Ok(())
}

fn object_field(
    value: Option<Value>,
    fallback: &Value,
    field: &'static str,
) -> Result<Value, ResearchScreeningStoreError> {
    match value {
        Some(value) => {
            if value.is_object() {
                Ok(value)
            } else {
                Err(ResearchScreeningStoreError::Invalid(field))
            }
        }
        None => Ok(fallback.clone()),
    }
}

/// Upsert the screening auto-exclusion policy for one protocol (or the tenant default).
pub async fn policy_set_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewScreeningPolicy,
) -> Result<ResearchScreeningPolicyRow, ResearchScreeningStoreError> {
    if !POLICY_STATUSES.contains(&input.status.as_str()) {
        return Err(ResearchScreeningStoreError::Invalid(
            "status is draft, active or revoked",
        ));
    }
    if let Some(protocol_id) = input.protocol_id {
        let exists: Option<i32> =
            sqlx::query_scalar("SELECT 1 FROM research_protocol WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(protocol_id)
                .fetch_optional(&mut *conn)
                .await?;
        if exists.is_none() {
            return Err(ResearchScreeningStoreError::NotFound("research protocol"));
        }
    }
    let existing_sql = format!(
        "SELECT {POLICY_COLUMNS} FROM research_screening_policy
          WHERE tenant_id = $1
            AND (protocol_id = $2::uuid OR ($2::uuid IS NULL AND protocol_id IS NULL))
          FOR UPDATE"
    );
    let existing =
        sqlx::query_as::<_, ResearchScreeningPolicyRow>(sqlx::AssertSqlSafe(existing_sql))
            .bind(tenant.as_uuid())
            .bind(input.protocol_id)
            .fetch_optional(&mut *conn)
            .await?;
    let empty = json!({});
    let (
        current_validation,
        current_thresholds,
        current_monitoring,
        current_verification,
        current_reversible,
    ) = match &existing {
        Some(row) => (
            row.validation_set.clone(),
            row.error_thresholds.clone(),
            row.monitoring.clone(),
            row.verification_policy.clone(),
            row.reversible_audit,
        ),
        None => (
            empty.clone(),
            empty.clone(),
            empty.clone(),
            empty.clone(),
            false,
        ),
    };
    let validation_set = object_field(
        input.validation_set.clone(),
        &current_validation,
        "validation_set must be a JSON object",
    )?;
    let error_thresholds = object_field(
        input.error_thresholds.clone(),
        &current_thresholds,
        "error_thresholds must be a JSON object",
    )?;
    let monitoring = object_field(
        input.monitoring.clone(),
        &current_monitoring,
        "monitoring must be a JSON object",
    )?;
    let verification_policy = object_field(
        input.verification_policy.clone(),
        &current_verification,
        "verification_policy must be a JSON object",
    )?;
    let reversible_audit = input.reversible_audit.unwrap_or(current_reversible);
    if input.status == "active" {
        validate_policy_fields(
            &validation_set,
            &error_thresholds,
            &monitoring,
            &verification_policy,
            reversible_audit,
        )
        .map_err(ResearchScreeningStoreError::PolicyIncomplete)?;
    }
    // A policy that binds a validation set to a corpus version (the locked validation set) is
    // checked here: the version must be a sealed corpus version of this tenant, and when the
    // policy is protocol-scoped the corpus and protocol must belong to the same project.
    if let Some(corpus_version_id) = validation_set
        .get("corpus_version_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
    {
        let bound: Option<(String, Option<Uuid>)> = sqlx::query_as(
            "SELECT v.status, c.project_id
               FROM research_corpus_version v
               JOIN research_corpus c
                 ON c.tenant_id = v.tenant_id AND c.id = v.corpus_id
              WHERE v.tenant_id = $1 AND v.id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(corpus_version_id)
        .fetch_optional(&mut *conn)
        .await?;
        let Some((status, corpus_project)) = bound else {
            return Err(ResearchScreeningStoreError::Invalid(
                "validation_set.corpus_version_id names no research corpus version in this tenant",
            ));
        };
        if status != "sealed" {
            return Err(ResearchScreeningStoreError::Invalid(
                "validation_set.corpus_version_id must name a sealed research corpus version",
            ));
        }
        if let Some(protocol_id) = input.protocol_id {
            let protocol_project: Option<Option<Uuid>> = sqlx::query_scalar(
                "SELECT project_id FROM research_protocol WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(protocol_id)
            .fetch_optional(&mut *conn)
            .await?;
            if let Some(Some(protocol_project)) = protocol_project
                && let Some(corpus_project) = corpus_project
                && protocol_project != corpus_project
            {
                return Err(ResearchScreeningStoreError::Invalid(
                    "validation_set.corpus_version_id belongs to another project than the \
                     policy's protocol",
                ));
            }
        }
    }
    match existing {
        Some(row) => {
            let sql = format!(
                "UPDATE research_screening_policy
                    SET status = $2::text, validation_set = $3::jsonb,
                        error_thresholds = $4::jsonb, monitoring = $5::jsonb,
                        verification_policy = $6::jsonb, reversible_audit = $7::bool,
                        activated_by = CASE WHEN $2::text = 'active' THEN $8::uuid ELSE activated_by END,
                        activated_at = CASE WHEN $2::text = 'active' THEN now() ELSE activated_at END,
                        revoked_by = CASE WHEN $2::text = 'revoked' THEN $8::uuid ELSE revoked_by END,
                        revoked_at = CASE WHEN $2::text = 'revoked' THEN now() ELSE revoked_at END,
                        version = version + 1, updated_at = now()
                  WHERE tenant_id = $1 AND id = $9::uuid
                 RETURNING {POLICY_COLUMNS}"
            );
            let updated = sqlx::query_as(sqlx::AssertSqlSafe(sql))
                .bind(tenant.as_uuid())
                .bind(&input.status)
                .bind(&validation_set)
                .bind(&error_thresholds)
                .bind(&monitoring)
                .bind(&verification_policy)
                .bind(reversible_audit)
                .bind(input.actor)
                .bind(row.id)
                .fetch_one(&mut *conn)
                .await?;
            Ok(updated)
        }
        None => {
            let sql = format!(
                "INSERT INTO research_screening_policy
                     (tenant_id, protocol_id, status, validation_set, error_thresholds,
                      monitoring, verification_policy, reversible_audit, created_by,
                      activated_by, activated_at, revoked_by, revoked_at)
                 VALUES ($1, $2::uuid, $3::text, $4::jsonb, $5::jsonb, $6::jsonb, $7::jsonb,
                         $8::bool, $9::uuid,
                         CASE WHEN $3::text = 'active' THEN $9::uuid END,
                         CASE WHEN $3::text = 'active' THEN now() END,
                         CASE WHEN $3::text = 'revoked' THEN $9::uuid END,
                         CASE WHEN $3::text = 'revoked' THEN now() END)
                 RETURNING {POLICY_COLUMNS}"
            );
            let inserted = sqlx::query_as(sqlx::AssertSqlSafe(sql))
                .bind(tenant.as_uuid())
                .bind(input.protocol_id)
                .bind(&input.status)
                .bind(&validation_set)
                .bind(&error_thresholds)
                .bind(&monitoring)
                .bind(&verification_policy)
                .bind(reversible_audit)
                .bind(input.actor)
                .fetch_one(&mut *conn)
                .await?;
            Ok(inserted)
        }
    }
}

/// The effective policy configured for a protocol (the protocol-scoped row, else the tenant
/// default), whatever its status.
pub async fn policy_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_id: Option<Uuid>,
) -> Result<Option<ResearchScreeningPolicyRow>, ResearchScreeningStoreError> {
    if let Some(protocol_id) = protocol_id {
        let scoped_sql = format!(
            "SELECT {POLICY_COLUMNS} FROM research_screening_policy
              WHERE tenant_id = $1 AND protocol_id = $2"
        );
        let scoped =
            sqlx::query_as::<_, ResearchScreeningPolicyRow>(sqlx::AssertSqlSafe(scoped_sql))
                .bind(tenant.as_uuid())
                .bind(protocol_id)
                .fetch_optional(&mut *conn)
                .await?;
        if scoped.is_some() {
            return Ok(scoped);
        }
    }
    let sql = format!(
        "SELECT {POLICY_COLUMNS} FROM research_screening_policy
          WHERE tenant_id = $1 AND protocol_id IS NULL"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_optional(&mut *conn)
        .await?)
}

/// The active auto-exclusion policy covering a protocol (protocol-scoped first, else the tenant
/// default).
pub async fn active_policy_for_protocol_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_id: Uuid,
) -> Result<Option<ResearchScreeningPolicyRow>, ResearchScreeningStoreError> {
    let sql = format!(
        "SELECT {POLICY_COLUMNS} FROM research_screening_policy
          WHERE tenant_id = $1 AND status = 'active'
            AND (protocol_id = $2 OR protocol_id IS NULL)
          ORDER BY (protocol_id IS NULL), created_at
          LIMIT 1"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_id)
        .fetch_optional(&mut *conn)
        .await?)
}

// ── proposal-only score ───────────────────────────────────────────────────────────────────

/// Append one proposal-only prioritisation score for an item; never a decision.
pub async fn score_propose_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewScreeningScore,
) -> Result<ResearchScreeningScoreRow, ResearchScreeningStoreError> {
    if !valid_stage(&input.stage) {
        return Err(ResearchScreeningStoreError::Invalid(
            "stage is title_abstract or full_text",
        ));
    }
    if !(1..=MAX_ROUND_NUMBER).contains(&input.round_number) {
        return Err(ResearchScreeningStoreError::Invalid(
            "round_number is between 1 and 1000",
        ));
    }
    if !input.score.is_finite() || !(0.0..=1.0).contains(&input.score) {
        return Err(ResearchScreeningStoreError::Invalid(
            "score is between 0 and 1",
        ));
    }
    if input.rank.is_some_and(|rank| rank < 1) {
        return Err(ResearchScreeningStoreError::Invalid(
            "rank is a positive integer when present",
        ));
    }
    if !matches!(
        input.proposed_by_kind.as_str(),
        "user" | "agent" | "service"
    ) {
        return Err(ResearchScreeningStoreError::Invalid(
            "proposed_by_kind is user, agent or service",
        ));
    }
    let scorer = input.scorer.trim();
    if scorer.is_empty() {
        return Err(ResearchScreeningStoreError::Invalid(
            "scorer must not be empty",
        ));
    }
    if !input.features.is_object() {
        return Err(ResearchScreeningStoreError::Invalid(
            "features must be a JSON object",
        ));
    }
    require_protocol_version_tx(&mut *conn, tenant, input.protocol_version_id).await?;
    let source_exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM research_source WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(input.source_id)
            .fetch_optional(&mut *conn)
            .await?;
    if source_exists.is_none() {
        return Err(ResearchScreeningStoreError::NotFound("research source"));
    }
    let sql = format!(
        "INSERT INTO research_screening_score
             (tenant_id, protocol_version_id, source_id, stage, round_number, score, rank,
              scorer, rationale, features, proposed_by, proposed_by_kind)
         VALUES ($1, $2, $3, $4, $5, $6::float8::numeric, $7, $8, $9, $10, $11, $12)
         RETURNING {SCORE_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.protocol_version_id)
        .bind(input.source_id)
        .bind(&input.stage)
        .bind(input.round_number)
        .bind(input.score)
        .bind(input.rank)
        .bind(scorer)
        .bind(input.rationale.trim())
        .bind(&input.features)
        .bind(input.proposed_by)
        .bind(&input.proposed_by_kind)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// List the proposal-only scores of a protocol version, newest first.
pub async fn score_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    source_id: Option<Uuid>,
    stage: Option<&str>,
) -> Result<Vec<ResearchScreeningScoreRow>, ResearchScreeningStoreError> {
    let sql = format!(
        "SELECT {SCORE_COLUMNS} FROM research_screening_score
          WHERE tenant_id = $1 AND protocol_version_id = $2
            AND ($3::uuid IS NULL OR source_id = $3)
            AND ($4::text IS NULL OR stage = $4)
          ORDER BY created_at DESC, id DESC"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(source_id)
        .bind(stage)
        .fetch_all(&mut *conn)
        .await?)
}

// ── flow ──────────────────────────────────────────────────────────────────────────────────

/// Derive the PRISMA flow counts of one protocol version from the rows, every call.
pub async fn flow_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
) -> Result<ScreeningFlow, ResearchScreeningStoreError> {
    let version = require_protocol_version_tx(&mut *conn, tenant, protocol_version_id).await?;
    let reviewers_required = version
        .definition
        .get("screening")
        .and_then(|screening| screening.get("reviewers_required"))
        .and_then(Value::as_i64)
        .filter(|count| *count >= 1)
        .unwrap_or(2) as usize;
    let assignment_rows: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT DISTINCT source_id FROM research_screening_assignment
          WHERE tenant_id = $1 AND protocol_version_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_all(&mut *conn)
    .await?;
    // R15-C / R16-A: the PRISMA identification population is the union of the sources assigned
    // for screening and the sources the protocol version's search runs recorded
    // (`results[].source_ids`) — a source named by both counts once, so nothing double counts. A
    // recorded id that does not resolve to a research source of this tenant is ignored.
    let search_rows: Vec<(Value, i32)> = sqlx::query_as(
        "SELECT results, hit_count FROM research_search_run
          WHERE tenant_id = $1 AND protocol_version_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut search_source_ids: BTreeSet<Uuid> = BTreeSet::new();
    let mut search_runs = 0i64;
    let mut search_hits = 0i64;
    for (results, hit_count) in &search_rows {
        search_runs += 1;
        search_hits += i64::from(*hit_count);
        let Some(items) = results.as_array() else {
            continue;
        };
        for item in items {
            let Some(ids) = item.get("source_ids").and_then(Value::as_array) else {
                continue;
            };
            for value in ids {
                if let Some(id) = value.as_str().and_then(|raw| Uuid::parse_str(raw).ok()) {
                    search_source_ids.insert(id);
                }
            }
        }
    }
    if !search_source_ids.is_empty() {
        let recorded: Vec<Uuid> = search_source_ids.iter().copied().collect();
        let existing: Vec<Uuid> = sqlx::query_scalar(
            "SELECT id FROM research_source WHERE tenant_id = $1 AND id = ANY($2)",
        )
        .bind(tenant.as_uuid())
        .bind(&recorded)
        .fetch_all(&mut *conn)
        .await?;
        search_source_ids = existing.into_iter().collect();
    }
    let mut identified: BTreeSet<Uuid> = assignment_rows.into_iter().map(|(id,)| id).collect();
    identified.extend(search_source_ids.iter().copied());
    let clusters = crate::research_dedupe::cluster_list_tx(&mut *conn, tenant, protocol_version_id)
        .await
        .map_err(|error| match error {
            crate::research_dedupe::ResearchDedupeStoreError::Database(db) => {
                ResearchScreeningStoreError::Database(db)
            }
            _ => ResearchScreeningStoreError::Invalid("the dedupe clusters could not be read"),
        })?;
    let mut merged_away: BTreeSet<Uuid> = BTreeSet::new();
    for view in &clusters {
        if let Some(resolution) = &view.current_resolution
            && resolution.resolution == "merge"
            && let Some(survivor) = resolution.survivor_source_id
        {
            for member in &view.members {
                if member.research_source_id != survivor {
                    merged_away.insert(member.research_source_id);
                }
            }
        }
    }
    let active: Vec<Uuid> = identified
        .iter()
        .copied()
        .filter(|source| !merged_away.contains(source))
        .collect();
    let decisions =
        decisions_current_tx(&mut *conn, tenant, protocol_version_id, None, None).await?;
    let mut latest_round: HashMap<(Uuid, String), i32> = HashMap::new();
    for row in &decisions {
        let entry = latest_round
            .entry((row.source_id, row.stage.clone()))
            .or_insert(row.round_number);
        if row.round_number > *entry {
            *entry = row.round_number;
        }
    }
    let mut by_item: HashMap<(Uuid, String), Vec<&ResearchScreeningDecisionRow>> = HashMap::new();
    for row in &decisions {
        if latest_round.get(&(row.source_id, row.stage.clone())) == Some(&row.round_number) {
            by_item
                .entry((row.source_id, row.stage.clone()))
                .or_default()
                .push(row);
        }
    }
    let conflicts = conflict_list_tx(&mut *conn, tenant, protocol_version_id, None).await?;
    let conflict_by_item: HashMap<(Uuid, String, i32), &ResearchScreeningConflictRow> = conflicts
        .iter()
        .map(|conflict| {
            (
                (
                    conflict.source_id,
                    conflict.stage.clone(),
                    conflict.round_number,
                ),
                conflict,
            )
        })
        .collect();
    let adjudication_rows: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT a.conflict_id, a.decision, a.reason_code
           FROM research_screening_adjudication a
           JOIN research_screening_conflict c
             ON c.tenant_id = a.tenant_id AND c.id = a.conflict_id
          WHERE a.tenant_id = $1 AND c.protocol_version_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_all(&mut *conn)
    .await?;
    let adjudications: HashMap<Uuid, (String, String)> = adjudication_rows
        .into_iter()
        .map(|(conflict_id, decision, reason)| (conflict_id, (decision, reason)))
        .collect();
    let mut ta_screened = 0i64;
    let mut ta_excluded = 0i64;
    let mut ta_included = 0i64;
    let mut ta_unsettled = 0i64;
    let mut ft_screened = 0i64;
    let mut ft_excluded = 0i64;
    let mut ft_included = 0i64;
    let mut ft_unsettled = 0i64;
    let mut reasons_ta: BTreeMap<String, i64> = BTreeMap::new();
    let mut reasons_ft: BTreeMap<String, i64> = BTreeMap::new();
    for source in &active {
        for stage in STAGES {
            let key = (*source, stage.to_owned());
            let Some(rows) = by_item.get(&key) else {
                continue;
            };
            let round = latest_round.get(&key).copied().unwrap_or(1);
            let seats: BTreeSet<Uuid> = rows.iter().map(|row| row.reviewer_position_id).collect();
            let dispositions: BTreeSet<&str> =
                rows.iter().map(|row| row.decision.as_str()).collect();
            let conflict = conflict_by_item.get(&(*source, stage.to_owned(), round));
            let settled: Option<(String, String)> = if let Some(conflict) = conflict
                && conflict.status == "adjudicated"
            {
                adjudications.get(&conflict.id).cloned()
            } else if seats.len() >= reviewers_required && dispositions.len() == 1 {
                rows.first()
                    .map(|row| (row.decision.clone(), row.reason_code.clone()))
            } else {
                None
            };
            match stage {
                "title_abstract" => {
                    ta_screened += 1;
                    match settled {
                        Some((ref decision, ref reason)) if decision == "exclude" => {
                            ta_excluded += 1;
                            *reasons_ta.entry(reason.clone()).or_insert(0) += 1;
                        }
                        Some((ref decision, _)) if decision == "include" => ta_included += 1,
                        _ => ta_unsettled += 1,
                    }
                }
                _ => {
                    ft_screened += 1;
                    match settled {
                        Some((ref decision, ref reason)) if decision == "exclude" => {
                            ft_excluded += 1;
                            *reasons_ft.entry(reason.clone()).or_insert(0) += 1;
                        }
                        Some((ref decision, _)) if decision == "include" => ft_included += 1,
                        _ => ft_unsettled += 1,
                    }
                }
            }
        }
    }
    let records_identified = identified.len() as i64;
    let duplicates_removed = identified
        .iter()
        .filter(|source| merged_away.contains(source))
        .count() as i64;
    let not_yet_screened = active.len() as i64 - ta_screened;
    let conflicts_open = conflicts
        .iter()
        .filter(|conflict| conflict.status == "open" || conflict.status == "unblinded")
        .count() as i64;
    // R15-C: the PRISMA identification counts are tied to the executed search runs of the
    // protocol version — the sources the runs registered (`results[].source_ids`), the number
    // of runs and the hits they reported. Sources assigned without a recorded search run count
    // as other identified sources.
    let identified_from_search = identified
        .iter()
        .filter(|source_id| search_source_ids.contains(source_id))
        .count() as i64;
    let counts = json!({
        "records_identified": records_identified,
        "records_identified_search": identified_from_search,
        "records_identified_other": records_identified - identified_from_search,
        "search_runs": search_runs,
        "search_hits": search_hits,
        "duplicates_removed": duplicates_removed,
        "records_screened": ta_screened,
        "not_yet_screened": not_yet_screened,
        "records_excluded_title_abstract": ta_excluded,
        "records_included_title_abstract": ta_included,
        "records_unsettled_title_abstract": ta_unsettled,
        "records_screened_full_text": ft_screened,
        "records_excluded_full_text": ft_excluded,
        "records_included_full_text": ft_included,
        "records_unsettled_full_text": ft_unsettled,
        "included": ft_included,
        "excluded": ta_excluded + ft_excluded,
        "unsettled": ta_unsettled + ft_unsettled,
        "conflicts_open": conflicts_open,
        "reviewers_required": reviewers_required as i64,
        "exclusion_reasons_title_abstract": reasons_ta,
        "exclusion_reasons_full_text": reasons_ft,
    });
    let hash = content_hash(&counts);
    Ok(ScreeningFlow {
        counts,
        content_hash: hash,
    })
}

// ── completion ────────────────────────────────────────────────────────────────────────────

/// Whether a protocol version's screening may be completed: it must be locked, have no
/// undecided assignment and no unresolved conflict, and must not already be complete.
pub async fn screen_complete_check_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
) -> Result<crate::research_protocol::ResearchProtocolVersionRow, ResearchScreeningStoreError> {
    let version =
        require_locked_protocol_version_tx(&mut *conn, tenant, protocol_version_id).await?;
    lock_protocol_version_tx(&mut *conn, tenant, protocol_version_id).await?;
    if result_exists_tx(&mut *conn, tenant, protocol_version_id).await? {
        return Err(ResearchScreeningStoreError::ResultExists);
    }
    let pending: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM research_screening_assignment
          WHERE tenant_id = $1 AND protocol_version_id = $2 AND status = 'assigned'",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_one(&mut *conn)
    .await?;
    if pending > 0 {
        return Err(ResearchScreeningStoreError::AssignmentsPending(pending));
    }
    let open: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM research_screening_conflict
          WHERE tenant_id = $1 AND protocol_version_id = $2
            AND status IN ('open', 'unblinded')",
    )
    .bind(tenant.as_uuid())
    .bind(protocol_version_id)
    .fetch_one(&mut *conn)
    .await?;
    if open > 0 {
        return Err(ResearchScreeningStoreError::ConflictOpen(open));
    }
    Ok(version)
}

/// Read the completion result of one protocol version, when it exists.
pub async fn result_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
) -> Result<Option<ResearchScreeningResultRow>, ResearchScreeningStoreError> {
    let sql = format!(
        "SELECT {RESULT_COLUMNS} FROM research_screening_result
          WHERE tenant_id = $1 AND protocol_version_id = $2"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .fetch_optional(&mut *conn)
        .await?)
}

/// Apply an approved `research.screening.complete` gate: recompute the flow and write the one
/// immutable completion row. Called inside `approvals.decide`'s transaction; an existing row is
/// returned unchanged (a no-op).
pub async fn apply_screening_complete_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    protocol_version_id: Uuid,
    approval_id: Uuid,
    approver: Option<Uuid>,
) -> Result<ResearchScreeningResultRow, ResearchScreeningStoreError> {
    lock_protocol_version_tx(&mut *conn, tenant, protocol_version_id).await?;
    if let Some(row) = result_get_tx(&mut *conn, tenant, protocol_version_id).await? {
        return Ok(row);
    }
    screen_complete_check_tx(&mut *conn, tenant, protocol_version_id).await?;
    let flow = flow_tx(&mut *conn, tenant, protocol_version_id).await?;
    let sql = format!(
        "INSERT INTO research_screening_result
             (tenant_id, protocol_version_id, flow, content_hash, approval_id, decided_by)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING {RESULT_COLUMNS}"
    );
    let row = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(protocol_version_id)
        .bind(&flow.counts)
        .bind(&flow.content_hash)
        .bind(approval_id)
        .bind(approver)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}
