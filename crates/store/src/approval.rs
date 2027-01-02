//! Approvals and their decisions.
//!
//! **The partial unique index is the guarantee, not a check-then-insert** (S03 §8 trap 5):
//! `uq_appr_pending` makes a second pending row for the same `(run, gate)` fail with 23505,
//! which this module surfaces as [`ApprovalStoreError::Conflict`]. Two API pods therefore see
//! the same single winner.
//!
//! `record_decision_tx` locks the approval row, counts the prior approvals, asks the domain
//! whether the gate accepts the decision, and only then inserts the decision and resolves the
//! gate — all in one transaction. A refused decision therefore writes nothing (there is no
//! decision row for the caller to roll back). The `(approval_id, approver_id)` unique index
//! is what stops one approver satisfying dual control twice.

use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use std::sync::OnceLock;

use chrono::{DateTime, Utc};
use conveyor_domain::{
    Approval, ApprovalError, ApprovalStatus, DeciderKind, Decision, DecisionKind, RunStatus,
    Separation, TenantId, decide_separation,
};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::approval_policy::{self, AGENT_ROLE, AGENT_SETTING, AgentRole};
use crate::development_gate;
use crate::parent::{Parent, ParentError, ensure_optional_parent_tx};
use crate::run::{RunStoreError, transition_run_tx};
use crate::version_of;

/// The approval gate name a work package's close uses (SPEC_V2 §5.4, §5.8).
pub const CARD_DONE_GATE: &str = "card_done";

/// The gate names of a board's decision. They are governed names, and a reader that takes a
/// board's decision by its gate name reads them here.
pub const BOARD_GATES: [&str; 3] = ["architecture_board", "design_board", "board"];

/// An approval to create.
#[derive(Clone, Debug)]
pub struct NewApproval {
    /// The run being gated; `None` for a card-level gate.
    pub run_id: Option<Uuid>,
    /// The card being gated.
    pub card_id: Option<Uuid>,
    /// The project the gate belongs to.
    pub project_id: Option<Uuid>,
    /// The eval this gate signs off (S19), when it is an eval gate.
    ///
    /// `Some` discriminates an eval gate from every run- and card-scoped gate: `uq_appr_pending`
    /// is `(tenant_id, run_id, gate)` and `run_id` is NULL here, so Postgres would treat two
    /// pending eval gates as distinct. `uq_appr_eval_pending` is the index that actually
    /// guarantees one pending sign-off per `(tenant, eval, gate)`.
    pub eval_id: Option<Uuid>,
    /// The gate name.
    pub gate: String,
    /// The gate's kind.
    pub kind: String,
    /// The quorum.
    pub required_decisions: u16,
    /// Who requested the gate.
    pub requested_by: Option<Uuid>,
    /// When the expiry job may resolve it.
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Where a channel delivery reports the result.
    pub callback_url: Option<String>,
    /// A correlation id linking the gate to its run.
    pub correlation_id: Option<Uuid>,
    /// Gate-specific payload.
    pub meta: Value,
}

impl NewApproval {
    /// A single-approver pending gate for `gate`, with empty payloads.
    pub fn new(gate: impl Into<String>, kind: impl Into<String>) -> Self {
        Self {
            run_id: None,
            card_id: None,
            project_id: None,
            eval_id: None,
            gate: gate.into(),
            kind: kind.into(),
            required_decisions: 1,
            requested_by: None,
            expires_at: None,
            callback_url: None,
            correlation_id: None,
            meta: Value::Object(serde_json::Map::new()),
        }
    }
}

/// Why an approval operation failed.
#[derive(Debug, thiserror::Error)]
pub enum ApprovalStoreError {
    /// A pending approval already exists for this `(run, gate)` (`uq_appr_pending`).
    #[error("a pending approval already exists for this (run, gate)")]
    Conflict,
    /// This approver already decided this approval.
    #[error("this approver already decided this approval")]
    AlreadyDecided,
    /// No such approval in this tenant.
    #[error("the approval does not exist in this tenant")]
    NotFound,
    /// The domain refused the decision.
    #[error(transparent)]
    Illegal(#[from] ApprovalError),
    /// A stored vocabulary value no longer parses.
    #[error("the database holds {what} = {value:?}, which the domain does not know")]
    Vocabulary {
        /// The column's meaning.
        what: &'static str,
        /// The stored value.
        value: String,
    },
    /// A referenced parent (`run_id`, `card_id`, `project_id`, `requested_by`) does not
    /// exist in this tenant.
    #[error(transparent)]
    Parent(#[from] ParentError),
    /// The run transition that opens the gate was refused (absent, or not `running`).
    #[error(transparent)]
    Run(#[from] RunStoreError),
    /// A gate was offered a non-human decision it did not declare (SPEC_V2 §5.4). Human is
    /// the default; a tenant must name the approver kind in its gate-policy row.
    #[error("gate {gate:?} must be decided by a human, not a machine")]
    HumanOnlyGate {
        /// The gate that refused the decision, named for the caller.
        gate: String,
    },
    /// An agent role was given this kind of gate, but the record names no maker of the work it
    /// judges, so the engine cannot tell the maker from the decider (conveyor#4717).
    #[error("gate {gate:?}: the record names no maker of the work, so a person decides it{}", no_maker_hint(.gate))]
    NoMakerRecorded {
        /// The gate that refused the decision.
        gate: String,
    },
    /// A closure gate was written outside the closure request. `projects.close_request` opens the
    /// project's `closure` gate with the closure asset it authorises, and a decision on it goes
    /// through `record_decision_tx`; no other writer opens one or stores one already decided.
    #[error(
        "gate {gate:?} decides a closure: projects.close_request opens a project's closure gate \
         with its closure asset, and approvals.decide records the decision"
    )]
    ClosureGateReserved {
        /// The gate that was refused.
        gate: String,
    },
    /// An `executor` gate was offered a machine decision (S21 step 5, ADR 0011). It is L3.
    #[error("an executor gate must be decided by a human, not a machine")]
    ExecutorGateHumanOnly,
    /// A human decided an eval gate without `evals:approve` (S06d / W1). The generic
    /// `approvals.decide` path must not be a weaker door into the same row.
    #[error("an eval sign-off requires the evals:approve scope")]
    EvalScopeRequired,
    /// An agent tried to approve a development gate without the record showing that all checks
    /// passed on the commit the gate judges (conveyor#4717). The gate stays pending.
    #[error("an agent cannot approve gate {gate:?}: {why}")]
    ChecksNotProven {
        /// The gate that refused the decision.
        gate: String,
        /// What the record lacks.
        why: String,
    },
    /// The implementing principal of a development project tried to decide a gate that judges
    /// its work (SPEC_V2 §5.4, §9.3; T6). The gate stays pending for a different principal.
    #[error("the implementer cannot decide the gate that judges its own work")]
    ImplementerCannotDecide,
    /// The person who started a run tried to decide a delivery gate opened on that run (the
    /// review or merge gate the delivery executor parked the run on). The gate judges the work
    /// of the run they started; it stays pending for a different principal.
    #[error("the run's starter cannot decide the delivery gate opened on the run they started")]
    GateDeciderIsStarter,
    /// A gate marked `requires_answer` was decided with no note: an empty answer is no answer.
    #[error("this gate requires an answer; a decision with no note answers nothing")]
    AnswerMissing,
    /// A work package's `card_done` gate requires the laya gate to have accepted first. A human
    /// approval can never override a laya refusal.
    #[error("the work package's laya gate has not accepted this close (outcome: {outcome})")]
    CardDoneLayaNotAccepted {
        /// `missing`, `refused`, `pending` or the stored outcome spelling.
        outcome: String,
    },
    /// A work package's `card_done` gate requires at least one independent reviewer agent's
    /// approve decision before a human can close it.
    #[error("a work package card_done gate needs an independent reviewer agent's approve decision")]
    CardDoneReviewerRequired,
    /// The acting agent is not an independent reviewer agent for this gate.
    #[error("only an independent reviewer agent may recommend a card_done gate")]
    CardDoneReviewerNotIndependent,
    /// The card's builder (assignee or creator) tried to decide its own close gate.
    #[error("the card's builder cannot decide its card_done gate")]
    CardDoneBuilderCannotDecide,
    /// A `card_done` gate was offered a decision not recorded by a human principal.
    #[error("a card_done gate must be decided by a human principal")]
    CardDoneHumanRequired,
    /// A human holding an excluded work-package role (PM, developer, QA, …) tried to decide a
    /// `card_done` gate.
    #[error("a human holding an excluded work-package role cannot decide this card_done gate")]
    CardDoneRoleExcluded,
    /// A meeting tried to resolve a work-package `card_done` gate.
    #[error("a work-package card_done gate is decided through its close chain, not a meeting")]
    WorkPackageGateMeetingUnsupported,
    /// A meeting tried to resolve a development gate (run-scoped or project-scoped); it is
    /// decided only through `approvals.decide`.
    #[error("a development gate is decided through approvals.decide, not a meeting")]
    DevelopmentGateMeetingUnsupported,
    /// A meeting tried to resolve a question of the coach; it is answered only through
    /// `approvals.decide`.
    #[error("a coach question is answered through approvals.decide, not a meeting")]
    CoachAskMeetingUnsupported,
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[derive(Debug, sqlx::FromRow)]
struct ApprovalRow {
    id: Uuid,
    run_id: Option<Uuid>,
    card_id: Option<Uuid>,
    project_id: Option<Uuid>,
    gate: String,
    kind: String,
    status: String,
    required_decisions: i32,
    expires_at: Option<chrono::DateTime<chrono::Utc>>,
    callback_url: Option<String>,
    version: i64,
}

fn vocabulary(what: &'static str, value: String) -> ApprovalStoreError {
    ApprovalStoreError::Vocabulary { what, value }
}

impl ApprovalRow {
    fn into_approval(self, approvals: u16) -> Result<Approval, ApprovalStoreError> {
        let status = ApprovalStatus::from_str(&self.status)
            .map_err(|_| vocabulary("approval.status", self.status))?;
        let required = u16::try_from(self.required_decisions).map_err(|_| {
            vocabulary(
                "approval.required_decisions",
                self.required_decisions.to_string(),
            )
        })?;
        Ok(Approval {
            id: self.id,
            run_id: self.run_id,
            card_id: self.card_id,
            project_id: self.project_id,
            gate: self.gate,
            kind: self.kind,
            status,
            required_decisions: required,
            approvals,
            expires_at: self.expires_at,
            callback_url: self.callback_url,
            version: version_of(self.version),
        })
    }
}

const COLUMNS: &str = "id, run_id, card_id, project_id, gate, kind, status, \
                       required_decisions, expires_at, callback_url, version";

/// One `approval` row with the read projection's sort key.
///
/// `approvals` on the domain value is derived from `approval_decision` (there is no stored
/// count), so the list query computes it per row; `created_at` is what the page sorts on.
#[derive(Clone, Debug)]
pub struct ApprovalRecord {
    /// The domain value.
    pub approval: Approval,
    /// When the gate was requested (the page's sort key).
    pub created_at: DateTime<Utc>,
    /// The eval this gate signs off (S19), read straight from the row.
    ///
    /// The domain `Approval` predates `approval.eval_id` and does not carry it; the read
    /// projection does, so the sign-off screen can list a version's gates without a second
    /// table or a join through `eval`.
    pub eval_id: Option<Uuid>,
    /// Who posed the gate (`approval.requested_by`), when it was a person's request.
    pub requested_by: Option<Uuid>,
    /// That person's label — display name, else email, else empty.
    ///
    /// Read with the row so the approvals screen renders a name per gate without an N+1 or a
    /// second members read (#285).
    pub requested_by_label: Option<String>,
    /// The gate's `meta` document, exactly as written at request time.
    ///
    /// Carries `target` (what a destructive gate authorises), `description`, `proposed_answer`
    /// and `allowed_decisions` — everything the approvals screen shows about a gate (#285).
    pub meta: Value,
}

/// One recorded decision on a gate. `approval_decision` is immutable, so this is a fact, never a
/// projection that can drift from the write.
#[derive(Clone, Debug)]
pub struct ApprovalDecisionRecord {
    /// The approval the decision belongs to.
    pub approval_id: Uuid,
    /// The deciding `app_user`.
    pub approver_id: Uuid,
    /// The approver's display name (`''` when absent).
    pub approver_display_name: String,
    /// The approver's email, when the principal records one. The column is nullable and a
    /// machine principal (`app_user.kind = 'agent'`) has none (#1877): the decision is a
    /// complete fact without an address, so this is `None`, never a placeholder.
    pub approver_email: Option<String>,
    /// `approve | reject`.
    pub decision: String,
    /// A free-text note (`''` when absent).
    pub note: String,
    /// `human | triage_agent | rule | agent`.
    pub decided_by_kind: String,
    /// The transport attribution the writer recorded, when it recorded one.
    pub via: Option<serde_json::Value>,
    /// When the decision was recorded.
    pub decided_at: DateTime<Utc>,
}

impl ApprovalDecisionRecord {
    /// The label a screen shows for the approver: display name, else a recorded email, else
    /// the principal id.
    ///
    /// A machine principal has no email (#1877), and an invented address would be a claim the
    /// row does not carry; the principal id identifies the actor exactly where no name does.
    pub fn approver_label(&self) -> String {
        let name = self.approver_display_name.trim();
        if !name.is_empty() {
            return name.to_owned();
        }
        match self.approver_email.as_deref().map(str::trim) {
            Some(email) if !email.is_empty() => email.to_owned(),
            _ => self.approver_id.to_string(),
        }
    }
}

/// Every decision recorded on each named gate, oldest first.
///
/// One query for a whole page: a per-row read would be N+1 on the cockpit and the run detail.
pub async fn list_decisions_for_approvals_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_ids: &[Uuid],
) -> Result<Vec<ApprovalDecisionRecord>, ApprovalStoreError> {
    if approval_ids.is_empty() {
        return Ok(Vec::new());
    }
    // A named row, not a nine-tuple: clippy's `type_complexity` is the gate's, not a style note.
    #[derive(Debug, sqlx::FromRow)]
    struct DecisionRow {
        approval_id: Uuid,
        approver_id: Uuid,
        approver_display_name: String,
        approver_email: Option<String>,
        decision: String,
        note: String,
        decided_by_kind: String,
        via: Option<serde_json::Value>,
        decided_at: DateTime<Utc>,
    }
    let rows: Vec<DecisionRow> = sqlx::query_as(
        "SELECT d.approval_id, d.approver_id, u.display_name AS approver_display_name,
                u.email AS approver_email,
                d.decision, d.note, d.decided_by_kind, d.via, d.created_at AS decided_at
           FROM approval_decision d
           JOIN app_user u ON u.id = d.approver_id
          WHERE d.tenant_id = $1 AND d.approval_id = ANY($2)
          ORDER BY d.created_at, d.id",
    )
    .bind(tenant.as_uuid())
    .bind(approval_ids)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| ApprovalDecisionRecord {
            approval_id: row.approval_id,
            approver_id: row.approver_id,
            approver_display_name: row.approver_display_name,
            approver_email: row.approver_email,
            decision: row.decision,
            note: row.note,
            decided_by_kind: row.decided_by_kind,
            via: row.via,
            decided_at: row.decided_at,
        })
        .collect())
}

#[derive(Debug, sqlx::FromRow)]
struct ApprovalRecordRow {
    id: Uuid,
    run_id: Option<Uuid>,
    card_id: Option<Uuid>,
    project_id: Option<Uuid>,
    eval_id: Option<Uuid>,
    gate: String,
    kind: String,
    status: String,
    required_decisions: i32,
    expires_at: Option<DateTime<Utc>>,
    callback_url: Option<String>,
    version: i64,
    created_at: DateTime<Utc>,
    approvals: i64,
    requested_by: Option<Uuid>,
    requested_by_label: Option<String>,
    meta: Value,
}

impl ApprovalRecordRow {
    fn into_record(self) -> Result<ApprovalRecord, ApprovalStoreError> {
        let created_at = self.created_at;
        let approvals = u16::try_from(self.approvals)
            .map_err(|_| vocabulary("approval.approvals", self.approvals.to_string()))?;
        let row = ApprovalRow {
            id: self.id,
            run_id: self.run_id,
            card_id: self.card_id,
            project_id: self.project_id,
            gate: self.gate,
            kind: self.kind,
            status: self.status,
            required_decisions: self.required_decisions,
            expires_at: self.expires_at,
            callback_url: self.callback_url,
            version: self.version,
        };
        Ok(ApprovalRecord {
            approval: row.into_approval(approvals)?,
            created_at,
            eval_id: self.eval_id,
            requested_by: self.requested_by,
            requested_by_label: self.requested_by_label,
            meta: self.meta,
        })
    }
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    matches!(error, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505"))
}

/// Insert a pending approval inside the caller's scoped transaction.
///
/// Each optional parent is resolved in the caller's tenant first (CONTRACT §2); a
/// cross-tenant run/card/project id is a store error, not an FK acceptance.
///
/// A `closure` gate names the closure asset it authorises (`meta.closure_asset_id`). One without
/// it could never close a project, only stand in front of the gate that can, so it is refused
/// for every caller.
pub async fn insert_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewApproval,
) -> Result<Approval, ApprovalStoreError> {
    refuse_closure_gate_without_asset(&input.gate, &input.meta)?;
    ensure_optional_parent_tx(conn, tenant, Parent::Run, input.run_id).await?;
    ensure_optional_parent_tx(conn, tenant, Parent::Card, input.card_id).await?;
    ensure_optional_parent_tx(conn, tenant, Parent::Project, input.project_id).await?;
    ensure_optional_parent_tx(conn, tenant, Parent::AppUser, input.requested_by).await?;
    let sql = format!(
        "INSERT INTO approval (tenant_id, run_id, card_id, project_id, eval_id, gate, kind,
                               required_decisions, requested_by, expires_at, callback_url,
                               correlation_id, meta)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
         RETURNING {COLUMNS}"
    );
    let row: ApprovalRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.run_id)
        .bind(input.card_id)
        .bind(input.project_id)
        .bind(input.eval_id)
        .bind(&input.gate)
        .bind(&input.kind)
        .bind(i32::from(input.required_decisions))
        .bind(input.requested_by)
        .bind(input.expires_at)
        .bind(&input.callback_url)
        .bind(input.correlation_id)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| {
            if is_unique_violation(&error) {
                ApprovalStoreError::Conflict
            } else {
                ApprovalStoreError::Database(error)
            }
        })?;
    // A fresh gate has no decisions yet.
    row.into_approval(0)
}

/// A review outcome recorded as a decided approval row: a rejection or a counted waiver.
///
/// B10 (#1722) extends the review gate with a recorded defect class instead of inferring one
/// from free-text reasons. The class rides in `meta.checklist_row` (`C1`…`C19`); a waiver is the
/// same writer with `meta.kind = "waiver"`. The row is inserted already decided, with its one
/// `approval_decision`, so `gate_counts_tx` counts it (`rejected`/`approved`) without a second
/// write path. No existing row is edited — the gate, its scenarios and its checklist stay as
/// they are.
#[derive(Clone, Debug)]
pub struct NewReviewOutcome<'a> {
    /// The run whose review this records, when the gate is run-scoped.
    pub run_id: Option<Uuid>,
    /// The card the gate judges, when it is card-scoped.
    pub card_id: Option<Uuid>,
    /// The project the gate belongs to.
    pub project_id: Option<Uuid>,
    /// The gate's name.
    pub gate: &'a str,
    /// `rejected` or `approved`; nothing else is a recorded outcome.
    pub status: &'a str,
    /// The gate-specific document — `checklist_row`, `reason`, `evidence`, a waiver's
    /// `kind`/`waived_rule`/`expires_at`.
    pub meta: Value,
    /// The deciding `app_user`.
    pub decided_by: Uuid,
    /// `human | triage_agent | rule | agent` (the `approval_decision` vocabulary).
    pub decided_by_kind: &'a str,
    /// The decision's note.
    pub note: &'a str,
}

/// Record one decided review outcome and its decision in the caller's transaction.
///
/// A closure is not a review outcome: it is decided through `approvals.decide`, so a closure
/// gate is refused here for every caller.
pub async fn record_review_outcome_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewReviewOutcome<'_>,
) -> Result<Approval, ApprovalStoreError> {
    if is_closure_gate(input.gate) {
        return Err(ApprovalStoreError::ClosureGateReserved {
            gate: input.gate.to_owned(),
        });
    }
    if input.decided_by_kind != "human" && approval_policy::always_person(input.gate) {
        return Err(ApprovalStoreError::HumanOnlyGate {
            gate: input.gate.to_owned(),
        });
    }
    if !matches!(input.status, "approved" | "rejected") {
        return Err(vocabulary("approval.status", input.status.to_owned()));
    }
    if input.gate.trim().is_empty() {
        return Err(vocabulary("approval.gate", input.gate.to_owned()));
    }
    if !matches!(
        input.decided_by_kind,
        "human" | "triage_agent" | "rule" | "agent"
    ) {
        return Err(vocabulary(
            "approval_decision.decided_by_kind",
            input.decided_by_kind.to_owned(),
        ));
    }
    ensure_optional_parent_tx(conn, tenant, Parent::Run, input.run_id).await?;
    ensure_optional_parent_tx(conn, tenant, Parent::Card, input.card_id).await?;
    ensure_optional_parent_tx(conn, tenant, Parent::Project, input.project_id).await?;
    ensure_optional_parent_tx(conn, tenant, Parent::AppUser, Some(input.decided_by)).await?;
    let sql = format!(
        "INSERT INTO approval (tenant_id, run_id, card_id, project_id, gate, kind, status, meta)
         VALUES ($1, $2, $3, $4, $5, 'gate', $6, $7)
         RETURNING {COLUMNS}"
    );
    let row: ApprovalRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.run_id)
        .bind(input.card_id)
        .bind(input.project_id)
        .bind(input.gate)
        .bind(input.status)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?;
    let decision = if input.status == "rejected" {
        "reject"
    } else {
        "approve"
    };
    sqlx::query(
        "INSERT INTO approval_decision
             (tenant_id, approval_id, approver_id, decision, note, decided_by_kind)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(tenant.as_uuid())
    .bind(row.id)
    .bind(input.decided_by)
    .bind(decision)
    .bind(input.note)
    .bind(input.decided_by_kind)
    .execute(&mut *conn)
    .await?;
    row.into_approval(1)
}

/// Open a gate on a run: `running → waiting_approval`, then the pending approval row.
///
/// The order is the invariant. The run is moved through the **domain** transition table
/// ([`conveyor_domain::Run::transition`], via [`transition_run_tx`]) before anything is
/// inserted, so a run that is `queued`, already waiting, or terminal refuses the gate instead
/// of carrying one it can never reach. The approval inherits the run's `card_id` and
/// `project_id` — the caller does not supply them, and [`insert_approval_tx`] resolves both in
/// the caller's tenant.
///
/// `uq_appr_pending` is the one-pending guarantee: a second concurrent caller gets the
/// existing [`ApprovalStoreError::Conflict`] from the insert, and the whole transaction —
/// including the transition — rolls back.
// The eight arguments are the gate's own columns; bundling them into a struct here would
// duplicate `NewApproval` and make the one call site harder to read, not easier.
#[allow(clippy::too_many_arguments)]
pub async fn open_gate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    gate: &str,
    kind: &str,
    required_decisions: u16,
    expires_at: Option<DateTime<Utc>>,
    requested_by: Option<Uuid>,
) -> Result<Approval, ApprovalStoreError> {
    open_gate_with_meta_tx(
        conn,
        tenant,
        run_id,
        gate,
        kind,
        required_decisions,
        expires_at,
        requested_by,
        Value::Object(serde_json::Map::new()),
    )
    .await
}

/// [`open_gate_tx`] carrying a gate-specific `meta` payload.
///
/// S11's process gates put the `run_step` identity (`position`, `attempt`) in `meta`: the
/// resume path is an `approval` decision, and this is what lets it find the step it authorises
/// without a second table or a new `run_step` status.
#[allow(clippy::too_many_arguments)]
pub async fn open_gate_with_meta_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    gate: &str,
    kind: &str,
    required_decisions: u16,
    expires_at: Option<DateTime<Utc>>,
    requested_by: Option<Uuid>,
    meta: Value,
) -> Result<Approval, ApprovalStoreError> {
    // Before the run moves: a refused gate must not leave its run waiting for it.
    refuse_closure_gate_without_asset(gate, &meta)?;
    let run = transition_run_tx(&mut *conn, tenant, run_id, RunStatus::WaitingApproval).await?;
    let mut input = NewApproval::new(gate, kind);
    input.meta = meta;
    input.run_id = Some(run.id);
    input.card_id = run.card_id;
    input.project_id = Some(run.project_id);
    input.required_decisions = required_decisions;
    input.expires_at = expires_at;
    input.requested_by = requested_by;
    let approval = insert_approval_tx(conn, tenant, &input).await?;
    // `approval.requested` belongs to the transition that opens the gate (S06 §5.6), so it
    // is written in the same transaction as `running → waiting_approval` and the gate insert.
    // The only ways this can fail are a database error (already fatal above) or a vocabulary
    // error, and both strings are constants — so the mapping keeps the caller's one error
    // channel instead of widening `ApprovalStoreError` with an event-only variant.
    crate::outbox::append_occurrence(
        conn,
        tenant,
        &crate::NewEvent {
            topic: format!("approval:{}", approval.id),
            event_type: "approval.requested".to_owned(),
            aggregate_type: "approval".to_owned(),
            aggregate_id: approval.id,
            payload: serde_json::json!({
                "approval_id": approval.id,
                "run_id": run_id,
                "gate": gate,
            }),
            correlation_id: None,
            causation_id: None,
        },
    )
    .await
    .map_err(|error| ApprovalStoreError::Database(sqlx::Error::Protocol(error.to_string())))?;
    Ok(approval)
}

/// One S11 process gate, read by its approval id.
///
/// `meta.position`/`meta.attempt` are read as TEXT and parsed here: casting an arbitrary
/// `meta->>'position'` to `int` in SQL would let a hand-written row abort the expiry sweep.
#[derive(Clone, Debug)]
pub struct ProcessGate {
    /// The approval row.
    pub approval_id: Uuid,
    /// The gated run; `None` is a malformed process gate (the resume refuses it).
    pub run_id: Option<Uuid>,
    /// The catalogue gate code the step named.
    pub gate: String,
    /// The approval status (`pending`, `approved`, `rejected`, `expired`, `voided`).
    pub status: String,
    /// The `run_step` position the gate authorises.
    pub position: Option<i32>,
    /// The attempt the gate authorises.
    pub attempt: Option<i32>,
}

#[derive(Debug, sqlx::FromRow)]
struct ProcessGateRow {
    id: Uuid,
    run_id: Option<Uuid>,
    gate: String,
    status: String,
    position: Option<String>,
    attempt: Option<String>,
}

/// Read an S11 process gate by approval id; `None` for any other kind of approval.
pub async fn process_gate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Option<ProcessGate>, sqlx::Error> {
    let row: Option<ProcessGateRow> = sqlx::query_as(
        "SELECT id, run_id, gate, status, meta->>'position' AS position,
                meta->>'attempt' AS attempt
           FROM approval
          WHERE tenant_id = $1 AND id = $2 AND kind = 'process'",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(|row| ProcessGate {
        approval_id: row.id,
        run_id: row.run_id,
        gate: row.gate,
        status: row.status,
        position: row.position.and_then(|value| value.parse().ok()),
        attempt: row.attempt.and_then(|value| value.parse().ok()),
    }))
}

/// The approved process gate for one `(run, position, attempt)`, when it exists.
///
/// This is the executor's "may this gated step run?" read. It is deliberately keyed by the
/// attempt, not just the position: a retry after a rejection re-enters the gate as a new attempt.
pub async fn approved_process_gate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    position: i32,
    attempt: i32,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM approval
          WHERE tenant_id = $1 AND run_id = $2 AND kind = 'process' AND status = 'approved'
            AND meta->>'position' = $3 AND meta->>'attempt' = $4
          ORDER BY created_at DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(position.to_string())
    .bind(attempt.to_string())
    .fetch_optional(&mut *conn)
    .await
}

/// One S13 workflow gate, as the decide and expiry paths need it.
#[derive(Clone, Debug)]
pub struct WorkflowGate {
    /// The approval row.
    pub approval_id: Uuid,
    /// The gated run; `None` is malformed and the resume refuses it.
    pub run_id: Option<Uuid>,
    /// The catalogue gate code the node named.
    pub gate: String,
    /// The approval status (`pending`, `approved`, `rejected`, `expired`, `voided`).
    pub status: String,
    /// The node the gate authorises.
    pub node_id: Option<String>,
    /// The attempt the gate authorises.
    pub attempt: Option<i32>,
}

#[derive(Debug, sqlx::FromRow)]
struct WorkflowGateRow {
    id: Uuid,
    run_id: Option<Uuid>,
    gate: String,
    status: String,
    node_id: Option<String>,
    attempt: Option<String>,
}

/// Read an S13 workflow gate by approval id; `None` for any other kind of approval.
pub async fn workflow_gate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Option<WorkflowGate>, sqlx::Error> {
    let row: Option<WorkflowGateRow> = sqlx::query_as(
        "SELECT id, run_id, gate, status, meta->>'node_id' AS node_id,
                meta->>'attempt' AS attempt
           FROM approval
          WHERE tenant_id = $1 AND id = $2 AND kind = 'workflow'",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(|row| WorkflowGate {
        approval_id: row.id,
        run_id: row.run_id,
        gate: row.gate,
        status: row.status,
        node_id: row.node_id,
        attempt: row.attempt.and_then(|value| value.parse().ok()),
    }))
}

/// The approved workflow gate for one `(run, node, attempt)`, when it exists.
///
/// This is the executor's "may this gated node run?" read, keyed by the attempt: a retry after a
/// rejection re-enters the gate as a new attempt.
pub async fn approved_workflow_gate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    node_id: &str,
    attempt: i32,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM approval
          WHERE tenant_id = $1 AND run_id = $2 AND kind = 'workflow' AND status = 'approved'
            AND meta->>'node_id' = $3 AND meta->>'attempt' = $4
          ORDER BY created_at DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(node_id)
    .bind(attempt.to_string())
    .fetch_optional(&mut *conn)
    .await
}

/// The latest workflow gate's status for one `(run, node, attempt)`, if a gate was ever opened.
pub async fn workflow_gate_status_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    node_id: &str,
    attempt: i32,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT status FROM approval
          WHERE tenant_id = $1 AND run_id = $2 AND kind = 'workflow'
            AND meta->>'node_id' = $3 AND meta->>'attempt' = $4
          ORDER BY created_at DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(node_id)
    .bind(attempt.to_string())
    .fetch_optional(&mut *conn)
    .await
}

/// Void every pending gate of a run, returning the ids the caller must announce.
///
/// `runs.cancel` withdraws the gates it abandons (S06 open question 4): a pending gate on a
/// cancelled run will never be answered, and leaving it pending would keep `uq_appr_pending`
/// occupied and `approval.expire` busy. The write is status-guarded, so a gate decided a
/// moment earlier is left alone and simply not returned.
pub async fn void_pending_for_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let rows: Vec<(Uuid,)> = sqlx::query_as(
        "UPDATE approval
            SET status = 'voided', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND run_id = $2 AND status = 'pending'
        RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

/// Void every pending gate of a project, returning the ids the caller must announce.
///
/// `tasks/cancel` (S06c) withdraws the gates its execution abandoned — including card-level
/// gates opened by the project's runs, which is why the filter is the project and not the run.
/// The write is status-guarded, so a gate decided a moment earlier is left alone and simply
/// not returned.
pub async fn void_project_pending_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let rows: Vec<(Uuid,)> = sqlx::query_as(
        "UPDATE approval
            SET status = 'voided', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND project_id = $2 AND status = 'pending'
        RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

/// One keyset page of approvals, newest first.
///
/// `cursor` is the decoded `(created_at, id)` of the previous page's last row (the action
/// layer uses [`crate::actions::encode_time_cursor`] /
/// [`crate::actions::decode_time_cursor`]). `approvals` is counted from
/// `approval_decision` in the same statement, so the returned value is the gate's real quorum
/// progress and not a remembered column.
/// The filters are independent optional ANDs (status, run, card, project) plus the keyset
/// cursor and the limit; a filter struct would be one more place to forget a field.
#[allow(clippy::too_many_arguments)]
pub async fn list_approvals_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
    run_id: Option<Uuid>,
    card_id: Option<Uuid>,
    project_id: Option<Uuid>,
    eval_id: Option<Uuid>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<ApprovalRecord>, ApprovalStoreError> {
    let rows: Vec<ApprovalRecordRow> = sqlx::query_as(
        "SELECT a.id, a.run_id, a.card_id, a.project_id, a.eval_id, a.gate, a.kind, a.status,
                a.required_decisions, a.expires_at, a.callback_url, a.version, a.created_at,
                a.requested_by, a.meta,
                COALESCE(NULLIF(BTRIM(u.display_name), ''), u.email) AS requested_by_label,
                (SELECT count(*) FROM approval_decision d
                  WHERE d.tenant_id = a.tenant_id AND d.approval_id = a.id
                    AND d.decision = 'approve'
                    AND (a.gate <> 'card_done' OR d.decided_by_kind = 'human')) AS approvals
           FROM approval a
           LEFT JOIN app_user u ON u.id = a.requested_by
          WHERE a.tenant_id = $1
            AND ($2::text IS NULL OR a.status = $2)
            AND ($3::uuid IS NULL OR a.run_id = $3)
            AND ($4::uuid IS NULL OR a.card_id = $4)
            AND ($5::uuid IS NULL OR a.project_id = $5)
            AND ($6::uuid IS NULL OR a.eval_id = $6)
            AND ($7::timestamptz IS NULL OR (a.created_at, a.id) < ($7, $8))
          ORDER BY a.created_at DESC, a.id DESC
          LIMIT $9",
    )
    .bind(tenant.as_uuid())
    .bind(status)
    .bind(run_id)
    .bind(card_id)
    .bind(project_id)
    .bind(eval_id)
    .bind(cursor.map(|cursor| cursor.0))
    .bind(cursor.map(|cursor| cursor.1))
    .bind(limit.max(1))
    .fetch_all(&mut *conn)
    .await?;
    rows.into_iter()
        .map(ApprovalRecordRow::into_record)
        .collect()
}

/// One gate by id, in the same read projection as the list.
///
/// A writer that must return the row it just created needs this: the domain value carries no
/// `created_at`, and the output document declares one (`approvals.request`, S06b). Filtering
/// the list by its run and card is not a substitute — a standalone escalation has neither.
pub async fn get_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Option<ApprovalRecord>, ApprovalStoreError> {
    let row: Option<ApprovalRecordRow> = sqlx::query_as(
        "SELECT a.id, a.run_id, a.card_id, a.project_id, a.eval_id, a.gate, a.kind, a.status,
                a.required_decisions, a.expires_at, a.callback_url, a.version, a.created_at,
                a.requested_by, a.meta,
                COALESCE(NULLIF(BTRIM(u.display_name), ''), u.email) AS requested_by_label,
                (SELECT count(*) FROM approval_decision d
                  WHERE d.tenant_id = a.tenant_id AND d.approval_id = a.id
                    AND d.decision = 'approve'
                    AND (a.gate <> 'card_done' OR d.decided_by_kind = 'human')) AS approvals
           FROM approval a
           LEFT JOIN app_user u ON u.id = a.requested_by
          WHERE a.tenant_id = $1 AND a.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    row.map(ApprovalRecordRow::into_record).transpose()
}

/// The one demo record a `(cadence, deliverable)` pair names, if a demo recorded it.
///
/// ADR 0030 §4 makes the designed approval row the demo record, not `programme_demo_credit`.
/// The row is raised at gate `cadences.demo` with `meta.cadence_id` and `meta.deliverable_id`;
/// this is the read that makes the record exactly one row per pair (conveyor#2276 CAD.2/CAD.5).
pub async fn find_demo_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cadence_id: Uuid,
    deliverable_id: Uuid,
) -> Result<Option<ApprovalRecord>, ApprovalStoreError> {
    let row: Option<ApprovalRecordRow> = sqlx::query_as(
        "SELECT a.id, a.run_id, a.card_id, a.project_id, a.eval_id, a.gate, a.kind, a.status,
                a.required_decisions, a.expires_at, a.callback_url, a.version, a.created_at,
                a.requested_by, a.meta,
                COALESCE(NULLIF(BTRIM(u.display_name), ''), u.email) AS requested_by_label,
                (SELECT count(*) FROM approval_decision d
                  WHERE d.tenant_id = a.tenant_id AND d.approval_id = a.id
                    AND d.decision = 'approve'
                    AND (a.gate <> 'card_done' OR d.decided_by_kind = 'human')) AS approvals
           FROM approval a
           LEFT JOIN app_user u ON u.id = a.requested_by
          WHERE a.tenant_id = $1
            AND a.gate = 'cadences.demo'
            AND a.meta->>'cadence_id' = $2
            AND a.meta->>'deliverable_id' = $3
          ORDER BY a.created_at, a.id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(cadence_id.to_string())
    .bind(deliverable_id.to_string())
    .fetch_optional(&mut *conn)
    .await?;
    row.map(ApprovalRecordRow::into_record).transpose()
}

/// Every demo record a demo cadence holds, oldest first.
///
/// The credit read projects these rows; the superseded `programme_demo_credit` table is no
/// longer the record's path (ADR 0030 §4; conveyor#2276 CAD.5).
pub async fn list_demo_approvals_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cadence_id: Uuid,
) -> Result<Vec<ApprovalRecord>, ApprovalStoreError> {
    let rows: Vec<ApprovalRecordRow> = sqlx::query_as(
        "SELECT a.id, a.run_id, a.card_id, a.project_id, a.eval_id, a.gate, a.kind, a.status,
                a.required_decisions, a.expires_at, a.callback_url, a.version, a.created_at,
                a.requested_by, a.meta,
                COALESCE(NULLIF(BTRIM(u.display_name), ''), u.email) AS requested_by_label,
                (SELECT count(*) FROM approval_decision d
                  WHERE d.tenant_id = a.tenant_id AND d.approval_id = a.id
                    AND d.decision = 'approve'
                    AND (a.gate <> 'card_done' OR d.decided_by_kind = 'human')) AS approvals
           FROM approval a
           LEFT JOIN app_user u ON u.id = a.requested_by
          WHERE a.tenant_id = $1
            AND a.gate = 'cadences.demo'
            AND a.meta->>'cadence_id' = $2
          ORDER BY a.created_at, a.id",
    )
    .bind(tenant.as_uuid())
    .bind(cadence_id.to_string())
    .fetch_all(&mut *conn)
    .await?;
    rows.into_iter()
        .map(ApprovalRecordRow::into_record)
        .collect()
}

/// The `meta` document of one approval row, exactly as written at request time.
///
/// The read projection carries `meta` too (the approvals screen renders it per row, #285); this
/// stays as the one-column read for a caller that wants the document and nothing else — the
/// destructive gate's `meta.target` check, which must not depend on how wide a projection grows.
pub async fn approval_meta_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Option<Value>, ApprovalStoreError> {
    let row: Option<(Value,)> =
        sqlx::query_as("SELECT meta FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(approval_id)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(row.map(|(meta,)| meta))
}

/// The `meta` of the latest approved gate named `gate` on `card`, if one exists.
///
/// `cards.move` reads the Definition-of-Done gate through this. The gate is approved only by its
/// decision, so this read is what lets the move refuse before the card row changes.
pub async fn approved_card_gate_meta_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    gate: &str,
) -> Result<Option<Value>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT meta FROM approval
          WHERE tenant_id = $1 AND card_id = $2 AND gate = $3 AND status = 'approved'
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(gate)
    .fetch_optional(&mut *conn)
    .await
}

/// The `meta` of the latest approved gate named `gate` on each of `card_ids` (one statement).
///
/// Same selection as [`approved_card_gate_meta_tx`]: per card, the approved row ordered by
/// `created_at DESC, id DESC` with `LIMIT 1`.
pub(crate) async fn approved_card_gate_metas_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    gate: &str,
    card_ids: &[Uuid],
) -> Result<HashMap<Uuid, Value>, sqlx::Error> {
    if card_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(Uuid, Value)> = sqlx::query_as(
        "SELECT DISTINCT ON (card_id) card_id, meta
           FROM approval
          WHERE tenant_id = $1 AND card_id = ANY($2::uuid[]) AND gate = $3
            AND status = 'approved'
          ORDER BY card_id, created_at DESC, id DESC",
    )
    .bind(tenant.as_uuid())
    .bind(card_ids.to_vec())
    .bind(gate)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().collect())
}

/// The latest approved gate named `gate` on `card`, with the identity and quorum the work-package
/// `card_done` chain reads.
#[derive(Clone, Debug)]
pub struct ApprovedCardGate {
    /// The approval row's id.
    pub id: Uuid,
    /// The quorum the gate resolved under.
    pub required_decisions: u16,
    /// The gate's stored `meta`.
    pub meta: Value,
}

/// Read the latest approved gate named `gate` on `card` (the `card_done` gate's own record).
pub async fn approved_card_gate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    gate: &str,
) -> Result<Option<ApprovedCardGate>, sqlx::Error> {
    let row: Option<(Uuid, i32, Value)> = sqlx::query_as(
        "SELECT id, required_decisions, meta FROM approval
          WHERE tenant_id = $1 AND card_id = $2 AND gate = $3 AND status = 'approved'
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(gate)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(|(id, required_decisions, meta)| ApprovedCardGate {
        id,
        required_decisions: u16::try_from(required_decisions).unwrap_or(u16::MAX),
        meta,
    }))
}

/// The digest-bound inputs a work package's `card_done` gate is judged on: its stored BDD spec
/// and the gate's evidence document. The laya decision must carry the same digest.
#[derive(Clone, Debug)]
pub struct CardDoneLayaBasis {
    /// The card the gate belongs to.
    pub card_id: Uuid,
    /// Canonical SHA-256 of `facts`.
    pub digest: String,
    /// The canonical facts document (spec + evidence + gate identity).
    pub facts: Value,
}

/// Build the canonical `card_done` facts document and its digest for one gate.
///
/// `None` when the approval is not a `card_done` gate, has no card, or the card has no stored
/// work-package spec: a missing spec is the DoD gate's own refusal, not a digest input.
pub async fn card_done_laya_basis_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Option<CardDoneLayaBasis>, sqlx::Error> {
    let row: Option<(Option<Uuid>, String, String, Value)> = sqlx::query_as(
        "SELECT card_id, gate, kind, meta FROM approval
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((Some(card_id), gate, kind, meta)) = row else {
        return Ok(None);
    };
    if gate != CARD_DONE_GATE {
        return Ok(None);
    }
    let spec: Option<(i64, String, String, String, String, Value)> = sqlx::query_as(
        "SELECT version, story_persona, story_action, story_benefit, feature, dor
           FROM work_package_spec WHERE tenant_id = $1 AND card_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((version, story_persona, story_action, story_benefit, feature, dor)) = spec else {
        return Ok(None);
    };
    let evidence = meta
        .get("evidence")
        .cloned()
        .unwrap_or_else(|| Value::Array(Vec::new()));
    let facts = serde_json::json!({
        "gate": CARD_DONE_GATE,
        "approval_id": approval_id,
        "card_id": card_id,
        "kind": kind,
        "spec": {
            "version": version,
            "story_persona": story_persona,
            "story_action": story_action,
            "story_benefit": story_benefit,
            "feature": feature,
            "dor": dor,
        },
        "evidence": evidence,
        "evidence_source": meta.get("evidence_source").cloned().unwrap_or(Value::Null),
        "evidence_waiver": meta.get("evidence_waiver").cloned().unwrap_or(Value::Null),
    });
    let digest = conveyor_domain::compare::content_hash(&facts);
    Ok(Some(CardDoneLayaBasis {
        card_id,
        digest,
        facts,
    }))
}

/// Whether a digest-bound `card_done` laya decision row already exists for this gate (any
/// outcome). Used to avoid re-asking laya once the gate has a verified decision.
pub async fn card_done_laya_decided_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let Some(basis) = card_done_laya_basis_tx(&mut *conn, tenant, approval_id).await? else {
        return Ok(false);
    };
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM decision
              WHERE tenant_id = $1 AND card_id = $2 AND kind = $3 AND rung = 'laya'
                AND input_hash = $4
         )",
    )
    .bind(tenant.as_uuid())
    .bind(basis.card_id)
    .bind(CARD_DONE_GATE)
    .bind(&basis.digest)
    .fetch_one(&mut *conn)
    .await
}

/// What the work package's laya gate decided for this card, from the latest laya decision
/// bound to this gate's spec/evidence digest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayaGate {
    /// The laya gate accepted.
    Accepted,
    /// The laya gate refused. A human approval cannot override it.
    Refused,
    /// No bound laya decision exists for this gate.
    Missing,
    /// The latest bound laya decision reached another outcome (for example an escalation or a
    /// null outcome while it is pending).
    NotAccepted(String),
}

impl LayaGate {
    /// The word the refusal and the caller's problem use.
    pub fn label(&self) -> String {
        match self {
            Self::Accepted => "accepted".to_owned(),
            Self::Refused => "refused".to_owned(),
            Self::Missing => "missing".to_owned(),
            Self::NotAccepted(other) => other.clone(),
        }
    }
}

/// The latest laya decision for `approval`'s work-package `card_done` gate: it must have
/// `kind = 'card_done'`, the same card, and the approval/spec-evidence digest in `input_hash`.
/// Any other laya decision (other kind, other digest, missing) answers `Missing`.
pub async fn laya_gate_for_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    approval_id: Uuid,
) -> Result<LayaGate, sqlx::Error> {
    let Some(basis) = card_done_laya_basis_tx(&mut *conn, tenant, approval_id).await? else {
        return Ok(LayaGate::Missing);
    };
    if basis.card_id != card_id {
        return Ok(LayaGate::Missing);
    }
    let outcome: Option<Option<String>> = sqlx::query_scalar(
        "SELECT outcome FROM decision
          WHERE tenant_id = $1 AND card_id = $2 AND kind = $3 AND rung = 'laya'
            AND input_hash = $4
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(CARD_DONE_GATE)
    .bind(&basis.digest)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(match outcome {
        None => LayaGate::Missing,
        Some(Some(outcome)) if outcome.eq_ignore_ascii_case("accepted") => LayaGate::Accepted,
        Some(Some(outcome)) if outcome.eq_ignore_ascii_case("refused") => LayaGate::Refused,
        Some(Some(outcome)) => LayaGate::NotAccepted(outcome),
        Some(None) => LayaGate::NotAccepted("pending".to_owned()),
    })
}

/// One principal recorded on a gate decision, with the app-user fields independence reads.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CardGateDecision {
    /// The deciding `app_user.id`.
    pub approver_id: Uuid,
    /// `approve` or `reject`.
    pub decision: String,
    /// `approval_decision.decided_by_kind`.
    pub decided_by_kind: String,
    /// `app_user.kind` (`human`, `agent`, `service`).
    pub principal_kind: String,
    /// The agent's deterministic `agent:<tenant>:<key>` subject, or a person's subject.
    pub oidc_subject: Option<String>,
    /// The principal's display name (an agent key is the display name).
    pub display_name: String,
    /// Whether the principal row is active.
    pub principal_active: bool,
}

/// The card/requester fields a `card_done` gate's independence rule excludes.
#[derive(Clone, Debug, sqlx::FromRow)]
struct CardGateContext {
    requested_by: Option<Uuid>,
    assignee_id: Option<Uuid>,
    created_by: Option<Uuid>,
}

async fn card_gate_context_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Option<CardGateContext>, sqlx::Error> {
    sqlx::query_as(
        "SELECT a.requested_by, c.assignee_id, c.created_by
           FROM approval a
           LEFT JOIN card c ON c.tenant_id = a.tenant_id AND c.id = a.card_id
          WHERE a.tenant_id = $1 AND a.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await
}

/// Whether the card records a maker (its assignee or creator), whom [`record_decision_tx`] keeps
/// from approving its close gate. Without one that rule excludes nobody but the requester.
pub async fn card_records_maker_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM card
                         WHERE tenant_id = $1 AND id = $2
                           AND (assignee_id IS NOT NULL OR created_by IS NOT NULL))",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_one(&mut *conn)
    .await
}

async fn card_gate_decisions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Vec<CardGateDecision>, sqlx::Error> {
    sqlx::query_as(
        "SELECT d.approver_id, d.decision, d.decided_by_kind,
                u.kind AS principal_kind, u.oidc_subject, u.display_name,
                (u.status = 'active') AS principal_active
           FROM approval_decision d
           JOIN app_user u ON u.id = d.approver_id
          WHERE d.tenant_id = $1 AND d.approval_id = $2
          ORDER BY d.created_at, d.id",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_all(&mut *conn)
    .await
}

/// The authoritative role-agent key that may recommend a work-package `card_done` gate.
const REVIEWER_ROLE_KEYS: [&str; 1] = ["reviewer"];

/// The work-package role keys that may not decide a close they helped build or govern.
const EXCLUDED_ROLE_KEYS: [&str; 12] = [
    "project_manager",
    "pm",
    "product_owner",
    "architect",
    "backend_engineer",
    "developer",
    "qa_engineer",
    "qa",
    "builder",
    "builders",
    "tech_lead",
    "platform_engineer",
];

/// The agent key out of a principal's deterministic subject (`agent:<tenant>:<key>`).
fn agent_key_for(tenant: TenantId, oidc_subject: Option<&str>) -> Option<&str> {
    let prefix = format!("agent:{}:", tenant.as_uuid());
    let subject = oidc_subject?;
    let key = subject.strip_prefix(&prefix)?;
    (!key.trim().is_empty()).then_some(key)
}

/// Whether `user_id` holds an active work-package role whose job key is excluded from deciding
/// a `card_done` gate (PM, developer, QA, …). The role comes from the authoritative position
/// graph's `job_catalogue.job_key`, never from a display name.
pub async fn human_holds_excluded_role_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let excluded: Vec<String> = EXCLUDED_ROLE_KEYS
        .iter()
        .map(|key| (*key).to_owned())
        .collect();
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM position p
               LEFT JOIN job_catalogue j ON j.tenant_id = p.tenant_id AND j.id = p.job_id
               LEFT JOIN job_binding b ON b.tenant_id = p.tenant_id AND b.id = p.binding_id
               LEFT JOIN job_catalogue bj ON bj.tenant_id = b.tenant_id AND bj.id = b.job_id
               LEFT JOIN capability_agent ca
                      ON ca.tenant_id = b.tenant_id AND ca.id = b.capability_agent_id
              WHERE p.tenant_id = $1 AND p.holder_user_id = $2
                AND p.status IN ('open', 'active')
                AND (j.job_key = ANY($3::text[]) OR bj.job_key = ANY($3::text[]) OR ca.key = ANY($3::text[]))
         )",
    )
    .bind(tenant.as_uuid())
    .bind(user_id)
    .bind(&excluded)
    .fetch_one(&mut *conn)
    .await
}

/// Whether an agent principal is the tenant's active reviewer agent in the authoritative
/// `capability_agent`/`capability` catalogue (the role declaration applied to the tenant).
async fn is_catalogue_reviewer_agent_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    oidc_subject: Option<&str>,
) -> Result<bool, sqlx::Error> {
    let Some(key) = agent_key_for(tenant, oidc_subject) else {
        return Ok(false);
    };
    if !REVIEWER_ROLE_KEYS.contains(&key) {
        return Ok(false);
    }
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM capability_agent a
               JOIN capability c ON c.tenant_id = a.tenant_id AND c.id = a.capability_id
              WHERE a.tenant_id = $1 AND a.key = $2
                AND a.status = 'active' AND c.status <> 'retired'
         )",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .fetch_one(&mut *conn)
    .await
}

/// Whether `approver` holds an active reviewer seat bound to the card's work package (its
/// `position.job_id` is the reviewer job, or its bound agent is the reviewer role agent).
async fn holds_reviewer_work_package_seat_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    approver_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM position p
               JOIN wbs_node w ON w.tenant_id = p.tenant_id AND w.id = p.work_package_id
               LEFT JOIN job_catalogue j ON j.tenant_id = p.tenant_id AND j.id = p.job_id
               LEFT JOIN job_binding b ON b.tenant_id = p.tenant_id AND b.id = p.binding_id
               LEFT JOIN job_catalogue bj ON bj.tenant_id = b.tenant_id AND bj.id = b.job_id
               LEFT JOIN capability_agent ca
                      ON ca.tenant_id = p.tenant_id AND ca.id = b.capability_agent_id
              WHERE p.tenant_id = $1 AND w.card_id = $2
                AND p.holder_user_id = $3 AND p.status IN ('open', 'active')
                AND (j.job_key = 'reviewer' OR bj.job_key = 'reviewer' OR ca.key = 'reviewer')
         )",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(approver_id)
    .fetch_one(&mut *conn)
    .await
}

/// Whether an agent principal is an independent reviewer for this card: active, catalogued as
/// the reviewer role agent (or seated as the work package's reviewer), and holding no excluded
/// PM/developer/QA/builder role.
async fn agent_is_independent_reviewer_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Option<Uuid>,
    principal: &AppUserPrincipal,
    approver_id: Uuid,
) -> Result<bool, sqlx::Error> {
    if !principal.active || principal.kind != "agent" {
        return Ok(false);
    }
    if human_holds_excluded_role_tx(&mut *conn, tenant, approver_id).await? {
        return Ok(false);
    }
    if is_catalogue_reviewer_agent_tx(&mut *conn, tenant, principal.oidc_subject.as_deref()).await?
    {
        return Ok(true);
    }
    match card_id {
        Some(card_id) => {
            holds_reviewer_work_package_seat_tx(&mut *conn, tenant, card_id, approver_id).await
        }
        None => Ok(false),
    }
}

/// Whether a human principal may contribute an approve decision to a work-package `card_done`
/// gate: not the requester, not the card's assignee/creator, not active in an excluded role.
pub async fn card_done_human_eligible_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    user_id: Uuid,
    requested_by: Option<Uuid>,
) -> Result<bool, sqlx::Error> {
    if requested_by == Some(user_id) {
        return Ok(false);
    }
    let card: Option<(Option<Uuid>, Option<Uuid>)> =
        sqlx::query_as("SELECT assignee_id, created_by FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(card_id)
            .fetch_optional(&mut *conn)
            .await?;
    if let Some((assignee_id, created_by)) = card
        && (assignee_id == Some(user_id) || created_by == Some(user_id))
    {
        return Ok(false);
    }
    Ok(!human_holds_excluded_role_tx(&mut *conn, tenant, user_id).await?)
}

/// The work-package `card_done` chain's recorded state for one gate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardDoneChain {
    /// The latest digest-bound laya decision for the gate.
    pub laya: LayaGate,
    /// Whether at least one independent reviewer agent approved.
    pub reviewer_approved: bool,
    /// The count of independent human approve decisions.
    pub human_approvals: u16,
    /// The gate's quorum (applies to the human approvals).
    pub required_human: u16,
}

/// Evaluate the work-package `card_done` chain from existing `decision` and
/// `approval_decision` rows — no second store: laya is the `decision` table's laya rung bound
/// to the gate digest, reviewer recommendations and human approvals are `approval_decision`
/// rows on the gate.
pub async fn card_done_chain_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Option<Uuid>,
    approval_id: Uuid,
    required_decisions: u16,
) -> Result<CardDoneChain, sqlx::Error> {
    let laya = match card_id {
        Some(card_id) => laya_gate_for_card_tx(&mut *conn, tenant, card_id, approval_id).await?,
        None => LayaGate::Missing,
    };
    let context = card_gate_context_tx(&mut *conn, tenant, approval_id).await?;
    let decisions = card_gate_decisions_tx(&mut *conn, tenant, approval_id).await?;
    let mut reviewer_approved = false;
    let mut human_approvals: u16 = 0;
    if let Some(context) = context {
        for decision in decisions {
            if decision.decision != "approve" || !decision.principal_active {
                continue;
            }
            let approver = Some(decision.approver_id);
            if approver == context.requested_by
                || approver == context.assignee_id
                || approver == context.created_by
            {
                continue;
            }
            if decision.decided_by_kind == "agent" && decision.principal_kind == "agent" {
                let principal = AppUserPrincipal {
                    kind: decision.principal_kind.clone(),
                    oidc_subject: decision.oidc_subject.clone(),
                    display_name: decision.display_name.clone(),
                    active: decision.principal_active,
                };
                if agent_is_independent_reviewer_tx(
                    &mut *conn,
                    tenant,
                    card_id,
                    &principal,
                    decision.approver_id,
                )
                .await?
                {
                    reviewer_approved = true;
                }
            }
            if decision.decided_by_kind == "human"
                && decision.principal_kind == "human"
                && !human_holds_excluded_role_tx(&mut *conn, tenant, decision.approver_id).await?
            {
                human_approvals = human_approvals.saturating_add(1);
            }
        }
    }
    Ok(CardDoneChain {
        laya,
        reviewer_approved,
        human_approvals,
        required_human: required_decisions,
    })
}

/// One `app_user` row's fields the `card_done` decision path verifies.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct AppUserPrincipal {
    /// `human | agent | service`.
    pub kind: String,
    /// The deterministic subject (`agent:<tenant>:<key>`, `dev:<login>`, …).
    pub oidc_subject: Option<String>,
    /// The display name.
    pub display_name: String,
    /// Whether the principal is active.
    pub active: bool,
}

/// The gate that carries the end-of-tranche review.
const TRANCHE_REVIEW_GATE: &str = "tranches.review";

/// The name, on an agent's decision of a closing gate, of the review it judged: a
/// [`ClosureDocumentRef`], or null when the record had none.
pub const REVIEW_DOCUMENT: &str = "review_document";

/// What a gate without a recorded maker lacks, for the gate where whoever asks can supply it.
fn no_maker_hint(gate: &str) -> &'static str {
    if gate == TRANCHE_REVIEW_GATE {
        "; an agent role decides it only when the gate names, in its proposed input, the published \
         review document of this tranche, written by another account than the requester"
    } else {
        ""
    }
}

/// The gates that close a project or a tranche. By default a person decides each of them
/// ([`record_decision_tx`]) and the approval is read again when it is used
/// ([`approval_counts_tx`]); a tenant may give a kind of gate to an agent role (#4717). The
/// gate set itself is the closure route.
pub const CLOSURE_GATES: [&str; 4] = ["closure", "projects.close", "pm.close", TRANCHE_REVIEW_GATE];

/// The gate that carries a project's closure decision.
pub const PROJECT_CLOSURE_GATE: &str = "closure";

/// The checked-in registration of accounts operated by AI agents or automated tests.
///
/// It is embedded at compile time: a missing file fails the build. A malformed file is refused
/// by every caller that reads the list (never treated as an empty list).
const AGENT_OPERATED_ACCOUNTS_JSON: &str =
    include_str!("../../../seed/agent_operated_accounts.json");

/// One row of `seed/agent_operated_accounts.json`.
#[derive(serde::Deserialize)]
struct AgentOperatedAccountRow {
    id: String,
    display_name: String,
    why: String,
}

/// The registration file the parser reads.
#[derive(serde::Deserialize)]
struct AgentOperatedAccountsFile {
    schema: String,
    accounts: Vec<AgentOperatedAccountRow>,
}

/// Parse the agent-operated accounts registration, refusing a malformed file and a file that
/// names no account.
pub fn parse_agent_operated_accounts(json: &str) -> Result<HashSet<Uuid>, String> {
    let file: AgentOperatedAccountsFile = serde_json::from_str(json)
        .map_err(|error| format!("agent-operated accounts registration is malformed: {error}"))?;
    if file.schema != "agent-operated-accounts/v1" {
        return Err(format!(
            "agent-operated accounts registration has schema {:?}, expected \"agent-operated-accounts/v1\"",
            file.schema
        ));
    }
    if file.accounts.is_empty() {
        return Err("agent-operated accounts registration names no account".to_owned());
    }
    let mut ids = HashSet::new();
    for row in file.accounts {
        let id = Uuid::parse_str(row.id.trim()).map_err(|error| {
            format!(
                "agent-operated accounts registration id {:?} is not a uuid: {error}",
                row.id
            )
        })?;
        if row.display_name.trim().is_empty() {
            return Err(format!(
                "agent-operated accounts registration account {id} has no display_name"
            ));
        }
        if row.why.trim().is_empty() {
            return Err(format!(
                "agent-operated accounts registration account {id} has no why"
            ));
        }
        if !ids.insert(id) {
            return Err(format!(
                "agent-operated accounts registration lists account {id} twice"
            ));
        }
    }
    Ok(ids)
}

/// The registered agent-operated account ids, parsed once from the embedded file.
fn agent_operated_accounts() -> Result<&'static HashSet<Uuid>, String> {
    static ACCOUNTS: OnceLock<Result<HashSet<Uuid>, String>> = OnceLock::new();
    ACCOUNTS
        .get_or_init(|| parse_agent_operated_accounts(AGENT_OPERATED_ACCOUNTS_JSON))
        .as_ref()
        .map_err(|error| error.clone())
}

/// Whether `user_id` is registered as operated by AI agents or automated tests.
///
/// A malformed registration file fails closed: the error is returned, never an empty list.
pub fn account_id_is_agent_operated(user_id: Uuid) -> Result<bool, String> {
    Ok(agent_operated_accounts()?.contains(&user_id))
}

/// The ids registered as operated by AI agents or automated tests, for a query that selects a
/// person. A malformed registration file fails closed, as above.
pub fn agent_operated_account_ids() -> Result<Vec<Uuid>, String> {
    Ok(agent_operated_accounts()?.iter().copied().collect())
}

/// Refuse a `closure` gate whose `meta` does not name the closure asset it authorises.
fn refuse_closure_gate_without_asset(gate: &str, meta: &Value) -> Result<(), ApprovalStoreError> {
    let named = meta
        .get("closure_asset_id")
        .and_then(Value::as_str)
        .is_some_and(|id| id.parse::<Uuid>().is_ok());
    if gate == PROJECT_CLOSURE_GATE && !named {
        return Err(ApprovalStoreError::ClosureGateReserved {
            gate: gate.to_owned(),
        });
    }
    Ok(())
}

/// Whether `gate` closes a project or a tranche.
pub fn is_closure_gate(gate: &str) -> bool {
    CLOSURE_GATES.contains(&gate)
}

/// Whether an approving decision counts where a person's act is needed: a person's own decision,
/// or, on a gate the tenant gave to an agent role, the decision an agent took under that setting.
///
/// A person's is stored as `human` by an account registered as a person and not on the
/// agent-operated registration. An agent's, or a rule's under its delegation, carries the role the
/// decision writer recorded (`via.agent_role`) and counts only while the setting gives the gate to
/// that same role. Both are read when the approval is used: a decision stored before its account was
/// registered as an agent does not count, and neither does an agent's decision once the tenant gave
/// the gate back to a person or to another role, or the setting has ended.
pub async fn counts_as_authorised_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    gate: &str,
    approver_id: Uuid,
    decided_by_kind: &str,
    via: Option<&Value>,
) -> Result<bool, sqlx::Error> {
    if decided_by_kind == "human" {
        return account_is_person_tx(conn, approver_id).await;
    }
    if !matches!(decided_by_kind, "agent" | "rule") {
        return Ok(false);
    }
    let Some(judged_as) = AgentRole::parse(via.and_then(|via| via.get(AGENT_ROLE))) else {
        return Ok(false);
    };
    let role = approval_policy::agent_role_for(conn, tenant, gate).await?;
    Ok(role == Some(judged_as))
}

/// Whether an approval counts where it is used: at least `required_decisions` approving decisions
/// that count. **The one reader of the closing gates and of a development project's gates.**
///
/// A decision counts by [`counts_as_authorised_tx`], which is a person's unless the tenant gave the
/// gate to an agent role; on the merge gate the tenant's earned auto-merge policy counts as well
/// ([`development_gate::is_earned_auto_merge`]). A development gate that needs an agent's decision
/// to reach its number also needs the checks of its commit to be passed on the record now
/// ([`development_gate::unproven_checks_tx`]).
///
/// The stored rows are not changed. A decision by a job's meeting seat names no account and does
/// not count.
pub async fn approval_counts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<bool, sqlx::Error> {
    counts_tx(&mut *conn, tenant, approval_id, None).await
}

/// Whether the recorded merge of a development project relied on this approval of its review or
/// merge gate.
///
/// The merge is where the two are used. Recording it needs a merge approval that counts then, and
/// refuses while the newest approved review is an agent's that does not. Those two are also the ones
/// a later step reads: it takes the newest approval of each gate, and one approved after the merge
/// is judged as it is now. The merge row is written once and never changed, so what relied on them
/// stays as it was: an agent's decision taken under the setting before the merge was recorded counts
/// here, whatever became of the setting and the checks since. Everything else counts as in
/// [`approval_counts_tx`]. `false` while no merge is recorded.
pub async fn counted_at_the_merge_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let merged_at: Option<DateTime<Utc>> = sqlx::query_scalar(
        "SELECT s.created_at
           FROM approval a
           JOIN development_project p
             ON p.tenant_id = a.tenant_id AND p.project_id = a.project_id
            AND p.id::text = a.meta ->> 'development_project_id'
           JOIN development_step s
             ON s.tenant_id = p.tenant_id AND s.development_project_id = p.id
            AND s.step = 'merge'
          WHERE a.tenant_id = $1 AND a.id = $2 AND a.kind = 'development'
            AND a.status = 'approved' AND a.gate IN ($3, $4)",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .bind(development_gate::REVIEW_GATE)
    .bind(development_gate::MERGE_GATE)
    .fetch_optional(&mut *conn)
    .await?;
    match merged_at {
        Some(merged_at) => counts_tx(&mut *conn, tenant, approval_id, Some(merged_at)).await,
        None => Ok(false),
    }
}

/// The count behind [`approval_counts_tx`], and behind [`counted_at_the_merge_tx`] with the time the
/// merge was recorded.
async fn counts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    merged_at: Option<DateTime<Utc>>,
) -> Result<bool, sqlx::Error> {
    let approval: Option<(String, i32)> = sqlx::query_as(
        "SELECT gate, required_decisions FROM approval WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((gate, required)) = approval else {
        return Ok(false);
    };
    #[derive(sqlx::FromRow)]
    struct DecisionRef {
        decision: String,
        decided_by_kind: String,
        approver_id: Uuid,
        via: Option<Value>,
        created_at: DateTime<Utc>,
    }
    let decisions: Vec<DecisionRef> = sqlx::query_as(
        "SELECT decision, decided_by_kind, approver_id, via, created_at
           FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2 AND approver_id IS NOT NULL",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_all(&mut *conn)
    .await?;
    let required = required.max(1);
    let (mut counted, mut by_agents) = (0i32, 0i32);
    for decision in decisions {
        if decision.decision != "approve" {
            continue;
        }
        let (kind, via) = (decision.decided_by_kind.as_str(), decision.via.as_ref());
        if development_gate::is_earned_auto_merge(&gate, kind, via) {
            counted += 1;
        } else if merged_at.is_some_and(|merged_at| {
            matches!(kind, "agent" | "rule")
                && decision.created_at <= merged_at
                && via.is_some_and(|via| {
                    via.get(AGENT_SETTING).is_some_and(Value::is_object)
                        && AgentRole::parse(via.get(AGENT_ROLE)).is_some()
                })
        }) {
            counted += 1;
            by_agents += 1;
        } else if counts_as_authorised_tx(
            &mut *conn,
            tenant,
            &gate,
            decision.approver_id,
            kind,
            via,
        )
        .await?
        {
            counted += 1;
            by_agents += i32::from(kind != "human");
        }
    }
    if counted < required {
        return Ok(false);
    }
    if merged_at.is_none()
        && development_gate::judges_development(&gate)
        && counted - by_agents < required
    {
        let unproven = development_gate::unproven_checks_tx(&mut *conn, tenant, approval_id);
        return Ok(unproven.await?.is_none());
    }
    Ok(true)
}

/// Whether the decisions that an approval took under the tenant's setting still give it the number
/// it needs. **The one check of an agent role's decision where an approval is used**, for every gate
/// that [`approval_counts_tx`] does not count in full.
///
/// A decision taken under the setting carries the role it was judged as, or the setting itself, and
/// counts by [`counts_as_authorised_tx`]: only while the setting gives the gate to that role. Every
/// other approving decision, a person's or one under a delegation, counts as it was accepted. An
/// approval without a decision under the setting is not recounted.
pub async fn agent_decisions_stand_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let approval: Option<(String, i32)> = sqlx::query_as(
        "SELECT gate, required_decisions FROM approval WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((gate, required)) = approval else {
        return Ok(false);
    };
    let decisions: Vec<(Option<Uuid>, String, Option<Value>)> = sqlx::query_as(
        "SELECT approver_id, decided_by_kind, via FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2 AND decision = 'approve'",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_all(&mut *conn)
    .await?;
    if !decisions
        .iter()
        .any(|(_, _, via)| under_the_setting(via.as_ref()))
    {
        return Ok(true);
    }
    let mut counted = 0i32;
    for (approver, kind, via) in &decisions {
        let counts = match approver {
            _ if !under_the_setting(via.as_ref()) => true,
            Some(approver) => {
                counts_as_authorised_tx(&mut *conn, tenant, &gate, *approver, kind, via.as_ref())
                    .await?
            }
            None => false,
        };
        counted += i32::from(counts);
    }
    Ok(counted >= required.max(1))
}

/// Whether a decision was taken under the tenant's autonomy setting: it carries the role it was
/// judged as, or the setting itself.
fn under_the_setting(via: Option<&Value>) -> bool {
    via.is_some_and(|via| {
        [AGENT_ROLE, AGENT_SETTING]
            .iter()
            .any(|key| via.get(key).is_some_and(|value| !value.is_null()))
    })
}

/// Whether an approved approval rests on decisions that could decide its gate. **The reader's check
/// where an approval is taken by its gate name or its project**, and not by a target it was asked
/// for.
///
/// Admissible are a person's decision, one under the published delegation it names, one by a job's
/// seat in a meeting (a row without an account), one of the kind the tenant's policy lets decide the
/// gate, and one under the autonomy setting while that stands. There must be as many as the approval
/// needs; a meeting decides by its own rule, so fewer approving decisions than that number must all
/// be admissible.
///
/// `architecture.board_decide` records a person's act in the approval alone. An approval without any
/// decision therefore rests on the account that recorded it, which must be a person's.
pub async fn rests_on_admissible_decisions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let approval: Option<(String, i32, Option<Uuid>)> = sqlx::query_as(
        "SELECT gate, required_decisions, requested_by FROM approval
          WHERE tenant_id = $1 AND id = $2 AND status = 'approved'",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((gate, required, recorded_by)) = approval else {
        return Ok(false);
    };
    let decisions: Vec<(Option<Uuid>, String, String, Option<Value>)> = sqlx::query_as(
        "SELECT approver_id, decision, decided_by_kind, via FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_all(&mut *conn)
    .await?;
    if decisions.is_empty() {
        return match recorded_by {
            Some(account) => account_is_person_tx(&mut *conn, account).await,
            None => Ok(false),
        };
    }
    let (mut approving, mut admissible) = (0i32, 0i32);
    for (approver, decision, kind, via) in &decisions {
        if decision != "approve" {
            continue;
        }
        approving += 1;
        let counts = match approver {
            None => true,
            Some(approver) => {
                is_admissible_tx(&mut *conn, tenant, &gate, *approver, kind, via.as_ref()).await?
            }
        };
        admissible += i32::from(counts);
    }
    Ok(approving > 0 && admissible >= required.max(1).min(approving))
}

/// Whether one account's approving decision could decide `gate`
/// ([`rests_on_admissible_decisions_tx`]).
async fn is_admissible_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    gate: &str,
    approver_id: Uuid,
    decided_by_kind: &str,
    via: Option<&Value>,
) -> Result<bool, sqlx::Error> {
    if decided_by_kind == "human" || under_the_setting(via) {
        return counts_as_authorised_tx(conn, tenant, gate, approver_id, decided_by_kind, via)
            .await;
    }
    if via.is_some_and(|via| via.get("delegation_ref").is_some_and(Value::is_string)) {
        return Ok(true);
    }
    // An agent decides in its own name under the setting only, which was read above.
    let Some(kind) = DeciderKind::ALL
        .into_iter()
        .find(|kind| kind.as_str() == decided_by_kind && *kind != DeciderKind::Agent)
    else {
        return Ok(false);
    };
    approval_policy::allows_approver_kind(conn, tenant, gate, kind)
        .await
        .map_err(|error| sqlx::Error::Protocol(error.to_string()))
}

/// Whether an approval carries as many persons' decisions as it needs: approving ones, stored as a
/// person's by an account that is registered as a person now.
pub async fn approved_by_persons_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let required: Option<i32> = sqlx::query_scalar(
        "SELECT required_decisions FROM approval WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(required) = required else {
        return Ok(false);
    };
    let approvers: Vec<Uuid> = sqlx::query_scalar(
        "SELECT approver_id FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2 AND decision = 'approve'
            AND decided_by_kind = 'human' AND approver_id IS NOT NULL",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut persons = 0i32;
    for approver in approvers {
        persons += i32::from(account_is_person_tx(&mut *conn, approver).await?);
    }
    Ok(persons >= required.max(1))
}

/// The closure-review document and the revision/content hash a closure decision saw.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosureDocumentRef {
    /// The document row id.
    pub id: Uuid,
    /// The document row's `version` (its revision) the decision saw.
    pub revision: i64,
    /// The document row's `content_hash` the decision saw.
    pub content_hash: String,
    /// The row's `published_at` (RFC 3339) the decision saw.
    pub published_at: String,
    /// The row's `updated_at` (RFC 3339) the decision saw.
    pub updated_at: String,
}

impl ClosureDocumentRef {
    /// The reference as a decision keeps it.
    fn recorded(&self) -> Value {
        serde_json::json!({
            "id": self.id,
            "revision": self.revision,
            "content_hash": self.content_hash,
            "published_at": self.published_at,
            "updated_at": self.updated_at,
        })
    }
}

/// One document row's closure-reference columns.
#[derive(sqlx::FromRow)]
struct ClosureDocumentRow {
    id: Uuid,
    version: i64,
    content_hash: Option<String>,
    published_at: Option<chrono::DateTime<chrono::Utc>>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

/// A document row's closure-reference fields, in RFC 3339 for the decision's `via`.
pub async fn closure_document_ref_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ClosureDocumentRef>, sqlx::Error> {
    let row: Option<ClosureDocumentRow> = sqlx::query_as(
        "SELECT id, version, content_hash, published_at, updated_at
           FROM document
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(|row| ClosureDocumentRef {
        id: row.id,
        revision: row.version,
        content_hash: row.content_hash.unwrap_or_default(),
        published_at: row
            .published_at
            .map(|at| at.to_rfc3339())
            .unwrap_or_default(),
        updated_at: row.updated_at.to_rfc3339(),
    }))
}

/// The newest published, active `closure-review` document of a project, with its current
/// revision, content_hash, published_at and updated_at.
pub async fn latest_closure_review_document_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Option<ClosureDocumentRef>, sqlx::Error> {
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id
           FROM document
          WHERE tenant_id = $1 AND project_id = $2 AND category = 'closure-review'
            AND published_at IS NOT NULL AND status = 'active'
          ORDER BY updated_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(id) = id else {
        return Ok(None);
    };
    closure_document_ref_tx(&mut *conn, tenant, id).await
}

/// Whether the account is registered as a person: `app_user.kind = 'human'` and not on the
/// agent-operated registration (`seed/agent_operated_accounts.json`).
///
/// The registered kind decides, not the way the account signed in. An account that does not
/// exist is not a person. A malformed registration file fails closed (error, never a person).
pub async fn account_is_person_tx(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    if account_id_is_agent_operated(user_id).map_err(sqlx::Error::Protocol)? {
        return Ok(false);
    }
    Ok(app_user_principal_tx(conn, user_id)
        .await?
        .is_some_and(|account| account.kind == "human"))
}

/// A record that is approved in place, without an approval gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApprovedRecord {
    /// `governed_asset`.
    GovernedAsset,
    /// `architecture_artifact`.
    ArchitectureArtifact,
}

/// Record on the row itself who approves it, when, and as which kind: `meta.approval`.
///
/// Called in the approving transaction, before the status changes, so that the revision of the
/// approval carries it.
pub async fn record_approver_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    record: ApprovedRecord,
    id: Uuid,
    approver_id: Uuid,
    kind: DeciderKind,
) -> Result<(), sqlx::Error> {
    let sql = match record {
        ApprovedRecord::GovernedAsset => {
            "UPDATE governed_asset
                SET meta = meta || jsonb_build_object('approval', jsonb_build_object(
                        'approver_id', $3::uuid, 'decided_by_kind', $4::text, 'approved_at', now()))
              WHERE tenant_id = $1 AND id = $2"
        }
        ApprovedRecord::ArchitectureArtifact => {
            "UPDATE architecture_artifact
                SET meta = meta || jsonb_build_object('approval', jsonb_build_object(
                        'approver_id', $3::uuid, 'decided_by_kind', $4::text, 'approved_at', now()))
              WHERE tenant_id = $1 AND id = $2"
        }
    };
    sqlx::query(sql)
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(approver_id)
        .bind(decider_kind(kind))
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Record on a governed asset the approver a gate's decision names: `meta.approval`, with the
/// kind stored on that decision.
///
/// Called in the gate's own transaction, before the asset's status changes.
pub async fn record_gate_approver_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    asset_id: Uuid,
    approval_id: Uuid,
    approver_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE governed_asset a
            SET meta = a.meta || jsonb_build_object('approval', jsonb_build_object(
                    'approver_id', d.approver_id, 'decided_by_kind', d.decided_by_kind,
                    'approved_at', now()))
           FROM (SELECT approver_id, decided_by_kind FROM approval_decision
                  WHERE tenant_id = $1 AND approval_id = $3 AND approver_id = $4
                    AND decision = 'approve'
                  ORDER BY created_at DESC LIMIT 1) d
          WHERE a.tenant_id = $1 AND a.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(asset_id)
    .bind(approval_id)
    .bind(approver_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// The metadata a caller may write: `next` without its own `approval` entry, with the entry the
/// approval recorded on `current` kept.
///
/// `meta.approval` is written by [`record_approver_tx`] and [`record_gate_approver_tx`] only.
pub(crate) fn with_recorded_approval(
    next: &serde_json::Value,
    current: Option<&serde_json::Value>,
) -> serde_json::Value {
    let recorded = current.and_then(|meta| meta.get("approval"));
    let mut meta = next.clone();
    if recorded.is_some() && !meta.is_object() {
        meta = serde_json::json!({});
    }
    if let Some(map) = meta.as_object_mut() {
        map.remove("approval");
        if let Some(recorded) = recorded {
            map.insert("approval".to_owned(), recorded.clone());
        }
    }
    meta
}

/// Read one principal's kind/subject for the `card_done` decision checks.
///
/// An account on the agent-operated registration is reported as `agent`, whatever its stored
/// kind says, so no person check can accept it as a person.
pub async fn app_user_principal_tx(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> Result<Option<AppUserPrincipal>, sqlx::Error> {
    let agent_operated = account_id_is_agent_operated(user_id).map_err(sqlx::Error::Protocol)?;
    let mut principal: Option<AppUserPrincipal> = sqlx::query_as(
        "SELECT kind, oidc_subject, display_name, (status = 'active') AS active
           FROM app_user WHERE id = $1",
    )
    .bind(user_id)
    .fetch_optional(&mut *conn)
    .await?;
    if agent_operated && let Some(principal) = principal.as_mut() {
        principal.kind = "agent".to_owned();
    }
    Ok(principal)
}

/// The latest approved gate named `gate` whose `meta.target` is exactly `target`, with at least
/// one approving decision: the decision that authorises a transition on the object `target` names.
///
/// `not_before` is the gated row's last write (`document.updated_at`): a decision opened before
/// that version judged older content and authorises nothing, so an edit after the approval — or
/// an unpublish followed by a republish — cannot reuse a stale decision. A tie accepts: an
/// approval opened at the same instant as the write is not older than it.
///
/// `documents.publish` and the `documents.update` transition into public read this before they
/// flip the public bit: the approval is the decision, and its id is what the public row records
/// as `meta.gate` (the pack renders it as the output's Gate). A gate that is pending, rejected or
/// expired — or one approved with no approving decision — authorises nothing.
pub async fn approved_for_target_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    gate: &str,
    target: &str,
    not_before: DateTime<Utc>,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT a.id
           FROM approval a
          WHERE a.tenant_id = $1 AND a.gate = $2 AND a.status = 'approved'
            AND a.meta->>'target' = $3
            AND a.created_at >= $4
            AND EXISTS (
                SELECT 1 FROM approval_decision d
                 WHERE d.tenant_id = a.tenant_id AND d.approval_id = a.id
                   AND d.decision = 'approve')
          ORDER BY a.created_at DESC, a.id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(gate)
    .bind(target)
    .bind(not_before)
    .fetch_optional(&mut *conn)
    .await
}

/// One approved gate for a target with its approving approvers and requester.
#[derive(Clone, Debug)]
pub struct TargetApprovalState {
    /// The approval row id.
    pub id: Uuid,
    /// Who requested the gate, when a person did.
    pub requested_by: Option<Uuid>,
    /// When the gate was requested.
    pub created_at: DateTime<Utc>,
    /// Every principal whose recorded decision was `approve`.
    pub approving_approvers: Vec<Uuid>,
}

/// The latest approved gate named `gate` whose `meta.target` is `target`, opened at or after
/// `not_before`, with its approving approvers. Same freshness rule as [`approved_for_target_tx`]:
/// a decision opened before the gated row's current version authorises nothing.
pub async fn approved_target_state_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    gate: &str,
    target: &str,
    not_before: DateTime<Utc>,
) -> Result<Option<TargetApprovalState>, sqlx::Error> {
    let row: Option<(Uuid, Option<Uuid>, DateTime<Utc>)> = sqlx::query_as(
        "SELECT a.id, a.requested_by, a.created_at
           FROM approval a
          WHERE a.tenant_id = $1 AND a.gate = $2 AND a.status = 'approved'
            AND a.meta->>'target' = $3
            AND a.created_at >= $4
            AND EXISTS (
                SELECT 1 FROM approval_decision d
                 WHERE d.tenant_id = a.tenant_id AND d.approval_id = a.id
                   AND d.decision = 'approve')
          ORDER BY a.created_at DESC, a.id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(gate)
    .bind(target)
    .bind(not_before)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((id, requested_by, created_at)) = row else {
        return Ok(None);
    };
    let approvers: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT approver_id FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2 AND decision = 'approve'
          ORDER BY created_at, approver_id",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_all(&mut *conn)
    .await?;
    Ok(Some(TargetApprovalState {
        id,
        requested_by,
        created_at,
        approving_approvers: approvers.into_iter().map(|(approver,)| approver).collect(),
    }))
}

/// Whether an approval resolved `approved` with at least one approving decision, and the card it
/// gates. `None` when the row is absent in the tenant.
///
/// The one read behind the L3 checks: `record_decision_tx` uses it to refuse a human decision on a
/// pending or rejected gate (`rework v1-w1c-2:T2`), and `ladder.apply_draft` re-checks it so a
/// decision recorded before the rule cannot apply a draft either.
pub async fn approved_gate_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Option<(Option<Uuid>, bool)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT a.card_id,
                (a.status = 'approved' AND EXISTS (
                    SELECT 1 FROM approval_decision d
                     WHERE d.tenant_id = a.tenant_id AND d.approval_id = a.id
                       AND d.decision = 'approve'))
           FROM approval a
          WHERE a.tenant_id = $1 AND a.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await
}

/// The project a closing gate closes: its own column, or the project its target names
/// (`project/<id>/close`, `job_binding/<id>/project/<id>/close`). `None` when the two name different
/// projects, and for a tranche's review, which closes no project.
fn closing_project(project_id: Option<Uuid>, meta: &Value) -> Option<Uuid> {
    if reviewed_tranche(meta).is_some() {
        return None;
    }
    let target = || -> Option<Uuid> {
        let mut parts = meta.get("target")?.as_str()?.split('/');
        parts.find(|part| *part == "project")?;
        parts.next()?.parse().ok()
    };
    match (project_id, target()) {
        (Some(own), Some(named)) if own != named => None,
        (own, named) => own.or(named),
    }
}

/// The projects whose work a gate judges: the one it closes, the members of the tranche it reviews,
/// or the one its development project belongs to. Empty for every other gate.
async fn judged_projects_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    gate: &str,
    project_id: Option<Uuid>,
    meta: &Value,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let (sql, subject): (&'static str, Option<Uuid>) = match gate {
        // A member without a tranche of its own names the number in its meta, as the tranche
        // driver reads it.
        TRANCHE_REVIEW_GATE => (
            "SELECT p.id FROM project p
               JOIN programme_tranche t
                 ON t.tenant_id = p.tenant_id AND t.programme_id = p.programme_id
              WHERE p.tenant_id = $1 AND t.id = $2
                AND (p.tranche_id = t.id
                     OR (p.tranche_id IS NULL AND p.meta->>'tranche' = t.number::text))",
            reviewed_tranche(meta),
        ),
        development_gate::REVIEW_GATE | development_gate::MERGE_GATE => (
            "SELECT project_id FROM development_project WHERE tenant_id = $1 AND id = $2",
            meta.get("development_project_id")
                .and_then(Value::as_str)
                .and_then(|id| id.parse().ok()),
        ),
        _ if is_closure_gate(gate) => {
            return Ok(closing_project(project_id, meta).into_iter().collect());
        }
        _ => return Ok(Vec::new()),
    };
    sqlx::query_scalar(sql)
        .bind(tenant.as_uuid())
        .bind(subject)
        .fetch_all(&mut *conn)
        .await
}

/// Whether the account is the capability agent that the gate's own run, or a run on one of these
/// projects, executed as.
///
/// Every run on the project counts, also one that only judged: the record does not say what a run
/// was for. Its kind, process and inputs come from whoever started it, and no decision names the run
/// it was taken in. An agent judges from outside the project's runs, with its own account or in a
/// run on another project.
async fn is_run_agent_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Option<Uuid>,
    projects: &[Uuid],
    account: Uuid,
) -> Result<bool, sqlx::Error> {
    let agents: Vec<String> = sqlx::query_scalar(
        "SELECT key FROM capability_agent
          WHERE tenant_id = $1
            AND id IN (SELECT capability_agent_id FROM run
                        WHERE tenant_id = $1 AND (id = $2 OR project_id = ANY($3)))",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(projects)
    .fetch_all(&mut *conn)
    .await?;
    if agents.is_empty() {
        return Ok(false);
    }
    let subject = app_user_principal_tx(&mut *conn, account)
        .await?
        .and_then(|account| account.oidc_subject);
    Ok(subject.is_some_and(|subject| {
        agents
            .iter()
            .any(|agent| subject == crate::identity::agent_subject(tenant, agent))
    }))
}

/// Whether the account started this run, a run on one of these projects, or a run above one of
/// them, as far as the record says so. It keeps an agent from deciding and no person.
///
/// A run without a recorded starter is read beside the audit record: a call of this account that
/// succeeded in the transaction that made the run, which is what the equal `created_at` says. That
/// is an inference and not a record of who started it. It can only exclude too many, never let
/// somebody decide: another call of the tenant that began in the same microsecond counts as well.
/// A service's call counts for nobody.
/// `runs.start` names its run, so that call counts whoever created the run.
async fn is_run_starter_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Option<Uuid>,
    projects: &[Uuid],
    account: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "WITH RECURSIVE judged AS (
            SELECT id, parent_run_id, started_by, created_at FROM run
             WHERE tenant_id = $1 AND (id = $2 OR project_id = ANY($3))
             UNION
            SELECT above.id, above.parent_run_id, above.started_by, above.created_at
              FROM run above JOIN judged ON judged.parent_run_id = above.id
             WHERE above.tenant_id = $1)
         SELECT EXISTS (SELECT 1 FROM judged WHERE started_by = $4)
             OR EXISTS (
                SELECT 1 FROM judged
                  JOIN audit_event a ON a.tenant_id = $1 AND a.created_at = judged.created_at
                 WHERE judged.started_by IS NULL AND a.actor_id = $4
                   AND a.actor_kind <> 'service' AND a.status = 'ok')
             OR EXISTS (
                SELECT 1 FROM judged
                  JOIN audit_event a ON a.tenant_id = $1 AND a.resource_type = 'runs'
                   AND a.resource_id = judged.id
                 WHERE a.action = 'runs.start' AND a.actor_id = $4
                   AND a.actor_kind <> 'service' AND a.status = 'ok')",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(projects)
    .bind(account)
    .fetch_one(&mut *conn)
    .await
}

/// Who started a run that `runs.create`, `cards.assign` or the delivery admission made; `None` for
/// the system and for every other run.
///
/// This is the starter that a person's separation of duties reads. The starter of a run that a
/// process, a workflow or the GTM engine made is stored in the same column and only keeps an agent
/// from deciding ([`is_run_starter_tx`]). Those runs are told apart by what they are: a process, a
/// workflow, a run under another one or a GTM loop.
async fn created_run_starter_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    let starter: Option<Option<Uuid>> = sqlx::query_scalar(
        "SELECT started_by FROM run r
          WHERE r.tenant_id = $1 AND r.id = $2
            AND r.kind NOT IN ('process', 'workflow')
            AND r.process_id IS NULL AND r.workflow_id IS NULL AND r.parent_run_id IS NULL
            AND NOT EXISTS (SELECT 1 FROM gtm_run g
                             WHERE g.tenant_id = r.tenant_id AND g.run_id = r.id)",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(starter
        .flatten()
        .filter(|starter| !crate::run::is_system_starter(*starter)))
}

/// Whether the account made the start card of one of these projects. An archived card counts.
async fn made_a_start_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    projects: &[Uuid],
    account: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM card c
              JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
              JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
             WHERE c.tenant_id = $1 AND b.project_id = ANY($2) AND c.created_by = $3
               AND t.code = 'project_start_request_analysis')",
    )
    .bind(tenant.as_uuid())
    .bind(projects)
    .bind(account)
    .fetch_one(&mut *conn)
    .await
}

/// The tranche a review gate is about: the one its target names (`tranche/<id>/review`).
fn reviewed_tranche(meta: &Value) -> Option<Uuid> {
    let mut parts = meta.get("target")?.as_str()?.split('/');
    parts.find(|part| *part == "tranche")?;
    parts.next()?.parse().ok()
}

/// The review document a tranche's review gate names in the input of the call it authorises
/// (`meta.proposed_input.document_id`), or `None` when it names none of that tranche.
///
/// The document is a published, active `tranche-review` that no recorded review used. One in a
/// project belongs to the tranche's programme. A unit `tranche-<number>` says which tranche it
/// reviews; without one, a project of another tranche holds no review of this one.
async fn named_tranche_review_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    meta: &Value,
) -> Result<Option<Uuid>, sqlx::Error> {
    let Some(tranche) = reviewed_tranche(meta) else {
        return Ok(None);
    };
    let input = meta.get("proposed_input");
    let named = |name: &str| -> Option<Uuid> { input?.get(name)?.as_str()?.parse().ok() };
    let Some(document) = named("document_id") else {
        return Ok(None);
    };
    if input.is_some_and(|input| input.get("id").is_some()) && named("id") != Some(tranche) {
        return Ok(None);
    }
    sqlx::query_scalar(
        "SELECT d.id FROM document d
           JOIN programme_tranche t ON t.tenant_id = d.tenant_id AND t.id = $2
           LEFT JOIN project p ON p.tenant_id = d.tenant_id AND p.id = d.project_id
          WHERE d.tenant_id = $1 AND d.id = $3 AND d.category = 'tranche-review'
            AND d.status = 'active' AND d.published_at IS NOT NULL
            AND (d.project_id IS NULL OR p.programme_id = t.programme_id)
            AND NOT EXISTS (
                SELECT 1 FROM programme_tranche_review r
                 WHERE r.tenant_id = d.tenant_id AND r.document_id = d.id)
            AND CASE
                WHEN d.unit ~ '^tranche-[0-9]+$' THEN d.unit = 'tranche-' || t.number::text
                WHEN d.project_id IS NULL THEN true
                WHEN p.tranche_id IS NOT NULL THEN p.tranche_id = t.id
                WHEN p.meta->>'tranche' ~ '^[0-9]+$' THEN p.meta->>'tranche' = t.number::text
                ELSE true
                END",
    )
    .bind(tenant.as_uuid())
    .bind(tranche)
    .bind(document)
    .fetch_optional(&mut *conn)
    .await
}

/// The review a closing gate is judged on, as it is now: the document a tranche's review gate names
/// ([`named_tranche_review_tx`]), or the newest published closure review of the project it closes.
async fn judged_review_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Option<ClosureDocumentRef>, sqlx::Error> {
    let judged: Option<(String, Option<Uuid>, Value)> = sqlx::query_as(
        "SELECT gate, project_id, meta FROM approval WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((gate, project_id, meta)) = judged else {
        return Ok(None);
    };
    if gate == TRANCHE_REVIEW_GATE {
        return match named_tranche_review_tx(&mut *conn, tenant, &meta).await? {
            Some(document) => closure_document_ref_tx(&mut *conn, tenant, document).await,
            None => Ok(None),
        };
    }
    if !is_closure_gate(&gate) {
        return Ok(None);
    }
    match closing_project(project_id, &meta) {
        Some(project) => latest_closure_review_document_tx(&mut *conn, tenant, project).await,
        None => Ok(None),
    }
}

/// Whether a recorded tranche review has this document already, when an agent role's decision is
/// what the next review of it would rely on.
///
/// An agent's decision is about a document that no recorded review used, and two gates may name the
/// same one while that holds. The document row is locked until the caller's transaction ends, so of
/// two recordings at once the second sees the first one's review. `false`, without a lock, when no
/// agent role decided: a person's decision is not judged here.
///
/// The tranche after the reviewed one is locked first, as the recording of a review does before it
/// stores the document, so that every recording takes its locks in one order. The caller holds the
/// lock on the reviewed tranche.
pub async fn agent_review_document_used_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    tranche: Uuid,
    document: Uuid,
) -> Result<bool, sqlx::Error> {
    let by_an_agent: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM approval_decision
             WHERE tenant_id = $1 AND approval_id = $2 AND decision = 'approve'
               AND via -> 'agent_setting' IS NOT NULL)",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_one(&mut *conn)
    .await?;
    if !by_an_agent {
        return Ok(false);
    }
    sqlx::query(
        "SELECT successor.id FROM programme_tranche successor
           JOIN programme_tranche t
             ON t.tenant_id = successor.tenant_id AND t.programme_id = successor.programme_id
            AND successor.number = t.number + 1
          WHERE t.tenant_id = $1 AND t.id = $2
            FOR UPDATE OF successor",
    )
    .bind(tenant.as_uuid())
    .bind(tranche)
    .execute(&mut *conn)
    .await?;
    sqlx::query("SELECT id FROM document WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
        .bind(tenant.as_uuid())
        .bind(document)
        .execute(&mut *conn)
        .await?;
    sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM programme_tranche_review WHERE tenant_id = $1 AND document_id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(document)
    .fetch_one(&mut *conn)
    .await
}

/// Why an agent's decision on a closing gate is not about the review that is used now, or `None`
/// when it is.
///
/// A decision under the tenant's setting keeps the review it judged ([`REVIEW_DOCUMENT`]). `used` is
/// the document the caller relies on; without one it is the review the gate would be judged on now.
/// A person's decision names no such review and is not judged here.
pub async fn agent_review_changed_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    used: Option<Uuid>,
) -> Result<Option<String>, sqlx::Error> {
    let decisions: Vec<Value> = sqlx::query_scalar(
        "SELECT via FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2 AND decision = 'approve'
            AND via -> 'agent_setting' IS NOT NULL",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_all(&mut *conn)
    .await?;
    if decisions.is_empty() {
        return Ok(None);
    }
    let current = match used {
        Some(document) => closure_document_ref_tx(&mut *conn, tenant, document).await?,
        None => judged_review_tx(&mut *conn, tenant, approval_id).await?,
    };
    let current = current.map_or(Value::Null, |document| document.recorded());
    let changed = decisions
        .iter()
        .any(|via| via.get(REVIEW_DOCUMENT).unwrap_or(&Value::Null) != &current);
    Ok(changed.then(|| {
        format!(
            "approval {approval_id} was decided by an agent role on another review document, or on \
             another revision of it, than the one in use now; request a new decision"
        )
    }))
}

/// Everyone the record names as an author of these documents: who created them, and who wrote or
/// restored their text.
async fn document_authors_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    documents: &[Uuid],
) -> Result<Vec<Uuid>, sqlx::Error> {
    let authors: Vec<Option<Uuid>> = sqlx::query_scalar(
        "SELECT created_by FROM document WHERE tenant_id = $1 AND id = ANY($2)
          UNION
         SELECT author_id FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = ANY($2)
            AND label IN ('created', 'updated', 'restored')",
    )
    .bind(tenant.as_uuid())
    .bind(documents)
    .fetch_all(&mut *conn)
    .await?;
    Ok(authors.into_iter().flatten().collect())
}

/// Everyone the record names as a maker of these governed assets: the owner, and the authors of
/// its text (a status change is not authorship).
async fn asset_makers_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    assets: &[Uuid],
) -> Result<Vec<Uuid>, sqlx::Error> {
    let makers: Vec<Option<Uuid>> = sqlx::query_scalar(
        "SELECT owner_user_id FROM governed_asset WHERE tenant_id = $1 AND id = ANY($2)
          UNION
         SELECT author_id FROM revision
          WHERE tenant_id = $1 AND entity_type = 'governed_asset' AND entity_id = ANY($2)
            AND label IN ('created', 'updated')",
    )
    .bind(tenant.as_uuid())
    .bind(assets)
    .fetch_all(&mut *conn)
    .await?;
    Ok(makers.into_iter().flatten().collect())
}

/// Everyone the record names as a maker of the gate's own subject: the procedure, process, tool
/// draft, card, eval, charter, baseline, exception or development project it judges.
///
/// `None` for a gate that has no such subject; empty when the subject names nobody or is not
/// found.
async fn subject_makers_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    gate: &str,
    project_id: Option<Uuid>,
    meta: &Value,
) -> Result<Option<Vec<Uuid>>, sqlx::Error> {
    let named = |key: &str| -> Option<Uuid> { meta.get(key)?.as_str()?.parse().ok() };
    // A target is the subject's id, or a path that holds it (`card/<id>/archive`).
    let target = || -> Option<Uuid> {
        meta.get("target")?
            .as_str()?
            .split('/')
            .find_map(|part| part.parse().ok())
    };
    // The subject, the statement that reads who made it, and the one that reads the governed
    // asset it is, or was derived from.
    let (subject, people, assets): (Option<Uuid>, Option<&'static str>, Option<&'static str>) =
        match gate {
            "procedures.publish" => (
                target(),
                None,
                Some("SELECT source_asset_id FROM procedure WHERE tenant_id = $1 AND id = $2"),
            ),
            "processes.publish" => (
                target(),
                Some("SELECT owner_user_id FROM process WHERE tenant_id = $1 AND id = $2"),
                Some("SELECT source_asset_id FROM process WHERE tenant_id = $1 AND id = $2"),
            ),
            "tools.publish" => (
                named("draft_id").or_else(target),
                None,
                Some("SELECT id FROM governed_asset WHERE tenant_id = $1 AND id = $2"),
            ),
            "cards.archive" => (
                target(),
                Some(
                    "SELECT unnest(ARRAY[assignee_id, created_by]) FROM card
                      WHERE tenant_id = $1 AND id = $2",
                ),
                None,
            ),
            "evals.retire" => (
                target(),
                Some("SELECT created_by FROM eval WHERE tenant_id = $1 AND id = $2"),
                None,
            ),
            "compliance_exception" => (
                named("subject_id"),
                Some(
                    "SELECT unnest(ARRAY[requested_by, accepting_owner_user_id])
                       FROM compliance_exception WHERE tenant_id = $1 AND id = $2",
                ),
                None,
            ),
            "charter" => match named("charter_asset_id") {
                Some(asset) => (
                    Some(asset),
                    None,
                    Some("SELECT id FROM governed_asset WHERE tenant_id = $1 AND id = $2"),
                ),
                None => (
                    project_id,
                    None,
                    Some(
                        "SELECT id FROM governed_asset
                          WHERE tenant_id = $1 AND project_id = $2 AND kind = 'charter'",
                    ),
                ),
            },
            "baseline" => match named("baseline_id") {
                Some(baseline) => (
                    Some(baseline),
                    Some("SELECT taken_by FROM project_baseline WHERE tenant_id = $1 AND id = $2"),
                    None,
                ),
                None => (
                    project_id,
                    Some(
                        "SELECT taken_by FROM project_baseline
                          WHERE tenant_id = $1 AND project_id = $2",
                    ),
                    None,
                ),
            },
            // Who implements the project, and who recorded its branch and its pull request.
            development_gate::REVIEW_GATE | development_gate::MERGE_GATE => (
                named("development_project_id"),
                Some(
                    "SELECT implementer_id FROM development_project
                      WHERE tenant_id = $1 AND id = $2
                      UNION
                     SELECT recorded_by FROM development_step
                      WHERE tenant_id = $1 AND development_project_id = $2
                        AND step IN ('branch', 'pull_request')",
                ),
                None,
            ),
            _ => return Ok(None),
        };
    let Some(subject) = subject else {
        return Ok(Some(Vec::new()));
    };
    let mut makers: Vec<Uuid> = Vec::new();
    if let Some(sql) = people {
        let found: Vec<Option<Uuid>> = sqlx::query_scalar(sql)
            .bind(tenant.as_uuid())
            .bind(subject)
            .fetch_all(&mut *conn)
            .await?;
        makers.extend(found.into_iter().flatten());
    }
    if let Some(sql) = assets {
        let found: Vec<Option<Uuid>> = sqlx::query_scalar(sql)
            .bind(tenant.as_uuid())
            .bind(subject)
            .fetch_all(&mut *conn)
            .await?;
        let found: Vec<Uuid> = found.into_iter().flatten().collect();
        makers.extend(asset_makers_tx(&mut *conn, tenant, &found).await?);
    }
    Ok(Some(makers))
}

/// Whom the record names as the maker of the work a gate judges, seen from one account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RecordedMaker {
    /// This account.
    ThisAccount,
    /// Somebody else, and not this account.
    Another,
    /// Nobody, so the maker cannot be told from the decider.
    Nobody,
}

/// Whether the record names this account as a maker of the work the gate judges.
///
/// The makers it names are: who the gate's card, or its run's card, is assigned to and who created
/// it; the agent its run, or a run on a project it judges, executed as; who started a run on a
/// project it judges, or a run above one ([`is_run_starter_tx`]); who made the gate's own subject
/// ([`subject_makers_tx`]); on a tranche's review, who wrote the document the gate names; on a
/// gate that closes a project, who wrote a closure review of it, who owns the closure asset and who
/// its cards are assigned to; and on both of these, who made the start card of a project.
///
/// Every gate an agent role can get ([`approval_policy::AGENT_ROLE_GATES`]) closes work or has a
/// subject of its own, and a gate with a subject needs that subject's maker on the record. A closing
/// gate needs an author of the review it is judged on now ([`judged_review_tx`]) or somebody on a
/// card of the project it closes, besides who asked for it and who owns the closure asset: those two
/// open the gate, and say nothing about who made what it closes. Nor does a replaced review, a card
/// of another project, who made a start card, the agent a run executed as or who started one: they
/// only keep those accounts from deciding.
///
/// The requester and every maker the record names are refused. An account the record does not
/// name is not found here.
async fn recorded_maker_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    account: Uuid,
) -> Result<RecordedMaker, sqlx::Error> {
    #[derive(sqlx::FromRow)]
    struct Judged {
        gate: String,
        run_id: Option<Uuid>,
        project_id: Option<Uuid>,
        requested_by: Option<Uuid>,
        meta: Value,
    }
    let judged: Judged = sqlx::query_as(
        "SELECT gate, run_id, project_id, requested_by, meta
           FROM approval
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_one(&mut *conn)
    .await?;
    let of_the_card: Vec<(Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
        "SELECT unnest(ARRAY[c.assignee_id, c.created_by]), b.project_id
           FROM approval a
           LEFT JOIN run r ON r.tenant_id = a.tenant_id AND r.id = a.run_id
           JOIN card c ON c.tenant_id = a.tenant_id AND (c.id = a.card_id OR c.id = r.card_id)
           LEFT JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
          WHERE a.tenant_id = $1 AND a.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_all(&mut *conn)
    .await?;
    let of_the_card: Vec<(Uuid, Option<Uuid>)> = of_the_card
        .into_iter()
        .filter_map(|(maker, project)| Some((maker?, project)))
        .collect();
    let of_the_subject = if judged.gate == crate::coach::ASK_GATE {
        Some(
            of_the_card
                .iter()
                .map(|(maker, _)| *maker)
                .collect::<Vec<Uuid>>(),
        )
    } else {
        subject_makers_tx(
            &mut *conn,
            tenant,
            &judged.gate,
            judged.project_id,
            &judged.meta,
        )
        .await?
    };
    if of_the_card.iter().any(|(maker, _)| *maker == account)
        || of_the_subject
            .as_ref()
            .is_some_and(|makers| makers.contains(&account))
    {
        return Ok(RecordedMaker::ThisAccount);
    }
    let projects = judged_projects_tx(
        &mut *conn,
        tenant,
        &judged.gate,
        judged.project_id,
        &judged.meta,
    )
    .await?;
    if is_run_agent_tx(&mut *conn, tenant, judged.run_id, &projects, account).await?
        || is_run_starter_tx(&mut *conn, tenant, None, &projects, account).await?
        || (is_closure_gate(&judged.gate)
            && made_a_start_card_tx(&mut *conn, tenant, &projects, account).await?)
    {
        return Ok(RecordedMaker::ThisAccount);
    }
    if !is_closure_gate(&judged.gate) {
        return Ok(if of_the_subject.is_some_and(|makers| !makers.is_empty()) {
            RecordedMaker::Another
        } else {
            RecordedMaker::Nobody
        });
    }
    let asset_id: Option<Uuid> = judged
        .meta
        .get("closure_asset_id")
        .and_then(Value::as_str)
        .and_then(|id| id.parse().ok());
    let asset_owner: Option<Uuid> = sqlx::query_scalar::<_, Option<Uuid>>(
        "SELECT owner_user_id FROM governed_asset WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(asset_id)
    .fetch_optional(&mut *conn)
    .await?
    .flatten();
    let closes = closing_project(judged.project_id, &judged.meta);
    let assignees: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT c.assignee_id FROM card c
           JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
          WHERE c.tenant_id = $1 AND b.project_id = $2 AND c.assignee_id IS NOT NULL",
    )
    .bind(tenant.as_uuid())
    .bind(closes)
    .fetch_all(&mut *conn)
    .await?;
    let reviews: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM document
          WHERE tenant_id = $1 AND project_id = $2 AND category = 'closure-review'",
    )
    .bind(tenant.as_uuid())
    .bind(closes)
    .fetch_all(&mut *conn)
    .await?;
    let of_any_review = document_authors_tx(&mut *conn, tenant, &reviews).await?;
    let current: Vec<Uuid> = judged_review_tx(&mut *conn, tenant, approval_id)
        .await?
        .map(|review| review.id)
        .into_iter()
        .collect();
    let of_the_review = document_authors_tx(&mut *conn, tenant, &current).await?;
    if asset_owner == Some(account)
        || [&assignees, &of_any_review, &of_the_review]
            .iter()
            .any(|makers| makers.contains(&account))
    {
        return Ok(RecordedMaker::ThisAccount);
    }
    let opened_the_gate =
        |maker: Uuid| judged.requested_by == Some(maker) || asset_owner == Some(maker);
    let named = of_the_card
        .into_iter()
        .filter(|(_, project)| closes.is_some() && *project == closes)
        .map(|(maker, _)| maker)
        .chain(assignees)
        .chain(of_the_review)
        .any(|maker| !opened_the_gate(maker));
    Ok(if named {
        RecordedMaker::Another
    } else {
        RecordedMaker::Nobody
    })
}

/// Record one decision and apply it to the gate, in the caller's transaction.
///
/// Order is deliberate: lock the gate, count the approvals that came before, ask the domain
/// to apply the decision, and only then insert the decision (the unique index refuses a second
/// decision by the same approver) and resolve the gate. The count is read under the row lock,
/// so two concurrent decisions cannot both believe they are the second approval; and a gate
/// that refuses the decision writes no row at all.
pub async fn record_decision_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    decision: &Decision,
    eval_authorized: bool,
) -> Result<Approval, ApprovalStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM approval WHERE tenant_id = $1 AND id = $2 FOR UPDATE");
    let row: Option<ApprovalRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(approval_id)
        .fetch_optional(&mut *conn)
        .await?;
    let row = row.ok_or(ApprovalStoreError::NotFound)?;
    let card_id = row.card_id;
    // The close chain applies to a work-package card_done gate. A plain card type's card_done
    // Definition-of-Done gate keeps the single human approval it always had.
    let is_card_done_chain = row.gate == CARD_DONE_GATE
        && match card_id {
            Some(card_id) => {
                crate::work_package_spec::is_work_package_card_tx(&mut *conn, tenant, card_id)
                    .await?
            }
            None => false,
        };
    let required_row = u16::try_from(row.required_decisions).unwrap_or(1);
    let card_done_context = if is_card_done_chain {
        card_gate_context_tx(&mut *conn, tenant, approval_id).await?
    } else {
        None
    };
    // D77 (owner decision 2026-12-01): a tenant with exactly one active human member may record
    // self-approval on a governed gate, and that human may then decide it. The policy row names
    // the gate — the same key the project, development and publication gates already use. An
    // unreadable policy authorises nothing: §5.4's strict rule is the fallback, and the waiver
    // applies only to that human's own human decision.
    let sole_holder =
        match approval_policy::sole_holder_approver(&mut *conn, tenant, &row.gate).await {
            Ok(sole_holder) => sole_holder,
            Err(approval_policy::ApprovalPolicyStoreError::Database(error)) => {
                return Err(ApprovalStoreError::Database(error));
            }
            Err(_) => None,
        };
    let sole_holder_waiver = !is_card_done_chain
        && decision.decided_by_kind == DeciderKind::Human
        && sole_holder == Some(decision.approver_id);
    // The work package's close gate rejects its builder (the card's assignee or creator) even
    // when a human: the gate judges the work that principal built.
    if is_card_done_chain
        && let Some(context) = &card_done_context
        && (Some(decision.approver_id) == context.assignee_id
            || Some(decision.approver_id) == context.created_by)
    {
        return Err(ApprovalStoreError::CardDoneBuilderCannotDecide);
    }
    // A human holding a PM, developer, QA or other excluded work-package role may not decide
    // the close; the role comes from the authoritative position graph, not a name.
    if is_card_done_chain
        && decision.decided_by_kind == DeciderKind::Human
        && human_holds_excluded_role_tx(&mut *conn, tenant, decision.approver_id).await?
    {
        return Err(ApprovalStoreError::CardDoneRoleExcluded);
    }
    // conveyor#4717: the agent role the tenant gave this kind of gate to, when an agent decides
    // it: as an agent, or as a rule under its delegation. `None` for a person, and for an agent
    // without the setting: then the rules below are exactly those of a tenant that chose nothing.
    let by_an_agent = match decision.decided_by_kind {
        DeciderKind::Agent => true,
        DeciderKind::Rule => app_user_principal_tx(&mut *conn, decision.approver_id)
            .await?
            .is_some_and(|account| account.kind == "agent"),
        _ => false,
    };
    let agent_setting = if by_an_agent && !is_card_done_chain {
        approval_policy::agent_setting_for(&mut *conn, tenant, &row.gate).await?
    } else {
        None
    };
    // T6 (SPEC_V2 §5.4, §9.3) and T1 P1.3 / P4: a development project's implementing principal
    // can never decide the review, merge or deploy gate that judges its own work, and the
    // requester cannot decide the gate that judges their own work. This is the one writer every
    // decision path traverses, so the exclusion lives here rather than in a UI or in
    // `approvals.decide` alone. D77 admits exactly one exception: the sole human member of the
    // tenant, under a stored `self_approval = allowed` policy for this gate, deciding personally,
    // and never for the work-package close chain. The decision is the extracted pure kernel, the
    // implementer check comes first, and a refusal before the insert leaves no decision row and
    // keeps the gate pending for a different principal.
    let requested_by: Option<Uuid> =
        sqlx::query_scalar("SELECT requested_by FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(approval_id)
            .fetch_one(&mut *conn)
            .await?;
    let implementer =
        crate::development::implementer_for_approval_tx(&mut *conn, tenant, approval_id).await?;
    // The delivery gates (ADR 0043 / status overview 2026-12-27 C1) are run-scoped development
    // gates opened by the delivery executor, whose `requested_by` is its own agent actor. The
    // requester position of the proven kernel therefore never names the person who started the
    // run, so the run's starter is read here on the run's own record (`run.started_by`, written
    // by `runs.create` / `cards.assign`) and given the same requester position: the starter is
    // the real requester of the run. The waiver (D77) is the kernel's alone — no inline
    // condition outside `decide_separation`.
    //
    // Three stored states, none of which is refused silently:
    // - a person/agent principal: excluded through the requester position;
    // - `run::SYSTEM_STARTER`: the system itself started the run (`wip.pull`'s delivery
    //   admission) — no person to exclude, the existing rules apply;
    // - `NULL`: no starter recorded (a pre-0338 row or a path that named no actor) — not refused
    //   across the board, the existing rules apply.
    //
    // D77 (owner decision 2026-12-01) admits the sole human member of the tenant on the
    // development review/merge/deploy gate: the same `sole_holder_waiver` the implementer and
    // requester rules use (`decide_separation`), recorded in `via.sole_holder_waiver`. A
    // one-person tenant must still be able to decide a delivery gate on a run they started.
    //
    // conveyor#4717: an agent that decides under the tenant's setting is excluded as the starter
    // on every run, not only a development one, whichever action made the run, and as a maker the
    // record names. For everybody else the starter is the one of a run that `runs.create`,
    // `cards.assign` or the delivery admission made ([`created_run_starter_tx`]).
    // #4593: one coach ask carries every question about its card, so each asker is a requester.
    let requester_is_approver = requested_by == Some(decision.approver_id)
        || crate::coach::asked_by_tx(&mut *conn, tenant, approval_id, decision.approver_id).await?;
    let starter_is_approver = match row.run_id {
        Some(run_id) if agent_setting.is_some() => {
            is_run_starter_tx(&mut *conn, tenant, Some(run_id), &[], decision.approver_id).await?
        }
        Some(run_id) if row.kind == "development" => {
            created_run_starter_tx(&mut *conn, tenant, run_id).await? == Some(decision.approver_id)
        }
        _ => false,
    };
    let recorded_maker = if agent_setting.is_some() {
        Some(recorded_maker_tx(&mut *conn, tenant, approval_id, decision.approver_id).await?)
    } else {
        None
    };
    let maker_is_approver = implementer == Some(decision.approver_id)
        || recorded_maker == Some(RecordedMaker::ThisAccount);
    match decide_separation(
        maker_is_approver,
        requester_is_approver || starter_is_approver,
        decision.decided_by_kind == DeciderKind::Human,
        sole_holder_waiver,
    ) {
        Separation::Allowed => {}
        Separation::ImplementerCannotDecide => {
            return Err(ApprovalStoreError::ImplementerCannotDecide);
        }
        Separation::RequesterCannotDecide => {
            // The refusal is the requester's own unless only the run's starter triggered it;
            // then the caller names the starter, keeping the order implementer, requester,
            // starter.
            if !requester_is_approver && starter_is_approver {
                return Err(ApprovalStoreError::GateDeciderIsStarter);
            }
            return Err(ApprovalStoreError::Illegal(
                ApprovalError::RequesterCannotDecide,
            ));
        }
    }
    // A free-text question must be answered. `approvals.request` marks one with
    // `meta.requires_answer`; a decision that records no note answers nothing. This is the one
    // writer every decision path traverses, so no channel can lose the answer. A yes/no gate
    // does not set the marker and is unchanged.
    let requires_answer: bool = sqlx::query_scalar(
        "SELECT COALESCE(meta->>'requires_answer' = 'true', false)
           FROM approval WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_one(&mut *conn)
    .await?;
    if requires_answer && decision.note.trim().is_empty() {
        return Err(ApprovalStoreError::AnswerMissing);
    }
    // S21 step 5: an `executor` gate is a person's act (SPEC_V2 §7.1). Like the eval gate, the
    // refusal lives in the one writer every decision path traverses, so `approvals.decide`, MCP
    // and a connector reply cannot disagree. Unconditional: an L3 gate is not a tenant's to
    // declare non-governance.
    if row.kind == "executor" && decision.decided_by_kind != DeciderKind::Human {
        return Err(ApprovalStoreError::ExecutorGateHumanOnly);
    }
    // The gate's own state is the primary conflict: a resolved gate accepts no decision,
    // whoever asks. Checked before the card_done chain so an already-decided gate answers
    // "not pending" rather than a policy or chain refusal.
    let current_status = ApprovalStatus::from_str(&row.status)
        .map_err(|_| vocabulary("approval.status", row.status.clone()))?;
    if current_status != ApprovalStatus::Pending {
        return Err(ApprovalError::NotPending {
            status: current_status,
        }
        .into());
    }
    // conveyor#4717: an agent decides under the tenant's setting only when the record can tell it
    // from the maker. A gate whose record names nobody is a person's to decide. This is judged
    // once, on the record the decision was taken on: an assignee is cleared when a card is
    // released, so reading it again at use would undo a decision that was independent.
    if recorded_maker == Some(RecordedMaker::Nobody) {
        return Err(ApprovalStoreError::NoMakerRecorded {
            gate: row.gate.clone(),
        });
    }
    // On a development gate an agent approves only what the record shows to have passed all its
    // checks on exactly that commit. Rejecting needs no such proof.
    if agent_setting.is_some()
        && decision.kind == DecisionKind::Approve
        && development_gate::judges_development(&row.gate)
        && let Some(why) =
            development_gate::unproven_checks_tx(&mut *conn, tenant, approval_id).await?
    {
        return Err(ApprovalStoreError::ChecksNotProven {
            gate: row.gate.clone(),
            why,
        });
    }
    // The work-package close chain (owner decision 2026-12-15): BDD/Lean code -> laya gate
    // (accepted) -> at least one independent reviewer agent's approve -> a human approve.
    // Reviewer recommendations are recorded as agent decisions on this same gate and never
    // satisfy the human quorum; a human approval cannot override a laya refusal.
    let card_done_advisory = is_card_done_chain && decision.decided_by_kind == DeciderKind::Agent;
    if is_card_done_chain {
        let principal = app_user_principal_tx(&mut *conn, decision.approver_id)
            .await?
            .ok_or(ApprovalStoreError::CardDoneHumanRequired)?;
        match decision.decided_by_kind {
            DeciderKind::Human => {
                if !principal.active || principal.kind != "human" {
                    return Err(ApprovalStoreError::CardDoneHumanRequired);
                }
                if decision.kind.as_str() == "approve" {
                    let chain =
                        card_done_chain_tx(&mut *conn, tenant, card_id, approval_id, required_row)
                            .await?;
                    if chain.laya != LayaGate::Accepted {
                        return Err(ApprovalStoreError::CardDoneLayaNotAccepted {
                            outcome: chain.laya.label(),
                        });
                    }
                    if !chain.reviewer_approved {
                        return Err(ApprovalStoreError::CardDoneReviewerRequired);
                    }
                }
            }
            DeciderKind::Agent => {
                if !agent_is_independent_reviewer_tx(
                    &mut *conn,
                    tenant,
                    card_id,
                    &principal,
                    decision.approver_id,
                )
                .await?
                {
                    return Err(ApprovalStoreError::CardDoneReviewerNotIndependent);
                }
                let laya = match card_id {
                    Some(card_id) => {
                        laya_gate_for_card_tx(&mut *conn, tenant, card_id, approval_id).await?
                    }
                    None => LayaGate::Missing,
                };
                if laya != LayaGate::Accepted {
                    return Err(ApprovalStoreError::CardDoneLayaNotAccepted {
                        outcome: laya.label(),
                    });
                }
            }
            _ => {
                return Err(ApprovalStoreError::HumanOnlyGate {
                    gate: row.gate.clone(),
                });
            }
        }
    }
    // A decision counts as a person's only when the account is registered as a person, however it
    // signed in. An agent's decision needs its delegation; it is refused here, not relabelled.
    if decision.decided_by_kind == DeciderKind::Human
        && !account_is_person_tx(&mut *conn, decision.approver_id).await?
    {
        return Err(ApprovalStoreError::HumanOnlyGate {
            gate: row.gate.clone(),
        });
    }
    // The gate's state was checked above; a decision on a non-pending gate was refused as
    // `NotPending` before the chain so an already-decided gate has nothing to fix.
    let prior: i64 = if is_card_done_chain {
        sqlx::query_scalar(
            "SELECT count(*) FROM approval_decision
              WHERE tenant_id = $1 AND approval_id = $2 AND decision = 'approve'
                AND decided_by_kind = 'human'",
        )
        .bind(tenant.as_uuid())
        .bind(approval_id)
        .fetch_one(&mut *conn)
        .await?
    } else {
        sqlx::query_scalar(
            "SELECT count(*) FROM approval_decision
              WHERE tenant_id = $1 AND approval_id = $2 AND decision = 'approve'",
        )
        .bind(tenant.as_uuid())
        .bind(approval_id)
        .fetch_one(&mut *conn)
        .await?
    };
    let prior = u16::try_from(prior).unwrap_or(u16::MAX);
    let gate = row.gate.clone();
    // conveyor#4616: by default a person decides a closure, approving or not. A delegation admits
    // no other decider, and a policy row only as the tenant's setting that gives this gate to an
    // agent role (conveyor#4717): `agent_setting`, read by its one reader above. The approval is
    // judged by the same setting again when it is used (`approval_counts_tx`).
    //
    // A development project's gates follow the same rule. The one thing they have beside it is a
    // rule's decision on the merge gate that names no delegation: the tenant's policy row decides
    // on that below, and the earned auto-merge policy records its own decision.
    let by_the_merge_policy = gate == development_gate::MERGE_GATE
        && decision.decided_by_kind == DeciderKind::Rule
        && !decision
            .via
            .as_ref()
            .is_some_and(|via| via.get("delegation_ref").is_some());
    if (is_closure_gate(&gate)
        || (development_gate::judges_development(&gate) && !by_the_merge_policy))
        && decision.decided_by_kind != DeciderKind::Human
        && agent_setting.is_none()
    {
        return Err(ApprovalStoreError::HumanOnlyGate { gate });
    }
    // M8 (#2779 P3): the strategy claim and brand-identity gates are person-only, unconditionally.
    // A policy row or a delegation authorisation never admits a machine decision on either gate.
    // D8 (conveyor#3326): a repository gate-set change is a governance change with its own
    // approver set, so a machine principal or job binding can never decide it either.
    // R2/R3 of the research capability (conveyor#3423): protocol lock, observation/claim
    // acceptance and supersession, screening completion, output publish and sign-off are
    // person-only acts too — a machine proposes, a person accepts.
    // #4593: an ask about money, deletion, publishing or outside contact is the owner's;
    // conveyor#4717: payments, erasing for good, the autonomy setting itself and what becomes
    // visible outside join them. The one list is `approval_policy::always_person`.
    if approval_policy::always_person(&gate) && decision.decided_by_kind != DeciderKind::Human {
        return Err(ApprovalStoreError::HumanOnlyGate { gate: gate.clone() });
    }
    let approval = row.into_approval(prior)?;
    let required = approval.required_decisions;
    let next = if card_done_advisory {
        // A reviewer agent's decision (approve or reject) is advisory: it never advances the
        // human quorum or resolves the gate. Its row is recorded beside the human decisions.
        let mut pending = approval.clone();
        pending.version = pending.version.next();
        pending
    } else {
        approval.decide(decision.clone(), required)?
    };
    // SPEC_V2 §5.4: a human approver is the DEFAULT for every gate, not only an eval gate. A
    // tenant may authorise a non-human approver (job/agent/service/rule) only for a gate it
    // explicitly declares non-governance — by naming that approver kind in its gate-policy row.
    // This check lives HERE, the one writer every decision path traverses, so `approvals.decide`,
    // `eval_signoffs.decide`, MCP `tasks/update` and a connector reply cannot disagree. An
    // absent, unreadable or corrupt policy row all keep the refusal.
    //
    // A decision that NAMES a published owner delegation is the tenant's explicit authorisation
    // for a `rule` act (§5.4: "a gate that requires a person accepts it only by naming its
    // delegation"). The actions layer validates the reference before recording it in `via`; the
    // one writer re-checks the document here, so no other path can forge the reference. This is
    // the operating model the programme records under: `approval_policies.set` is a destructive
    // action's policy, and a charter/baseline/change gate has no such action to declare. A
    // closure was settled above: a delegation alone does not carry it.
    if decision.decided_by_kind != DeciderKind::Human && !is_card_done_chain {
        let delegated = match decision
            .via
            .as_ref()
            .and_then(|via| via.get("delegation_ref"))
            .and_then(Value::as_str)
        {
            Some(text) => match Uuid::parse_str(text) {
                Ok(reference) => sqlx::query_scalar::<_, i32>(
                    "SELECT 1 FROM document
                          WHERE tenant_id = $1 AND id = $2
                            AND status = 'active' AND published_at IS NOT NULL
                            AND category = 'decision'",
                )
                .bind(tenant.as_uuid())
                .bind(reference)
                .fetch_optional(&mut *conn)
                .await?
                .is_some(),
                Err(_) => false,
            },
            None => false,
        };
        let allowed = delegated
            || match approval_policy::allows_approver_kind(
                &mut *conn,
                tenant,
                &gate,
                decision.decided_by_kind,
            )
            .await
            {
                Ok(allowed) => allowed,
                Err(approval_policy::ApprovalPolicyStoreError::Database(error)) => {
                    return Err(error.into());
                }
                Err(_) => false,
            };
        if !allowed {
            return Err(ApprovalStoreError::HumanOnlyGate { gate: gate.clone() });
        }
    }
    // An eval sign-off additionally needs the caller to hold `evals:approve` (S06d / W1). The
    // eval gate's human-only rule is the general rule above, not a special case. `eval_id` is
    // not in `COLUMNS`; it is read under the same row lock.
    let eval_gate: Option<Uuid> =
        sqlx::query_scalar("SELECT eval_id FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(approval_id)
            .fetch_one(&mut *conn)
            .await?;
    if eval_gate.is_some() && !eval_authorized {
        return Err(ApprovalStoreError::EvalScopeRequired);
    }

    // The recorded override: under D77 the decision says, on the row itself, that the usual
    // exclusion did not apply. `via` is the decision's own surface document; the marker is added
    // beside it and nothing is invented for a decision that did not need the waiver.
    //
    // `agent_role`, `agent_setting` and `review_document` are the writer's alone: the role an agent
    // judged as under the tenant's setting, that setting as it was read above, and on a closing gate
    // the review it judged. A reader counts the decision by the role, a later change overwrites the
    // setting, and the close compares the review; what a caller supplied is dropped.
    let mut decision_via = decision.via.clone();
    if let Some(Value::Object(map)) = decision_via.as_mut() {
        map.remove(AGENT_ROLE);
        map.remove(AGENT_SETTING);
        map.remove(REVIEW_DOCUMENT);
    }
    let mut recorded: Vec<(&str, Value)> = Vec::new();
    if sole_holder_waiver {
        recorded.push(("sole_holder_waiver", Value::Bool(true)));
    }
    if let Some(setting) = &agent_setting {
        recorded.push((AGENT_ROLE, Value::from(setting.role.as_str())));
        recorded.push((AGENT_SETTING, setting.recorded(&gate)));
        if is_closure_gate(&gate) {
            let review = judged_review_tx(&mut *conn, tenant, approval_id).await?;
            let review = review.map_or(Value::Null, |review| review.recorded());
            recorded.push((REVIEW_DOCUMENT, review));
        }
    }
    for (name, value) in recorded {
        let mut map = match decision_via.take() {
            Some(Value::Object(map)) => map,
            _ => serde_json::Map::new(),
        };
        map.insert(name.to_owned(), value);
        decision_via = Some(Value::Object(map));
    }
    sqlx::query(
        "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision, note,
                                        item_decisions, decided_by_kind, via)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .bind(decision.approver_id)
    .bind(decision.kind.as_str())
    .bind(&decision.note)
    .bind(&decision.item_decisions)
    .bind(decider_kind(decision.decided_by_kind))
    .bind(&decision_via)
    .execute(&mut *conn)
    .await
    .map_err(|error| {
        if is_unique_violation(&error) {
            ApprovalStoreError::AlreadyDecided
        } else {
            ApprovalStoreError::Database(error)
        }
    })?;

    let sql = format!(
        "UPDATE approval
            SET status = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'pending'
         RETURNING {COLUMNS}"
    );
    let row: Option<ApprovalRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(approval_id)
        .bind(next.status.as_str())
        .fetch_optional(&mut *conn)
        .await?;
    let row = row.ok_or(ApprovalStoreError::NotFound)?;
    // `approvals` on the returned value counts this decision; the row's stored count does not
    // exist — it is derived from `approval_decision`, which is why it is passed here.
    row.into_approval(next.approvals)
}

/// One seat's row in a meeting resolution. The participant is exactly one of a human or a job
/// binding, matching the `approval_decision` extension (0065_meetings.sql).
pub struct MeetingDecisionRow<'a> {
    /// `app_user.id` for a human seat; `None` for a job seat.
    pub approver_id: Option<Uuid>,
    /// `job_binding.id` for a job seat; `None` for a human seat.
    pub job_binding_id: Option<Uuid>,
    /// `human | job`, matching the row's CHECK.
    pub participant_kind: &'a str,
    /// `approve | reject`.
    pub decision: &'a str,
    pub note: &'a str,
    /// `{"surface":"meeting","channel":"web|telegram|mcp","meeting_id":"…"}`.
    pub via: &'a Value,
    /// `human | agent` — a job seat's decision is agent-kind.
    pub decided_by_kind: &'a str,
}

/// Record a meeting's whole seat set and set the gate's status once.
///
/// This is deliberately not a loop over [`record_decision_tx`]: that path applies the
/// single-decider rule (a reject resolves immediately; a decision after resolution is refused),
/// while a meeting's rule is the forum's — a majority may approve with a recorded dissent. The
/// insert still honours `(approval_id, participant)` uniqueness, so a seat that already decided
/// keeps its row (the first decision wins). The caller checks the gate's policy floors (required
/// decisions, distinct approvers, evidence, P4) under this row lock before calling.
pub async fn record_meeting_decisions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    rows: &[MeetingDecisionRow<'_>],
    approved: bool,
) -> Result<Approval, ApprovalStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM approval WHERE tenant_id = $1 AND id = $2 FOR UPDATE");
    let row: Option<ApprovalRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(approval_id)
        .fetch_optional(&mut *conn)
        .await?;
    let row = row.ok_or(ApprovalStoreError::NotFound)?;
    if row.status != "pending" {
        return Err(ApprovalStoreError::AlreadyDecided);
    }
    if row.gate == CARD_DONE_GATE
        && let Some(card_id) = row.card_id
        && crate::work_package_spec::is_work_package_card_tx(&mut *conn, tenant, card_id).await?
    {
        return Err(ApprovalStoreError::WorkPackageGateMeetingUnsupported);
    }
    // A development gate (the delivery executor's run-scoped review/merge gate or a
    // project-scoped gate, no run) is decided only through `approvals.decide`: a meeting may not
    // resolve it at all, like the work-package card_done gate above. Excluding the starter and
    // the implementer seat-by-seat is not a separation — the whole meeting door is closed and
    // `approvals.decide` is the only one.
    if row.kind == "development" {
        return Err(ApprovalStoreError::DevelopmentGateMeetingUnsupported);
    }
    // #4593: who may answer a question of the coach is checked in `approvals.decide`.
    if crate::coach::is_ask_gate(&row.gate) {
        return Err(ApprovalStoreError::CoachAskMeetingUnsupported);
    }
    // A seat recorded as a human's decision must be a person's account (account kind and the
    // agent-operated registration, not the label alone). A closing gate and an always-a-person
    // gate take no other seat.
    let persons_only = is_closure_gate(&row.gate) || approval_policy::always_person(&row.gate);
    for seat in rows {
        if seat.decided_by_kind != "human" {
            if persons_only {
                return Err(ApprovalStoreError::HumanOnlyGate { gate: row.gate });
            }
            continue;
        }
        let person = match seat.approver_id {
            Some(approver_id) => account_is_person_tx(&mut *conn, approver_id).await?,
            None => false,
        };
        if !person {
            return Err(ApprovalStoreError::HumanOnlyGate { gate: row.gate });
        }
    }
    for seat in rows {
        sqlx::query(
            "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, job_binding_id,
                                            participant_kind, decision, note, decided_by_kind, via)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
             ON CONFLICT DO NOTHING",
        )
        .bind(tenant.as_uuid())
        .bind(approval_id)
        .bind(seat.approver_id)
        .bind(seat.job_binding_id)
        .bind(seat.participant_kind)
        .bind(seat.decision)
        .bind(seat.note)
        .bind(seat.decided_by_kind)
        .bind(seat.via)
        .execute(&mut *conn)
        .await?;
    }
    let approvals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2 AND decision = 'approve'",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_one(&mut *conn)
    .await?;
    let approvals = u16::try_from(approvals).unwrap_or(u16::MAX);
    let status = if approved { "approved" } else { "rejected" };
    let sql = format!(
        "UPDATE approval
            SET status = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'pending'
         RETURNING {COLUMNS}"
    );
    let row: Option<ApprovalRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(approval_id)
        .bind(status)
        .fetch_optional(&mut *conn)
        .await?;
    let row = row.ok_or(ApprovalStoreError::AlreadyDecided)?;
    row.into_approval(approvals)
}

fn decider_kind(kind: DeciderKind) -> &'static str {
    kind.as_str()
}

/// Whether `approver` already decided this gate.
///
/// `tasks/update` (S06c) makes a repeated answer a replay instead of a `409`: the
/// `(approval_id, approver_id)` unique index is the real idempotency guard, and this read lets
/// the caller recognise the case the index would refuse.
pub async fn decision_by_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    approver_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM approval_decision
                         WHERE tenant_id = $1 AND approval_id = $2 AND approver_id = $3)",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .bind(approver_id)
    .fetch_one(&mut *conn)
    .await
}

/// The approver whose decision resolved the gate, if it was approved.
///
/// A gate under a quorum has several approving decisions; the review records the first one
/// (the decision that met the quorum) as the reviewer. The row is immutable, so this is a fact,
/// never a projection that can drift from the write.
pub async fn deciding_approver_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT approver_id FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2 AND decision = 'approve'
            AND approver_id IS NOT NULL
          ORDER BY created_at ASC, approver_id ASC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await
}

/// Resolve every pending gate whose `expires_at` has passed. Returns the number resolved.
///
/// The sweep is a job (`approval.expire`), not a timer (data-arch §3.3). A gate without an
/// expiry is never touched. The deadline is compared with SQL `now()`: a caller-supplied
/// Rust clock would let a skewed process expire a gate early or late (data-arch §8 trap 6).
pub async fn expire_due_tx(conn: &mut PgConnection, tenant: TenantId) -> Result<u64, sqlx::Error> {
    let rows = sqlx::query(
        "UPDATE approval
            SET status = 'expired', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND status = 'pending'
            AND expires_at IS NOT NULL AND expires_at <= now()",
    )
    .bind(tenant.as_uuid())
    .execute(&mut *conn)
    .await?
    .rows_affected();
    Ok(rows)
}

/// Resolve every pending gate whose `expires_at` has passed, returning the ids the caller
/// must announce.
///
/// [`expire_due_tx`] answers "how many"; the `approval.expire` job needs "which" — one
/// `approval.expired` event per gate and, when the gate's run is still `waiting_approval`, a
/// `run.cancelled` after it. Both are the same status-guarded write, so this is the
/// id-returning twin rather than a second sweep with a subtly different predicate.
///
/// `run_id` is `None` for a card-level gate; the caller must not invent a run for it. `card_id`
/// is `None` for a project-scoped gate, which has no card a coach interruption could attach to.
pub async fn expire_due_ids_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<(Uuid, Option<Uuid>, Option<Uuid>)>, sqlx::Error> {
    sqlx::query_as(
        "UPDATE approval
            SET status = 'expired', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND status = 'pending'
            AND expires_at IS NOT NULL AND expires_at <= now()
        RETURNING id, run_id, card_id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await
}

// ── the gate vocabulary (P8) ────────────────────────────────────────────────────────────

/// One row of the global `gate_kind` vocabulary.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct GateKindRecord {
    /// The gate key every `approval.gate` names.
    pub key: String,
    /// `team | programme_increment | portfolio | other`.
    pub boundary: String,
    /// How many approving decisions the gate needs.
    pub required_decisions: i32,
    /// What the gate decides; empty when absent.
    pub description: String,
    /// When the kind was registered (seeded, backfilled or auto-registered).
    pub created_at: DateTime<Utc>,
}

/// The whole gate vocabulary, ordered by boundary then key.
///
/// The table is global reference data (no tenant_id, no RLS), so this read takes no tenant; the
/// caller still runs inside its tenant-scoped transaction.
pub async fn list_gate_kinds_tx(
    conn: &mut PgConnection,
) -> Result<Vec<GateKindRecord>, sqlx::Error> {
    sqlx::query_as(
        "SELECT key, boundary, required_decisions, description, created_at
           FROM gate_kind
          ORDER BY boundary, key",
    )
    .fetch_all(&mut *conn)
    .await
}
