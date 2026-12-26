#![forbid(unsafe_code)]
//! The dependency-free leaf the Rust→Lean extractor reads (Charon/Aeneas).
//!
//! [`Step::requires`] is the decision function: every step names its predecessors, and closure
//! requires the full ordered set. It is pure and has no dependencies, so the extractor can
//! translate it without pulling in `serde`, `thiserror` or any IO type.

use std::fmt;
use std::str::FromStr;

/// The approval decision-separation leaf (`approvals.decide`, AS-08 `svc-08.2`, #2912).
pub mod approval;

/// The board move decision leaf (`cards.move`, AS-10 `svc-10.2`, #2665).
pub mod board;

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
    /// Abandoned by explicit owner decision; terminal, refuses later transitions.
    Abandoned,
}

impl RunStatus {
    /// Every status.
    pub const ALL: [RunStatus; 7] = [
        RunStatus::Queued,
        RunStatus::Running,
        RunStatus::WaitingApproval,
        RunStatus::Succeeded,
        RunStatus::Failed,
        RunStatus::Cancelled,
        RunStatus::Abandoned,
    ];

    /// The terminal statuses. A run that holds one accepts no transition.
    pub const TERMINAL: [RunStatus; 4] = [
        RunStatus::Succeeded,
        RunStatus::Failed,
        RunStatus::Cancelled,
        RunStatus::Abandoned,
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
            RunStatus::Abandoned => "abandoned",
        }
    }

    /// True for `succeeded | failed | cancelled`.
    ///
    /// An explicit match, not `TERMINAL.contains(..)`: the extractor maps this to a finite
    /// case split, while a generic slice membership would not be modelled.
    pub fn is_terminal(self) -> bool {
        match self {
            RunStatus::Succeeded
            | RunStatus::Failed
            | RunStatus::Cancelled
            | RunStatus::Abandoned => true,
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
            | (RunStatus::WaitingApproval, RunStatus::Cancelled)
            | (RunStatus::Queued, RunStatus::Abandoned)
            | (RunStatus::Running, RunStatus::Abandoned)
            | (RunStatus::WaitingApproval, RunStatus::Abandoned) => true,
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

// ── the effect scale and the binding ceiling (wave 2, #2579) ─────────────────────────────

/// What an invocation does to the tenant's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Reads only; no `action_invocation` mutation beyond the log row itself.
    Read,
    /// Creates or updates.
    Write,
    /// Publishes to a surface outside the tenant: a site, a feed, a repository. Ranked above
    /// `write` because the change becomes visible beyond the tenant's own readers.
    Publish,
    /// Sends a message to a person or an outside channel. Ranked above `publish` because it
    /// reaches a named recipient and cannot be recalled.
    Send,
    /// Costs the tenant money without deleting anything: a model call, a render, a metered render
    /// seconds. Ranked above `write` because an approval ceiling that permits writes must not
    /// silently permit spending, and below `destructive` because nothing is removed (§11.4).
    Spend,
    /// Deletes or irreversibly transitions.
    Destructive,
}

impl Effect {
    /// The spelling used in the manifest and OpenAPI.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Publish => "publish",
            Self::Send => "send",
            Self::Spend => "spend",
            Self::Destructive => "destructive",
        }
    }

    /// How far up the scale this effect sits:
    /// `read < write < publish < send < spend < destructive`.
    ///
    /// The order is the whole point of a binding's ceiling — a job bound to `read` may not reach a
    /// `write`, and comparisons are made on this rank, never on the string.
    pub fn rank(self) -> u8 {
        match self {
            Self::Read => 0,
            Self::Write => 1,
            Self::Publish => 2,
            Self::Send => 3,
            Self::Spend => 4,
            Self::Destructive => 5,
        }
    }

    /// Parse the manifest/OpenAPI spelling. `None` for anything else, so an unknown ceiling is
    /// refused rather than silently treated as unlimited.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "read" => Some(Self::Read),
            "write" => Some(Self::Write),
            "publish" => Some(Self::Publish),
            "send" => Some(Self::Send),
            "spend" => Some(Self::Spend),
            "destructive" => Some(Self::Destructive),
            _ => None,
        }
    }
}

/// Whether a binding ceiling permits `requested`: a ceiling narrows only, so it permits
/// exactly the requests at or below its own rank (§11.4, D45).
pub fn ceiling_permits(ceiling: Effect, requested: Effect) -> bool {
    requested.rank() <= ceiling.rank()
}

// ── the role vocabulary and the scope-authorisation table (wave 2, #2579) ────────────────

/// `membership.role`.
///
/// There is no `owner`: the tenant owns itself and `admin` is the tenant-admin (George
/// 2026-11-09). A single-user tenant's user is `admin` by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Role {
    Admin,
    Member,
    Viewer,
    /// The conveyor's synthetic tenant-admin: a machine principal (agent or service) that
    /// creates and runs the system's shared assets. It holds every tenant scope an `admin`
    /// does and is never a human's membership role — `members.set_role` refuses it for a
    /// `human` app_user.
    ///
    /// `rename_all = "lowercase"` would spell it `kataexecutor`; the vocabulary is one word
    /// with an underscore in the database and on the wire.
    #[cfg_attr(feature = "serde", serde(rename = "kata_executor"))]
    KataExecutor,
}

impl Role {
    /// The vocabulary in CHECK order.
    pub const ALL: [Role; 4] = [Role::Admin, Role::Member, Role::Viewer, Role::KataExecutor];

    /// The database spelling.
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Admin => "admin",
            Role::Member => "member",
            Role::Viewer => "viewer",
            Role::KataExecutor => "kata_executor",
        }
    }

    /// True for an admin. Kept as a method so the two admin predicates read the same.
    pub fn is_admin(self) -> bool {
        match self {
            Role::Admin => true,
            Role::Member | Role::Viewer | Role::KataExecutor => false,
        }
    }

    /// True for the synthetic tenant-admin. A machine principal only: the role holds every
    /// tenant scope an `admin` does, and a human must not acquire it by a role change.
    pub fn is_kata_executor(self) -> bool {
        match self {
            Role::KataExecutor => true,
            Role::Admin | Role::Member | Role::Viewer => false,
        }
    }

    /// Parse the database spelling; `None` is a vocabulary the build does not know.
    pub fn parse(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.as_str() == raw)
    }
}

// ── the scope vocabulary and the scope-authorisation table ──────────────────────────────

/// The scope vocabulary of this slice. A scope outside this list is a registry error, not
/// an action nobody can call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    ActionsRead,
    ActionsWrite,
    MeRead,
    TenantsRead,
    TenantsWrite,
    MembersRead,
    MembersWrite,
    DepartmentsRead,
    DepartmentsWrite,
    AuditRead,
    JobsRead,
    JobsWrite,
    SchedulesRead,
    SchedulesWrite,
    EventsRead,
    LicencesRead,
    ProjectsRead,
    ProjectsWrite,
    BoardsRead,
    BoardsWrite,
    ListsRead,
    ListsWrite,
    CardsRead,
    CardsWrite,
    // S06 — the control plane. Nine resource:verb pairs across the slice's six action
    // families; `cards.claim`/`.renew`/`.release` reuse `CardsWrite`. #1258 P2 adds
    // `andon:read` for the scoped cord's state and history reads.
    RunsRead,
    RunsWrite,
    ApprovalsRead,
    ApprovalsWrite,
    /// Read the andon cord's current state and its transitions.
    AndonRead,
    /// Pull or release the andon cord.
    AndonWrite,
    MessagesWrite,
    NotificationsRead,
    NotificationsWrite,
    ChannelsWrite,
    /// Read a conversation and subscribe to its live event stream (S1 1.4, D94).
    ConversationsRead,
    // S07 — the requirements lifecycle (`governance:*`), the read-only catalogue vocabulary
    // (`catalogues:*`), the CP→conveyor intake bridge (`requests:*`) and ranked search.
    /// Read requirements, principles, decisions and their revisions.
    GovernanceRead,
    /// Create or change a requirement, principle or decision.
    GovernanceWrite,
    /// Read catalogue entries.
    CataloguesRead,
    /// Import catalogue entries — platform administration.
    CataloguesWrite,
    /// Read inbound project requests.
    RequestsRead,
    /// Create, decide and promote inbound project requests.
    RequestsWrite,
    /// Run a ranked search over assets, cards and catalogue entries.
    SearchRead,
    // S08 — the portfolio surface that survives: stakeholders and the programmes over S03's
    // `programme`. **Both share this pair.** They deliberately do NOT reuse `ProjectsRead` /
    // `ProjectsWrite`: `ProjectsWrite` is admin-only, and a member owns stakeholders.
    // ⚠️ 2026-11-08: capabilities, deliverables, registers and TOCs were dropped by migration
    // 0011 (S00 day 2), and their `portfolio:read`/`portfolio:write` users went with them.
    /// Read programmes and stakeholders.
    PortfolioRead,
    /// Create, change or delete a programme or a stakeholder.
    PortfolioWrite,
    /// Read models, their elements, relationships and views, and the architecture tools.
    ModelRead,
    /// Create, change or delete a model, element, relationship, view, object or connection,
    /// and publish or validate a model.
    ModelWrite,
    // S09 — documents (bytes in the object store) and secrets (write-only, sealed at rest). Secrets do NOT
    // reuse `DocumentsRead`: a tenant may let a member read documents without letting them enumerate or
    // rotate credentials, and a single pair would make that impossible to express.
    /// Read documents and download their bytes.
    DocumentsRead,
    /// Upload, change and delete documents.
    DocumentsWrite,
    // #842 — the tenant's feedback about the platform. A read is open to every role; a
    // submission is a member write (a viewer does not create rows).
    /// Read this tenant's feedback.
    FeedbackRead,
    /// Submit feedback about the platform.
    FeedbackWrite,
    /// Read secret metadata (never a value — there is no reveal action).
    SecretsRead,
    /// Create, rotate and delete secrets.
    SecretsWrite,
    /// Call an external service's read surface (workers, artifacts, billing, retrieval, coding job status).
    IntegrationsRead,
    /// Dispatch work to an external service (`coding_jobs.create`).
    IntegrationsWrite,
    // T14 (§11.8–§11.9): the estate toolkit catalogue. `tools.call` deliberately does NOT use
    // this pair — a job's authority is its binding, resolved per run (`runs:write`) — but
    // publishing a toolkit version, probing a destination and disabling bindings are platform
    // administration, so they get a scope of their own rather than borrowing `catalogues:write`
    // (a tenant override for the governance catalogue must not silently grant the tool estate).
    /// Read the toolkit catalogue, its probes and its usage report.
    ToolsRead,
    /// Publish a toolkit version, probe a destination and unbind on failure.
    ToolsWrite,
    // T7 — the hostile-authority surface (SPEC_V2 §11.4): restarting, scaling and rolling back
    // a workload. Admin-only, and never sufficient on its own — every `ops.*` write also names
    // an approved approval (see `control::approvals::require_approval_tx`).
    /// Restart, scale and roll back cluster workloads.
    OpsWrite,
    /// Read the tenant's incident queue and its runbook set (#1388, U9).
    OpsRead,
    // S11 — executable processes: ordered registry actions on one card.
    /// Read process templates, their steps and their published revisions.
    ProcessesRead,
    /// Create, change, publish and retire a process template.
    ProcessesWrite,
    // S21 step 3 (#15) — the prompt recipe catalogue. Its system sections are operator
    // instructions, so authoring is admin-only even though reading the catalogue is open.
    /// Read prompt recipes and their versions.
    PromptsRead,
    /// Create, activate and retire a prompt recipe version.
    PromptsWrite,
    // S17 — the benchmark harness. `benchmarks:read` covers suites, runs, cases and compare;
    // `benchmarks:write` starts, cancels and promotes runs. No benchmark action is in
    // `AGENT_TOOLS`: a model-driven principal cannot start a run or read an answer (CONTRACT §19).
    /// Read suites, runs, cases and comparisons.
    BenchmarksRead,
    /// Start, cancel and promote benchmark runs.
    BenchmarksWrite,
    // S16 — the inference ledger and the prompt audit.
    /// Read the inference ledger, the audits and their findings.
    InferenceRead,
    /// Start an audit and decide a finding.
    InferenceWrite,
    // S19 — the eval instrument. Three scopes, deliberately not two: **building is not
    // signing**, and the held-out trace and the run cost hang off the sign-off.
    /// Read evals, their versions, cases and metrics.
    ///
    /// Held by `member` and above rather than by every role: an eval's case inputs and its
    /// held-out split are the instrument, not general project content.
    EvalsRead,
    /// Create, change and retire an eval, its cases and its metrics.
    EvalsWrite,
    /// Sign off an eval's inputs and grading — a human act, never a machine's.
    ///
    /// ⛔ `Owner | Admin` **explicitly**, never the `admin` predicate: that predicate includes
    /// `Role::KataExecutor`, which is held only by a machine principal, and a scope a machine
    /// holds cannot be a sign-off (CONTRACT §20, trap 1).
    EvalsApprove,
    // S13 — the workflow engine's templates. One document per version, versioned by key; the
    // engine executes published versions only, so `workflows:write` is an authoring permission.
    /// Read workflow definitions, their versions and their published revisions.
    WorkflowsRead,
    /// Create, change, publish and retire a workflow definition.
    WorkflowsWrite,
    // S15 — the capability aggregate: its configured executor, knowledge bindings, relations and
    // work-package memory. A read is open; a write is `member`-and-above, intersected with the
    // caller's own scopes at readiness (CONTRACT §17), so a member cannot configure an executor
    // to act beyond what they may do themselves.
    /// Read capabilities, their agents, their knowledge bindings and their relations.
    CapabilitiesRead,
    /// Configure an executor, bind a knowledge pack and write work-package memory.
    CapabilitiesWrite,
    // T0 — the organisation spine (SPEC_V2 §4): industries, the job catalogue, releases and
    // bindings. A read is open; a write is platform administration, like `departments:write`.
    /// Read industries, the job catalogue, releases and bindings.
    OrganisationRead,
    /// Create and change industries, jobs, releases and bindings.
    OrganisationWrite,
    // T5 (SPEC_V2 §6.3, §9.3–§9.4; issue #77): the kata. A read is open; a write is work on the
    // tenant's own improvement record (a member's and the kata executor's), not platform
    // administration — adoption is P3's separate, human-only gate.
    /// Read a kata, its six Gets and its measurement.
    KataRead,
    /// Open a kata and record its Gets and its held-out measurement.
    KataWrite,
    // T4/T10 (#1308): the Kanban Coach's queue and the lessons are readable by every role;
    // the writes stay on their own scopes.
    /// Read the coach queue: flow interruptions and their remedies.
    CoachRead,
    // T8 (SPEC_V2 §7.6, §10.3, §10.4, §12 T8, D36; issue #79): organisational memory. A job's
    // executor proposes a lesson (`lessons:write`); only a person may review or promote it
    // (`lessons:review`, granted to the two human roles literally — never the machine
    // `kata_executor`).
    /// Read lessons and their evidence.
    LessonsRead,
    /// Propose a lesson with its independent evidence references.
    LessonsWrite,
    /// Review a lesson and promote it to a knowledge-source draft — a person's act.
    LessonsReview,
    // M5V (#1749; `docs/plans/merqi/M5V/video-editor-design.md` §5.1, §9.1): the video
    // editing studio. Three scopes, deliberately not two: proposing is a machine's act and
    // writing the timeline is a person's, so an AI job binding can propose (W7) and never
    // apply. `studio:read` is an open read; `studio:write` is the two human roles; the
    // machine-only `kata_executor` holds `studio:propose` instead.
    /// Read a video project, its timeline, media bin, revisions, proposals and render status.
    StudioRead,
    /// Create a project, create and edit the timeline, import media, decide a proposal and
    /// start/finalise a render.
    StudioWrite,
    /// Propose a typed timeline patch with its rationale — never apply one.
    StudioPropose,
    // R2 of the research capability (conveyor#3423): the field-neutral research kernel's
    // protocol, corpus, source and profile primitives. A read is open (a research record is
    // tenant content, like governance); a write is work on the tenant's own research record,
    // so `member` and above, never platform administration.
    /// Read research profiles, protocols, corpora and sources.
    ResearchRead,
    /// Create and version research profiles, protocols and corpora, register sources and
    /// request the protocol-lock gate.
    ResearchWrite,
    /// Write the governance ERP register (parties, contracts, commitments, invoices, payments,
    /// deliveries) — #3355.
    ErpWrite,
}

impl Scope {
    /// Parse a scope's wire spelling.
    ///
    /// Scans [`Scope::ALL`] and compares [`Scope::as_str`], so the parser cannot drift from the
    /// vocabulary: a new variant joins both directions in one edit.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|scope| scope.as_str() == text)
    }

    /// Every scope this build knows.
    pub const ALL: [Scope; 87] = [
        Scope::ActionsRead,
        Scope::ActionsWrite,
        Scope::MeRead,
        Scope::TenantsRead,
        Scope::TenantsWrite,
        Scope::MembersRead,
        Scope::MembersWrite,
        Scope::DepartmentsRead,
        Scope::DepartmentsWrite,
        Scope::AuditRead,
        Scope::JobsRead,
        Scope::JobsWrite,
        Scope::SchedulesRead,
        Scope::SchedulesWrite,
        Scope::EventsRead,
        Scope::LicencesRead,
        Scope::ProjectsRead,
        Scope::ProjectsWrite,
        Scope::BoardsRead,
        Scope::BoardsWrite,
        Scope::ListsRead,
        Scope::ListsWrite,
        Scope::CardsRead,
        Scope::CardsWrite,
        Scope::RunsRead,
        Scope::RunsWrite,
        Scope::ApprovalsRead,
        Scope::ApprovalsWrite,
        Scope::AndonRead,
        Scope::AndonWrite,
        Scope::MessagesWrite,
        Scope::NotificationsRead,
        Scope::NotificationsWrite,
        Scope::ChannelsWrite,
        Scope::ConversationsRead,
        Scope::GovernanceRead,
        Scope::GovernanceWrite,
        Scope::CataloguesRead,
        Scope::CataloguesWrite,
        Scope::RequestsRead,
        Scope::RequestsWrite,
        Scope::SearchRead,
        Scope::PortfolioRead,
        Scope::PortfolioWrite,
        Scope::ModelRead,
        Scope::ModelWrite,
        Scope::DocumentsRead,
        Scope::DocumentsWrite,
        Scope::FeedbackRead,
        Scope::FeedbackWrite,
        Scope::SecretsRead,
        Scope::SecretsWrite,
        Scope::IntegrationsRead,
        Scope::IntegrationsWrite,
        Scope::ToolsRead,
        Scope::ToolsWrite,
        Scope::ProcessesRead,
        Scope::ProcessesWrite,
        Scope::PromptsRead,
        Scope::PromptsWrite,
        Scope::BenchmarksRead,
        Scope::BenchmarksWrite,
        Scope::InferenceRead,
        Scope::InferenceWrite,
        Scope::EvalsRead,
        Scope::EvalsWrite,
        Scope::EvalsApprove,
        Scope::WorkflowsRead,
        Scope::WorkflowsWrite,
        Scope::CapabilitiesRead,
        Scope::CapabilitiesWrite,
        Scope::OrganisationRead,
        Scope::OrganisationWrite,
        Scope::CoachRead,
        Scope::KataRead,
        Scope::KataWrite,
        Scope::LessonsRead,
        Scope::LessonsWrite,
        Scope::LessonsReview,
        Scope::OpsWrite,
        Scope::OpsRead,
        Scope::StudioRead,
        Scope::StudioWrite,
        Scope::StudioPropose,
        Scope::ResearchRead,
        Scope::ResearchWrite,
        Scope::ErpWrite,
    ];

    /// The wire spelling (`<resource>:<verb>`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ActionsRead => "actions:read",
            Self::ActionsWrite => "actions:write",
            Self::MeRead => "me:read",
            Self::TenantsRead => "tenants:read",
            Self::TenantsWrite => "tenants:write",
            Self::MembersRead => "members:read",
            Self::MembersWrite => "members:write",
            Self::DepartmentsRead => "departments:read",
            Self::DepartmentsWrite => "departments:write",
            Self::AuditRead => "audit:read",
            Self::JobsRead => "jobs:read",
            Self::JobsWrite => "jobs:write",
            Self::SchedulesRead => "schedules:read",
            Self::SchedulesWrite => "schedules:write",
            Self::EventsRead => "events:read",
            Self::LicencesRead => "licences:read",
            Self::ProjectsRead => "projects:read",
            Self::ProjectsWrite => "projects:write",
            Self::BoardsRead => "boards:read",
            Self::BoardsWrite => "boards:write",
            Self::ListsRead => "lists:read",
            Self::ListsWrite => "lists:write",
            Self::CardsRead => "cards:read",
            Self::CardsWrite => "cards:write",
            Self::RunsRead => "runs:read",
            Self::RunsWrite => "runs:write",
            Self::ApprovalsRead => "approvals:read",
            Self::ApprovalsWrite => "approvals:write",
            Self::AndonRead => "andon:read",
            Self::AndonWrite => "andon:write",
            Self::MessagesWrite => "messages:write",
            Self::NotificationsRead => "notifications:read",
            Self::NotificationsWrite => "notifications:write",
            Self::ChannelsWrite => "channels:write",
            Self::ConversationsRead => "conversations:read",
            Self::GovernanceRead => "governance:read",
            Self::GovernanceWrite => "governance:write",
            Self::CataloguesRead => "catalogues:read",
            Self::CataloguesWrite => "catalogues:write",
            Self::RequestsRead => "requests:read",
            Self::RequestsWrite => "requests:write",
            Self::SearchRead => "search:read",
            Self::PortfolioRead => "portfolio:read",
            Self::PortfolioWrite => "portfolio:write",
            Self::ModelRead => "model:read",
            Self::ModelWrite => "model:write",
            Self::DocumentsRead => "documents:read",
            Self::DocumentsWrite => "documents:write",
            Self::FeedbackRead => "feedback:read",
            Self::FeedbackWrite => "feedback:write",
            Self::SecretsRead => "secrets:read",
            Self::SecretsWrite => "secrets:write",
            Self::IntegrationsRead => "integrations:read",
            Self::IntegrationsWrite => "integrations:write",
            Self::ToolsRead => "tools:read",
            Self::ToolsWrite => "tools:write",
            Self::OpsWrite => "ops:write",
            Self::OpsRead => "ops:read",
            Self::ProcessesRead => "processes:read",
            Self::ProcessesWrite => "processes:write",
            Self::PromptsRead => "prompts:read",
            Self::PromptsWrite => "prompts:write",
            Self::BenchmarksRead => "benchmarks:read",
            Self::BenchmarksWrite => "benchmarks:write",
            Self::InferenceRead => "inference:read",
            Self::InferenceWrite => "inference:write",
            Self::EvalsRead => "evals:read",
            Self::EvalsWrite => "evals:write",
            Self::EvalsApprove => "evals:approve",
            Self::WorkflowsRead => "workflows:read",
            Self::WorkflowsWrite => "workflows:write",
            Self::CapabilitiesRead => "capabilities:read",
            Self::CapabilitiesWrite => "capabilities:write",
            Self::OrganisationRead => "organisation:read",
            Self::OrganisationWrite => "organisation:write",
            Self::KataRead => "kata:read",
            Self::KataWrite => "kata:write",
            Self::CoachRead => "coach:read",
            Self::LessonsRead => "lessons:read",
            Self::LessonsWrite => "lessons:write",
            Self::LessonsReview => "lessons:review",
            Self::StudioRead => "studio:read",
            Self::StudioWrite => "studio:write",
            Self::StudioPropose => "studio:propose",
            Self::ResearchRead => "research:read",
            Self::ResearchWrite => "research:write",
            Self::ErpWrite => "erp:write",
        }
    }

    /// Whether a role holds this scope. Reads are open to every member; a write on the work
    /// itself (a run, a gate, the cord, a message, a notification preference, a requirement, a
    /// project request, a stakeholder, a deliverable) is `member`/`admin`/`owner`; a write on
    /// the platform's configuration is `admin`/`owner` only — `channels:write` binds a route to
    /// a tenant and `catalogues:write` imports the shared vocabulary, both platform
    /// administration.
    /// The mapping lives here, once, so HTTP and MCP cannot disagree about who may call what.
    ///
    /// S19's three scopes are the deliberate exception on both sides: `evals:read` and
    /// `evals:write` are `member`-and-above rather than open reads (an eval's case inputs and
    /// its held-out split are the instrument, not general project content), and
    /// `evals:approve` is `Admin` literally, because the `admin` predicate would hand a
    /// sign-off to the machine role `kata_executor`.
    pub fn granted_to(self, role: Role) -> bool {
        // `kata_executor` is the synthetic tenant-admin (George 2026-11-09): it holds every
        // tenant scope an admin does, so it appears in both predicates. It is granted only to
        // a machine principal (`members.set_role` refuses it for a human), and the MCP agent
        // allowlist still bounds what an agent principal may call.
        let admin = match role {
            Role::Admin | Role::KataExecutor => true,
            Role::Member | Role::Viewer => false,
        };
        let member = match role {
            Role::Admin | Role::Member | Role::KataExecutor => true,
            Role::Viewer => false,
        };
        match self {
            Self::ActionsRead
            | Self::MeRead
            | Self::TenantsRead
            | Self::MembersRead
            | Self::DepartmentsRead
            | Self::AuditRead
            | Self::JobsRead
            | Self::SchedulesRead
            | Self::EventsRead
            | Self::LicencesRead
            | Self::ProjectsRead
            | Self::BoardsRead
            | Self::ListsRead
            | Self::CardsRead
            | Self::RunsRead
            | Self::ApprovalsRead
            | Self::AndonRead
            | Self::ConversationsRead
            | Self::NotificationsRead
            | Self::GovernanceRead
            | Self::CataloguesRead
            | Self::RequestsRead
            | Self::SearchRead
            | Self::PortfolioRead
            | Self::ModelRead
            | Self::DocumentsRead
            | Self::FeedbackRead
            | Self::SecretsRead
            | Self::ProcessesRead
            | Self::PromptsRead
            | Self::BenchmarksRead
            | Self::InferenceRead
            | Self::IntegrationsRead
            | Self::WorkflowsRead
            | Self::CapabilitiesRead
            | Self::ToolsRead
            | Self::OrganisationRead
            | Self::CoachRead
            | Self::LessonsRead
            | Self::KataRead
            | Self::OpsRead
            | Self::StudioRead
            | Self::ResearchRead => true,
            Self::RunsWrite
            | Self::ApprovalsWrite
            | Self::AndonWrite
            | Self::MessagesWrite
            | Self::NotificationsWrite
            | Self::GovernanceWrite
            | Self::RequestsWrite
            | Self::PortfolioWrite
            | Self::ModelWrite
            | Self::DocumentsWrite
            | Self::FeedbackWrite
            | Self::SecretsWrite
            | Self::ProcessesWrite
            | Self::BenchmarksWrite
            | Self::InferenceWrite
            | Self::IntegrationsWrite
            | Self::EvalsRead
            | Self::EvalsWrite
            | Self::WorkflowsWrite
            | Self::CapabilitiesWrite
            | Self::KataWrite
            | Self::LessonsWrite
            | Self::ResearchWrite => member,
            Self::ErpWrite => member,
            Self::ChannelsWrite
            | Self::CataloguesWrite
            | Self::ActionsWrite
            | Self::TenantsWrite
            | Self::MembersWrite
            | Self::DepartmentsWrite
            | Self::JobsWrite
            | Self::SchedulesWrite
            | Self::ProjectsWrite
            | Self::BoardsWrite
            | Self::ListsWrite
            | Self::CardsWrite
            | Self::OrganisationWrite
            | Self::ToolsWrite
            | Self::PromptsWrite
            | Self::OpsWrite => admin,
            // ⛔ NOT the `admin` predicate: that includes `Role::KataExecutor`, a machine
            // role, and a scope a machine holds cannot be a sign-off (CONTRACT §20 trap 1).
            Self::EvalsApprove => match role {
                Role::Admin => true,
                Role::Member | Role::Viewer | Role::KataExecutor => false,
            },
            // M5V §9.1: the timeline is a person's edit. `studio:write` is the two human roles
            // literally, never the machine `kata_executor`; `studio:propose` is the exact
            // mirror image — the machine role only, so an AI job binding can propose and no
            // tenant viewer can. (`studio:read` is in the open-read arm above.)
            Self::StudioWrite => match role {
                Role::Admin | Role::Member => true,
                Role::Viewer | Role::KataExecutor => false,
            },
            Self::StudioPropose => match role {
                Role::KataExecutor => true,
                Role::Admin | Role::Member | Role::Viewer => false,
            },
            // D36's person's review, likewise literal: `admin` and `member` are the two roles a
            // human can hold. `kata_executor` is machine-only, so a job's executor can propose
            // (`lessons:write`) but never review or promote its own lesson.
            Self::LessonsReview => match role {
                Role::Admin | Role::Member => true,
                Role::Viewer | Role::KataExecutor => false,
            },
        }
    }
}

// ── WIP admission (wave 2, #2579) ───────────────────────────────────────────────────────

/// A lane's WIP cap: unlimited, or at most this many live cards in the active lane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WipLimit {
    /// No cap (`list.wip_limit IS NULL`): admission is unlimited.
    Unlimited,
    /// At most this many active cards.
    Capped(u32),
}

/// The admission slots a `wip.pull` may fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WipSlots {
    /// The lane is uncapped: admission is unlimited.
    Unlimited,
    /// This many cards may still be admitted, never negative.
    Remaining(u32),
}

/// How many cards `wip.pull` may move into the active lane.
///
/// A capped lane admits `max(0, cap - busy)` slots; an uncapped lane admits without a limit.
/// Unsigned and total so the extractor can translate it and the theorem states the documented
/// arithmetic.
pub fn wip_slots(limit: WipLimit, busy: u32) -> WipSlots {
    match limit {
        WipLimit::Unlimited => WipSlots::Unlimited,
        WipLimit::Capped(cap) => WipSlots::Remaining(cap.saturating_sub(busy)),
    }
}

// ── the coding action surface (#2780) ────────────────────────────────────────────────────

/// One conveyor broker action that reaches the coding service, in registry order.
///
/// The mapping is the single source for the action name, the static `/api` path, HTTP method
/// and whether it can mutate state. `crates/actions/src/integrations/external.rs` builds the
/// `coding_github.call` spec from [`CodingAction::GithubCall`], and its integration test checks
/// every [`CodingAction::ALL`] entry against the live action registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CodingAction {
    /// `coding_jobs.create` — create a job.
    JobsCreate,
    /// `coding_jobs.get` — read one job's status.
    JobsGet,
    /// `coding_jobs.cancel` — cancel a job.
    JobsCancel,
    /// `coding_jobs.events` — read a job's event log.
    JobsEvents,
    /// `coding_jobs.list` — list tenant jobs.
    JobsList,
    /// `coding_jobs.files` — page a job's artifact files.
    JobsFiles,
    /// `coding_jobs.artifacts` — fetch one stored report artifact.
    JobsArtifacts,
    /// `coding_workspaces.create` — create a workspace.
    WorkspacesCreate,
    /// `coding_workspaces.status` — read workspace metadata and roots.
    WorkspacesStatus,
    /// `coding_workspaces.tree` — list workspace files.
    WorkspacesTree,
    /// `coding_workspaces.read` — read workspace files.
    WorkspacesRead,
    /// `coding_workspaces.search` — search workspace text.
    WorkspacesSearch,
    /// `coding_workspaces.apply` — apply an atomic edit batch.
    WorkspacesApply,
    /// `coding_workspaces.import` — import a source root.
    WorkspacesImport,
    /// `coding_workspaces.diff` — diff against the base snapshot.
    WorkspacesDiff,
    /// `coding_workspaces.symbols` — outline workspace symbols.
    WorkspacesSymbols,
    /// `coding_workspaces.list` — list workspaces.
    WorkspacesList,
    /// `coding_workspaces.delete` — delete a workspace.
    WorkspacesDelete,
    /// `coding_workspaces.restore` — restore a workspace revision.
    WorkspacesRestore,
    /// `coding_workspaces.blob` — read a base64 byte chunk.
    WorkspacesBlob,
    /// `coding_workspaces.revisions` — page workspace history.
    WorkspacesRevisions,
    /// `coding_workspaces.checkpoint` — label a revision.
    WorkspacesCheckpoint,
    /// `coding_github.call` — run one typed GitHub gateway operation.
    GithubCall,
    /// `coding_capabilities.get` — read the coding service's static capability document.
    CapabilitiesGet,
    /// `coding_workspaces.graph` — build the deterministic code graph.
    WorkspacesGraph,
    /// `coding_workspaces.diagrams` — render programmatic UML / architecture diagrams.
    WorkspacesDiagrams,
    /// `coding_workspaces.architecture` — read a low-level architecture artifact bundle.
    WorkspacesArchitecture,
    /// `coding_workspaces.traceability` — read BDD and artifact-anchor traceability.
    WorkspacesTraceability,
    /// `coding_workspaces.impact` — read change impact for changed workspace paths.
    WorkspacesImpact,
}

impl CodingAction {
    /// Every coding action, in registry order.
    pub const ALL: [CodingAction; 29] = [
        CodingAction::JobsCreate,
        CodingAction::JobsGet,
        CodingAction::JobsCancel,
        CodingAction::JobsEvents,
        CodingAction::JobsList,
        CodingAction::JobsFiles,
        CodingAction::JobsArtifacts,
        CodingAction::WorkspacesCreate,
        CodingAction::WorkspacesStatus,
        CodingAction::WorkspacesTree,
        CodingAction::WorkspacesRead,
        CodingAction::WorkspacesSearch,
        CodingAction::WorkspacesApply,
        CodingAction::WorkspacesImport,
        CodingAction::WorkspacesDiff,
        CodingAction::WorkspacesSymbols,
        CodingAction::WorkspacesList,
        CodingAction::WorkspacesDelete,
        CodingAction::WorkspacesRestore,
        CodingAction::WorkspacesBlob,
        CodingAction::WorkspacesRevisions,
        CodingAction::WorkspacesCheckpoint,
        CodingAction::GithubCall,
        CodingAction::CapabilitiesGet,
        CodingAction::WorkspacesGraph,
        CodingAction::WorkspacesDiagrams,
        CodingAction::WorkspacesArchitecture,
        CodingAction::WorkspacesTraceability,
        CodingAction::WorkspacesImpact,
    ];

    /// The registered action name.
    pub fn action_name(self) -> &'static str {
        match self {
            Self::JobsCreate => "coding_jobs.create",
            Self::JobsGet => "coding_jobs.get",
            Self::JobsCancel => "coding_jobs.cancel",
            Self::JobsEvents => "coding_jobs.events",
            Self::JobsList => "coding_jobs.list",
            Self::JobsFiles => "coding_jobs.files",
            Self::JobsArtifacts => "coding_jobs.artifacts",
            Self::WorkspacesCreate => "coding_workspaces.create",
            Self::WorkspacesStatus => "coding_workspaces.status",
            Self::WorkspacesTree => "coding_workspaces.tree",
            Self::WorkspacesRead => "coding_workspaces.read",
            Self::WorkspacesSearch => "coding_workspaces.search",
            Self::WorkspacesApply => "coding_workspaces.apply",
            Self::WorkspacesImport => "coding_workspaces.import",
            Self::WorkspacesDiff => "coding_workspaces.diff",
            Self::WorkspacesSymbols => "coding_workspaces.symbols",
            Self::WorkspacesList => "coding_workspaces.list",
            Self::WorkspacesDelete => "coding_workspaces.delete",
            Self::WorkspacesRestore => "coding_workspaces.restore",
            Self::WorkspacesBlob => "coding_workspaces.blob",
            Self::WorkspacesRevisions => "coding_workspaces.revisions",
            Self::WorkspacesCheckpoint => "coding_workspaces.checkpoint",
            Self::GithubCall => "coding_github.call",
            Self::CapabilitiesGet => "coding_capabilities.get",
            Self::WorkspacesGraph => "coding_workspaces.graph",
            Self::WorkspacesDiagrams => "coding_workspaces.diagrams",
            Self::WorkspacesArchitecture => "coding_workspaces.architecture",
            Self::WorkspacesTraceability => "coding_workspaces.traceability",
            Self::WorkspacesImpact => "coding_workspaces.impact",
        }
    }

    /// The HTTP method the coding service route expects: POST for every action except the
    /// static capability document read.
    pub fn method(self) -> &'static str {
        match self {
            Self::CapabilitiesGet => "GET",
            Self::JobsCreate
            | Self::JobsGet
            | Self::JobsCancel
            | Self::JobsEvents
            | Self::JobsList
            | Self::JobsFiles
            | Self::JobsArtifacts
            | Self::WorkspacesCreate
            | Self::WorkspacesStatus
            | Self::WorkspacesTree
            | Self::WorkspacesRead
            | Self::WorkspacesSearch
            | Self::WorkspacesApply
            | Self::WorkspacesImport
            | Self::WorkspacesDiff
            | Self::WorkspacesSymbols
            | Self::WorkspacesList
            | Self::WorkspacesDelete
            | Self::WorkspacesRestore
            | Self::WorkspacesBlob
            | Self::WorkspacesRevisions
            | Self::WorkspacesCheckpoint
            | Self::GithubCall
            | Self::WorkspacesGraph
            | Self::WorkspacesDiagrams
            | Self::WorkspacesArchitecture
            | Self::WorkspacesTraceability
            | Self::WorkspacesImpact => "POST",
        }
    }

    /// The static coding-service path the action calls.
    pub fn path(self) -> &'static str {
        match self {
            Self::JobsCreate => "/api/jobs",
            Self::JobsGet => "/api/jobs/status",
            Self::JobsCancel => "/api/jobs/cancel",
            Self::JobsEvents => "/api/jobs/events",
            Self::JobsList => "/api/jobs/list",
            Self::JobsFiles => "/api/jobs/files",
            Self::JobsArtifacts => "/api/jobs/artifacts",
            Self::WorkspacesCreate => "/api/workspaces",
            Self::WorkspacesStatus => "/api/workspaces/status",
            Self::WorkspacesTree => "/api/workspaces/tree",
            Self::WorkspacesRead => "/api/workspaces/read",
            Self::WorkspacesSearch => "/api/workspaces/search",
            Self::WorkspacesApply => "/api/workspaces/apply",
            Self::WorkspacesImport => "/api/workspaces/import",
            Self::WorkspacesDiff => "/api/workspaces/diff",
            Self::WorkspacesSymbols => "/api/workspaces/symbols",
            Self::WorkspacesList => "/api/workspaces/list",
            Self::WorkspacesDelete => "/api/workspaces/delete",
            Self::WorkspacesRestore => "/api/workspaces/restore",
            Self::WorkspacesBlob => "/api/workspaces/blob",
            Self::WorkspacesRevisions => "/api/workspaces/revisions",
            Self::WorkspacesCheckpoint => "/api/workspaces/checkpoint",
            Self::GithubCall => "/api/github",
            Self::CapabilitiesGet => "/api/capabilities",
            Self::WorkspacesGraph => "/api/workspaces/graph",
            Self::WorkspacesDiagrams => "/api/workspaces/diagrams",
            Self::WorkspacesArchitecture => "/api/workspaces/architecture",
            Self::WorkspacesTraceability => "/api/workspaces/traceability",
            Self::WorkspacesImpact => "/api/workspaces/impact",
        }
    }

    /// Whether the action can mutate coding or GitHub state.
    pub fn is_write(self) -> bool {
        match self {
            Self::JobsCreate
            | Self::JobsCancel
            | Self::WorkspacesCreate
            | Self::WorkspacesApply
            | Self::WorkspacesImport
            | Self::WorkspacesDelete
            | Self::WorkspacesRestore
            | Self::WorkspacesCheckpoint
            | Self::GithubCall => true,
            Self::JobsGet
            | Self::JobsEvents
            | Self::JobsList
            | Self::JobsFiles
            | Self::JobsArtifacts
            | Self::WorkspacesStatus
            | Self::WorkspacesTree
            | Self::WorkspacesRead
            | Self::WorkspacesSearch
            | Self::WorkspacesDiff
            | Self::WorkspacesSymbols
            | Self::WorkspacesList
            | Self::WorkspacesBlob
            | Self::WorkspacesRevisions
            | Self::CapabilitiesGet
            | Self::WorkspacesGraph
            | Self::WorkspacesDiagrams
            | Self::WorkspacesArchitecture
            | Self::WorkspacesTraceability
            | Self::WorkspacesImpact => false,
        }
    }
}
