#![forbid(unsafe_code)]
//! The dependency-free leaf the Rust→Lean extractor reads (Charon/Aeneas).
//!
//! [`Step::requires`] is the decision function: every step names its predecessors, and closure
//! requires the full ordered set. It is pure and has no dependencies, so the extractor can
//! translate it without pulling in `serde`, `thiserror` or any IO type.

use std::fmt;
use std::str::FromStr;

/// One step of the delivery path, in order (§9.1 3–8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Step {
    /// The lane branch.
    Branch,
    /// The pull request.
    PullRequest,
    /// The CI run's verdict.
    Ci,
    /// The merge commit.
    Merge,
    /// The rollback plan, recorded before the deploy.
    RollbackPlan,
    /// The deployed image digest.
    Deploy,
    /// The live check at the deployed digest.
    LiveVerify,
    /// An exercised rollback: the prior digest serves again.
    RollbackExercise,
}

impl Step {
    /// Every step, in delivery order.
    pub const ALL: [Step; 8] = [
        Step::Branch,
        Step::PullRequest,
        Step::Ci,
        Step::Merge,
        Step::RollbackPlan,
        Step::Deploy,
        Step::LiveVerify,
        Step::RollbackExercise,
    ];

    /// The steps closure requires. An exercised rollback is evidence the closure carries when
    /// it exists; it is not a precondition of an ordinary landing.
    pub const REQUIRED_FOR_CLOSURE: [Step; 7] = [
        Step::Branch,
        Step::PullRequest,
        Step::Ci,
        Step::Merge,
        Step::RollbackPlan,
        Step::Deploy,
        Step::LiveVerify,
    ];

    /// The stored and wire spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Branch => "branch",
            Self::PullRequest => "pull_request",
            Self::Ci => "ci",
            Self::Merge => "merge",
            Self::RollbackPlan => "rollback_plan",
            Self::Deploy => "deploy",
            Self::LiveVerify => "live_verify",
            Self::RollbackExercise => "rollback_exercise",
        }
    }

    /// The steps that must already be recorded before this one. §9.1's order, with the rollback
    /// plan before the deploy and the live check after it.
    pub fn requires(self) -> &'static [Step] {
        match self {
            Self::Branch => &[],
            Self::PullRequest => &[Self::Branch],
            Self::Ci => &[Self::PullRequest],
            Self::Merge => &[Self::Ci],
            Self::RollbackPlan => &[Self::Merge],
            Self::Deploy => &[Self::Merge, Self::RollbackPlan],
            Self::LiveVerify => &[Self::Deploy],
            Self::RollbackExercise => &[Self::Deploy],
        }
    }
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why a string is not a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepError;

impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown development step")
    }
}

impl std::error::Error for StepError {}

impl FromStr for Step {
    type Err = StepError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Step::ALL
            .into_iter()
            .find(|step| step.as_str() == raw)
            .ok_or(StepError)
    }
}

// ── the run lifecycle (data-arch §3.2) ──────────────────────────────────────────────────

/// The six run statuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum RunStatus {
    /// Accepted, not started.
    Queued,
    /// Executing.
    Running,
    /// Blocked on an approval gate.
    WaitingApproval,
    /// Finished successfully; terminal.
    Succeeded,
    /// Finished with an error; terminal.
    Failed,
    /// Withdrawn before finishing; terminal.
    Cancelled,
}

impl RunStatus {
    /// Every status.
    pub const ALL: [RunStatus; 6] = [
        RunStatus::Queued,
        RunStatus::Running,
        RunStatus::WaitingApproval,
        RunStatus::Succeeded,
        RunStatus::Failed,
        RunStatus::Cancelled,
    ];

    /// The terminal statuses. A run that holds one accepts no transition.
    pub const TERMINAL: [RunStatus; 3] = [
        RunStatus::Succeeded,
        RunStatus::Failed,
        RunStatus::Cancelled,
    ];

    /// The stored `run.status`.
    pub fn as_str(self) -> &'static str {
        match self {
            RunStatus::Queued => "queued",
            RunStatus::Running => "running",
            RunStatus::WaitingApproval => "waiting_approval",
            RunStatus::Succeeded => "succeeded",
            RunStatus::Failed => "failed",
            RunStatus::Cancelled => "cancelled",
        }
    }

    /// True for `succeeded | failed | cancelled`.
    ///
    /// An explicit match, not `TERMINAL.contains(..)`: the extractor maps this to a finite
    /// case split, while a generic slice membership would not be modelled.
    pub fn is_terminal(self) -> bool {
        match self {
            RunStatus::Succeeded | RunStatus::Failed | RunStatus::Cancelled => true,
            RunStatus::Queued | RunStatus::Running | RunStatus::WaitingApproval => false,
        }
    }

    /// The documented transition table (data-arch §3.2).
    ///
    /// An explicit match over the ordered pair, so the extraction is a finite case split
    /// rather than a `matches!` over a tuple the translator would have to reason about.
    // The explicit match is deliberate: the Aeneas translation is a finite case split, and that
    // is what makes the statement provable. Clippy's `matches!` advice is declined locally.
    #[allow(clippy::match_like_matches_macro)]
    pub fn may_transition_to(self, to: RunStatus) -> bool {
        match (self, to) {
            (RunStatus::Queued, RunStatus::Running)
            | (RunStatus::Queued, RunStatus::Cancelled)
            | (RunStatus::Running, RunStatus::WaitingApproval)
            | (RunStatus::Running, RunStatus::Succeeded)
            | (RunStatus::Running, RunStatus::Failed)
            | (RunStatus::Running, RunStatus::Cancelled)
            | (RunStatus::WaitingApproval, RunStatus::Running)
            | (RunStatus::WaitingApproval, RunStatus::Cancelled) => true,
            _ => false,
        }
    }
}

impl fmt::Display for RunStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why a string is not a run status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunStatusError(pub String);

impl fmt::Display for RunStatusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown run status {:?}", self.0)
    }
}

impl std::error::Error for RunStatusError {}

impl FromStr for RunStatus {
    type Err = RunStatusError;
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        RunStatus::ALL
            .into_iter()
            .find(|status| status.as_str() == raw)
            .ok_or_else(|| RunStatusError(raw.to_owned()))
    }
}

// ── the approval gate's vocabulary and pure decision ────────────────────────────────────

/// The five approval statuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ApprovalStatus {
    /// Awaiting decisions.
    Pending,
    /// The quorum was reached.
    Approved,
    /// Any reject resolves the gate.
    Rejected,
    /// The expiry job ran at `expires_at`.
    Expired,
    /// Withdrawn by `runs.cancel`; it will never be answered.
    Voided,
}

impl ApprovalStatus {
    /// Every status.
    pub const ALL: [ApprovalStatus; 5] = [
        ApprovalStatus::Pending,
        ApprovalStatus::Approved,
        ApprovalStatus::Rejected,
        ApprovalStatus::Expired,
        ApprovalStatus::Voided,
    ];

    /// The stored `approval.status`.
    pub fn as_str(self) -> &'static str {
        match self {
            ApprovalStatus::Pending => "pending",
            ApprovalStatus::Approved => "approved",
            ApprovalStatus::Rejected => "rejected",
            ApprovalStatus::Expired => "expired",
            ApprovalStatus::Voided => "voided",
        }
    }

    /// True unless the gate is still awaiting decisions.
    pub fn is_resolved(self) -> bool {
        self != ApprovalStatus::Pending
    }
}

impl fmt::Display for ApprovalStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why a string is not an approval status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApprovalStatusError(pub String);

impl fmt::Display for ApprovalStatusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown approval status {:?}", self.0)
    }
}

impl std::error::Error for ApprovalStatusError {}

impl FromStr for ApprovalStatus {
    type Err = ApprovalStatusError;
    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        ApprovalStatus::ALL
            .into_iter()
            .find(|status| status.as_str() == raw)
            .ok_or_else(|| ApprovalStatusError(raw.to_owned()))
    }
}

/// What one approver decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum DecisionKind {
    /// One step towards the quorum.
    Approve,
    /// Resolves the gate immediately.
    Reject,
    /// Sends the gated work back: a process gate records its step for a retry. It resolves the
    /// gate like a rejection, but the step re-runs rather than closing the run (#2181 P1).
    Rework,
    /// The decision is taken under a published decision document (`delegation_ref`): recorded
    /// as a rule acting under that document and counted towards the quorum like an approval
    /// (#2181 P2).
    Delegate,
}

impl DecisionKind {
    /// Every kind — the server's decision vocabulary (`allowed_decisions` is checked against it).
    pub const ALL: [DecisionKind; 4] = [
        DecisionKind::Approve,
        DecisionKind::Reject,
        DecisionKind::Rework,
        DecisionKind::Delegate,
    ];

    /// The decision's the server offers and accepts — the `as_str` set.
    pub fn as_str(self) -> &'static str {
        match self {
            DecisionKind::Approve => "approve",
            DecisionKind::Reject => "reject",
            DecisionKind::Rework => "rework",
            DecisionKind::Delegate => "delegate",
        }
    }

    /// The value stored in `approval_decision.decision`.
    ///
    /// The column's CHECK (`0002_domain.sql`) admits only the two quorum values and this unit
    /// carries no migration: a rework is the rejection it resolves to and a delegate is the
    /// approval it counts towards. The offered kind stays on the row in `via.decision`.
    pub fn stored(self) -> DecisionKind {
        match self {
            DecisionKind::Rework => DecisionKind::Reject,
            DecisionKind::Delegate => DecisionKind::Approve,
            other => other,
        }
    }
}

impl fmt::Display for DecisionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why the pure decision function refuses to record a decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecideRefusal {
    /// Only a pending gate accepts a decision.
    NotPending,
    /// A quorum of zero is not a gate.
    InvalidRequirement,
}

/// Record one decision against a gate, purely.
///
/// A reject or rework resolves the gate immediately, leaving the tally unchanged. An approve
/// or delegate advances the tally by one (`saturating_add`, so a gate at the maximum stays
/// there) and resolves the gate exactly when the new tally reaches `required`. A non-pending
/// gate, and a `required` of zero, are refused before anything changes.
///
/// The caller (`Approval::decide`) owns the version bump and maps [`DecideRefusal`] onto its
/// typed error; this function is the whole decision and nothing else, so it can be extracted.
pub fn decide(
    status: ApprovalStatus,
    kind: DecisionKind,
    approvals: u16,
    required: u16,
) -> Result<(ApprovalStatus, u16), DecideRefusal> {
    // An explicit match, not `status != Pending`: the extractor then needs no derived
    // `PartialEq` on a user enum, only a discriminant case split.
    match status {
        ApprovalStatus::Pending => {}
        _ => return Err(DecideRefusal::NotPending),
    }
    if required == 0 {
        return Err(DecideRefusal::InvalidRequirement);
    }
    match kind {
        DecisionKind::Reject | DecisionKind::Rework => Ok((ApprovalStatus::Rejected, approvals)),
        DecisionKind::Approve | DecisionKind::Delegate => {
            let approvals = approvals.saturating_add(1);
            if approvals >= required {
                Ok((ApprovalStatus::Approved, approvals))
            } else {
                Ok((ApprovalStatus::Pending, approvals))
            }
        }
    }
}

// ── the applied-version tolerance (issue #669) ─────────────────────────────────────────

/// One case a migration ledger can present to a running binary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppliedVersionCase {
    /// `_sqlx_migrations` carries a version this binary does not embed — a newer release
    /// applied it after this binary was built.
    NewerThanEmbedded,
    /// A migration this binary *does* embed has a different checksum in the ledger: an applied
    /// migration was edited after it ran.
    EmbeddedChecksumChanged,
}

/// Whether the runtime migrator tolerates `case`.
///
/// Every variant is decided explicitly and the default is refusal: an added case must add its
/// arm here before it can be tolerated. `APPLIED_VERSION_RULES` in `conveyor-domain` carries
/// the reasons and a test asserts its `tolerated` column equals this function.
#[must_use]
pub fn tolerated(case: AppliedVersionCase) -> bool {
    match case {
        AppliedVersionCase::NewerThanEmbedded => true,
        AppliedVersionCase::EmbeddedChecksumChanged => false,
    }
}
