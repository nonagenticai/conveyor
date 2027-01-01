#![forbid(unsafe_code)]
//! Development projects — the self-development path (SPEC_V2 §5.2, §5.4, §6.4, §9.1, §9.3,
//! §12 T6; issue #80).
//!
//! A development project is an ordinary `project` row with a `development` type and a stricter
//! gate set. This family records what makes that path auditable:
//!
//! - [`development_projects.charter`] — one repo, one lane, the implementer and the gate set the
//!   project is judged by, written before any branch;
//! - [`development_projects.record_step`] — immutable evidence rows, one per step, in §9.1's order:
//!   branch → PR → CI → merge → rollback plan → deploy → live check. A predecessor that is
//!   missing is a refusal, never a skipped step. Until the merge, a reworked change adds the pull
//!   request and CI evidence of its new commit beside the earlier rows, and a gate counts only for
//!   the commit it judged (conveyor#4713);
//! - [`development_projects.review_gate`], [`.merge_gate`], [`.deploy_gate`] — the three gates,
//!   as ordinary `approval` rows of kind `development`. The implementing principal can never
//!   decide them (the store's one decision writer refuses that);
//! - [`development_projects.merge_gate`] reads the tenant's `approval_policy` row for the earned
//!   auto-merge decision (§6.4): the approver kind, the typed conditions and the expiry are
//!   data, never constants. A red CI verdict is a refusal, never a retry;
//! - [`development_projects.deploy_gate`] refuses a deploy with no tested rollback plan (§9.3).
//!   Every migration must be expand/contract (backward-compatible with the immediately prior
//!   release); a plan that declares the deploy's migrations non-additive must name the restore
//!   path, and an application-only rollback is then refused (issue #669);
//! - [`development_projects.close`] writes the closure record linking the lane, PR, CI run,
//!   reviewer, merge SHA, deployed digest, applied migration generation and live check, and
//!   refuses a `merge_sha` that is not the merged PR's merge commit (#3369);
//!   reviewer, merge SHA, deployed digest, applied migration generation and live check;
//! - [`development_projects.deploy`] rolls a merged change out through the cluster: it requires
//!   the approved deploy gate and tested rollback plan, patches the Deployment's container image to
//!   the digest, reads the image back and records the deploy step (digest, migration generation,
//!   namespace, deployment, read-back);
//! - [`development_projects.live_verify`] probes the serving service's `check_url` and records the
//!   live-check step only when `/health` answers 200 serving the deployed digest;
//! - [`development_projects.rollback`] drives a failed live probe's rollback through
//!   `ops.k8s_rollback`, restores the previous revision, re-probes `/health` for a 200 serving the
//!   restored digest, and records the failed revision on the deploy step plus the exercised
//!   rollback (both digests, the schema generation and the observed health);
//! - [`development_projects.change_judging_surface`] is the project's attempt to change the
//!   gates, policy or instrument that judge it: always refused, and recorded by the invoke
//!   layer's refusal audit (§9.3);
//! - [`dev.gate_set_get`], [`dev.gate_set_set`] — the tenant-scoped per-repository development
//!   gate set (protected paths, required checks, explicit auto-merge) with an explicit
//!   `not_configured` read and a separately approved change gate (conveyor#3326);
//! - [`development_projects.sync_github`] is the GitHub channel (conveyor#3177): one action
//!   syncs a registered repository's issues, branches, pull requests, check runs and merges
//!   into tenant-scoped fact rows, idempotently, retaining every changed fact as history;
//! - [`development_projects.github_state`] reads a unit's issue, branch, PR, check and merge
//!   state from those synced rows only — never GitHub, never a committed registry file;
//! - `development_projects.record_step` refuses a `pull_request`, `ci` or `merge` evidence
//!   claim that contradicts the synced GitHub fact for the project's repository and SHA, and
//!   records the verified GitHub fact reference on the accepted step (conveyor#3177).
//! - [`development_projects.pr_open`] and [`development_projects.pr_merge`] are the work-package
//!   PR callers. `pr_open` resolves the project's registered repository and lane, calls the
//!   coding gateway's `github.pulls_create` through the engine (`Authority::Internal`) and
//!   records the `pull_request` step from the gateway's response; a repeat adopts the recorded
//!   step and opens nothing. `pr_merge` enforces the recorded CI verdict, the approved human
//!   review gate, the approved merge gate (human or earned auto-merge; no self-approval) and
//!   the exact CI head before calling `github.pulls_merge`, and returns the merge commit for
//!   the caller to record after the GitHub facts are synced. The coding gateway keeps the
//!   GitHub App credential; the conveyor resolves the project's repository registration, and
//!   an unconfigured coding destination is the gateway's typed `action-service-unconfigured`
//!   refusal.
//!
//! Writes declare `projects:write`; opening a gate also declares `approvals:write`. The reads
//! declare `projects:read`.

use std::collections::BTreeSet;

use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use conveyor_domain::development::{
    ApproverKind, AutoMergeConditions, AutoMergeInputs, CiVerdict, JUDGING_SURFACES,
    RollbackBoundary, Step, auto_merge_in_force, live_check_passed, validate_evidence,
};
use conveyor_store as store;
use conveyor_store::approval::{ApprovalDecisionRecord, ApprovalRecord};
use conveyor_store::development::{
    DevelopmentClosureRow, DevelopmentProjectRow, DevelopmentStepRow, DevelopmentStoreError,
    NewDevelopmentClosure, NewDevelopmentProject,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::integrations::github::{GitHub, GitHubError, RepoRef};
use crate::integrations::registry::{LiveCheckObservation, ProbeError, probe_live_check};

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// The review gate's name. A person, never the implementer, decides it.
pub const REVIEW_GATE: &str = "development_projects.review";
/// The merge gate's name. It is also the `approval_policy` key for the earned auto-merge row.
pub const MERGE_GATE: &str = "development_projects.merge_gate";
/// The deploy gate's name. §9.3: a separate decision from the merge, always a person's.
pub const DEPLOY_GATE: &str = "development_projects.deploy_gate";

/// The specification's lifecycle vocabulary (§10.4, §12 T6/D34). A `dev.*` response names the
/// development stage — `review`, `merge`, `deploy` — while the persisted approval row keeps the
/// store's internal `development_projects.*` key. Only the `dev.*` wrappers map: the
/// `development_projects.*` responses keep their existing vocabulary, so their consumers see no
/// change (`conveyor#1553`).
pub const DEV_REVIEW_STAGE: &str = "review";
/// The merge stage, in the specification's vocabulary.
pub const DEV_MERGE_STAGE: &str = "merge";
/// The deploy stage, in the specification's vocabulary.
pub const DEV_DEPLOY_STAGE: &str = "deploy";
/// The `approval.kind` every development gate carries. The decision writer uses it (together
/// with `meta.development_project_id`) to refuse the implementer.
pub const GATE_KIND: &str = "development";

/// The actions whose `approval_policy` row may carry T6's earned auto-merge terms.
///
/// The review and deploy gates stay human: §9.3 makes the deploy a separate decision, and the
/// reviewer is what makes review independent. Auto-merge is the merge gate only.
pub fn is_governed_gate(name: &str) -> bool {
    name == MERGE_GATE
}

// ── views ────────────────────────────────────────────────────────────────────────────────

/// `development_projects.charter` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentCharterIn {
    /// The project's display name.
    pub title: String,
    /// An explicit project key; derived from the title when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Free text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The one repository this project delivers through (`owner/name` or its URL).
    pub repo: String,
    /// The one lane (branch) the project delivers on.
    pub lane: String,
    /// The GitHub issue that carries this unit's intent (`owner/name#N`), when one does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue_ref: Option<String>,
    /// The implementing principal. It cannot decide the gates that judge its work.
    pub implementer_id: Uuid,
    /// The project's own acceptance command, run at the live check.
    pub acceptance_command: String,
    /// The eval/benchmark instrument that measures the project, when one applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instrument_ref: Option<String>,
    /// The gate set the project is judged by. Defaults to review/merge/deploy; it is written
    /// before any branch and the project's own actions never change it (§9.3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate_set: Option<Vec<String>>,
    /// The engine-derived unit certificate's policy (#837). Absent means the unit carries no
    /// pinned specification and its Definition of done stays advisory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof_policy: Option<DevelopmentProofPolicyIn>,
    /// The programme the delivery project rolls up to. When `parent_project_id` is supplied
    /// the new project inherits the parent's programme and tranche; an explicit value that
    /// contradicts the parent is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programme_id: Option<Uuid>,
    /// The programme tranche (the ART) the delivery project belongs to; it must be a tranche
    /// of the named programme. Inherited from `parent_project_id` when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tranche_id: Option<Uuid>,
    /// A parent project in this tenant; the new project is created as its child and inherits
    /// its programme and tranche.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_project_id: Option<Uuid>,
}

/// The unit certificate's policy, as the charter writes it.
///
/// `spec_sha256` is the specification the certificate answers, frozen here: an implementer who
/// could re-pin it would certify against an easier document. `required` selects the Definition of
/// done gate — advisory when false, refusing when true — and only a principal other than the
/// implementer may loosen it (`change_judging_surface`).
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentProofPolicyIn {
    /// The specification's name (for example `docs/SPEC_V2.md`).
    pub spec_name: String,
    /// That specification's SHA-256. Empty is allowed only while the policy is advisory.
    #[serde(default)]
    pub spec_sha256: String,
    /// Whether the unit's Definition of done requires the certificate.
    #[serde(default)]
    pub required: bool,
    /// The weakest link grade the unit certificate may carry (`assumed`, `traced` or
    /// `extracted`). Absent means `assumed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_link_grade: Option<String>,
}

/// The normalized policy, before the development project row exists.
struct ProofPolicySpec {
    spec_name: String,
    spec_sha256: String,
    required: bool,
    required_link_grade: Option<String>,
}

/// One recorded step.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DevelopmentStepOut {
    /// `branch | pull_request | ci | merge | rollback_plan | deploy | live_verify |
    /// rollback_exercise`.
    pub step: String,
    /// The step's evidence document, exactly as recorded.
    pub evidence: Value,
    /// Who recorded it.
    pub recorded_by: Option<String>,
    /// When it was recorded.
    pub recorded_at: DateTime<Utc>,
}

/// `development_projects.pr_open` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentPrOpenIn {
    /// The development project whose pull request is opened.
    pub development_project_id: Uuid,
    /// The pull request's title.
    pub title: String,
    /// The pull request's body.
    pub body: String,
    /// The base branch. Defaults to `project/<project key>` for a `wp/...` lane and to the
    /// registered repository's default branch otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    /// The head branch. Defaults to the development project's lane; when named it must equal it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<String>,
    /// Open the pull request as a draft. Defaults to false: a work-package PR is non-draft.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draft: Option<bool>,
    /// The changed paths the PR touches, recorded on the `pull_request` step for the auto-merge
    /// path-scope condition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paths: Option<Vec<String>>,
}

/// `development_projects.pr_open` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DevelopmentPrOpenOut {
    /// The development project.
    pub development_project_id: String,
    /// The repository slug (`owner/name`).
    pub repo: String,
    /// The head branch.
    pub head: String,
    /// The base branch.
    pub base: String,
    /// The pull request number.
    pub pr_number: u64,
    /// The pull request URL.
    pub pr_url: String,
    /// The pull request head SHA.
    pub head_sha: String,
    /// True when the recorded `pull_request` step was returned and no gateway call was made.
    pub adopted: bool,
    /// The recorded `pull_request` step.
    pub step: DevelopmentStepOut,
}

/// `development_projects.pr_merge` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentPrMergeIn {
    /// The development project whose pull request is merged.
    pub development_project_id: Uuid,
    /// The pull request number. Defaults to the number recorded on the `pull_request` step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pr_number: Option<u64>,
    /// The expected head SHA. Defaults to the CI step's head SHA; when named it must equal it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_head_sha: Option<String>,
    /// `merge | squash | rebase`; defaults to `squash` (a work-package PR squashes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merge_method: Option<String>,
    /// The merge commit title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit_title: Option<String>,
    /// The merge commit message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit_message: Option<String>,
}

/// `development_projects.pr_merge` output: the merged pull request.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DevelopmentPrMergeOut {
    /// The development project.
    pub development_project_id: String,
    /// The repository slug (`owner/name`).
    pub repo: String,
    /// The pull request number.
    pub pr_number: u64,
    /// True when GitHub merged the pull request.
    pub merged: bool,
    /// The merge commit SHA GitHub created.
    pub merge_sha: String,
    /// The head SHA the merge was bound to (the recorded CI head).
    pub head_sha: String,
    /// GitHub's merge message.
    pub message: String,
}

/// One development gate as the actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DevelopmentGateOut {
    /// The gate's name.
    pub gate: String,
    /// The `approval` row id.
    pub approval_id: String,
    /// `pending | approved | rejected | expired | voided`.
    pub status: String,
    /// The quorum.
    pub required_decisions: u16,
    /// Approvals recorded so far.
    pub approvals: u16,
    /// What the gate authorises (the project, gate and head/merge/digest).
    pub target: String,
    /// `human | auto` — read from the tenant's policy row, never from code.
    pub approver_kind: String,
    /// The typed conditions the policy row carries (empty for a human policy).
    pub conditions: Value,
    /// The policy's expiry, when it has one.
    pub expires_at: Option<DateTime<Utc>>,
    /// True when this call resolved the gate under the earned auto-merge policy.
    pub auto_merge: bool,
    /// True when every typed condition was satisfiable from the recorded evidence.
    pub conditions_satisfied: bool,
    /// Why a condition did not hold, when one did not.
    pub reasons: Vec<String>,
    /// True when this call created the gate; false when it returned an existing one.
    pub created: bool,
}

/// The closure record (P1.1): the links the issue's scenarios name.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DevelopmentClosureOut {
    /// The closure row id.
    pub id: String,
    /// The lane the project delivered on.
    pub lane: String,
    /// The pull request's URL.
    pub pr_url: String,
    /// The CI run that gated the merge.
    pub ci_run_id: String,
    /// Always `green` — a red run never reaches closure.
    pub ci_verdict: String,
    /// The independent reviewer's principal id.
    pub reviewer_id: String,
    /// The reviewer's decision (`approve`).
    pub reviewer_decision: String,
    /// The merge commit.
    pub merge_sha: String,
    /// The image digest that was deployed.
    pub deployed_digest: String,
    /// The live check that passed at that digest.
    pub live_check: Value,
    /// The exercised rollback, when the deployment was rolled back (P3.2).
    pub rollback: Option<Value>,
    /// The rendered closure document.
    pub closure: Value,
    /// When the closure was written.
    pub closed_at: DateTime<Utc>,
}

/// The project as `development_projects.get` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DevelopmentProjectOut {
    /// The development project row id.
    pub id: String,
    /// The ordinary project row it charters.
    pub project_id: String,
    /// The one repository.
    pub repo: String,
    /// The one lane.
    pub lane: String,
    /// The GitHub issue that carries this unit's intent, when one does.
    pub issue_ref: Option<String>,
    /// The implementing principal.
    pub implementer_id: String,
    /// The gate set the project is judged by.
    pub gate_set: Value,
    /// The measuring instrument, when one applies.
    pub instrument_ref: Option<String>,
    /// The project's own acceptance command.
    pub acceptance_command: String,
    /// `chartered | in_progress | merged | deployed | verified | closed | refused`.
    pub status: String,
    /// Every step recorded, in order.
    pub steps: Vec<DevelopmentStepOut>,
    /// The three gates, when they exist.
    pub gates: Vec<DevelopmentGateOut>,
    /// The closure record, once the project closes.
    pub closure: Option<DevelopmentClosureOut>,
    /// The charter's row version.
    pub version: i64,
    /// When the project was chartered.
    pub created_at: DateTime<Utc>,
    /// When the charter last changed.
    pub updated_at: DateTime<Utc>,
}

/// `development_projects.record_step` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentStepIn {
    /// The development project.
    pub development_project_id: Uuid,
    /// `branch | pull_request | ci | merge | rollback_plan | deploy | live_verify |
    /// rollback_exercise`.
    pub step: String,
    /// The step's evidence (typed by the step; see the module documentation).
    pub evidence: Value,
}

/// `development_projects.review_gate|merge_gate|deploy_gate` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentGateIn {
    /// The development project.
    pub development_project_id: Uuid,
}

/// `development_projects.close` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentCloseIn {
    /// The development project.
    pub development_project_id: Uuid,
}

/// `development_projects.get` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentGetIn {
    /// The development project.
    pub development_project_id: Uuid,
}

/// `development_projects.change_judging_surface` input — the project's own attempt.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentJudgingChangeIn {
    /// The development project whose judging surface would change.
    pub development_project_id: Uuid,
    /// `gate_set | approval_policy | instrument`.
    pub surface: String,
    /// The requested change (recorded nowhere: the refusal is the answer).
    pub change: Value,
}

/// The outcome of a `change_judging_surface` attempt.
///
/// The three original surfaces always refuse — a development project cannot change what judges
/// it. `proof_policy` admits one safe change (`required`), recorded by the wrapper; `refused` is
/// false only when that toggle was applied, and the refused calls remain refusals.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DevelopmentJudgingChangeOut {
    /// Whether the attempt was refused. False only for an admitted `proof_policy.required`
    /// toggle.
    pub refused: bool,
}

/// `development_projects.deploy` input — the production rollout of a merged change.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentDeployIn {
    /// The development project.
    pub development_project_id: Uuid,
    /// The namespace of the workload to roll out.
    pub namespace: String,
    /// The Deployment to roll out.
    pub deployment: String,
    /// The digest the live check and the deploy record name (what `/health` reports).
    pub digest: String,
    /// The exact container image to roll out (e.g. `ghcr.io/owner/name@sha256:...`); defaults to
    /// `digest` when it is already an image reference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// The container to update; the Deployment's first container when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<String>,
    /// The max applied migration version at deploy time.
    pub migration_generation: i64,
}

/// `development_projects.live_verify` input — the production live probe.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentLiveVerifyIn {
    /// The development project.
    pub development_project_id: Uuid,
    /// The service's public `/health` URL that reports the serving digest.
    pub check_url: String,
    /// The project's own acceptance command, recorded with the observation; the probe itself is
    /// the `/health` request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acceptance_command: Option<String>,
}

/// `development_projects.rollback` input — an exercised rollback's evidence (P3.2).
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentRollbackIn {
    /// The development project.
    pub development_project_id: Uuid,
    /// The digest the deployed change was serving (what was rolled back from). It must equal the
    /// recorded deploy digest.
    pub deployed_digest: String,
    /// The prior release's digest that serves again after the rollback.
    pub restored_digest: String,
    /// The max applied migration version at deploy time — the schema generation the rollback
    /// names. It must equal the deploy step's recorded generation when that carries one.
    pub migration_generation: i64,
    /// `/health` at the restored digest. P3.2 requires 200.
    pub health_status: u16,
    /// What proves the rollback was exercised (commands, timestamps, links).
    pub evidence: Vec<String>,
}

/// `development_projects.sync_github` input (conveyor#3177).
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentGithubSyncIn {
    /// The registered repository (`repository` row) whose GitHub facts are synced.
    pub repository_id: Uuid,
}

/// `development_projects.sync_github` output: the counts the sync wrote.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DevelopmentGithubSyncOut {
    /// The repository row the fact rows belong to.
    pub repository_id: String,
    /// Issue facts inserted or updated.
    pub issues: i64,
    /// Branch facts inserted or updated.
    pub branches: i64,
    /// Pull-request facts inserted or updated.
    pub pull_requests: i64,
    /// Check-run facts inserted or updated.
    pub check_runs: i64,
    /// Merge facts inserted or updated.
    pub merges: i64,
    /// Current fact rows inserted across every kind.
    pub inserted: i64,
    /// Current fact rows updated across every kind.
    pub updated: i64,
    /// Append-only history rows written for the changed facts.
    pub history: i64,
}

/// `development_projects.github_state` input — the unit's GitHub issue reference (conveyor#3177).
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentGithubStateIn {
    /// The unit's GitHub issue (`owner/name#N`).
    pub issue_ref: String,
}

/// One synced issue fact as `development_projects.github_state` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GithubIssueStateOut {
    /// GitHub's numeric issue id.
    pub github_id: i64,
    /// The issue number.
    pub number: i64,
    /// The issue title.
    pub title: String,
    /// `open` or `closed`.
    pub state: String,
    /// The issue's browser URL.
    pub html_url: String,
}

/// One synced branch fact as `development_projects.github_state` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GithubBranchStateOut {
    /// The branch name.
    pub name: String,
    /// The commit SHA at the branch head.
    pub head_sha: String,
}

/// One synced pull-request fact as `development_projects.github_state` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GithubPullRequestStateOut {
    /// GitHub's numeric pull request id.
    pub github_id: i64,
    /// The pull request number.
    pub number: i64,
    /// The pull request title.
    pub title: String,
    /// `open` or `closed`.
    pub state: String,
    /// The head branch name.
    pub head_ref: String,
    /// The head commit SHA.
    pub head_sha: String,
    /// The base branch name.
    pub base_ref: String,
    /// Whether the pull request was merged.
    pub merged: bool,
    /// When it was merged, when it was.
    pub merged_at: Option<DateTime<Utc>>,
    /// GitHub's merge commit SHA, when merged.
    pub merge_commit_sha: Option<String>,
    /// The pull request's browser URL.
    pub html_url: String,
}

/// One synced check-run fact as `development_projects.github_state` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GithubCheckRunStateOut {
    /// GitHub's numeric check-run id.
    pub github_id: i64,
    /// The commit SHA the check ran on.
    pub head_sha: String,
    /// The check's name.
    pub name: String,
    /// The check's status.
    pub status: String,
    /// The check's conclusion, when completed.
    pub conclusion: Option<String>,
    /// The pull request number the check belongs to, when known.
    pub pull_number: Option<i64>,
}

/// One synced merge fact as `development_projects.github_state` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GithubMergeStateOut {
    /// The merged pull request's number.
    pub pull_number: i64,
    /// The merge commit SHA.
    pub merge_sha: String,
    /// The merged pull request's head SHA.
    pub head_sha: String,
    /// The base branch it merged into.
    pub base_ref: String,
    /// When it was merged.
    pub merged_at: DateTime<Utc>,
}

/// The unit's GitHub state, read from the synced conveyor rows (conveyor#3177).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DevelopmentGithubStateOut {
    /// The unit's GitHub issue reference.
    pub issue_ref: String,
    /// The repository row the rows belong to.
    pub repository_id: String,
    /// The synced issue, when one exists.
    pub issue: Option<GithubIssueStateOut>,
    /// Synced branches linked to the unit (its lane's branches).
    pub branches: Vec<GithubBranchStateOut>,
    /// Synced pull requests linked to the unit.
    pub pull_requests: Vec<GithubPullRequestStateOut>,
    /// Synced check runs on the unit's PR heads.
    pub checks: Vec<GithubCheckRunStateOut>,
    /// Synced merges of the unit's pull requests.
    pub merges: Vec<GithubMergeStateOut>,
}

// ── errors and mappers ───────────────────────────────────────────────────────────────────

fn development_error(error: DevelopmentStoreError, action: &str) -> ActionError {
    match error {
        DevelopmentStoreError::Database(error) => store_error(error, action),
        DevelopmentStoreError::NotFound(id) => {
            ActionError::resource_not_found(&format!("such development project ({id})"))
        }
        DevelopmentStoreError::ProjectAlreadyChartered(project) => ActionError::new(
            409,
            "development_project_exists",
            format!("{action}: project {project} already carries a development charter"),
        ),
        DevelopmentStoreError::IssueAlreadyChartered(issue) => ActionError::new(
            409,
            "issue_already_chartered",
            format!("{action}: issue {issue} already carries a development unit"),
        ),
        DevelopmentStoreError::ImplementerNotFound(id) => {
            ActionError::resource_not_found(&format!("such implementer ({id})"))
        }
        DevelopmentStoreError::StepAlreadyRecorded(step) => ActionError::new(
            409,
            "step_already_recorded",
            format!("{action}: the {step} step is evidence; it is recorded once"),
        ),
        DevelopmentStoreError::StepOutOfOrder { step, missing } => ActionError::new(
            409,
            "step_out_of_order",
            format!(
                "{action}: the {step} step cannot be recorded before {}",
                missing.join(", ")
            ),
        ),
        DevelopmentStoreError::ClosureExists(id) => ActionError::new(
            409,
            "already_closed",
            format!("{action}: development project {id} already has its closure record"),
        ),
        DevelopmentStoreError::ClosureGateMissing(gate) => ActionError::new(
            409,
            "gate_not_approved",
            format!("{action}: the {gate} gate is not approved"),
        ),
        DevelopmentStoreError::ProofPolicyExists(id) => ActionError::new(
            409,
            "proof_policy_exists",
            format!("{action}: development project {id} already carries a proof policy"),
        ),
        DevelopmentStoreError::ProofPolicyMissing(id) => ActionError::new(
            409,
            "proof_policy_missing",
            format!("{action}: development project {id} carries no proof policy"),
        ),
    }
}

fn charter_project_store_error(
    error: store::project::ProjectStoreError,
    action: &str,
) -> ActionError {
    match error {
        store::project::ProjectStoreError::Parent(parent) => {
            crate::control::parent_error(parent, action)
        }
        store::project::ProjectStoreError::TrancheWithoutProgramme => invalid(
            "tranche_id",
            "invalid_value",
            "a tranche belongs to a programme; name the programme too",
        ),
        store::project::ProjectStoreError::TrancheNotInProgramme { .. } => invalid(
            "tranche_id",
            "invalid_value",
            "the tranche is not a tranche of the named programme",
        ),
        store::project::ProjectStoreError::PortfolioMismatch {
            explicit,
            programme,
        } => invalid(
            "portfolio_id",
            "invalid_value",
            format!("portfolio {explicit} is not the programme's portfolio {programme}"),
        ),
        store::project::ProjectStoreError::ParentCycle => ActionError::new(
            409,
            "parent_cycle",
            "the parent assignment would form a cycle among projects",
        ),
        store::project::ProjectStoreError::KeyExhausted { .. } => ActionError::new(
            409,
            "conflict",
            "every derived key for this title is taken; supply an explicit `key`",
        ),
        store::project::ProjectStoreError::Database(database) => store_error(database, action),
        other => {
            tracing::error!(error = %other, action, "charter the development project row");
            ActionError::internal()
        }
    }
}

fn policy_from_row(row: &DevelopmentProjectRow) -> DevelopmentProjectOut {
    DevelopmentProjectOut {
        id: row.id.to_string(),
        project_id: row.project_id.to_string(),
        repo: row.repo.clone(),
        lane: row.lane.clone(),
        issue_ref: row.issue_ref.clone(),
        implementer_id: row.implementer_id.to_string(),
        gate_set: row.gate_set.clone(),
        instrument_ref: row.instrument_ref.clone(),
        acceptance_command: row.acceptance_command.clone(),
        status: row.status.clone(),
        steps: Vec::new(),
        gates: Vec::new(),
        closure: None,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn step_out(row: &DevelopmentStepRow) -> DevelopmentStepOut {
    DevelopmentStepOut {
        step: row.step.clone(),
        evidence: row.evidence.clone(),
        recorded_by: row.recorded_by.map(|id| id.to_string()),
        recorded_at: row.created_at,
    }
}

fn closure_out(row: &DevelopmentClosureRow) -> DevelopmentClosureOut {
    let rollback = row
        .closure
        .get("rollback")
        .cloned()
        .filter(|v| !v.is_null());
    DevelopmentClosureOut {
        id: row.id.to_string(),
        lane: row.lane.clone(),
        pr_url: row.pr_url.clone(),
        ci_run_id: row.ci_run_id.clone(),
        ci_verdict: row.ci_verdict.clone(),
        reviewer_id: row.reviewer_id.to_string(),
        reviewer_decision: row
            .closure
            .get("review")
            .and_then(|review| review.get("decision"))
            .and_then(Value::as_str)
            .unwrap_or("approve")
            .to_owned(),
        merge_sha: row.merge_sha.clone(),
        deployed_digest: row.deployed_digest.clone(),
        live_check: row.live_check.clone(),
        rollback,
        closure: row.closure.clone(),
        closed_at: row.created_at,
    }
}

fn gate_out(
    record: &ApprovalRecord,
    policy: &GatePolicy,
    created: bool,
    reasons: Vec<String>,
) -> DevelopmentGateOut {
    DevelopmentGateOut {
        gate: record.approval.gate.clone(),
        approval_id: record.approval.id.to_string(),
        status: record.approval.status.as_str().to_owned(),
        required_decisions: record.approval.required_decisions,
        approvals: record.approval.approvals,
        target: record
            .meta
            .get("target")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        approver_kind: policy.approver_kind.as_str().to_owned(),
        conditions: policy.conditions.clone(),
        expires_at: policy.expires_at,
        auto_merge: policy.auto_merge,
        conditions_satisfied: policy.conditions_satisfied,
        reasons,
        created,
    }
}

/// The evaluated policy for one gate.
struct GatePolicy {
    approver_kind: ApproverKind,
    conditions: Value,
    expires_at: Option<DateTime<Utc>>,
    auto_merge: bool,
    conditions_satisfied: bool,
    reasons: Vec<String>,
}

impl GatePolicy {
    fn human() -> Self {
        Self {
            approver_kind: ApproverKind::Human,
            conditions: json!({}),
            expires_at: None,
            auto_merge: false,
            conditions_satisfied: false,
            reasons: Vec::new(),
        }
    }
}

// ── shared reads ────────────────────────────────────────────────────────────────────────

fn require_project(
    row: Option<DevelopmentProjectRow>,
    id: Uuid,
) -> Result<DevelopmentProjectRow, ActionError> {
    row.ok_or_else(|| ActionError::resource_not_found(&format!("such development project ({id})")))
}

async fn load_project(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    id: Uuid,
) -> Result<DevelopmentProjectRow, ActionError> {
    let row = store::development::get_tx(&mut *tx, tenant, id)
        .await
        .map_err(|error| development_error(error, "development_projects.get"))?;
    require_project(row, id)
}

async fn load_step(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    development_project_id: Uuid,
    step: Step,
) -> Result<Option<DevelopmentStepRow>, ActionError> {
    store::development::step_tx(&mut *tx, tenant, development_project_id, step)
        .await
        .map_err(|error| development_error(error, "development_projects"))
}

/// The rollback plan's typed boundary (issue #669).
///
/// The deploy gate, the rollback action and the domain's evidence validator all read
/// [`RollbackBoundary::decide`], so the plan has one reader and no caller restates the
/// `backward_compatible`/`restore_path` rule. A plan that does not declare the boundary is
/// refused rather than defaulted.
fn rollback_boundary(plan: &DevelopmentStepRow) -> Result<RollbackBoundary, ActionError> {
    let backward_compatible = plan
        .evidence
        .get("backward_compatible")
        .and_then(Value::as_bool)
        .ok_or_else(|| {
            ActionError::new(
                409,
                "rollback_plan_incomplete",
                "the rollback plan carries no `backward_compatible` declaration; the schema \
                 boundary it crosses cannot be decided",
            )
        })?;
    RollbackBoundary::decide(
        backward_compatible,
        plan.evidence.get("restore_path").and_then(Value::as_str),
    )
    .map_err(|error| ActionError::new(409, "rollback_plan_incomplete", error.to_string()))
}

fn parse_step(raw: &str) -> Result<Step, ActionError> {
    raw.parse::<Step>()
        .map_err(|error| invalid("step", "invalid_value", error.to_string()))
}

/// Refuse a step whose predecessors are missing before any gate or digest check runs, so the
/// caller is told about the skipped step rather than about a gate that cannot exist yet. The
/// store repeats the check under the project's row lock; this is the readable half.
async fn ensure_predecessors(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    development_project_id: Uuid,
    step: Step,
) -> Result<(), ActionError> {
    let steps = store::development::steps_tx(&mut *tx, tenant, development_project_id)
        .await
        .map_err(|error| development_error(error, "development_projects.record_step"))?;
    let recorded: Vec<&str> = steps.iter().map(|row| row.step.as_str()).collect();
    let missing: Vec<String> = step
        .requires()
        .iter()
        .filter(|required| !recorded.iter().any(|current| *current == required.as_str()))
        .map(|required| required.as_str().to_owned())
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(development_error(
        DevelopmentStoreError::StepOutOfOrder {
            step: step.as_str().to_owned(),
            missing,
        },
        "development_projects.record_step",
    ))
}

/// The development gate that stands for `(project, gate)`: a pending one first, then the newest
/// approved one, unless a later decision rejected it.
///
/// `pub(crate)` because the unit facts builder (`crate::proof::facts`) derives the same gate
/// observations the close path resolves; there is one gate reader, not a second one.
pub(crate) async fn find_gate(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    project_id: Uuid,
    gate: &str,
) -> Result<Option<ApprovalRecord>, ActionError> {
    find_gate_on(tx, tenant, project_id, gate, None).await
}

/// Whether a gate was opened for the commit `ci` judged.
///
/// A reworked change has a later CI verdict on another commit; a decision about the earlier commit
/// says nothing about it. A gate that names no commit counts for the evidence it was opened after.
fn gate_judges(record: &ApprovalRecord, ci: &DevelopmentStepRow) -> bool {
    match record.meta.get("head_sha").and_then(Value::as_str) {
        Some(head) => ci
            .evidence
            .get("sha")
            .and_then(Value::as_str)
            .is_some_and(|sha| sha.eq_ignore_ascii_case(head)),
        None => record.created_at >= ci.created_at,
    }
}

/// The project's gates of one name, on the commit `ci` judged when it is given.
async fn gates_on(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    project_id: Uuid,
    gate: &str,
    ci: Option<&DevelopmentStepRow>,
) -> Result<Vec<ApprovalRecord>, ActionError> {
    let rows = store::approval::list_approvals_tx(
        &mut *tx,
        tenant,
        None,
        None,
        None,
        Some(project_id),
        None,
        None,
        store::actions::MAX_LIMIT,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, gate, "list the project's development gates");
        ActionError::internal()
    })?;
    Ok(rows
        .into_iter()
        .filter(|row| row.approval.gate == gate && row.approval.kind == GATE_KIND)
        .filter(|row| ci.is_none_or(|ci| gate_judges(row, ci)))
        .collect())
}

/// The ids of the rejected gates among `gates`.
fn rejected_gates(gates: &[ApprovalRecord]) -> Vec<Uuid> {
    gates
        .iter()
        .filter(|row| row.approval.status == conveyor_domain::ApprovalStatus::Rejected)
        .map(|row| row.approval.id)
        .collect()
}

/// [`find_gate`], counting only the gates on the commit `ci` judged when it is given.
async fn find_gate_on(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    project_id: Uuid,
    gate: &str,
    ci: Option<&DevelopmentStepRow>,
) -> Result<Option<ApprovalRecord>, ActionError> {
    let matching = gates_on(&mut *tx, tenant, project_id, gate, ci).await?;
    // A pending gate is the current one. Otherwise the latest decision counts: an approval stands
    // only when its gate was opened after the last rejection, so whoever gave it could know of
    // that rejection. Two decisions that cross each other are a rejection.
    if let Some(pending) = matching
        .iter()
        .find(|row| row.approval.status == conveyor_domain::ApprovalStatus::Pending)
    {
        return Ok(Some(pending.clone()));
    }
    let rejected = rejected_gates(&matching);
    let Some(approved) = matching
        .into_iter()
        .filter(|row| row.approval.status == conveyor_domain::ApprovalStatus::Approved)
        .max_by_key(|row| row.approval.id)
    else {
        return Ok(None);
    };
    let outranked =
        store::approval::rejected_since_tx(&mut *tx, tenant, approved.approval.id, &rejected)
            .await
            .map_err(|error| {
                tracing::error!(%error, gate, "compare the gate's decisions");
                ActionError::internal()
            })?;
    Ok((!outranked).then_some(approved))
}

/// Request a development gate, or return the existing pending/approved one.
///
/// The partial unique index `uq_appr_development_pending` backs the "one pending" half; the
/// re-read after the insert means a race surfaces as the existing row rather than a second gate.
async fn request_gate(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project: &DevelopmentProjectRow,
    gate: &'static str,
    target: String,
    extra_meta: Value,
    ci: Option<&DevelopmentStepRow>,
) -> Result<(ApprovalRecord, bool), ActionError> {
    if let Some(existing) = find_gate_on(&mut *tx, ctx.tenant, project.project_id, gate, ci).await?
    {
        return Ok((existing, false));
    }
    let mut meta = match extra_meta {
        Value::Object(object) => object,
        _ => serde_json::Map::new(),
    };
    meta.insert(
        "development_project_id".to_owned(),
        Value::String(project.id.to_string()),
    );
    meta.insert(
        "implementer_id".to_owned(),
        Value::String(project.implementer_id.to_string()),
    );
    meta.insert("target".to_owned(), Value::String(target));
    meta.insert("gate_set".to_owned(), project.gate_set.clone());
    // The tenant's policy row governs the gate, its quorum included: `approval_policies.set`
    // admits this gate and stores the count; absent means one decision. The opener supplies no
    // count, so it cannot lower the tenant's policy (v1-u5-merge-gate-quorum).
    let policy = store::approval_policy::get(&mut *tx, ctx.tenant, gate)
        .await
        .map_err(|error| {
            tracing::error!(%error, gate, "read the gate's approval policy");
            ActionError::internal()
        })?;
    let required_decisions = policy.map(|policy| policy.required_decisions).unwrap_or(1);
    let new = store::approval::NewApproval {
        project_id: Some(project.project_id),
        gate: gate.to_owned(),
        kind: GATE_KIND.to_owned(),
        required_decisions,
        requested_by: Some(ctx.actor_id),
        meta: Value::Object(meta),
        ..store::approval::NewApproval::new(gate, GATE_KIND)
    };
    let approval = store::approval::insert_approval_tx(&mut *tx, ctx.tenant, &new)
        .await
        .map_err(|error| match error {
            store::ApprovalStoreError::Conflict => ActionError::new(
                409,
                "gate_exists",
                format!("{gate} already has a pending gate for this project"),
            ),
            other => {
                tracing::error!(%other, gate, "insert a development gate");
                ActionError::internal()
            }
        })?;
    let record = store::approval::get_approval_tx(&mut *tx, ctx.tenant, approval.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "read the development gate just inserted");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)?;
    Ok((record, true))
}

pub(crate) fn gate_approved(record: &Option<ApprovalRecord>) -> bool {
    record
        .as_ref()
        .is_some_and(|record| record.approval.status == conveyor_domain::ApprovalStatus::Approved)
}

fn ci_verdict(evidence: &Value) -> Option<CiVerdict> {
    evidence
        .get("verdict")
        .and_then(Value::as_str)
        .and_then(|raw| raw.parse().ok())
}

// ── development_projects.charter ────────────────────────────────────────────────────────

/// The programme hierarchy a charter asks the delivery project to sit in.
struct CharterHierarchy {
    programme_id: Option<Uuid>,
    tranche_id: Option<Uuid>,
    parent_project_id: Option<Uuid>,
}

fn describe_optional_id(id: Option<Uuid>) -> String {
    id.map_or_else(|| "none".to_owned(), |id| id.to_string())
}

/// Resolve the delivery project's programme, tranche and parent.
///
/// A `parent_project_id` inherits the parent's `programme_id` and `tranche_id`; an explicit
/// value that contradicts the parent is a `409 hierarchy_conflict`. Without a parent the
/// explicit values stand. References must exist in the tenant and a tranche must belong to
/// the programme that owns it.
async fn resolve_charter_hierarchy(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    action: &str,
    input: &DevelopmentCharterIn,
) -> Result<CharterHierarchy, ActionError> {
    let (programme_id, tranche_id) = match input.parent_project_id {
        Some(parent_id) => {
            let parent: Option<(Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
                "SELECT programme_id, tranche_id
                   FROM project
                  WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(parent_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "read the parent project for a charter");
                ActionError::internal()
            })?;
            let Some((parent_programme, parent_tranche)) = parent else {
                return Err(ActionError::resource_not_found("such parent project"));
            };
            if let Some(explicit) = input.programme_id
                && Some(explicit) != parent_programme
            {
                return Err(ActionError::new(
                    409,
                    "hierarchy_conflict",
                    format!(
                        "{action}: programme_id {explicit} contradicts the parent project's \
                         programme {}",
                        describe_optional_id(parent_programme)
                    ),
                ));
            }
            if let Some(explicit) = input.tranche_id
                && Some(explicit) != parent_tranche
            {
                return Err(ActionError::new(
                    409,
                    "hierarchy_conflict",
                    format!(
                        "{action}: tranche_id {explicit} contradicts the parent project's \
                         tranche {}",
                        describe_optional_id(parent_tranche)
                    ),
                ));
            }
            (parent_programme, parent_tranche)
        }
        None => (input.programme_id, input.tranche_id),
    };
    if let Some(programme_id) = programme_id {
        let present: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM programme WHERE tenant_id = $1 AND id = $2)",
        )
        .bind(tenant.as_uuid())
        .bind(programme_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "validate the charter programme");
            ActionError::internal()
        })?;
        if !present {
            return Err(ActionError::resource_not_found("such programme"));
        }
    }
    if let Some(tranche_id) = tranche_id {
        let Some(programme_id) = programme_id else {
            return Err(invalid(
                "tranche_id",
                "invalid_value",
                "a tranche belongs to a programme; name the programme too",
            ));
        };
        let belongs: bool = sqlx::query_scalar(
            "SELECT EXISTS (
                 SELECT 1
                   FROM programme_tranche
                  WHERE tenant_id = $1 AND programme_id = $2 AND id = $3
             )",
        )
        .bind(tenant.as_uuid())
        .bind(programme_id)
        .bind(tranche_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "validate the charter tranche");
            ActionError::internal()
        })?;
        if !belongs {
            return Err(invalid(
                "tranche_id",
                "invalid_value",
                "the tranche is not a tranche of the named programme",
            ));
        }
    }
    Ok(CharterHierarchy {
        programme_id,
        tranche_id,
        parent_project_id: input.parent_project_id,
    })
}

/// Charter a development project: one repo, one lane, before any branch (§6.4, §9.1 1).
///
/// The project row, the charter and the project's board (from the tenant's `board_template`,
/// through the one helper `projects.create` uses) are written in the same transaction, so a
/// chartered project has a board whose lanes accept cards and runs.
#[crate::action(
    name = "development_projects.charter",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_charter(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentCharterIn,
) -> Result<HandlerOutput<DevelopmentProjectOut>, ActionError> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    let repo = input.repo.trim();
    if repo.is_empty() || repo.chars().any(char::is_whitespace) {
        return Err(invalid(
            "repo",
            "invalid_value",
            "one repository, with no whitespace",
        ));
    }
    let lane = input.lane.trim();
    if lane.is_empty() || lane.chars().any(char::is_whitespace) {
        return Err(invalid(
            "lane",
            "invalid_value",
            "one lane (branch name), with no whitespace",
        ));
    }
    let issue_ref = match input.issue_ref.as_deref() {
        None => None,
        Some(raw) => {
            let candidate = raw.trim();
            let shape = candidate.rsplit_once('#').and_then(|(slug, number)| {
                let (owner, name) = slug.split_once('/')?;
                let part_ok = |value: &str| {
                    !value.is_empty()
                        && value
                            .chars()
                            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
                };
                let number_ok = number.parse::<u64>().is_ok_and(|number| number > 0);
                (part_ok(owner) && part_ok(name) && number_ok).then_some(candidate)
            });
            match shape {
                Some(issue) => Some(issue.to_owned()),
                None => {
                    return Err(invalid(
                        "issue_ref",
                        "issue_ref_invalid",
                        "expected owner/name#N, a public repository slug and a positive issue number",
                    ));
                }
            }
        }
    };
    let acceptance = input.acceptance_command.trim();
    if acceptance.is_empty() {
        return Err(invalid(
            "acceptance_command",
            "required",
            "the project's own acceptance command is required",
        ));
    }
    let gate_set = match input.gate_set.as_ref() {
        None => json!(conveyor_domain::development::DEFAULT_GATE_SET),
        Some(gates) => {
            if gates.is_empty() {
                return Err(invalid("gate_set", "invalid_value", "must not be empty"));
            }
            for gate in gates {
                if !matches!(gate.as_str(), "design" | "review" | "merge" | "deploy") {
                    return Err(invalid(
                        "gate_set",
                        "invalid_value",
                        format!(
                            "unknown gate {gate:?}; the development gates are design, review, \
                             merge and deploy"
                        ),
                    ));
                }
            }
            for required in ["merge", "deploy"] {
                if !gates.iter().any(|gate| gate == required) {
                    return Err(invalid(
                        "gate_set",
                        "invalid_value",
                        format!("the gate set must include {required:?}"),
                    ));
                }
            }
            json!(gates)
        }
    };

    // The unit certificate's policy is normalized here, before any row exists: the digest shape
    // and the required/blank-spec rule are the action's refusals, and the table's CHECKs are the
    // backstop for a row written by any other path.
    let proof_policy = match input.proof_policy.as_ref() {
        None => None,
        Some(policy) => {
            let spec_name = policy.spec_name.trim();
            if spec_name.is_empty() {
                return Err(invalid(
                    "proof_policy.spec_name",
                    "required",
                    "must not be empty",
                ));
            }
            let spec_sha256 = policy.spec_sha256.trim();
            let digest_ok = spec_sha256.is_empty()
                || (spec_sha256.len() == 64
                    && spec_sha256
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)));
            if !digest_ok {
                return Err(invalid(
                    "proof_policy.spec_sha256",
                    "invalid_value",
                    "must be a lower-case SHA-256 (64 hex characters) or empty",
                ));
            }
            if policy.required && spec_sha256.is_empty() {
                return Err(invalid(
                    "proof_policy.spec_sha256",
                    "required",
                    "a required unit gate must pin the specification digest",
                ));
            }
            let required_link_grade = match policy.required_link_grade.as_deref() {
                None => None,
                Some(raw) => {
                    let parsed = store::proof::LinkGrade::parse(raw.trim()).ok_or_else(|| {
                        ActionError::new(
                            422,
                            "proof_policy.required_link_grade",
                            "required_link_grade is `assumed`, `traced` or `extracted`",
                        )
                    })?;
                    Some(parsed.as_str().to_owned())
                }
            };
            Some(ProofPolicySpec {
                spec_name: spec_name.to_owned(),
                spec_sha256: spec_sha256.to_owned(),
                required: policy.required,
                required_link_grade,
            })
        }
    };

    let hierarchy =
        resolve_charter_hierarchy(&mut *tx, ctx.tenant, "development_projects.charter", &input)
            .await?;

    let key = match input.key.as_deref() {
        Some(raw) => {
            // A replay names the same charter and gets the same row. The key is the tenant's
            // project key, so the read is the unique index and cannot race the insert: two
            // first-time charters with one key serialise on the project insert itself.
            //
            // The key is read as given when it is a `Code` or has the shape the charter itself
            // derives (`store::project::derive_key` writes uppercase, which `Code` refuses), so a
            // derived-key project can replay. Any other key is refused before the read. `Code`
            // still governs a key that names no project: the only case in which one is minted.
            let parsed = conveyor_domain::Code::parse(raw)
                .map_err(|error| invalid("key", "invalid_value", error.to_string()));
            let parsed = match parsed {
                Err(error) if !store::project::is_derived_key_shape(raw) => return Err(error),
                other => other,
            };
            let key = raw.to_owned();
            if let Some(project) = store::project::get_project_by_key_tx(&mut *tx, ctx.tenant, &key)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "read the development project by key");
                    ActionError::internal()
                })?
            {
                let existing = store::development::get_by_project_id_tx(
                    &mut *tx, ctx.tenant, project.id,
                )
                .await
                .map_err(|error| {
                    tracing::error!(%error, "read the development charter by project");
                    ActionError::internal()
                })?
                .ok_or_else(|| {
                    ActionError::new(
                        409,
                        "project_exists_without_charter",
                        format!(
                            "development_projects.charter: project {key} exists but carries no \
                             development charter"
                        ),
                    )
                })?;
                let mut mismatched = Vec::new();
                if existing.repo != repo {
                    mismatched.push("repo");
                }
                if existing.lane != lane {
                    mismatched.push("lane");
                }
                if existing.implementer_id != input.implementer_id {
                    mismatched.push("implementer_id");
                }
                if issue_ref.is_some() && existing.issue_ref != issue_ref {
                    mismatched.push("issue_ref");
                }
                // The fields that judge the work are written once, so a replay that restates one
                // differently is another charter. An omitted gate set restates nothing. The title
                // is not compared: a project's name is editable after its charter.
                if existing.acceptance_command != acceptance {
                    mismatched.push("acceptance_command");
                }
                if input.gate_set.is_some() && existing.gate_set != gate_set {
                    mismatched.push("gate_set");
                }
                let (existing_programme, existing_tranche, existing_parent): (
                    Option<Uuid>,
                    Option<Uuid>,
                    Option<Uuid>,
                ) = sqlx::query_as(
                    "SELECT programme_id, tranche_id, parent_project_id
                       FROM project
                      WHERE tenant_id = $1 AND id = $2",
                )
                .bind(ctx.tenant.as_uuid())
                .bind(project.id)
                .fetch_one(&mut *tx)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "read the development project hierarchy");
                    ActionError::internal()
                })?;
                if existing_programme != hierarchy.programme_id {
                    mismatched.push("programme_id");
                }
                if existing_tranche != hierarchy.tranche_id {
                    mismatched.push("tranche_id");
                }
                if existing_parent != hierarchy.parent_project_id {
                    mismatched.push("parent_project_id");
                }
                let existing_policy =
                    store::development::proof_policy_tx(&mut *tx, ctx.tenant, existing.id)
                        .await
                        .map_err(|error| {
                            tracing::error!(?error, "read the development proof policy");
                            ActionError::internal()
                        })?;
                let policy_matches = match (&proof_policy, &existing_policy) {
                    (None, None) => true,
                    (Some(requested), Some(existing)) => {
                        let requested_grade = requested
                            .required_link_grade
                            .as_deref()
                            .unwrap_or("assumed");
                        requested.spec_name == existing.spec_name
                            && requested.spec_sha256 == existing.spec_sha256
                            && requested.required == existing.required
                            && requested_grade == existing.required_link_grade.as_str()
                    }
                    _ => false,
                };
                if !policy_matches {
                    mismatched.push("proof_policy");
                }
                if !mismatched.is_empty() {
                    return Err(ActionError::new(
                        409,
                        "charter_mismatch",
                        format!(
                            "development_projects.charter: key {key} is already chartered with a \
                             different {}; a replay must name the same charter",
                            mismatched.join(", ")
                        ),
                    ));
                }
                // Older chartered projects predate the board fix: a replay repairs a missing
                // board from the tenant's template (the same helper the create path uses, which
                // is idempotent by board name and lane kind). A project that already has its
                // board is left untouched, so a tenant without a template is unaffected; a
                // project with no board and no template keeps replaying as before rather than
                // refusing — the replay names the same row and returns it.
                // A closed or archived project takes no new work, so it is not given a board.
                let boards = store::board::list_boards_tx(&mut *tx, ctx.tenant, project.id)
                    .await
                    .map_err(|error| {
                        tracing::error!(%error, "read the chartered project's boards");
                        ActionError::internal()
                    })?;
                let takes_work = !matches!(project.status.as_str(), "closed" | "archived");
                if boards.is_empty() && takes_work {
                    match crate::board::projects::insert_board_from_template(
                        &mut *tx, &ctx, project.id, None,
                    )
                    .await
                    {
                        Ok(()) => {}
                        Err(error) if error.code == "board-template-missing" => {
                            tracing::warn!(
                                project_id = %project.id,
                                "development_projects.charter: replay found no board and no board \
                                 template to repair it from"
                            );
                        }
                        Err(error) => return Err(error),
                    }
                }
                return Ok(HandlerOutput::ok(policy_from_row(&existing)));
            }
            parsed?.to_string()
        }
        None => store::project::derive_project_key_tx(&mut *tx, ctx.tenant, title)
            .await
            .map_err(|error| match error {
                store::project::ProjectStoreError::KeyExhausted { .. } => ActionError::new(
                    409,
                    "conflict",
                    "every derived key for this title is taken; supply an explicit `key`",
                ),
                other => {
                    tracing::error!(%other, "derive the development project key");
                    ActionError::internal()
                }
            })?,
    };

    let project = store::project::insert_project_tx(
        &mut *tx,
        ctx.tenant,
        &store::project::NewProject {
            key,
            name: title.to_owned(),
            description: input.description.unwrap_or_default(),
            status: Some("active".to_owned()),
            programme_id: hierarchy.programme_id,
            portfolio_id: None,
            tranche_id: hierarchy.tranche_id,
            project_type_code: Some("development".to_owned()),
            phase_code: None,
            owner_user_id: Some(ctx.actor_id),
            repo_url: Some(repo.to_owned()),
            meta: json!({"development_project": true, "lane": lane}),
        },
    )
    .await
    .map_err(|error| charter_project_store_error(error, "development_projects.charter"))?;

    if let Some(parent_id) = hierarchy.parent_project_id {
        store::project::set_project_parent_tx(&mut *tx, ctx.tenant, project.id, Some(parent_id))
            .await
            .map_err(|error| charter_project_store_error(error, "development_projects.charter"))?;
    }
    if let Some(tranche_id) = hierarchy.tranche_id {
        // A chartered delivery unit carries the same active membership history as any other
        // project assigned to a tranche; the matrix reads memberships, not the column.
        store::portfolio::assign_project_tranche_tx(
            &mut *tx, ctx.tenant, project.id, tranche_id, None,
        )
        .await
        .map_err(|error| {
            crate::portfolio::portfolio_error(error, "development_projects.charter")
        })?;
    }

    let row = store::development::insert_tx(
        &mut *tx,
        ctx.tenant,
        &NewDevelopmentProject {
            project_id: project.id,
            repo: repo.to_owned(),
            lane: lane.to_owned(),
            issue_ref,
            implementer_id: input.implementer_id,
            gate_set,
            instrument_ref: input.instrument_ref,
            acceptance_command: acceptance.to_owned(),
            created_by: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| development_error(error, "development_projects.charter"))?;

    if let Some(policy) = &proof_policy {
        store::development::insert_proof_policy_tx(
            &mut *tx,
            ctx.tenant,
            &store::development::NewProofPolicy {
                development_project_id: row.id,
                spec_name: policy.spec_name.clone(),
                spec_sha256: policy.spec_sha256.clone(),
                required: policy.required,
                required_link_grade: policy.required_link_grade.clone(),
            },
        )
        .await
        .map_err(|error| development_error(error, "development_projects.charter"))?;
    }

    // A chartered project has a board like a created one: its lanes take cards and a card
    // starts a run. The one helper `projects.create` uses, in this same transaction, so a
    // chartered project without a board is impossible (S5-D5); a missing board template is
    // the same `409 board-template-missing` the create action refuses.
    crate::board::projects::insert_board_from_template(&mut *tx, &ctx, project.id, None).await?;

    Ok(HandlerOutput::created(policy_from_row(&row)))
}

// ── the GitHub channel: repository lookup, fact verification and state reads ─────────────

/// Resolve the tenant's registered repository whose URL (or slug) is `slug` (`owner/name`).
///
/// The repository row is what carries the sealed credential and the id the fact rows are keyed
/// by. A project whose `repo` has no registered repository keeps the pre-channel behaviour.
pub(crate) async fn resolve_repository_by_slug(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    slug: &str,
    action: &'static str,
) -> Result<Option<store::repository::RepositoryRecord>, ActionError> {
    let repositories = store::repository::list_repositories_tx(&mut *tx, tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "read the tenant's repositories");
            ActionError::internal()
        })?;
    let wanted = slug.trim();
    Ok(repositories.into_iter().find(|repository| {
        RepoRef::parse(&repository.url)
            .or_else(|| RepoRef::parse_slug(&repository.url))
            .is_some_and(|parsed| parsed.slug().eq_ignore_ascii_case(wanted))
    }))
}

/// Parse `owner/name#N` into the repository reference and the positive issue number.
fn parse_issue_ref(raw: &str) -> Result<(RepoRef, i64), ActionError> {
    let candidate = raw.trim();
    let invalid_ref = || {
        invalid(
            "issue_ref",
            "issue_ref_invalid",
            "expected owner/name#N, a public repository slug and a positive issue number",
        )
    };
    let (slug, number) = candidate.rsplit_once('#').ok_or_else(invalid_ref)?;
    let reference = RepoRef::parse_slug(slug).ok_or_else(invalid_ref)?;
    let number = number
        .parse::<i64>()
        .ok()
        .filter(|value| *value > 0)
        .ok_or_else(invalid_ref)?;
    Ok((reference, number))
}

/// Whether `text` references issue `number` as `#<number>` (not as part of a longer number).
fn references_issue(text: &str, number: i64) -> bool {
    let needle = format!("#{number}");
    let bytes = text.as_bytes();
    let mut start = 0;
    while let Some(found) = text[start..].find(&needle) {
        let index = start + found;
        let after = index + needle.len();
        let before_ok = index == 0 || !bytes[index - 1].is_ascii_alphanumeric();
        let after_ok = after >= bytes.len() || !bytes[after].is_ascii_alphanumeric();
        if before_ok && after_ok {
            return true;
        }
        start = index + 1;
    }
    false
}

/// The check-run conclusions that make a commit's CI verdict `red`.
const FAILING_CHECK_CONCLUSIONS: [&str; 7] = [
    "failure",
    "timed_out",
    "cancelled",
    "startup_failure",
    "action_required",
    "stale",
    "error",
];

/// The check-run conclusions that, with status `completed`, pass a check.
const PASSING_CHECK_CONCLUSIONS: [&str; 3] = ["success", "neutral", "skipped"];

/// Derive a commit's CI verdict from its synced check runs: `Red` when any concluded failing,
/// `Green` when every check is completed with a passing conclusion, `None` while incomplete.
pub(crate) fn synced_ci_verdict(
    runs: &[store::github_channel::GithubCheckRunFact],
) -> Option<CiVerdict> {
    if runs.is_empty() {
        return None;
    }
    if runs.iter().any(|run| {
        run.conclusion
            .as_deref()
            .is_some_and(|conclusion| FAILING_CHECK_CONCLUSIONS.contains(&conclusion))
    }) {
        return Some(CiVerdict::Red);
    }
    let all_passed = runs.iter().all(|run| {
        run.status == "completed"
            && run
                .conclusion
                .as_deref()
                .is_some_and(|conclusion| PASSING_CHECK_CONCLUSIONS.contains(&conclusion))
    });
    all_passed.then_some(CiVerdict::Green)
}

/// What a commit's check runs say about the checks its repository requires.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RequiredChecks {
    /// Every required check completed with a passing conclusion.
    Green,
    /// These required checks have a run that has not completed.
    Pending(Vec<String>),
    /// These required checks concluded failing.
    Red(Vec<String>),
    /// These required checks have no run on the commit.
    Missing(Vec<String>),
}

/// Judge `(name, status, conclusion)` check runs of ONE commit against the required check names.
///
/// A failing run decides over a missing one, and a missing one over a pending one. A completed run
/// whose conclusion is not a passing one is red.
pub(crate) fn required_checks_verdict<'a>(
    required: &[String],
    runs: impl Iterator<Item = (&'a str, &'a str, Option<&'a str>)> + Clone,
) -> RequiredChecks {
    let (mut red, mut missing, mut pending) = (Vec::new(), Vec::new(), Vec::new());
    for name in required {
        let mut own = runs.clone().filter(|run| run.0 == name).peekable();
        if own.peek().is_none() {
            missing.push(name.clone());
            continue;
        }
        let (mut failed, mut incomplete) = (false, false);
        for (_, status, conclusion) in own {
            if status != "completed" {
                incomplete = true;
            } else if !conclusion.is_some_and(|value| PASSING_CHECK_CONCLUSIONS.contains(&value)) {
                failed = true;
            }
        }
        if failed {
            red.push(name.clone());
        } else if incomplete {
            pending.push(name.clone());
        }
    }
    if !red.is_empty() {
        RequiredChecks::Red(red)
    } else if !missing.is_empty() {
        RequiredChecks::Missing(missing)
    } else if !pending.is_empty() {
        RequiredChecks::Pending(pending)
    } else {
        RequiredChecks::Green
    }
}

/// The check names the repository's gate set requires; empty when none are configured. Which checks
/// are required is the tenant's data, so a caller that needs green checks refuses an empty list.
pub(crate) async fn required_checks_tx(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    repository_id: Uuid,
    action: &'static str,
) -> Result<Vec<String>, ActionError> {
    let row = store::development::gate_set_tx(&mut *tx, tenant, repository_id)
        .await
        .map_err(|error| store_error(error, action))?;
    Ok(dev_gate_set_out(repository_id, row.as_ref())?
        .required_checks
        .unwrap_or_default())
}

/// Attach the verified GitHub fact reference to an accepted step's evidence.
fn set_github_fact(evidence: &mut Value, fact: Value) {
    if let Some(object) = evidence.as_object_mut() {
        object.insert("github_fact".to_owned(), fact);
    }
}

/// Refuse a `pull_request`, `ci` or `merge` step whose evidence contradicts the synced GitHub
/// facts for the project's repository and SHA (conveyor#3177).
///
/// A repository that carries no synced facts (never synced) keeps the pre-channel behaviour; once
/// the channel has synced the repository, a contradicting or unverifiable claim is refused with
/// `github_fact_mismatch` before any step row is written. An accepted step gains its
/// `github_fact` reference in the stored evidence.
async fn verify_step_against_github_facts(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    project: &DevelopmentProjectRow,
    step: Step,
    evidence: &mut Value,
) -> Result<(), ActionError> {
    let action = "development_projects.record_step";
    if !matches!(step, Step::PullRequest | Step::Ci | Step::Merge) {
        return Ok(());
    }
    let Some(repo_ref) =
        RepoRef::parse_slug(project.repo.trim()).or_else(|| RepoRef::parse(project.repo.trim()))
    else {
        return Ok(());
    };
    let Some(repository) =
        resolve_repository_by_slug(&mut *tx, tenant, &repo_ref.slug(), action).await?
    else {
        return Ok(());
    };
    let has_facts = store::github_channel::repository_has_facts_tx(&mut *tx, tenant, repository.id)
        .await
        .map_err(|error| store_error(error, action))?;
    if !has_facts {
        return Ok(());
    }
    match step {
        Step::PullRequest => {
            let number = evidence
                .get("number")
                .and_then(Value::as_i64)
                .unwrap_or_default();
            let claimed_head = evidence
                .get("head_sha")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let pull = store::github_channel::pull_request_by_number_tx(
                &mut *tx,
                tenant,
                repository.id,
                number,
            )
            .await
            .map_err(|error| store_error(error, action))?;
            let Some(pull) = pull else {
                return Err(ActionError::new(
                    409,
                    "github_fact_mismatch",
                    format!(
                        "{action}: no synced pull request #{number} exists for repository {}; \
                         the claimed pull_request evidence contradicts the synced GitHub facts",
                        repo_ref.slug()
                    ),
                ));
            };
            if !pull.head_sha.eq_ignore_ascii_case(&claimed_head) {
                return Err(ActionError::new(
                    409,
                    "github_fact_mismatch",
                    format!(
                        "{action}: the pull_request evidence claims head_sha {claimed_head:?}, \
                         but the synced GitHub pull request #{number} has head_sha {:?}",
                        pull.head_sha
                    ),
                ));
            }
            set_github_fact(
                evidence,
                json!({
                    "kind": "pull_request",
                    "repository_id": repository.id.to_string(),
                    "number": pull.number,
                    "head_sha": pull.head_sha,
                    "state": pull.state,
                    "merged": pull.merged,
                }),
            );
            Ok(())
        }
        Step::Ci => {
            let sha = evidence
                .get("sha")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let claimed = evidence
                .get("verdict")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let runs =
                store::github_channel::check_runs_for_sha_tx(&mut *tx, tenant, repository.id, &sha)
                    .await
                    .map_err(|error| store_error(error, action))?;
            if runs.is_empty() {
                return Err(ActionError::new(
                    409,
                    "github_fact_mismatch",
                    format!(
                        "{action}: no synced check run exists on commit {sha:?} for repository \
                         {}; the claimed CI verdict cannot be verified against the synced facts",
                        repo_ref.slug()
                    ),
                ));
            }
            let summary: Vec<Value> = runs
                .iter()
                .map(|run| {
                    json!({
                        "name": run.name,
                        "status": run.status,
                        "conclusion": run.conclusion,
                    })
                })
                .collect();
            match synced_ci_verdict(&runs) {
                Some(verdict) if verdict.as_str() == claimed => {
                    set_github_fact(
                        evidence,
                        json!({
                            "kind": "check_runs",
                            "repository_id": repository.id.to_string(),
                            "head_sha": sha,
                            "verdict": claimed,
                            "checks": summary,
                        }),
                    );
                    Ok(())
                }
                Some(verdict) => Err(ActionError::new(
                    409,
                    "github_fact_mismatch",
                    format!(
                        "{action}: the ci evidence claims verdict {claimed:?} on {sha}, but the \
                         synced GitHub check runs conclude {verdict:?}: {summary:?}"
                    ),
                )),
                None => Err(ActionError::new(
                    409,
                    "github_fact_mismatch",
                    format!(
                        "{action}: the synced GitHub check runs on {sha} are not complete, so \
                         the claimed verdict {claimed:?} cannot be verified: {summary:?}"
                    ),
                )),
            }
        }
        Step::Merge => {
            let merge_sha = evidence
                .get("merge_sha")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let merge =
                store::github_channel::merge_by_sha_tx(&mut *tx, tenant, repository.id, &merge_sha)
                    .await
                    .map_err(|error| store_error(error, action))?;
            let Some(merge) = merge else {
                return Err(ActionError::new(
                    409,
                    "github_fact_mismatch",
                    format!(
                        "{action}: no synced merged pull request exists at merge SHA \
                         {merge_sha:?} for repository {}; the claimed merge evidence contradicts \
                         the synced GitHub facts",
                        repo_ref.slug()
                    ),
                ));
            };
            set_github_fact(
                evidence,
                json!({
                    "kind": "merge",
                    "repository_id": repository.id.to_string(),
                    "pull_number": merge.pull_number,
                    "merge_sha": merge.merge_sha,
                    "head_sha": merge.head_sha,
                    "merged_at": merge.merged_at,
                }),
            );
            Ok(())
        }
        _ => Ok(()),
    }
}

// ── development_projects.record_step ────────────────────────────────────────────────────

/// Record one step's immutable evidence, refusing a skipped predecessor (§9.1 3–8).
#[crate::action(
    name = "development_projects.record_step",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_record_step(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentStepIn,
) -> Result<HandlerOutput<DevelopmentStepOut>, ActionError> {
    let step = parse_step(&input.step)?;
    validate_evidence(step, &input.evidence)
        .map_err(|error| invalid("evidence", "invalid_value", error.to_string()))?;
    let project = load_project(&mut *tx, ctx.tenant, input.development_project_id).await?;
    ensure_predecessors(&mut *tx, ctx.tenant, project.id, step).await?;
    // #3177: once the project's repository has synced GitHub facts, a pull_request, ci or merge
    // evidence claim that contradicts them is refused before any row is written; an accepted
    // step carries the verified `github_fact` reference in its stored evidence.
    let mut evidence = input.evidence.clone();
    verify_step_against_github_facts(&mut *tx, ctx.tenant, &project, step, &mut evidence).await?;

    match step {
        // A second run on the same branch repeats the first step. It says nothing new, so the
        // recorded row is the answer; another branch or base is refused below.
        Step::Branch => {
            if let Some(recorded) = load_step(&mut *tx, ctx.tenant, project.id, step).await?
                && ["name", "base"]
                    .iter()
                    .all(|key| recorded.evidence.get(key) == evidence.get(key))
            {
                return Ok(HandlerOutput::ok(step_out(&recorded)));
            }
        }
        Step::Merge => {
            let ci = load_step(&mut *tx, ctx.tenant, project.id, Step::Ci).await?;
            let gate = find_gate_on(
                &mut *tx,
                ctx.tenant,
                project.project_id,
                MERGE_GATE,
                ci.as_ref(),
            )
            .await?;
            if !gate_approved(&gate) {
                return Err(ActionError::new(
                    409,
                    "merge_gate_pending",
                    "the merge step requires an approved merge gate; a CI result is evidence, not \
                     an approval",
                ));
            }
            // AS-29 svc-29.1: the merge is recorded against the exact CI head. Any other
            // 40-hex sha is refused before the row is written.
            let ci = ci.ok_or_else(|| {
                ActionError::new(
                    409,
                    "step_out_of_order",
                    "the merge step follows the CI verdict at the lane head",
                )
            })?;
            let ci_head = ci
                .evidence
                .get("sha")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let merge_sha = evidence
                .get("merge_sha")
                .and_then(Value::as_str)
                .unwrap_or_default();
            // #3177: a synced GitHub merge fact binds the merge commit SHA to the merged PR's
            // head SHA; the merge queue squashes, so `merge_sha` is the merge commit, not the
            // branch head. The CI head must equal either `merge_sha` itself (the pre-channel
            // shape) or the synced merge fact's head SHA.
            let synced_head = evidence
                .get("github_fact")
                .filter(|fact| fact.get("kind").and_then(Value::as_str) == Some("merge"))
                .and_then(|fact| fact.get("head_sha"))
                .and_then(Value::as_str);
            if merge_sha != ci_head && synced_head != Some(ci_head) {
                return Err(ActionError::new(
                    409,
                    "merge_head_mismatch",
                    format!(
                        "the merge step records merge_sha {merge_sha:?}, but the CI verdict is \
                         recorded at head {ci_head:?}; a merge is recorded against the exact CI \
                         head"
                    ),
                ));
            }
        }
        Step::Deploy => {
            let gate = find_gate(&mut *tx, ctx.tenant, project.project_id, DEPLOY_GATE).await?;
            if !gate_approved(&gate) {
                return Err(ActionError::new(
                    409,
                    "deploy_gate_pending",
                    "the deploy step requires an approved deploy gate; the merge gate is a \
                     separate decision",
                ));
            }
        }
        Step::LiveVerify => {
            let deploy = load_step(&mut *tx, ctx.tenant, project.id, Step::Deploy)
                .await?
                .ok_or_else(|| {
                    ActionError::new(
                        409,
                        "step_out_of_order",
                        "the live check cannot be recorded before the deploy",
                    )
                })?;
            let deployed = deploy.evidence.get("digest").and_then(Value::as_str);
            let serving = evidence.get("serving_digest").and_then(Value::as_str);
            if deployed != serving {
                return Err(invalid(
                    "evidence.serving_digest",
                    "invalid_value",
                    format!(
                        "the live check reports {serving:?} but the deployed digest is \
                         {deployed:?}; the check must run against the deployed revision"
                    ),
                ));
            }
        }
        _ => {}
    }

    let row = record_step_row(
        &mut *tx,
        &ctx,
        &project,
        step,
        &evidence,
        "development_projects.record_step",
    )
    .await?;
    Ok(HandlerOutput::created(step_out(&row)))
}

/// Persist one validated step row and move the project's status to match.
///
/// The shared write of `development_projects.record_step` and `development_projects.pr_open`:
/// the caller has already validated the evidence and run the step's own gate checks; the store
/// repeats the predecessor check under the project's row lock.
async fn record_step_row(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project: &DevelopmentProjectRow,
    step: Step,
    evidence: &Value,
    action: &'static str,
) -> Result<DevelopmentStepRow, ActionError> {
    let row = store::development::record_step_tx(
        &mut *tx,
        ctx.tenant,
        project.id,
        step,
        evidence,
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| development_error(error, action))?;

    let status = match step {
        Step::Merge => "merged",
        Step::Deploy => "deployed",
        Step::LiveVerify => "verified",
        _ => "in_progress",
    };
    store::development::update_status_tx(&mut *tx, ctx.tenant, project.id, status)
        .await
        .map_err(|error| development_error(error, action))?;
    Ok(row)
}

// ── development_projects.pr_open / pr_merge — the work-package PR callers ────────────────

/// The development project's registered GitHub repository.
///
/// The project row names one repo (`owner/name` or a GitHub URL); the tenant's `repository`
/// row is its registration — the GitHub identity the gateway's allowlist and the fact channel
/// key by. A project whose repo is not registered is refused before any gateway call. The
/// gateway holds the GitHub App credential, so no sealed conveyor secret is read here; an
/// unconfigured coding destination surfaces as the gateway's `action-service-unconfigured`.
async fn resolve_project_repository(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    project: &DevelopmentProjectRow,
    action: &'static str,
) -> Result<(RepoRef, store::repository::RepositoryBinding), ActionError> {
    let raw = project.repo.trim();
    if raw.is_empty() {
        return Err(ActionError::new(
            422,
            "repository_missing",
            format!("{action}: the development project carries no repository"),
        ));
    }
    let repo_ref = RepoRef::parse(raw)
        .or_else(|| RepoRef::parse_slug(raw))
        .ok_or_else(|| {
            ActionError::new(
                422,
                "repository_url_invalid",
                format!(
                    "{action}: the development project's repo {raw:?} is not a GitHub repository (owner/name or https://github.com/owner/name)"
                ),
            )
        })?;
    let slug = repo_ref.slug();
    let binding = store::repository::resolve_repository_binding_tx(
        &mut *tx,
        tenant,
        Some(project.project_id),
        Some(slug.as_str()),
    )
    .await
    .map_err(|error| match error {
        store::repository::RepositoryStoreError::NotRegistered { .. } => ActionError::new(
            422,
            "repository_missing",
            format!(
                "{action}: the repository {slug} is not registered in this tenant; register it (repositories.create) before opening or merging its pull request"
            ),
        ),
        store::repository::RepositoryStoreError::CredentialMissing { url } => ActionError::new(
            422,
            "repository_credential_missing",
            format!(
                "{action}: the repository {url} carries a credential secret that cannot be opened"
            ),
        ),
        store::repository::RepositoryStoreError::Database(error) => store_error(error, action),
        other => {
            tracing::error!(%other, action, "resolve the development project's repository");
            ActionError::internal()
        }
    })?
    .ok_or_else(|| {
        ActionError::new(
            422,
            "repository_missing",
            format!("{action}: the repository {slug} is not registered in this tenant"),
        )
    })?;
    Ok((repo_ref, binding))
}

/// A malformed response from the GitHub gateway is a `502`, never a silently recorded step.
fn gateway_response_invalid(action: &str, gateway_action: &str, detail: &str) -> ActionError {
    ActionError::new(
        502,
        "github_gateway_response_invalid",
        format!("{action}: the github gateway `{gateway_action}` response is invalid: {detail}"),
    )
}

/// Call one `github.*` gateway action through the engine under `Authority::Internal`.
///
/// The gateway action is the project's GitHub credential path: the coding service keeps the
/// GitHub App credential and the repository allowlists, so the call carries no token — only the
/// caller's tenant and the closed request body. The gateway's refusal keeps its status and code
/// (403 `action-upstream-unauthenticated`, 422 `action-external-refused`, 502
/// `action-upstream-failed`, 503 `action-service-unconfigured`) with the calling action named.
async fn invoke_github_gateway(
    ctx: &HandlerCtx,
    action: &'static str,
    gateway_action: &'static str,
    input: Value,
) -> Result<Value, ActionError> {
    let Some(pool) = ctx.pool.as_ref() else {
        tracing::error!(
            action,
            gateway_action,
            "the action has no engine pool for the github gateway"
        );
        return Err(ActionError::internal());
    };
    let request = crate::invoke::InvokeRequest {
        action: gateway_action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: ctx.actor_id,
        actor_kind: ctx.actor_kind.clone(),
        role: ctx.role,
        policy: ctx.policy.clone(),
        authority: crate::invoke::Authority::Internal,
        request_id: Some(format!(
            "{action}:gateway:{gateway_action}:{}",
            ctx.request_id.as_deref().unwrap_or("derive")
        )),
        trace_id: None,
        depth: ctx.depth.saturating_add(1),
        app_key: ctx.app_key.clone(),
        usage: None,
        credential_alias: None,
    };
    let outcome = crate::invoke::invoke(pool, crate::registry::registry(), ctx.tenant, request)
        .await
        .map_err(|error| {
            tracing::warn!(
                action,
                gateway_action,
                status = error.status,
                code = error.code,
                "the github gateway refused the call"
            );
            ActionError::new(
                error.status,
                error.code,
                format!(
                    "{action}: github gateway `{gateway_action}` refused: {}",
                    error.detail
                ),
            )
        })?;
    Ok(outcome.body.get("output").cloned().unwrap_or(Value::Null))
}

/// The approving decisions on one development gate, refusing a self-approved gate.
///
/// The store's one decision writer already refuses the implementer and the requester deciding
/// a development gate (SPEC_V2 §5.4, §9.3); the merge re-reads the recorded decisions so a gate
/// resolved through another path (the D77 sole-holder waiver, a stored `self_approval =
/// allowed` policy) cannot merge the work it judged. A `rule` decision is the earned auto-merge
/// policy's resolution, not a principal's approval, and is exempt.
async fn require_distinct_approval(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    project: &DevelopmentProjectRow,
    record: &ApprovalRecord,
    action: &'static str,
) -> Result<Vec<ApprovalDecisionRecord>, ActionError> {
    let decisions =
        store::approval::list_decisions_for_approvals_tx(&mut *tx, tenant, &[record.approval.id])
            .await
            .map_err(|error| {
                tracing::error!(
                    %error,
                    action,
                    gate = %record.approval.gate,
                    "read the development gate's decisions"
                );
                ActionError::internal()
            })?;
    let self_approved = decisions.iter().any(|decision| {
        decision.decision == "approve"
            && decision.decided_by_kind != "rule"
            && (decision.approver_id == project.implementer_id
                || Some(decision.approver_id) == record.requested_by)
    });
    if self_approved {
        return Err(ActionError::new(
            409,
            "self_approved",
            format!(
                "{action}: the {} gate was approved by the implementing principal or its requester; a distinct approver must decide the gate (SPEC_V2 §5.4)",
                record.approval.gate
            ),
        ));
    }
    Ok(decisions)
}

/// The `pr_open` view from the recorded `pull_request` step.
fn pr_open_out(
    project: &DevelopmentProjectRow,
    repo_ref: &RepoRef,
    head: &str,
    base: &str,
    step: &DevelopmentStepRow,
    adopted: bool,
) -> Result<DevelopmentPrOpenOut, ActionError> {
    let evidence = &step.evidence;
    let number = evidence
        .get("number")
        .and_then(Value::as_u64)
        .ok_or_else(ActionError::internal)?;
    Ok(DevelopmentPrOpenOut {
        development_project_id: project.id.to_string(),
        repo: repo_ref.slug(),
        head: head.to_owned(),
        base: base.to_owned(),
        pr_number: number,
        pr_url: evidence
            .get("url")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        head_sha: evidence
            .get("head_sha")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        adopted,
        step: step_out(step),
    })
}

/// Open (or adopt) the development project's pull request through the GitHub gateway.
///
/// The head is the project's lane (`wp/<KEY>-<wp8>-<slug>` for a work package); the base is
/// `project/<KEY>` for a `wp/...` lane and the repository's default branch otherwise. The
/// gateway opens the PR with the coding service's GitHub credential; the returned number, URL
/// and head SHA are recorded as the `pull_request` step under `record_step`'s rules (the
/// branch step is its predecessor and must name the head). A repeat returns the recorded step
/// (`adopted: true`) and opens nothing; the gateway's refusal keeps its status and code.
#[crate::action(
    name = "development_projects.pr_open",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_pr_open(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentPrOpenIn,
) -> Result<HandlerOutput<DevelopmentPrOpenOut>, ActionError> {
    let action = "development_projects.pr_open";
    let title = input.title.trim();
    if title.is_empty() {
        return Err(invalid(
            "title",
            "required",
            "the pull request title must not be empty",
        ));
    }
    let body = input.body.trim();
    if body.is_empty() {
        return Err(invalid(
            "body",
            "required",
            "the pull request body must not be empty",
        ));
    }
    if let Some(paths) = input.paths.as_ref()
        && paths.iter().any(|path| path.trim().is_empty())
    {
        return Err(invalid(
            "paths",
            "invalid_value",
            "paths must be non-empty strings",
        ));
    }
    let project = load_project(&mut *tx, ctx.tenant, input.development_project_id).await?;
    let (repo_ref, binding) =
        resolve_project_repository(&mut *tx, ctx.tenant, &project, action).await?;

    let lane = project.lane.trim();
    let head = match input
        .head
        .as_deref()
        .map(str::trim)
        .filter(|head| !head.is_empty())
    {
        Some(head) => {
            if head != lane {
                return Err(ActionError::new(
                    409,
                    "branch_mismatch",
                    format!(
                        "{action}: head branch {head:?} is not the development project's lane {lane:?}; the project delivers on one lane"
                    ),
                ));
            }
            head.to_owned()
        }
        None => lane.to_owned(),
    };
    if head.is_empty() {
        return Err(ActionError::new(
            422,
            "branch_missing",
            format!(
                "{action}: the development project carries no lane and no head branch was named"
            ),
        ));
    }
    let base = match input
        .base
        .as_deref()
        .map(str::trim)
        .filter(|base| !base.is_empty())
    {
        Some(base) => base.to_owned(),
        None if head.starts_with("wp/") => {
            let linked = store::project::get_project_tx(&mut *tx, ctx.tenant, project.project_id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, action, "read the development project's project row");
                    ActionError::internal()
                })?;
            let key = linked.map(|row| row.key.clone()).unwrap_or_default();
            let key = key.trim();
            if key.is_empty() {
                return Err(ActionError::new(
                    422,
                    "base_missing",
                    format!("{action}: the project key is empty; name `base` explicitly"),
                ));
            }
            format!("project/{key}")
        }
        None => {
            let default_branch = binding.repository.default_branch.trim();
            if default_branch.is_empty() {
                "main".to_owned()
            } else {
                default_branch.to_owned()
            }
        }
    };
    if base == head {
        return Err(invalid(
            "base",
            "invalid_value",
            "the base and head branch must differ",
        ));
    }
    if head.starts_with("wp/") && base == "main" {
        return Err(ActionError::new(
            422,
            "wrong_base",
            format!(
                "{action}: a wp/... branch targets its project branch (project/<KEY>), never main"
            ),
        ));
    }

    // Adoption: the pull_request step is evidence, recorded once. A repeat returns the recorded
    // pull request and opens nothing.
    if let Some(existing) = load_step(&mut *tx, ctx.tenant, project.id, Step::PullRequest).await? {
        return Ok(HandlerOutput::ok(pr_open_out(
            &project, &repo_ref, &head, &base, &existing, true,
        )?));
    }
    // The branch step is the predecessor; it names the head branch.
    ensure_predecessors(&mut *tx, ctx.tenant, project.id, Step::PullRequest).await?;
    let branch = load_step(&mut *tx, ctx.tenant, project.id, Step::Branch)
        .await?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "step_out_of_order",
                format!("{action}: the pull_request step cannot be recorded before branch"),
            )
        })?;
    let branch_name = branch
        .evidence
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if branch_name != head {
        return Err(ActionError::new(
            409,
            "branch_mismatch",
            format!(
                "{action}: the recorded branch step names {branch_name:?}, not the head branch {head:?}; the pull request opens from the recorded lane"
            ),
        ));
    }

    let output = invoke_github_gateway(
        &ctx,
        action,
        "github.pulls_create",
        json!({
            "op": "pulls_create",
            "repo": repo_ref.slug(),
            "title": title,
            "head": head.as_str(),
            "base": base.as_str(),
            "body": body,
            "draft": input.draft.unwrap_or(false),
        }),
    )
    .await?;
    let number = output
        .get("number")
        .and_then(Value::as_u64)
        .filter(|number| *number > 0)
        .ok_or_else(|| {
            gateway_response_invalid(action, "github.pulls_create", "no positive `number`")
        })?;
    let url = output
        .get("html_url")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|url| url.starts_with("https://") || url.starts_with("http://"))
        .ok_or_else(|| {
            gateway_response_invalid(action, "github.pulls_create", "no http(s) `html_url`")
        })?;
    let head_sha = output
        .pointer("/head/sha")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|sha| {
            (7..=64).contains(&sha.len()) && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
        .ok_or_else(|| {
            gateway_response_invalid(action, "github.pulls_create", "no hex `head.sha`")
        })?;

    let mut evidence = json!({
        "number": number,
        "url": url,
        "head_sha": head_sha,
    });
    if let Some(paths) = input.paths.as_ref() {
        evidence["paths"] = json!(paths);
    }
    validate_evidence(Step::PullRequest, &evidence)
        .map_err(|error| invalid("evidence", "invalid_value", error.to_string()))?;
    let row = record_step_row(
        &mut *tx,
        &ctx,
        &project,
        Step::PullRequest,
        &evidence,
        action,
    )
    .await?;
    Ok(HandlerOutput::created(pr_open_out(
        &project, &repo_ref, &head, &base, &row, false,
    )?))
}

/// Merge the development project's pull request through the GitHub gateway behind the recorded
/// gates.
///
/// The merge requires: the recorded CI step at a green verdict; the approved human review gate
/// (a human approver distinct from the implementer and the gate's requester); the approved
/// merge gate (human or the earned auto-merge policy; no self-approval); and the exact CI head
/// as the merge's expected head. The gateway merges with that `sha`, so GitHub refuses a head
/// that moved. The merge commit is returned for the caller to record as the `merge` step after
/// the GitHub facts are synced: recording it here would contradict the synced merge fact.
#[crate::action(
    name = "development_projects.pr_merge",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 120000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_pr_merge(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentPrMergeIn,
) -> Result<HandlerOutput<DevelopmentPrMergeOut>, ActionError> {
    let action = "development_projects.pr_merge";
    let project = load_project(&mut *tx, ctx.tenant, input.development_project_id).await?;
    let (repo_ref, _binding) =
        resolve_project_repository(&mut *tx, ctx.tenant, &project, action).await?;

    // The merge follows the pull request and the CI verdict at the lane head (§9.1).
    ensure_predecessors(&mut *tx, ctx.tenant, project.id, Step::Merge).await?;
    let pr = load_step(&mut *tx, ctx.tenant, project.id, Step::PullRequest)
        .await?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "step_out_of_order",
                format!("{action}: the merge follows the pull request"),
            )
        })?;
    let ci = load_step(&mut *tx, ctx.tenant, project.id, Step::Ci)
        .await?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "step_out_of_order",
                format!("{action}: the merge follows the CI verdict at the lane head"),
            )
        })?;
    if ci_verdict(&ci.evidence) != Some(CiVerdict::Green) {
        return Err(ActionError::new(
            409,
            "ci_red",
            format!(
                "{action}: the CI run is red; the merge is refused until a green run is recorded"
            ),
        ));
    }
    let ci_head = ci
        .evidence
        .get("sha")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();
    if ci_head.is_empty() {
        return Err(ActionError::new(
            409,
            "head_sha_missing",
            format!("{action}: the recorded CI step carries no head SHA"),
        ));
    }

    // The human review gate on the CI head: approved, by a human other than the implementer and
    // the gate's requester.
    let review = find_gate_on(
        &mut *tx,
        ctx.tenant,
        project.project_id,
        REVIEW_GATE,
        Some(&ci),
    )
    .await?;
    if !gate_approved(&review) {
        return Err(ActionError::new(
            409,
            "review_gate_pending",
            format!("{action}: the merge requires the independent reviewer's approved review gate"),
        ));
    }
    let review = review.expect("gate_approved implies Some");
    let review_decisions =
        require_distinct_approval(&mut *tx, ctx.tenant, &project, &review, action).await?;
    let human_review = review_decisions
        .iter()
        .any(|decision| decision.decision == "approve" && decision.decided_by_kind == "human");
    if !human_review {
        return Err(ActionError::new(
            409,
            "review_not_human",
            format!(
                "{action}: the review gate carries no human approving decision; a person must decide the review"
            ),
        ));
    }

    // The merge gate: approved, by a person or the tenant's earned auto-merge policy; never a
    // self-approval.
    let merge_gate = find_gate_on(
        &mut *tx,
        ctx.tenant,
        project.project_id,
        MERGE_GATE,
        Some(&ci),
    )
    .await?;
    if !gate_approved(&merge_gate) {
        return Err(ActionError::new(
            409,
            "merge_gate_pending",
            format!(
                "{action}: the merge requires an approved merge gate; a CI result is evidence, not an approval"
            ),
        ));
    }
    let merge_gate = merge_gate.expect("gate_approved implies Some");
    let merge_decisions =
        require_distinct_approval(&mut *tx, ctx.tenant, &project, &merge_gate, action).await?;
    let allowed_merge = merge_decisions.iter().any(|decision| {
        decision.decision == "approve"
            && matches!(decision.decided_by_kind.as_str(), "human" | "rule")
    });
    if !allowed_merge {
        return Err(ActionError::new(
            409,
            "merge_gate_not_human",
            format!(
                "{action}: the merge gate carries no human or earned auto-merge approving decision"
            ),
        ));
    }

    // The pull request number: the recorded one, or the caller's when it agrees.
    let recorded_number = pr
        .evidence
        .get("number")
        .and_then(Value::as_u64)
        .filter(|number| *number > 0)
        .ok_or_else(|| {
            ActionError::new(
                409,
                "pr_missing",
                format!("{action}: the recorded pull_request step carries no PR number"),
            )
        })?;
    if let Some(named) = input.pr_number {
        if named == 0 {
            return Err(invalid(
                "pr_number",
                "invalid_value",
                "the pull request number must be positive",
            ));
        }
        if named != recorded_number {
            return Err(ActionError::new(
                409,
                "pr_mismatch",
                format!(
                    "{action}: pull request #{named} is not the recorded pull request #{recorded_number}"
                ),
            ));
        }
    }
    // The merge is bound to the exact CI head; a caller-named head that disagrees is refused.
    if let Some(expected) = input
        .expected_head_sha
        .as_deref()
        .map(str::trim)
        .filter(|sha| !sha.is_empty())
        && !expected.eq_ignore_ascii_case(&ci_head)
    {
        return Err(ActionError::new(
            409,
            "merge_head_mismatch",
            format!(
                "{action}: the expected head {expected:?} is not the recorded CI head {ci_head:?}; the merge is recorded against the exact CI head"
            ),
        ));
    }
    let merge_method = match input
        .merge_method
        .as_deref()
        .map(str::trim)
        .filter(|method| !method.is_empty())
    {
        None => "squash",
        Some(method @ ("merge" | "squash" | "rebase")) => method,
        Some(other) => {
            return Err(invalid(
                "merge_method",
                "invalid_value",
                format!("unknown merge_method {other:?}; expected merge, squash or rebase"),
            ));
        }
    };
    let mut gateway_input = json!({
        "op": "pulls_merge",
        "repo": repo_ref.slug(),
        "pull_number": recorded_number,
        "merge_method": merge_method,
        "sha": ci_head.as_str(),
    });
    if let Some(title) = input
        .commit_title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
    {
        gateway_input["commit_title"] = json!(title);
    }
    if let Some(message) = input
        .commit_message
        .as_deref()
        .map(str::trim)
        .filter(|message| !message.is_empty())
    {
        gateway_input["commit_message"] = json!(message);
    }
    let output = invoke_github_gateway(&ctx, action, "github.pulls_merge", gateway_input).await?;
    let merged = output
        .get("merged")
        .and_then(Value::as_bool)
        .ok_or_else(|| {
            gateway_response_invalid(action, "github.pulls_merge", "no boolean `merged`")
        })?;
    if !merged {
        let reason = output
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("GitHub did not merge the pull request");
        return Err(ActionError::new(
            409,
            "merge_refused",
            format!("{action}: GitHub refused the merge: {reason}"),
        ));
    }
    let merge_sha = output
        .get("sha")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|sha| sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .ok_or_else(|| gateway_response_invalid(action, "github.pulls_merge", "no 40-hex `sha`"))?;
    let message = output
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    Ok(HandlerOutput::ok(DevelopmentPrMergeOut {
        development_project_id: project.id.to_string(),
        repo: repo_ref.slug(),
        pr_number: recorded_number,
        merged: true,
        merge_sha: merge_sha.to_owned(),
        head_sha: ci_head,
        message,
    }))
}

// ── the gates ───────────────────────────────────────────────────────────────────────────

/// Open (or return) the review gate. The reviewer is a person other than the implementer.
#[crate::action(
    name = "development_projects.review_gate",
    version = 1,
    kind = "internal",
    scopes = ["projects:write", "approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_review_gate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentGateIn,
) -> Result<HandlerOutput<DevelopmentGateOut>, ActionError> {
    let project = load_project(&mut *tx, ctx.tenant, input.development_project_id).await?;
    let ci = load_step(&mut *tx, ctx.tenant, project.id, Step::Ci)
        .await?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "ci_missing",
                "the review gate opens after the CI run's verdict is recorded",
            )
        })?;
    if ci_verdict(&ci.evidence) != Some(CiVerdict::Green) {
        return Err(ActionError::new(
            422,
            "ci_red",
            "the CI run is red; review and merge stop until a green run is recorded",
        ));
    }
    let head = ci
        .evidence
        .get("sha")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let target = format!("review:{}:{head}", project.project_id);
    let verdict = ci
        .evidence
        .get("verdict")
        .and_then(Value::as_str)
        .unwrap_or("green");
    let (record, created) = request_gate(
        &mut *tx,
        &ctx,
        &project,
        REVIEW_GATE,
        target,
        json!({"head_sha": head, "verdict": verdict}),
        Some(&ci),
    )
    .await?;
    let policy = GatePolicy::human();
    Ok(HandlerOutput::created(gate_out(
        &record,
        &policy,
        created,
        Vec::new(),
    )))
}

/// Read the tenant's merge-gate policy and evaluate its typed conditions against the project.
async fn merge_gate_policy(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    project: &DevelopmentProjectRow,
    ci: &DevelopmentStepRow,
) -> Result<GatePolicy, ActionError> {
    let policy = match store::approval_policy::get(&mut *tx, ctx.tenant, MERGE_GATE).await {
        Ok(Some(policy)) => policy,
        Ok(None) => store::approval_policy::ApprovalPolicy::default_for(MERGE_GATE),
        Err(store::approval_policy::ApprovalPolicyStoreError::Vocabulary { what, value }) => {
            tracing::error!(what, value = %value, "a stored merge-gate policy is outside the vocabulary");
            store::approval_policy::ApprovalPolicy::default_for(MERGE_GATE)
        }
        Err(error) => {
            tracing::error!(%error, "read the merge-gate policy");
            return Err(ActionError::internal());
        }
    };
    let mut gate_policy = GatePolicy {
        approver_kind: policy.approver_kind,
        conditions: policy.conditions.clone(),
        expires_at: policy.expires_at,
        auto_merge: false,
        conditions_satisfied: false,
        reasons: Vec::new(),
    };
    if policy.approver_kind != ApproverKind::Auto {
        return Ok(gate_policy);
    }

    let conditions = match AutoMergeConditions::parse(&policy.conditions) {
        Ok(conditions) => conditions,
        Err(error) => {
            // A corrupt/unknown condition set fails closed. It is never "no conditions".
            gate_policy.reasons.push(format!(
                "the tenant's auto-merge conditions are not usable: {error}"
            ));
            return Ok(gate_policy);
        }
    };
    let green_runs = u32::from(ci_verdict(&ci.evidence) == Some(CiVerdict::Green));
    // No revert evidence can exist on a development project that reaches its merge gate: a
    // revert is a new project. The tenant's ceiling is still read and evaluated.
    let reverts = 0;
    let pr = load_step(&mut *tx, ctx.tenant, project.id, Step::PullRequest).await?;
    let changed_paths: Option<Vec<String>> = pr.as_ref().and_then(|row| {
        row.evidence
            .get("paths")
            .and_then(Value::as_array)
            .map(|paths| {
                paths
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
    });
    let review = find_gate_on(
        &mut *tx,
        ctx.tenant,
        project.project_id,
        REVIEW_GATE,
        Some(ci),
    )
    .await?;
    let independent_reviewer = match review {
        Some(record) if record.approval.status == conveyor_domain::ApprovalStatus::Approved => {
            let decisions = store::approval::list_decisions_for_approvals_tx(
                &mut *tx,
                ctx.tenant,
                &[record.approval.id],
            )
            .await
            .map_err(|error| {
                tracing::error!(%error, "read the review gate's decisions");
                ActionError::internal()
            })?;
            decisions
                .iter()
                .any(|d| d.decision == "approve" && d.approver_id != project.implementer_id)
        }
        _ => false,
    };
    let evaluation = conditions.evaluate(&AutoMergeInputs {
        green_runs,
        reverts,
        changed_paths: changed_paths.as_deref(),
        independent_reviewer,
    });
    gate_policy.conditions_satisfied = evaluation.satisfied;
    gate_policy.reasons = evaluation.reasons;
    gate_policy.auto_merge =
        auto_merge_in_force(policy.expires_at, Utc::now()) && evaluation.satisfied;
    if !auto_merge_in_force(policy.expires_at, Utc::now()) {
        gate_policy
            .reasons
            .push("the auto-merge policy has expired".to_owned());
    }
    // A rule never overrules a person: after a rejection a person decides about this commit.
    let merges = gates_on(
        &mut *tx,
        ctx.tenant,
        project.project_id,
        MERGE_GATE,
        Some(ci),
    )
    .await?;
    if !rejected_gates(&merges).is_empty() {
        gate_policy.auto_merge = false;
        gate_policy
            .reasons
            .push("the merge of this commit was rejected: a person decides again".to_owned());
    }
    Ok(gate_policy)
}

/// Open (or return) the merge gate. A red CI verdict is a refusal, never a retry (§9.1 7).
///
/// The tenant's `approval_policy` row decides whether a person or the earned auto-merge policy
/// resolves the gate; its kind, conditions and expiry are read, never hard-coded (§6.4).
#[crate::action(
    name = "development_projects.merge_gate",
    version = 1,
    kind = "internal",
    scopes = ["projects:write", "approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_merge_gate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentGateIn,
) -> Result<HandlerOutput<DevelopmentGateOut>, ActionError> {
    let project = load_project(&mut *tx, ctx.tenant, input.development_project_id).await?;
    let ci = load_step(&mut *tx, ctx.tenant, project.id, Step::Ci)
        .await?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "ci_missing",
                "a merge gate needs the CI run's verdict; a green run is evidence, not an approval",
            )
        })?;
    if ci_verdict(&ci.evidence) != Some(CiVerdict::Green) {
        return Err(ActionError::new(
            409,
            "ci_red",
            "the CI run is red: the merge gate is refused and recorded; it is never retried \
             until green",
        ));
    }
    let review = find_gate_on(
        &mut *tx,
        ctx.tenant,
        project.project_id,
        REVIEW_GATE,
        Some(&ci),
    )
    .await?;
    if !gate_approved(&review) {
        return Err(ActionError::new(
            409,
            "review_gate_pending",
            "the merge gate waits for the independent reviewer's approved decision",
        ));
    }

    let mut policy = merge_gate_policy(&mut *tx, &ctx, &project, &ci).await?;
    let head = ci
        .evidence
        .get("sha")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let target = format!("merge:{}:{head}", project.project_id);
    let (mut record, created) = request_gate(
        &mut *tx,
        &ctx,
        &project,
        MERGE_GATE,
        target,
        json!({"head_sha": head}),
        Some(&ci),
    )
    .await?;

    // A run-scoped gate (`run_id` is set) was opened by the delivery executor on a run and is
    // always a person's decision: the auto-merge policy never resolves it. Only the
    // project-scoped merge gate (`run_id = NULL`) may carry the earned auto-merge path.
    if record.approval.run_id.is_some() {
        policy.auto_merge = false;
        policy.reasons.push(
            "the gate is run-scoped: a person decides it, never the auto-merge policy".to_owned(),
        );
    }

    // The earned auto-merge path: resolve the pending gate with a recorded `rule` decision. The
    // decision writer is bypassed deliberately — a rule has no principal — and the row says
    // `decided_by_kind = 'rule'` with the policy in `via`, so the audit still tells the truth.
    if policy.auto_merge && record.approval.status == conveyor_domain::ApprovalStatus::Pending {
        let policy_document = json!({
            "action": MERGE_GATE,
            "approver_kind": policy.approver_kind.as_str(),
            "conditions": policy.conditions.clone(),
            "expires_at": policy.expires_at,
        });
        store::development::auto_approve_tx(
            &mut *tx,
            ctx.tenant,
            record.approval.id,
            ctx.actor_id,
            &policy_document,
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "resolve the merge gate under the auto-merge policy");
            ActionError::internal()
        })?;
        record = store::approval::get_approval_tx(&mut *tx, ctx.tenant, record.approval.id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "re-read the auto-approved merge gate");
                ActionError::internal()
            })?
            .ok_or_else(ActionError::internal)?;
    }

    Ok(HandlerOutput::created(gate_out(
        &record,
        &policy,
        created,
        policy.reasons.clone(),
    )))
}

/// Open (or return) the deploy gate. A deployable change with no tested rollback plan is refused
/// (§9.3); the refusal names the missing rollback evidence.
#[crate::action(
    name = "development_projects.deploy_gate",
    version = 1,
    kind = "internal",
    scopes = ["projects:write", "approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_deploy_gate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentGateIn,
) -> Result<HandlerOutput<DevelopmentGateOut>, ActionError> {
    let project = load_project(&mut *tx, ctx.tenant, input.development_project_id).await?;
    let merge = load_step(&mut *tx, ctx.tenant, project.id, Step::Merge)
        .await?
        .ok_or_else(|| {
            ActionError::new(409, "merge_missing", "the deploy gate follows the merge")
        })?;
    let merge_gate = find_gate(&mut *tx, ctx.tenant, project.project_id, MERGE_GATE).await?;
    if !gate_approved(&merge_gate) {
        return Err(ActionError::new(
            409,
            "merge_gate_pending",
            "the deploy gate follows an approved merge gate",
        ));
    }
    let plan = load_step(&mut *tx, ctx.tenant, project.id, Step::RollbackPlan)
        .await?
        .ok_or_else(|| {
            ActionError::new(
                422,
                "rollback_plan_missing",
                "the deploy gate is refused: no recorded rollback plan exists. §9.3 requires a \
                 tested rollback before a deployable change is deployed. Every migration must be \
                 expand/contract (backward-compatible with the immediately prior release); a \
                 non-additive migration requires a restore-based rollback through the gated ops \
                 path, never an application-only rollback",
            )
        })?;
    if plan.evidence.get("tested").and_then(Value::as_bool) != Some(true) {
        return Err(ActionError::new(
            422,
            "rollback_untested",
            "the deploy gate is refused: the recorded rollback plan is marked untested. A deploy \
             without a tested rollback is refused",
        ));
    }
    // One typed boundary decision (issue #669): a plan that declares the deploy's migrations
    // non-additive must name the gated restore path, and a plan that declares nothing is
    // refused rather than defaulted.
    if let Err(error) = rollback_boundary(&plan) {
        return Err(ActionError::new(
            422,
            "restore_path_missing",
            format!(
                "the deploy gate is refused: {}. A non-additive migration requires a \
                 restore-based rollback through the gated ops path; an application-only \
                 rollback is refused",
                error.detail
            ),
        ));
    }
    if plan
        .evidence
        .get("evidence")
        .and_then(Value::as_array)
        .is_none_or(Vec::is_empty)
    {
        return Err(ActionError::new(
            422,
            "rollback_evidence_missing",
            "the deploy gate is refused: the rollback plan carries no evidence that it was \
             exercised",
        ));
    }

    let merge_sha = merge
        .evidence
        .get("merge_sha")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let target = format!("deploy:{}:{merge_sha}", project.project_id);
    let (record, created) = request_gate(
        &mut *tx,
        &ctx,
        &project,
        DEPLOY_GATE,
        target,
        json!({"merge_sha": merge_sha}),
        None,
    )
    .await?;
    let policy = GatePolicy::human();
    Ok(HandlerOutput::created(gate_out(
        &record,
        &policy,
        created,
        Vec::new(),
    )))
}

// ── development_projects.deploy ────────────────────────────────────────────────────────

/// Check the deploy gate and the tested rollback plan before a production rollout (P2).
async fn require_deploy_gate_and_plan(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    project: &DevelopmentProjectRow,
) -> Result<DevelopmentStepRow, ActionError> {
    ensure_predecessors(&mut *tx, tenant, project.id, Step::Deploy).await?;
    let gate = find_gate(&mut *tx, tenant, project.project_id, DEPLOY_GATE).await?;
    if !gate_approved(&gate) {
        return Err(ActionError::new(
            409,
            "deploy_gate_pending",
            "the deploy requires an approved deploy gate; the merge gate is a separate decision",
        ));
    }
    let plan = load_step(&mut *tx, tenant, project.id, Step::RollbackPlan)
        .await?
        .ok_or_else(|| {
            ActionError::new(
                422,
                "rollback_plan_missing",
                "the rollout is refused: no recorded rollback plan exists. §9.3 requires a tested rollback before a deployable change is deployed",
            )
        })?;
    if plan.evidence.get("tested").and_then(Value::as_bool) != Some(true) {
        return Err(ActionError::new(
            422,
            "rollback_untested",
            "the rollout is refused: the recorded rollback plan is marked untested. A deploy without a tested rollback is refused",
        ));
    }
    if let Err(error) = rollback_boundary(&plan) {
        return Err(ActionError::new(
            422,
            "restore_path_missing",
            format!(
                "the rollout is refused: {}. A non-additive migration requires a restore-based rollback through the gated ops path; an application-only rollback is refused",
                error.detail
            ),
        ));
    }
    if plan
        .evidence
        .get("evidence")
        .and_then(Value::as_array)
        .is_none_or(Vec::is_empty)
    {
        return Err(ActionError::new(
            422,
            "rollback_evidence_missing",
            "the rollout is refused: the rollback plan carries no evidence that it was exercised",
        ));
    }
    Ok(plan)
}

/// Roll a merged change out through the production deploy path: patch the Deployment's container
/// image to the requested digest/image, read the image back and record the deploy step with the
/// digest, the migration generation and the read-back. The deploy gate and tested rollback plan
/// are required before any cluster call.
#[crate::action(
    name = "development_projects.deploy",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_deploy(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentDeployIn,
) -> Result<HandlerOutput<DevelopmentStepOut>, ActionError> {
    let project = load_project(&mut *tx, ctx.tenant, input.development_project_id).await?;
    let _plan = require_deploy_gate_and_plan(&mut *tx, ctx.tenant, &project).await?;

    let namespace = crate::ops::name_of("namespace", &input.namespace)?;
    let deployment = crate::ops::name_of("deployment", &input.deployment)?;
    let digest = input.digest.trim();
    if digest.is_empty() {
        return Err(invalid(
            "digest",
            "required",
            "the deployed digest is required",
        ));
    }
    if input.migration_generation < 1 {
        return Err(invalid(
            "migration_generation",
            "invalid_value",
            "the migration generation is the positive max applied migration version at deploy time",
        ));
    }
    let image_ref = input
        .image
        .as_deref()
        .map(str::trim)
        .filter(|image| !image.is_empty())
        .unwrap_or(digest)
        .to_owned();

    let path = format!("/apis/apps/v1/namespaces/{namespace}/deployments/{deployment}");
    let client = crate::ops::client()?;
    let observed = client
        .get_json(&path, &[])
        .await
        .map_err(crate::ops::refusal)?;
    let containers = observed
        .pointer("/spec/template/spec/containers")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if containers.is_empty() {
        return Err(ActionError::new(
            422,
            "deployment_without_containers",
            format!("deployment {deployment:?} declares no containers"),
        ));
    }
    let index = match input.container.as_deref().map(str::trim) {
        Some(name) if !name.is_empty() => containers
            .iter()
            .position(|container| container.get("name").and_then(Value::as_str) == Some(name))
            .ok_or_else(|| {
                ActionError::new(
                    422,
                    "container_not_found",
                    format!("deployment {deployment:?} has no container {name:?}"),
                )
            })?,
        _ => 0,
    };
    let container_name = containers[index]
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let previous_image = containers[index]
        .get("image")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let mut container = containers[index].clone();
    container["image"] = json!(image_ref.as_str());
    let mut patched = containers;
    patched[index] = container;
    let body = json!({"spec": {"template": {"spec": {"containers": patched}}}});
    client
        .patch_json(&path, &[], &body)
        .await
        .map_err(crate::ops::refusal)?;
    let after = client
        .get_json(&path, &[])
        .await
        .map_err(crate::ops::refusal)?;
    let applied = after
        .pointer("/spec/template/spec/containers")
        .and_then(Value::as_array)
        .and_then(|containers| {
            containers.iter().find(|container| {
                container.get("name").and_then(Value::as_str) == Some(container_name.as_str())
            })
        })
        .and_then(|container| container.get("image"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    if applied != image_ref {
        return Err(ActionError::new(
            502,
            "deploy_readback_mismatch",
            format!(
                "after the rollout deployment {deployment:?} container {container_name:?} carries image {applied:?}, not {image_ref:?}"
            ),
        ));
    }

    let evidence = json!({
        "digest": digest,
        "migration_generation": input.migration_generation,
        "namespace": namespace,
        "deployment": deployment,
        "container": container_name,
        "image": image_ref,
        "previous_image": previous_image,
        "read_back": {
            "image": applied,
            "checked_at": Utc::now().to_rfc3339(),
        },
    });
    validate_evidence(Step::Deploy, &evidence)
        .map_err(|error| invalid("evidence", "invalid_value", error.to_string()))?;
    let row = store::development::record_step_tx(
        &mut *tx,
        ctx.tenant,
        project.id,
        Step::Deploy,
        &evidence,
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| development_error(error, "development_projects.deploy"))?;
    store::development::update_status_tx(&mut *tx, ctx.tenant, project.id, "deployed")
        .await
        .map_err(|error| development_error(error, "development_projects.deploy"))?;
    Ok(HandlerOutput::created(step_out(&row)))
}

// ── development_projects.live_verify ────────────────────────────────────────────────────

/// Probe the serving service's `/health` and record the live-check step only when it answers 200
/// serving the deployed digest. The observation comes from the service, never from the caller.
#[crate::action(
    name = "development_projects.live_verify",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_live_verify(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentLiveVerifyIn,
) -> Result<HandlerOutput<DevelopmentStepOut>, ActionError> {
    let project = load_project(&mut *tx, ctx.tenant, input.development_project_id).await?;
    ensure_predecessors(&mut *tx, ctx.tenant, project.id, Step::LiveVerify).await?;
    let deploy = load_step(&mut *tx, ctx.tenant, project.id, Step::Deploy)
        .await?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "step_out_of_order",
                "the live check cannot run before the deploy",
            )
        })?;
    let deployed_digest = deploy
        .evidence
        .get("digest")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|digest| !digest.is_empty())
        .ok_or_else(|| {
            ActionError::new(
                409,
                "deploy_digest_missing",
                "the deploy step records no digest; the live check needs the deployed revision",
            )
        })?
        .to_owned();
    let check_url = input.check_url.trim();
    if check_url.is_empty() {
        return Err(invalid(
            "check_url",
            "required",
            "the live-check URL is required",
        ));
    }
    let observation = probe_live_check(check_url, &deployed_digest)
        .await
        .map_err(|error| {
            let detail = match error {
                ProbeError::InvalidUrl(detail) | ProbeError::Unavailable(detail) => detail,
            };
            ActionError::new(
                409,
                "live_verify_unavailable",
                format!("GET {check_url} could not be observed: {detail}"),
            )
        })?;
    if observation.status != 200 {
        return Err(ActionError::new(
            409,
            "live_verify_failed",
            format!(
                "GET {check_url} answered {}; a live verify requires a 200 response",
                observation.status
            ),
        ));
    }
    let serving = observation.digest.clone().unwrap_or_default();
    if serving != deployed_digest {
        return Err(ActionError::new(
            409,
            "serving_digest_mismatch",
            format!(
                "GET {check_url} serves {serving:?}, not the deployed digest {deployed_digest:?}"
            ),
        ));
    }
    let acceptance_command = input
        .acceptance_command
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("GET {check_url}"));
    let evidence = json!({
        "health_status": observation.status,
        "serving_digest": serving,
        "check_url": check_url,
        "acceptance_command": acceptance_command,
        "acceptance_exit": 0,
        "observed_at": observation.checked_at.to_rfc3339(),
        "observed": true,
    });
    validate_evidence(Step::LiveVerify, &evidence)
        .map_err(|error| invalid("evidence", "invalid_value", error.to_string()))?;
    let row = store::development::record_step_tx(
        &mut *tx,
        ctx.tenant,
        project.id,
        Step::LiveVerify,
        &evidence,
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| development_error(error, "development_projects.live_verify"))?;
    store::development::update_status_tx(&mut *tx, ctx.tenant, project.id, "verified")
        .await
        .map_err(|error| development_error(error, "development_projects.live_verify"))?;
    Ok(HandlerOutput::created(step_out(&row)))
}

// ── development_projects.rollback ───────────────────────────────────────────────────────

/// The bounded wait for a rolled-back Deployment to serve the restored digest. The cluster patch
/// is asynchronous, so a single immediate probe would observe the old ReplicaSet still serving
/// the rolled-back digest (or a dropped port-forward) and refuse a rollback that is in fact
/// rolling out.
const ROLLBACK_HEALTH_TIMEOUT: Duration = Duration::from_secs(45);
/// How often the rollback probe re-observes `/health` while the rollout settles.
const ROLLBACK_HEALTH_POLL_INTERVAL: Duration = Duration::from_millis(500);

/// Observe `/health` until the restored digest answers 200, or the rollout wait expires.
async fn await_restored_health(
    check_url: &str,
    expected_digest: &str,
) -> Result<LiveCheckObservation, ActionError> {
    let deadline = Instant::now() + ROLLBACK_HEALTH_TIMEOUT;
    loop {
        match probe_live_check(check_url, expected_digest).await {
            Ok(observation)
                if observation.status == 200
                    && observation.digest.as_deref() == Some(expected_digest) =>
            {
                return Ok(observation);
            }
            Ok(observation) => {
                let observed = observation.digest.clone().unwrap_or_default();
                let message = format!(
                    "after the rollback {check_url} answered status {} with digest {observed:?}, \
                     not 200 serving the restored digest {expected_digest:?}",
                    observation.status
                );
                if Instant::now() >= deadline {
                    return Err(ActionError::new(409, "rollback_health_failed", message));
                }
            }
            Err(ProbeError::InvalidUrl(detail)) => {
                return Err(ActionError::new(
                    409,
                    "rollback_health_unavailable",
                    format!("the restored digest could not be observed at {check_url}: {detail}"),
                ));
            }
            Err(ProbeError::Unavailable(detail)) => {
                if Instant::now() >= deadline {
                    return Err(ActionError::new(
                        409,
                        "rollback_health_unavailable",
                        format!(
                            "the restored digest could not be observed at {check_url}: {detail}"
                        ),
                    ));
                }
            }
        }
        tokio::time::sleep(ROLLBACK_HEALTH_POLL_INTERVAL).await;
    }
}

/// Roll back a failed release through `ops.k8s_rollback` and record the failed revision.
///
/// AS-29 svc-29.3: the rollback is driven by a recorded **failed** live probe, the previous
/// revision is restored through the one restore path (`ops.k8s_rollback`), and the failed revision
/// stays recorded on the deploy step while the exercised rollback records both digests.
#[crate::action(
    name = "development_projects.rollback",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 75000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_rollback(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentRollbackIn,
) -> Result<HandlerOutput<DevelopmentStepOut>, ActionError> {
    let project = load_project(&mut *tx, ctx.tenant, input.development_project_id).await?;
    let deploy = load_step(&mut *tx, ctx.tenant, project.id, Step::Deploy)
        .await?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "step_out_of_order",
                "a rollback is exercised against a deployed change",
            )
        })?;
    // The Given: a release whose live probe fails. A passing probe is refused; an unrecorded
    // probe is not evidence of a failure.
    let live = load_step(&mut *tx, ctx.tenant, project.id, Step::LiveVerify)
        .await?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "live_probe_missing",
                "a rollback requires a recorded live probe; no live check is recorded for this \
                 release",
            )
        })?;
    if live_check_passed(&live.evidence) {
        return Err(ActionError::new(
            409,
            "live_probe_passed",
            "a rollback requires a failed live probe; this release's live check passed",
        ));
    }
    // The rollback plan is schema-aware (issue #669): the plan's typed boundary decides
    // whether the prior release may serve against the newer schema. A schema-incompatible
    // boundary has no application-only answer; the plan names the restore path instead.
    let plan = load_step(&mut *tx, ctx.tenant, project.id, Step::RollbackPlan)
        .await?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "step_out_of_order",
                "a rollback plan exists before the deploy (§9.1 8)",
            )
        })?;
    if let RollbackBoundary::SchemaRestore { restore_path } = rollback_boundary(&plan)? {
        return Err(ActionError::new(
            409,
            "schema_restore_required",
            format!(
                "the application rollback is refused: the recorded rollback plan declares the \
                 deploy's migrations non-additive, so the prior release cannot serve against the \
                 newer schema. Restore the database to the matching generation through the gated \
                 ops path and record that as the rollback evidence: {restore_path}"
            ),
        ));
    }
    let deployed = deploy.evidence.get("digest").and_then(Value::as_str);
    if deployed != Some(&input.deployed_digest) {
        return Err(invalid(
            "deployed_digest",
            "invalid_value",
            format!("the deployed digest is {deployed:?}, not the rollback's deployed digest"),
        ));
    }
    let restored = plan.evidence.get("prior_digest").and_then(Value::as_str);
    if restored != Some(&input.restored_digest) {
        return Err(invalid(
            "restored_digest",
            "invalid_value",
            format!(
                "the rollback plan's prior digest is {restored:?}, not the rollback's restored \
                 digest"
            ),
        ));
    }
    if let Some(deployed_generation) = deploy
        .evidence
        .get("migration_generation")
        .and_then(Value::as_i64)
        && deployed_generation != input.migration_generation
    {
        return Err(invalid(
            "migration_generation",
            "invalid_value",
            format!(
                "the deploy recorded migration generation {deployed_generation}, not {}; the \
                 rollback must name the generation the deploy applied",
                input.migration_generation
            ),
        ));
    }
    let mut evidence = json!({
        "deployed_digest": input.deployed_digest,
        "restored_digest": input.restored_digest,
        "migration_generation": input.migration_generation,
        "health_status": input.health_status,
        "evidence": input.evidence,
    });
    validate_evidence(Step::RollbackExercise, &evidence)
        .map_err(|error| invalid("evidence", "invalid_value", error.to_string()))?;

    // Restore the previous revision through the one restore path (`ops.k8s_rollback`), never by
    // recording the caller's claim. The deploy step names the workload it rolled out.
    let namespace = deploy
        .evidence
        .get("namespace")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| {
            ActionError::new(
                409,
                "deployment_target_missing",
                "the deploy step records no namespace; ops.k8s_rollback needs the workload's namespace",
            )
        })?;
    let deployment = deploy
        .evidence
        .get("deployment")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| {
            ActionError::new(
                409,
                "deployment_target_missing",
                "the deploy step records no deployment; ops.k8s_rollback needs the workload's name",
            )
        })?;
    let restored_by = crate::ops::writes::ops_rollback(
        &mut *tx,
        ctx.clone(),
        crate::ops::RollbackIn {
            namespace: namespace.to_owned(),
            deployment: deployment.to_owned(),
            revision: None,
            dry_run: false,
        },
    )
    .await?;
    // The rollback is exercised through the production path only when the restored digest serves
    // a 200 `/health`. The observation comes from the service, never from the caller's claim.
    let check_url = live
        .evidence
        .get("check_url")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            ActionError::new(
                409,
                "live_check_url_missing",
                "the live_verify step records no check_url; the rollback cannot observe the \
                 restored digest",
            )
        })?;
    let observation = await_restored_health(check_url, &input.restored_digest).await?;
    let observed_digest = observation.digest.clone().unwrap_or_default();
    if let Value::Object(object) = &mut evidence {
        object.insert("health_status".to_owned(), json!(observation.status));
        object.insert("serving_digest".to_owned(), json!(observed_digest.clone()));
        object.insert(
            "health_observed".to_owned(),
            json!({
                "url": check_url,
                "status": observation.status,
                "digest": observed_digest,
                "checked_at": observation.checked_at.to_rfc3339(),
            }),
        );
        object.insert(
            "ops_rollback".to_owned(),
            json!({
                "target": restored_by.value.target,
                "checks": restored_by.value.checks,
            }),
        );
    }
    let row = store::development::record_step_tx(
        &mut *tx,
        ctx.tenant,
        project.id,
        Step::RollbackExercise,
        &evidence,
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| development_error(error, "development_projects.rollback"))?;
    Ok(HandlerOutput::created(step_out(&row)))
}

// ── development_projects.close ──────────────────────────────────────────────────────────

/// Resolve the unit's Definition of done against the engine's own rows (#837).
///
/// The policy the charter pinned selects the mode. With no policy the unit is advisory and the
/// closure says so. With a policy, the engine derives the facts, finds the newest proven
/// certificate over exactly those facts and that specification pin, and resolves it through the
/// same `lean_proof` arm a PM gate uses. Required refuses the close when the certificate is
/// missing or invalid; advisory records the outcome in the closure and lets the close proceed.
async fn unit_dod(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    project: &DevelopmentProjectRow,
) -> Result<Value, ActionError> {
    use crate::proof::facts;

    let policy = store::development::proof_policy_tx(&mut *conn, tenant, project.id)
        .await
        .map_err(|error| development_error(error, "development_projects.close"))?;
    let Some(policy) = policy else {
        return Ok(json!({
            "required": false,
            "lean_proof": "missing",
            "reason": "the unit carries no proof_policy",
        }));
    };
    if policy.spec_sha256.trim().is_empty() {
        if policy.required {
            return Err(ActionError::new(
                422,
                "gate_evidence_missing",
                format!(
                    "the unit's required proof_policy ({}) pins no specification digest; a \
                     lean_proof certificate cannot exist",
                    policy.spec_name
                ),
            ));
        }
        return Ok(json!({
            "required": false,
            "lean_proof": "missing",
            "reason": "the proof_policy pins no specification digest",
        }));
    }

    let facts = match facts::derive_unit_record(&mut *conn, tenant, project.id).await {
        Ok(facts) => facts,
        Err(error) if policy.required => return Err(error),
        Err(error) => {
            return Ok(json!({
                "required": false,
                "lean_proof": "unproven",
                "reason": error.code,
                "detail": error.detail,
            }));
        }
    };
    let canonical = facts.canonical()?;
    let facts_sha256 = conveyor_domain::compare::content_hash(&Value::String(canonical));
    let proof = facts::proof_on_facts(
        &mut *conn,
        tenant,
        project.id,
        &facts_sha256,
        &policy.spec_sha256,
    )
    .await?;
    let Some(proof) = proof else {
        if policy.required {
            return Err(ActionError::new(
                422,
                "gate_evidence_missing",
                format!(
                    "the unit's required proof_policy ({} pinned to {}) requires a proven \
                     lean_proof certificate over the current facts; none exists",
                    policy.spec_name, policy.spec_sha256
                ),
            ));
        }
        return Ok(json!({
            "required": false,
            "lean_proof": "missing",
            "facts_sha256": facts_sha256,
        }));
    };

    // The policy's link-grade floor (#2335). Every row written before the column existed reads
    // as `assumed`, so this changes nothing for today's units.
    let required_link_grade = store::proof::LinkGrade::parse(&policy.required_link_grade)
        .unwrap_or(store::proof::LinkGrade::Assumed);
    match crate::pm::resolve_lean_proof(
        &mut *conn,
        tenant,
        proof.id,
        Some(&policy.spec_sha256),
        Some(&required_link_grade),
    )
    .await
    {
        Ok(evidence) => Ok(json!({
            "required": policy.required,
            "lean_proof": "proven",
            "proof_id": proof.id,
            "facts_sha256": facts_sha256,
            "evidence": evidence,
        })),
        Err(error) if policy.required => Err(error),
        Err(error) => Ok(json!({
            "required": false,
            "lean_proof": "unproven",
            "proof_id": proof.id,
            "facts_sha256": facts_sha256,
            "reason": error.code,
            "detail": error.detail,
        })),
    }
}

/// Write the closure record, after every step and gate passed (P1.1, §9.1 9).
#[crate::action(
    name = "development_projects.close",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_close(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentCloseIn,
) -> Result<HandlerOutput<DevelopmentClosureOut>, ActionError> {
    let project = load_project(&mut *tx, ctx.tenant, input.development_project_id).await?;

    // 1. Every required step exists. "No step may be skipped" is the issue's P1 rule.
    let steps = store::development::steps_tx(&mut *tx, ctx.tenant, project.id)
        .await
        .map_err(|error| development_error(error, "development_projects.close"))?;
    let recorded: Vec<&str> = steps.iter().map(|row| row.step.as_str()).collect();
    let missing: Vec<&str> = Step::REQUIRED_FOR_CLOSURE
        .iter()
        .map(|step| step.as_str())
        .filter(|step| !recorded.contains(step))
        .collect();
    if !missing.is_empty() {
        return Err(ActionError::new(
            409,
            "steps_missing",
            format!(
                "the closure record is refused: these steps were not recorded: {}",
                missing.join(", ")
            ),
        ));
    }

    // 2. The gates are approved, each with its evidence.
    let review = find_gate(&mut *tx, ctx.tenant, project.project_id, REVIEW_GATE).await?;
    let merge = find_gate(&mut *tx, ctx.tenant, project.project_id, MERGE_GATE).await?;
    let deploy = find_gate(&mut *tx, ctx.tenant, project.project_id, DEPLOY_GATE).await?;
    for (gate, record) in [
        (REVIEW_GATE, &review),
        (MERGE_GATE, &merge),
        (DEPLOY_GATE, &deploy),
    ] {
        if !gate_approved(record) {
            return Err(development_error(
                DevelopmentStoreError::ClosureGateMissing(gate),
                "development_projects.close",
            ));
        }
    }
    let review = review.expect("approved review gate");
    let merge = merge.expect("approved merge gate");
    let deploy = deploy.expect("approved deploy gate");

    // 3. The reviewer is a different principal from the implementer, and approved.
    let decisions = store::approval::list_decisions_for_approvals_tx(
        &mut *tx,
        ctx.tenant,
        &[review.approval.id],
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "read the closure's review decisions");
        ActionError::internal()
    })?;
    let decision = decisions
        .iter()
        .find(|d| d.decision == "approve" && d.approver_id != project.implementer_id)
        .ok_or_else(|| {
            ActionError::new(
                409,
                "reviewer_missing",
                "the closure record needs an approving review decision by a principal other than \
                 the implementer",
            )
        })?;

    // 4. The unit's Definition of done: the engine-derived certificate, when the charter pinned
    //    one. Required refuses the close; advisory reports the outcome in the closure. The same
    //    `lean_proof` evidence arm a PM gate resolves is reused — one path, not two.
    let dod = unit_dod(&mut *tx, ctx.tenant, &project).await?;

    // 5. The steps' typed evidence, read from the rows (never from the caller).
    let by_step = |step: Step| steps.iter().find(|row| row.step == step.as_str());
    let pr = by_step(Step::PullRequest).expect("required pull_request step");
    let ci = by_step(Step::Ci).expect("required ci step");
    let merged = by_step(Step::Merge).expect("required merge step");
    let plan = by_step(Step::RollbackPlan).expect("required rollback_plan step");
    let deployed = by_step(Step::Deploy).expect("required deploy step");
    let live = by_step(Step::LiveVerify).expect("required live_verify step");
    let rollback = by_step(Step::RollbackExercise);

    if ci_verdict(&ci.evidence) != Some(CiVerdict::Green) {
        return Err(ActionError::new(
            409,
            "ci_red",
            "the closure record is refused: the CI verdict is not green",
        ));
    }
    let deployed_digest = deployed
        .evidence
        .get("digest")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let serving = live
        .evidence
        .get("serving_digest")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if deployed_digest != serving {
        return Err(ActionError::new(
            409,
            "digest_mismatch",
            format!(
                "the closure record is refused: the live check ran against {serving:?}, not the \
                 deployed digest {deployed_digest:?}"
            ),
        ));
    }

    let lane = project.lane.clone();
    let pr_url = pr
        .evidence
        .get("url")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let ci_run_id = ci
        .evidence
        .get("run_id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let merge_sha = merged
        .evidence
        .get("merge_sha")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    // #1764 P3 (CRR.5): a closure carries the delivery evidence the rule names or it is refused.
    // There is no record-only exemption: a project with no run, merge or digest is re-certified
    // through the merged-PR path, not closed by the record. This is checked before any source is
    // opened so the refusal names exactly what is missing, not a downstream symptom.
    let missing_delivery: Vec<&str> = [
        ("ci_run_id", ci_run_id.as_str()),
        ("merge_sha", merge_sha.as_str()),
        ("deployed_digest", deployed_digest),
    ]
    .into_iter()
    .filter(|(_, value)| value.is_empty())
    .map(|(name, _)| name)
    .collect();
    if !missing_delivery.is_empty() {
        return Err(ActionError::new(
            409,
            "delivery_evidence_missing",
            format!(
                "the closure receipt is refused: the closure carries no delivery evidence; \
                 missing {}",
                missing_delivery.join(", ")
            ),
        ));
    }
    // #1480 P1: the receipt's run and merge resolve against GitHub, not the evidence strings.
    // The transport supplies the read token (the HTTP door takes it from its `Config`); an
    // unconfigured token is refused, never an anonymous call.
    let ci_sha = ci
        .evidence
        .get("sha")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let token = ctx
        .sources
        .github_read_token
        .as_deref()
        .filter(|token| !token.trim().is_empty())
        .ok_or_else(|| {
            ActionError::new(
                503,
                "receipt_sources_unconfigured",
                "the closure receipt cannot be resolved: GITHUB_READ_TOKEN is not configured \
                 for this deployment",
            )
        })?;
    let repo = RepoRef::parse(&project.repo)
        .or_else(|| RepoRef::parse_slug(&project.repo))
        .ok_or_else(|| {
            ActionError::new(
                409,
                "receipt_repo_invalid",
                format!(
                    "the closure receipt is refused: repo {:?} is not owner/name",
                    project.repo
                ),
            )
        })?;
    let github =
        GitHub::with_credential(token, &ctx.sources.github_api_base, None).map_err(|error| {
            tracing::error!(%error, "build the GitHub client for the closure receipt");
            ActionError::new(
                503,
                "receipt_sources_unconfigured",
                "the closure receipt cannot be resolved: the GitHub API base is not an http(s) URL \
             or GITHUB_READ_TOKEN is not a usable credential",
            )
        })?;
    if ci_run_id.is_empty() || ci_run_id.contains('/') {
        return Err(ActionError::new(
            409,
            "ci_run_unresolved",
            format!(
                "the closure receipt is refused: ci_run_id {ci_run_id:?} is not a GitHub run id"
            ),
        ));
    }
    let run = github
        .run(&repo, &ci_run_id)
        .await
        .map_err(|error| match error {
            GitHubError::NotFound { .. } => ActionError::new(
                409,
                "ci_run_unresolved",
                format!(
                    "the closure receipt is refused: ci_run_id {ci_run_id:?} names no GitHub run"
                ),
            ),
            other => {
                tracing::error!(%other, run_id = %ci_run_id, "resolve the closure's GitHub run");
                ActionError::new(
                    503,
                    "receipt_resolution_unavailable",
                    format!(
                        "the closure receipt cannot be resolved: GitHub is unavailable for run \
                     {ci_run_id}"
                    ),
                )
            }
        })?;
    if run.conclusion.as_deref() != Some("success") {
        return Err(ActionError::new(
            409,
            "ci_run_not_success",
            format!(
                "the closure receipt is refused: GitHub run {ci_run_id:?} concluded {:?}, not \
                 success",
                run.conclusion
            ),
        ));
    }
    if run.head_sha != ci_sha {
        return Err(ActionError::new(
            409,
            "ci_run_head_mismatch",
            format!(
                "the closure receipt is refused: GitHub run {ci_run_id:?} ran at head {:?}, not \
                 the recorded CI sha {ci_sha:?}",
                run.head_sha
            ),
        ));
    }
    let ancestry = github.compare(&repo, &merge_sha, "main").await.map_err(
        |error| match error {
            GitHubError::NotFound { .. } => ActionError::new(
                409,
                "merge_sha_not_in_main",
                format!(
                    "the closure receipt is refused: merge_sha {merge_sha:?} is not a commit \
                     `main` can compare against"
                ),
            ),
            other => {
                tracing::error!(
                    %other,
                    merge_sha = %merge_sha,
                    "resolve the closure's merge ancestry"
                );
                ActionError::new(
                    503,
                    "receipt_resolution_unavailable",
                    format!(
                        "the closure receipt cannot be resolved: GitHub is unavailable for merge \
                         sha {merge_sha}"
                    ),
                )
            }
        },
    )?;
    if !matches!(ancestry.as_str(), "ahead" | "identical") {
        return Err(ActionError::new(
            409,
            "merge_sha_not_in_main",
            format!(
                "the closure receipt is refused: merge_sha {merge_sha:?} is not an ancestor of \
                 main (compare status {ancestry:?})"
            ),
        ));
    }
    // #3369 (CF-1480.1): ancestry alone accepts any ancestor of main. The merge receipt must
    // equal the merged PR's own merge commit; an unmerged PR or one with no merge commit fails
    // closed. The PR number comes from the recorded pull_request step, never the caller.
    let pr_number = pr
        .evidence
        .get("number")
        .and_then(Value::as_i64)
        .filter(|number| *number > 0)
        .ok_or_else(|| {
            ActionError::new(
                409,
                "pull_request_unresolved",
                "the closure receipt is refused: the pull_request evidence carries no PR number",
            )
        })? as u64;
    let pull_merge_commit = github
        .merged_pull_commit(&repo, pr_number)
        .await
        .map_err(|error| match error {
            GitHubError::NotFound { .. } => ActionError::new(
                409,
                "pull_request_unresolved",
                format!(
                    "the closure receipt is refused: pull request #{pr_number} names no GitHub \
                     pull request"
                ),
            ),
            other => {
                tracing::error!(
                    %other,
                    pr_number,
                    "resolve the closure's pull request merge commit"
                );
                ActionError::new(
                    503,
                    "receipt_resolution_unavailable",
                    format!(
                        "the closure receipt cannot be resolved: GitHub is unavailable for pull \
                         request #{pr_number}"
                    ),
                )
            }
        })?;
    let Some(pr_merge_commit) = pull_merge_commit.as_deref() else {
        return Err(ActionError::new(
            409,
            "merge_sha_not_pr_merge_commit",
            format!(
                "the closure receipt is refused: pull request #{pr_number} is not merged (no \
                 merge commit), so merge_sha {merge_sha:?} is not its merge commit"
            ),
        ));
    };
    if !merge_sha.eq_ignore_ascii_case(pr_merge_commit) {
        return Err(ActionError::new(
            409,
            "merge_sha_not_pr_merge_commit",
            format!(
                "the closure receipt is refused: merge_sha {merge_sha:?} is not the merge commit \
                 {pr_merge_commit:?} of pull request #{pr_number}"
            ),
        ));
    }
    // #2310 Design A: the serving service itself is the live source. The recorded check_url is
    // re-observed unauthenticated; a 200 whose JSON `digest` equals the recorded deployed digest
    // confirms the closure. No registry manifest or project.meta.receipt_sources is consulted:
    // the deployment injects CONVEYOR_DEPLOYED_DIGEST and /health reports it.
    let check_url = live
        .evidence
        .get("check_url")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            ActionError::new(
                409,
                "live_check_unreproducible",
                "the closure receipt is refused: live_verify evidence carries no check_url, so \
                 the live check cannot be re-observed",
            )
        })?;
    let observation = probe_live_check(check_url, deployed_digest)
        .await
        .map_err(|error| {
            let detail = match error {
                ProbeError::InvalidUrl(detail) | ProbeError::Unavailable(detail) => detail,
            };
            tracing::error!(detail = %detail, "probe the closure's live check");
            ActionError::new(
                503,
                "receipt_resolution_unavailable",
                format!(
                    "the closure receipt cannot be resolved: the live check at {check_url:?} \
                     could not be observed"
                ),
            )
        })?;
    if observation.status != 200 || observation.digest.as_deref() != Some(deployed_digest) {
        return Err(ActionError::new(
            409,
            "live_check_unreproducible",
            format!(
                "the closure receipt is refused: GET {check_url} observed status {} with digest \
                 {:?}, not the deployed digest {deployed_digest:?}",
                observation.status, observation.digest
            ),
        ));
    }
    // The schema generation the deploy applied (P3.2: the closure is schema-aware). Older
    // records, written before #669, carry no generation and render `null` honestly.
    let migration_generation = deployed
        .evidence
        .get("migration_generation")
        .cloned()
        .unwrap_or(Value::Null);

    let closure = json!({
        "development_project_id": project.id,
        "project_id": project.project_id,
        "repo": project.repo,
        "lane": lane,
        "pull_request": pr.evidence,
        "ci": {"run_id": ci_run_id, "verdict": "green", "evidence": ci.evidence},
        "review": {
            "approval_id": review.approval.id,
            "reviewer_id": decision.approver_id,
            "decision": "approve",
            "decided_by_kind": decision.decided_by_kind,
            "decided_at": decision.decided_at,
        },
        "merge": {"approval_id": merge.approval.id, "merge_sha": merge_sha},
        // #1480 P1: the observed resolution, not the evidence strings it was read from.
        "receipt_resolution": {
            "run": {
                "id": ci_run_id,
                "head_sha": run.head_sha,
                "conclusion": run.conclusion,
                "status": run.status,
            },
            "ancestry": {"main": ancestry},
            "pull_request": {
                "number": pr_number,
                "merged": true,
                "merge_commit_sha": pr_merge_commit,
            },
        },
        "rollback_plan": plan.evidence,
        "deploy": {
            "approval_id": deploy.approval.id,
            "digest": deployed_digest,
            "migration_generation": migration_generation,
        },
        "live_check": live.evidence,
        // #2310 Design A: the observation this close actually made of the public digest route,
        // not the recorded strings it read.
        "serving_digest": observation.digest.clone(),
        "live_check_observed": {
            "url": check_url,
            "status": observation.status,
            "digest": observation.digest,
            "checked_at": observation.checked_at,
        },
        "rollback": rollback.map(|row| row.evidence.clone()),
        "dod": dod,
    });

    let row = store::development::insert_closure_tx(
        &mut *tx,
        ctx.tenant,
        &NewDevelopmentClosure {
            development_project_id: project.id,
            review_approval_id: review.approval.id,
            merge_approval_id: merge.approval.id,
            deploy_approval_id: deploy.approval.id,
            lane: lane.clone(),
            pr_url: pr_url.clone(),
            ci_run_id: ci_run_id.clone(),
            reviewer_id: decision.approver_id,
            merge_sha: merge_sha.clone(),
            deployed_digest: deployed_digest.to_owned(),
            live_check: live.evidence.clone(),
            closure: closure.clone(),
            closed_by: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| development_error(error, "development_projects.close"))?;
    store::development::update_status_tx(&mut *tx, ctx.tenant, project.id, "closed")
        .await
        .map_err(|error| development_error(error, "development_projects.close"))?;

    Ok(HandlerOutput::created(closure_out(&row)))
}

// ── development_projects.get ────────────────────────────────────────────────────────────

/// The project, its steps, its gates and its closure.
#[crate::action(
    name = "development_projects.get",
    version = 1,
    kind = "internal",
    scopes = ["projects:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentGetIn,
) -> Result<DevelopmentProjectOut, ActionError> {
    let project = load_project(&mut *tx, ctx.tenant, input.development_project_id).await?;
    let steps = store::development::steps_tx(&mut *tx, ctx.tenant, project.id)
        .await
        .map_err(|error| development_error(error, "development_projects.get"))?;
    let closure = store::development::closure_tx(&mut *tx, ctx.tenant, project.id)
        .await
        .map_err(|error| development_error(error, "development_projects.get"))?;

    let mut gates = Vec::new();
    for gate in [REVIEW_GATE, MERGE_GATE, DEPLOY_GATE] {
        if let Some(record) = find_gate(&mut *tx, ctx.tenant, project.project_id, gate).await? {
            let policy = if gate == MERGE_GATE {
                let ci = steps.iter().find(|row| row.step == Step::Ci.as_str());
                match ci {
                    Some(ci) => merge_gate_policy(&mut *tx, &ctx, &project, ci).await?,
                    None => GatePolicy::human(),
                }
            } else {
                GatePolicy::human()
            };
            gates.push(gate_out(&record, &policy, false, policy.reasons.clone()));
        }
    }

    let mut out = policy_from_row(&project);
    out.steps = steps.iter().map(step_out).collect();
    out.gates = gates;
    out.closure = closure.as_ref().map(closure_out);
    Ok(out)
}

// ── development_projects.list ───────────────────────────────────────────────────────────

/// `development_projects.list` input.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentListIn {
    /// Only units delivering through this repository (`owner/name`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    /// Only units in this status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Only the unit carrying this GitHub issue (`owner/name#N`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue_ref: Option<String>,
    /// At most this many units (default 100, capped at 500).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// One unit in `development_projects.list`: the charter and the latest step.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DevelopmentUnitOut {
    /// The development project row id.
    pub id: String,
    /// The ordinary project row it charters.
    pub project_id: String,
    /// The ordinary project's tenant-unique key.
    pub project_key: String,
    /// The one repository.
    pub repo: String,
    /// The one lane.
    pub lane: String,
    /// The GitHub issue that carries the unit's intent, when one does.
    pub issue_ref: Option<String>,
    /// `chartered | in_progress | merged | deployed | verified | closed | refused`.
    pub status: String,
    /// The last step recorded, in the step order; `null` when none is.
    pub latest_step: Option<String>,
    /// When that step was recorded.
    pub latest_step_at: Option<DateTime<Utc>>,
    /// When the unit was chartered.
    pub created_at: DateTime<Utc>,
}

/// The tenant's delivery units, newest first.
#[crate::action(
    name = "development_projects.list",
    version = 1,
    kind = "internal",
    scopes = ["projects:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentListIn,
) -> Result<Vec<DevelopmentUnitOut>, ActionError> {
    let status = match input.status.as_deref() {
        None => None,
        Some(raw) => {
            let candidate = raw.trim();
            if !matches!(
                candidate,
                "chartered"
                    | "in_progress"
                    | "merged"
                    | "deployed"
                    | "verified"
                    | "closed"
                    | "refused"
            ) {
                return Err(invalid(
                    "status",
                    "invalid_value",
                    "unknown development status; expected one of chartered, in_progress, merged, \
                     deployed, verified, closed, refused",
                ));
            }
            Some(candidate)
        }
    };
    let repo = input
        .repo
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let issue_ref = input
        .issue_ref
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let limit = i64::from(input.limit.unwrap_or(100).clamp(1, 500));
    let rows = store::development::list_tx(&mut *tx, ctx.tenant, repo, status, issue_ref, limit)
        .await
        .map_err(|error| {
            development_error(
                DevelopmentStoreError::Database(error),
                "development_projects.list",
            )
        })?;
    Ok(rows
        .into_iter()
        .map(|row| DevelopmentUnitOut {
            id: row.id.to_string(),
            project_id: row.project_id.to_string(),
            project_key: row.project_key,
            repo: row.repo,
            lane: row.lane,
            issue_ref: row.issue_ref,
            status: row.status,
            latest_step: row.latest_step,
            latest_step_at: row.latest_step_at,
            created_at: row.created_at,
        })
        .collect())
}

// ── development_projects.sync_github ────────────────────────────────────────────────────

/// Sync one registered repository's issues, branches, pull requests, check runs and merges into
/// tenant-scoped fact rows (conveyor#3177).
///
/// The credential comes from the repository's sealed secret; the caller supplies no verdicts.
/// A repeated sync is idempotent and a changed fact updates its row while retaining the previous
/// snapshot in `github_fact_history`.
#[crate::action(
    name = "development_projects.sync_github",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = true,
    // Raised from 120000 to 240000 (2026-12-29, conveyor#4437), then to 600000 (2026-12-30,
    // conveyor#4577): with the pull list paginated (~2,188 PRs = 22 pages) and ~2,100 PR fact
    // upserts in one transaction, the 240 s budget walled out four consecutive syncs (504, wall
    // 240286/240132 ms; the two pre-pagination syncs took 154.8 s and 231.9 s). 600 s is 2.6x
    // that measured baseline; the check-run fan-out below is cut to the heads that matter.
    timeout_ms = 600000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_sync_github(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentGithubSyncIn,
) -> Result<DevelopmentGithubSyncOut, ActionError> {
    let action = "development_projects.sync_github";
    let repository =
        store::repository::get_repository_tx(&mut *tx, ctx.tenant, input.repository_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "sync_github: read repository");
                ActionError::internal()
            })?
            .ok_or_else(|| ActionError::resource_not_found("such repository"))?;
    if repository.credential_secret_id.is_none() {
        return Err(ActionError::new(
            422,
            "repository_credential_missing",
            "the repository has no sealed GitHub credential; set credential_secret_id on the \
             repository row before syncing",
        ));
    }
    let Some(repo_ref) =
        RepoRef::parse(&repository.url).or_else(|| RepoRef::parse_slug(&repository.url))
    else {
        return Err(ActionError::new(
            422,
            "repository_url_invalid",
            "the repository URL is not a GitHub repository (owner/name or \
             https://github.com/owner/name)",
        ));
    };
    let client = crate::blog::repository_read_client(&mut *tx, &ctx, &repository, action).await?;

    // The three top-level reads are independent: issue them together rather than one after the
    // other (the pull list is ~2.5 MB and the issue list ~1.1 MB for a busy repository).
    let (issues, branches, pulls) = tokio::try_join!(
        client.issues(&repo_ref),
        client.branches_with_heads(&repo_ref),
        client.pull_requests(&repo_ref),
    )
    .map_err(|error| crate::blog::github_failure(action, error))?;

    // Check runs are read only for the heads that matter (conveyor#4577), in priority order
    // within a 100-distinct-head cap: the default branch head; then every open PR head (the
    // delivery executor's CI verdict and `github_state` read them before a merge); then any PR
    // referencing a work package still awaiting acceptance (the acceptance check matches the
    // work package UUID in the PR body or `-<wp8>-` in the head branch); then the 20 most
    // recently merged PR heads. Heads beyond the 100-head cap are skipped in that order, so
    // open PR heads are covered while they fit under the cap and the later categories fill only
    // the remaining room. The pre-pagination 100-newest-PR window re-read check runs for dozens
    // of long-merged heads once the pull list was paginated (conveyor#4557) and pushed the sync
    // past the timeout. GitHub's repeated check-run ids are deduped below.
    const CHECK_RUN_HEAD_LIMIT: usize = 100;
    const CHECK_RUN_RECENT_MERGES: usize = 20;
    let mut shas: BTreeSet<String> = BTreeSet::new();
    if let Some(default) = branches
        .iter()
        .find(|branch| branch.name == repository.default_branch)
        && !default.head_sha.trim().is_empty()
    {
        shas.insert(default.head_sha.clone());
    }
    for pull in pulls
        .iter()
        .filter(|pull| pull.state.eq_ignore_ascii_case("open"))
    {
        if shas.len() >= CHECK_RUN_HEAD_LIMIT {
            break;
        }
        if !pull.head_sha.trim().is_empty() {
            shas.insert(pull.head_sha.clone());
        }
    }
    let open_work_packages = store::spine::list_open_work_package_ids_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_error(error, action))?;
    if !open_work_packages.is_empty() {
        let keys: Vec<(String, String)> = open_work_packages
            .iter()
            .map(|id| {
                let key = id.to_string();
                let wp8: String = key.chars().take(8).collect();
                (key, format!("-{wp8}-"))
            })
            .collect();
        for pull in &pulls {
            if shas.len() >= CHECK_RUN_HEAD_LIMIT {
                break;
            }
            if pull.head_sha.trim().is_empty() {
                continue;
            }
            let body = pull.body.to_ascii_lowercase();
            let head_ref = pull.head_ref.to_ascii_lowercase();
            if keys.iter().any(|(key, branch)| {
                body.contains(key.as_str()) || head_ref.contains(branch.as_str())
            }) {
                shas.insert(pull.head_sha.clone());
            }
        }
    }
    let mut merged: Vec<&crate::integrations::github::PullRequestInfo> =
        pulls.iter().filter(|pull| pull.merged).collect();
    merged.sort_by(|a, b| {
        b.merged_at
            .cmp(&a.merged_at)
            .then_with(|| b.number.cmp(&a.number))
            .then_with(|| b.id.cmp(&a.id))
    });
    for pull in merged.into_iter().take(CHECK_RUN_RECENT_MERGES) {
        if shas.len() >= CHECK_RUN_HEAD_LIMIT {
            break;
        }
        if !pull.head_sha.trim().is_empty() {
            shas.insert(pull.head_sha.clone());
        }
    }
    // The per-SHA reads are independent and each takes ~1 s on a busy repository (~100 s for the
    // conveyor repository when issued one after the other, which overran the action timeout);
    // they run with bounded concurrency. The dedupe below is unchanged: results are collected in
    // completion order, so `check_runs` carries the same set of runs as the sequential loop.
    const CHECK_RUN_FETCHES: usize = 8;
    let mut check_runs = Vec::new();
    let mut seen_checks: BTreeSet<u64> = BTreeSet::new();
    let mut pending = shas.into_iter();
    let mut fetches: tokio::task::JoinSet<
        Result<Vec<crate::integrations::github::CheckRunInfo>, GitHubError>,
    > = tokio::task::JoinSet::new();
    loop {
        while fetches.len() < CHECK_RUN_FETCHES {
            let Some(sha) = pending.next() else { break };
            let client = client.clone();
            let repo = repo_ref.clone();
            fetches.spawn(async move { client.check_runs_for(&repo, &sha).await });
        }
        let Some(joined) = fetches.join_next().await else {
            break;
        };
        let runs = match joined {
            Ok(Ok(runs)) => runs,
            Ok(Err(error)) => return Err(crate::blog::github_failure(action, error)),
            Err(error) => {
                tracing::error!(%error, action, "sync_github: check-run fetch task failed");
                return Err(ActionError::internal());
            }
        };
        for run in runs {
            if seen_checks.insert(run.id) {
                check_runs.push(run);
            }
        }
    }
    // Two concurrent syncs of one repository update the same rows: write them in one fixed order,
    // because completion order would let the transactions lock each other's rows (deadlock).
    check_runs.sort_unstable_by_key(|run| run.id);

    let snapshot = store::github_channel::GithubSnapshot {
        issues: issues
            .iter()
            .map(|issue| store::github_channel::GithubIssueFact {
                github_id: issue.id as i64,
                number: issue.number as i64,
                title: issue.title.clone(),
                state: issue.state.clone(),
                html_url: issue.html_url.clone(),
            })
            .collect(),
        branches: branches
            .iter()
            .map(|branch| store::github_channel::GithubBranchFact {
                name: branch.name.clone(),
                head_sha: branch.head_sha.to_ascii_lowercase(),
            })
            .collect(),
        pull_requests: pulls
            .iter()
            .map(|pull| store::github_channel::GithubPullRequestFact {
                github_id: pull.id as i64,
                number: pull.number as i64,
                title: pull.title.clone(),
                body: pull.body.clone(),
                state: pull.state.clone(),
                head_ref: pull.head_ref.clone(),
                head_sha: pull.head_sha.to_ascii_lowercase(),
                base_ref: pull.base_ref.clone(),
                merged: pull.merged,
                merged_at: pull.merged_at,
                merge_commit_sha: pull
                    .merge_commit_sha
                    .as_deref()
                    .map(str::to_ascii_lowercase),
                html_url: pull.html_url.clone(),
            })
            .collect(),
        check_runs: check_runs
            .iter()
            .map(|run| store::github_channel::GithubCheckRunFact {
                github_id: run.id as i64,
                head_sha: run.head_sha.to_ascii_lowercase(),
                name: run.name.clone(),
                status: run.status.clone(),
                conclusion: run.conclusion.clone(),
                pull_number: run.pull_numbers.first().map(|number| *number as i64),
            })
            .collect(),
        merges: pulls
            .iter()
            .filter_map(|pull| {
                if !pull.merged {
                    return None;
                }
                let merge_sha = pull.merge_commit_sha.as_deref()?.to_ascii_lowercase();
                let merged_at = pull.merged_at?;
                if merge_sha.len() != 40 {
                    return None;
                }
                Some(store::github_channel::GithubMergeFact {
                    pull_number: pull.number as i64,
                    merge_sha,
                    head_sha: pull.head_sha.to_ascii_lowercase(),
                    base_ref: pull.base_ref.clone(),
                    merged_at,
                })
            })
            .collect(),
    };
    let counts =
        store::github_channel::sync_facts_tx(&mut *tx, ctx.tenant, repository.id, &snapshot)
            .await
            .map_err(|error| store_error(error, action))?;
    Ok(DevelopmentGithubSyncOut {
        repository_id: repository.id.to_string(),
        issues: counts.issues,
        branches: counts.branches,
        pull_requests: counts.pull_requests,
        check_runs: counts.check_runs,
        merges: counts.merges,
        inserted: counts.inserted,
        updated: counts.updated,
        history: counts.history,
    })
}

// ── development_projects.github_state ───────────────────────────────────────────────────

/// Read a unit's issue, branch, PR, check and merge state from the synced conveyor rows.
///
/// This reads rows only: no GitHub call, no credential and no committed registry file
/// (conveyor#3177). It is the programme-sync role's read path.
#[crate::action(
    name = "development_projects.github_state",
    version = 1,
    kind = "internal",
    scopes = ["projects:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_github_state(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentGithubStateIn,
) -> Result<DevelopmentGithubStateOut, ActionError> {
    let action = "development_projects.github_state";
    let (repo_ref, issue_number) = parse_issue_ref(&input.issue_ref)?;
    let repository = resolve_repository_by_slug(&mut *tx, ctx.tenant, &repo_ref.slug(), action)
        .await?
        .ok_or_else(|| ActionError::resource_not_found("such repository"))?;

    let issue = store::github_channel::issue_by_number_tx(
        &mut *tx,
        ctx.tenant,
        repository.id,
        issue_number,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    let lane_prefix = format!("issue/{issue_number}-");
    let related_pulls: Vec<store::github_channel::GithubPullRequestFact> =
        store::github_channel::list_pull_requests_tx(&mut *tx, ctx.tenant, repository.id)
            .await
            .map_err(|error| store_error(error, action))?
            .into_iter()
            .filter(|pull| {
                pull.head_ref.starts_with(&lane_prefix)
                    || references_issue(&pull.title, issue_number)
                    || references_issue(&pull.body, issue_number)
            })
            .collect();
    let pull_branches: BTreeSet<&str> = related_pulls
        .iter()
        .map(|pull| pull.head_ref.as_str())
        .collect();
    let branches: Vec<store::github_channel::GithubBranchFact> =
        store::github_channel::list_branches_tx(&mut *tx, ctx.tenant, repository.id)
            .await
            .map_err(|error| store_error(error, action))?
            .into_iter()
            .filter(|branch| {
                branch.name.starts_with(&lane_prefix)
                    || pull_branches.contains(branch.name.as_str())
            })
            .collect();
    let checks: Vec<store::github_channel::GithubCheckRunFact> =
        store::github_channel::list_check_runs_tx(&mut *tx, ctx.tenant, repository.id)
            .await
            .map_err(|error| store_error(error, action))?
            .into_iter()
            .filter(|run| {
                related_pulls.iter().any(|pull| {
                    run.pull_number == Some(pull.number) || run.head_sha == pull.head_sha
                })
            })
            .collect();
    let merges: Vec<store::github_channel::GithubMergeFact> =
        store::github_channel::list_merges_tx(&mut *tx, ctx.tenant, repository.id)
            .await
            .map_err(|error| store_error(error, action))?
            .into_iter()
            .filter(|merge| {
                related_pulls
                    .iter()
                    .any(|pull| pull.number == merge.pull_number)
            })
            .collect();

    Ok(DevelopmentGithubStateOut {
        issue_ref: input.issue_ref.trim().to_owned(),
        repository_id: repository.id.to_string(),
        issue: issue.map(|row| GithubIssueStateOut {
            github_id: row.github_id,
            number: row.number,
            title: row.title,
            state: row.state,
            html_url: row.html_url,
        }),
        branches: branches
            .into_iter()
            .map(|row| GithubBranchStateOut {
                name: row.name,
                head_sha: row.head_sha,
            })
            .collect(),
        pull_requests: related_pulls
            .into_iter()
            .map(|row| GithubPullRequestStateOut {
                github_id: row.github_id,
                number: row.number,
                title: row.title,
                state: row.state,
                head_ref: row.head_ref,
                head_sha: row.head_sha,
                base_ref: row.base_ref,
                merged: row.merged,
                merged_at: row.merged_at,
                merge_commit_sha: row.merge_commit_sha,
                html_url: row.html_url,
            })
            .collect(),
        checks: checks
            .into_iter()
            .map(|row| GithubCheckRunStateOut {
                github_id: row.github_id,
                head_sha: row.head_sha,
                name: row.name,
                status: row.status,
                conclusion: row.conclusion,
                pull_number: row.pull_number,
            })
            .collect(),
        merges: merges
            .into_iter()
            .map(|row| GithubMergeStateOut {
                pull_number: row.pull_number,
                merge_sha: row.merge_sha,
                head_sha: row.head_sha,
                base_ref: row.base_ref,
                merged_at: row.merged_at,
            })
            .collect(),
    })
}

// ── development_projects.change_judging_surface ────────────────────────────────────────

/// The development project's attempt to change a surface that judges it (§9.3).
///
/// The refusal is the feature for `gate_set`, `approval_policy` and `instrument`: the legitimate
/// path is a separate governance project with a different approver set, and the invoke layer
/// records the refused call as an `action_invocation` + `audit_event` (outcome `refused`).
///
/// `proof_policy` is the one exception, and only in the safe direction: a principal other than
/// the implementer may toggle `required`, and the implementer may tighten it. The specification
/// pin is never rewritten — an implementer who could re-pin to an easier specification would
/// defeat the certificate — and the implementer may never loosen the gate (#837).
#[crate::action(
    name = "development_projects.change_judging_surface",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn development_projects_change_judging_surface(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentJudgingChangeIn,
) -> Result<HandlerOutput<DevelopmentJudgingChangeOut>, ActionError> {
    if !JUDGING_SURFACES.contains(&input.surface.as_str()) {
        return Err(invalid(
            "surface",
            "invalid_value",
            "must be gate_set, approval_policy, instrument or proof_policy",
        ));
    }
    if !input.change.is_object() {
        return Err(invalid("change", "invalid_value", "must be a JSON object"));
    }
    let project = load_project(&mut *tx, ctx.tenant, input.development_project_id).await?;
    if input.surface == "proof_policy" {
        return change_proof_required(&mut *tx, &ctx, &project, &input.change).await;
    }
    Err(ActionError::new(
        403,
        "judging_surface_immutable",
        format!(
            "the development project {} cannot change its own {}: that surface judges this \
             project (§9.3). It is changed only by a separate governance project with a \
             different approver set (architecture board, governance:write); the charter's gate \
             set, approval policy and instrument are unchanged",
            project.id, input.surface
        ),
    ))
}

/// The `proof_policy` surface's one admissible change: `required`.
///
/// The specification pin is frozen at charter. A principal other than the implementer may toggle
/// the requirement either way; the implementer may only tighten it — loosening the gate that
/// judges its own work is exactly what §9.3 refuses (#837).
async fn change_proof_required(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    project: &DevelopmentProjectRow,
    change: &Value,
) -> Result<HandlerOutput<DevelopmentJudgingChangeOut>, ActionError> {
    let object = change.as_object().expect("the caller checked an object");
    if let Some(key) = object.keys().find(|key| key.as_str() != "required") {
        return Err(ActionError::new(
            403,
            "judging_surface_immutable",
            format!(
                "the proof policy's {key:?} is frozen at charter; only `required` may be \
                 toggled. Re-pinning the specification would let an implementer certify against \
                 an easier document"
            ),
        ));
    }
    let required = object
        .get("required")
        .and_then(Value::as_bool)
        .ok_or_else(|| invalid("change.required", "invalid_value", "must be a boolean"))?;
    let policy = store::development::proof_policy_tx(&mut *conn, ctx.tenant, project.id)
        .await
        .map_err(|error| development_error(error, "development_projects.change_judging_surface"))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "proof_policy_missing",
                format!("development project {} carries no proof policy", project.id),
            )
        })?;
    if required && policy.spec_sha256.trim().is_empty() {
        return Err(ActionError::new(
            422,
            "proof_spec_unpinned",
            "a required unit gate needs the charter's specification digest; this policy has none",
        ));
    }
    if !required && ctx.actor_id == project.implementer_id {
        return Err(ActionError::new(
            403,
            "judging_surface_immutable",
            format!(
                "the implementer of development project {} cannot loosen its proof requirement: \
                 only a principal other than the implementer may (the same separation-of-duties \
                 rule that keeps the implementer out of its gates)",
                project.id
            ),
        ));
    }
    store::development::set_proof_required_tx(&mut *conn, ctx.tenant, project.id, required)
        .await
        .map_err(|error| development_error(error, "development_projects.change_judging_surface"))?;
    Ok(HandlerOutput::ok(DevelopmentJudgingChangeOut {
        refused: false,
    }))
}

// ── the dev.* composition family (#1420) ─────────────────────────────────────────────────
//
// §10.4 names the development family `dev.open|implement|verify|merge|release|rollback` as the
// one that "composes coding/git/CI actions". The composition here is over the project's own
// store and gate path — one store, one gate path, never a second lifecycle. Owner decision
// 2026-12-03: the spec stays as written; these actions carry its names.

// ── dev.open ────────────────────────────────────────────────────────────────────────────
/// `dev.open`, composing `development_projects.charter` (§6.4: one repo, one lane, one issue).
#[crate::action(
    name = "dev.open",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn dev_open(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentCharterIn,
) -> Result<HandlerOutput<DevelopmentProjectOut>, ActionError> {
    let lane = input.lane.trim().to_owned();
    // The charter owns the whitespace-lane 422; only a real lane is judged for its claim.
    if lane.is_empty() {
        return development_projects_charter(tx, ctx, input).await;
    }
    // AS-29 svc-29.4: opening a lane without a claimed issue and its pushed lane is refused
    // with no project/lane row written. The claim is the issue reference and the pushed lane is
    // the `issue/<n>-<slug>` branch for that same issue.
    let Some(issue) = input
        .issue_ref
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Err(ActionError::new(
            409,
            "claim_required",
            "dev.open: opening a lane requires a claimed issue (issue_ref) and a pushed lane; \
             no claimed issue is named",
        ));
    };
    let number = issue
        .rsplit_once('#')
        .and_then(|(_, raw)| raw.parse::<u64>().ok())
        .filter(|number| *number > 0)
        .ok_or_else(|| {
            invalid(
                "issue_ref",
                "issue_ref_invalid",
                "dev.open: issue_ref must be owner/name#N, a positive issue number",
            )
        })?;
    let prefix = format!("issue/{number}-");
    if !lane.starts_with(&prefix) {
        return Err(ActionError::new(
            409,
            "lane_not_pushed",
            format!(
                "dev.open: lane {lane:?} is not the pushed lane for issue #{number}; a lane \
                 opens as {prefix}<slug>"
            ),
        ));
    }
    development_projects_charter(tx, ctx, input).await
}

// ── dev.implement ───────────────────────────────────────────────────────────────────────
/// `dev.implement`, composing `development_projects.record_step`.
#[crate::action(
    name = "dev.implement",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn dev_implement(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentStepIn,
) -> Result<HandlerOutput<DevelopmentStepOut>, ActionError> {
    development_projects_record_step(tx, ctx, input).await
}

// ── dev.verify ──────────────────────────────────────────────────────────────────────────
/// `dev.verify`, composing `development_projects.review_gate` with the CI verdict evidence.
#[crate::action(
    name = "dev.verify",
    version = 1,
    kind = "internal",
    scopes = ["projects:write", "approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn dev_verify(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentGateIn,
) -> Result<HandlerOutput<DevelopmentGateOut>, ActionError> {
    let mut out = development_projects_review_gate(tx, ctx, input).await?;
    out.value.gate = DEV_REVIEW_STAGE.to_owned();
    Ok(out)
}

// ── dev.merge ───────────────────────────────────────────────────────────────────────────
/// `dev.merge`, composing `development_projects.merge_gate`.
#[crate::action(
    name = "dev.merge",
    version = 1,
    kind = "internal",
    scopes = ["projects:write", "approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn dev_merge(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentGateIn,
) -> Result<HandlerOutput<DevelopmentGateOut>, ActionError> {
    let mut out = development_projects_merge_gate(tx, ctx, input).await?;
    out.value.gate = DEV_MERGE_STAGE.to_owned();
    Ok(out)
}

// ── dev.release ─────────────────────────────────────────────────────────────────────────
/// `dev.release`, composing `development_projects.deploy_gate`.
#[crate::action(
    name = "dev.release",
    version = 1,
    kind = "internal",
    scopes = ["projects:write", "approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn dev_release(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentGateIn,
) -> Result<HandlerOutput<DevelopmentGateOut>, ActionError> {
    let mut out = development_projects_deploy_gate(tx, ctx, input).await?;
    out.value.gate = DEV_DEPLOY_STAGE.to_owned();
    Ok(out)
}

// ── dev.rollback ────────────────────────────────────────────────────────────────────────
/// `dev.rollback`, composing `development_projects.rollback`.
#[crate::action(
    name = "dev.rollback",
    version = 1,
    kind = "internal",
    scopes = ["projects:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn dev_rollback(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevelopmentRollbackIn,
) -> Result<HandlerOutput<DevelopmentStepOut>, ActionError> {
    development_projects_rollback(tx, ctx, input).await
}

// ── dev.gate_set_get/set — the repository development gate set (T6, #3326) ───────────────
//
// `docs/plans/inception/T6/02-architecture-design.md` I4/I5/D3/D8 and SPEC_V2 §9.3: the
// tenant's repository gate set is DATA (protected paths, required checks, explicit auto-merge),
// read from `dev_gate_set`. An absent row is an explicit `not_configured` answer, never a
// silent default; a change requires its own approved `dev.gate_set_set` gate, and neither the
// implementing project's principal nor its machine binding may set or decide it.

/// The gate name a repository gate-set change is approved under (D8).
pub const GATE_SET_CHANGE_GATE: &str = "dev.gate_set_set";

/// `dev.gate_set_get` input — name the repository by id or by its GitHub slug/URL.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevGateSetGetIn {
    /// The registered repository id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository_id: Option<Uuid>,
    /// The repository's `owner/name` slug or GitHub URL, when the id is not supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
}

/// `dev.gate_set_set` input — the complete repository gate set.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevGateSetSetIn {
    /// The registered repository id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository_id: Option<Uuid>,
    /// The repository's `owner/name` slug or GitHub URL, when the id is not supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    /// Repository paths a development change may not touch without a `gate_set_change`
    /// approval (for example `.github/workflows/**`, `.github/CODEOWNERS`).
    pub protected_paths: Vec<String>,
    /// The CI check names a development pull request must carry green.
    pub required_checks: Vec<String>,
    /// Whether the tenant explicitly arms auto-merge for this repository. The merge gate alone
    /// carries the earned auto-merge conditions (§6.4); the deploy gate remains human (§9.3).
    pub auto_merge: bool,
}

/// One repository's development gate set as `dev.gate_set_get/set` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DevGateSetOut {
    /// The repository row the gate set belongs to.
    pub repository_id: String,
    /// True when a `dev_gate_set` row is stored; false is the explicit `not_configured` state.
    pub configured: bool,
    /// `configured` or `not_configured`.
    pub status: String,
    /// Protected repository paths, present only when configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protected_paths: Option<Vec<String>>,
    /// Required CI check names, present only when configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_checks: Option<Vec<String>>,
    /// Whether auto-merge is explicitly armed, present only when configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_merge: Option<bool>,
    /// The row version, present only when configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
    /// When the row was last changed, present only when configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<Utc>>,
}

/// The repository reference a gate-set call names: exactly one of id or slug/URL.
fn gate_set_choice(
    repository_id: Option<Uuid>,
    repo: Option<&str>,
) -> Result<(Option<Uuid>, Option<&str>), ActionError> {
    let repo = repo.map(str::trim).filter(|value| !value.is_empty());
    match (repository_id, repo) {
        (Some(_), Some(_)) => Err(invalid(
            "repository_id",
            "invalid_value",
            "name either repository_id or repo, not both",
        )),
        (None, None) => Err(invalid(
            "repository_id",
            "required",
            "name repository_id or repo",
        )),
        (Some(id), None) => Ok((Some(id), None)),
        (None, Some(repo)) => Ok((None, Some(repo))),
    }
}

/// `dev.gate_set_set`'s canonical approval target, for `approvals.request` and the handler.
///
/// The target is computed from the input alone: `gate_set/<repository-id>` or the normalised
/// GitHub slug. An approval for one repository's gate set can never authorise another.
fn target_dev_gate_set(input: &DevGateSetSetIn) -> Result<String, String> {
    match (
        &input.repository_id,
        input
            .repo
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty()),
    ) {
        (Some(id), None) => Ok(format!("gate_set/{id}")),
        (None, Some(raw)) => {
            let parsed = RepoRef::parse(raw)
                .or_else(|| RepoRef::parse_slug(raw))
                .ok_or_else(|| "repo must be owner/name or a GitHub repository URL".to_owned())?;
            Ok(format!("gate_set/{}", parsed.slug().to_ascii_lowercase()))
        }
        _ => Err("name exactly one of repository_id or repo".to_owned()),
    }
}

/// Resolve the repository record a gate-set call names.
async fn resolve_gate_set_repository(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    repository_id: Option<Uuid>,
    repo: Option<&str>,
    action: &'static str,
) -> Result<store::repository::RepositoryRecord, ActionError> {
    let (id, repo) = gate_set_choice(repository_id, repo)?;
    if let Some(id) = id {
        return store::repository::get_repository_tx(&mut *tx, tenant, id)
            .await
            .map_err(|error| match error {
                store::repository::RepositoryStoreError::Database(error) => {
                    store_error(error, action)
                }
                other => {
                    tracing::error!(%other, action, "read the gate-set repository");
                    ActionError::internal()
                }
            })?
            .ok_or_else(|| ActionError::resource_not_found("such repository"));
    }
    let raw = repo.expect("gate_set_choice guarantees a reference");
    let parsed = RepoRef::parse(raw)
        .or_else(|| RepoRef::parse_slug(raw))
        .ok_or_else(|| {
            invalid(
                "repo",
                "invalid_value",
                "must be owner/name or a GitHub repository URL",
            )
        })?;
    let wanted = parsed.slug();
    let repositories = store::repository::list_repositories_tx(&mut *tx, tenant)
        .await
        .map_err(|error| match error {
            store::repository::RepositoryStoreError::Database(error) => store_error(error, action),
            other => {
                tracing::error!(%other, action, "list the gate-set repositories");
                ActionError::internal()
            }
        })?;
    repositories
        .into_iter()
        .find(|repository| {
            RepoRef::parse(&repository.url)
                .or_else(|| RepoRef::parse_slug(&repository.url))
                .is_some_and(|parsed| parsed.slug().eq_ignore_ascii_case(&wanted))
        })
        .ok_or_else(|| ActionError::resource_not_found("such repository"))
}

fn validate_gate_set_entries(field: &str, values: &[String]) -> Result<Value, ActionError> {
    for value in values {
        if value.trim().is_empty() {
            return Err(invalid(field, "invalid_value", "entries must not be blank"));
        }
    }
    Ok(json!(values))
}

fn dev_gate_set_out(
    repository_id: Uuid,
    row: Option<&store::development::DevGateSetRow>,
) -> Result<DevGateSetOut, ActionError> {
    let Some(row) = row else {
        return Ok(DevGateSetOut {
            repository_id: repository_id.to_string(),
            configured: false,
            status: "not_configured".to_owned(),
            protected_paths: None,
            required_checks: None,
            auto_merge: None,
            version: None,
            updated_at: None,
        });
    };
    let protected_paths: Vec<String> = serde_json::from_value(row.protected_paths.clone())
        .map_err(|error| {
            tracing::error!(%error, "parse dev_gate_set.protected_paths");
            ActionError::internal()
        })?;
    let required_checks: Vec<String> = serde_json::from_value(row.required_checks.clone())
        .map_err(|error| {
            tracing::error!(%error, "parse dev_gate_set.required_checks");
            ActionError::internal()
        })?;
    Ok(DevGateSetOut {
        repository_id: row.repository_id.to_string(),
        configured: true,
        status: "configured".to_owned(),
        protected_paths: Some(protected_paths),
        required_checks: Some(required_checks),
        auto_merge: Some(row.auto_merge),
        version: Some(row.version),
        updated_at: Some(row.updated_at),
    })
}

/// `dev.gate_set_get` — read one repository's development gate set, or its explicit
/// `not_configured` state when the tenant stored none.
#[crate::action(
    name = "dev.gate_set_get",
    version = 1,
    kind = "internal",
    scopes = ["projects:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn dev_gate_set_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevGateSetGetIn,
) -> Result<HandlerOutput<DevGateSetOut>, ActionError> {
    let repository = resolve_gate_set_repository(
        &mut *tx,
        ctx.tenant,
        input.repository_id,
        input.repo.as_deref(),
        "dev.gate_set_get",
    )
    .await?;
    let row = store::development::gate_set_tx(&mut *tx, ctx.tenant, repository.id)
        .await
        .map_err(|error| store_error(error, "dev.gate_set_get"))?;
    Ok(HandlerOutput::ok(dev_gate_set_out(
        repository.id,
        row.as_ref(),
    )?))
}

/// `dev.gate_set_set` — record the repository's gate set behind its own approved change gate
/// (SPEC_V2 §9.3, D8).
///
/// The change requires an approved `dev.gate_set_set` approval whose target is this repository;
/// the implementing project's principal or machine binding is refused outright and cannot decide
/// the change gate (the one decision writer also refuses an implementer's decision).
#[crate::action(
    name = "dev.gate_set_set",
    version = 1,
    kind = "internal",
    scopes = ["projects:write", "approvals:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant",
    approval_target = "target_dev_gate_set"
)]
async fn dev_gate_set_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DevGateSetSetIn,
) -> Result<HandlerOutput<DevGateSetOut>, ActionError> {
    let protected_paths = validate_gate_set_entries("protected_paths", &input.protected_paths)?;
    let required_checks = validate_gate_set_entries("required_checks", &input.required_checks)?;
    let repository = resolve_gate_set_repository(
        &mut *tx,
        ctx.tenant,
        input.repository_id,
        input.repo.as_deref(),
        GATE_SET_CHANGE_GATE,
    )
    .await?;
    let implementers =
        store::development::implementers_for_repository_tx(&mut *tx, ctx.tenant, &repository.url)
            .await
            .map_err(|error| store_error(error, GATE_SET_CHANGE_GATE))?;
    if implementers.contains(&ctx.actor_id) {
        return Err(ActionError::new(
            403,
            "gate_set_immutable",
            format!(
                "{GATE_SET_CHANGE_GATE}: principal {} is the implementing principal of a \
                 development project delivering through {}; the implementing project cannot \
                 change its own gate set (SPEC_V2 §9.3)",
                ctx.actor_id, repository.url
            ),
        ));
    }
    if !implementers.is_empty() && ctx.actor_kind != "user" {
        return Err(ActionError::new(
            403,
            "gate_set_immutable",
            format!(
                "{GATE_SET_CHANGE_GATE}: a {} principal cannot change the gate set of {} while a \
                 development project delivers through it; the implementing project's binding is \
                 refused (D8)",
                ctx.actor_kind, repository.url
            ),
        ));
    }
    let target =
        target_dev_gate_set(&input).map_err(|detail| invalid("input", "invalid_value", detail))?;
    crate::control::approvals::require_approval_tx(
        &mut *tx,
        &ctx,
        GATE_SET_CHANGE_GATE,
        &target,
        ctx.approval_id,
    )
    .await?;
    let row = store::development::set_gate_set_tx(
        &mut *tx,
        ctx.tenant,
        repository.id,
        &protected_paths,
        &required_checks,
        input.auto_merge,
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| store_error(error, GATE_SET_CHANGE_GATE))?;
    Ok(HandlerOutput::ok(dev_gate_set_out(
        repository.id,
        Some(&row),
    )?))
}
