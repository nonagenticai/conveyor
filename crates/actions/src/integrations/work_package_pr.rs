#![forbid(unsafe_code)]
//! C5 (conveyor#4312) — the work-package PR actions over the GitHub transport.
//!
//! The GitHub write transport ([`crate::integrations::github::GitHub`]) and the coding gateway
//! (`github_gateway.rs`, 37 closed `GithubOp` variants forwarded to the external coding service)
//! both exist; the content, blog and site lanes call the transport, but nothing called it for a
//! WBS `work_package`. These two internal actions are that caller, following ADR 0043:
//!
//! * `work_package.pr_open` — open (or adopt) the work package's **one** PR on its branch
//!   `wp/<project-key>-<wp8>-<slug>` (`wp8` = [`short_id`], a hint for people) targeting
//!   `project/<project-key>` (never `main`), carrying `Closes #<anchor>`, the full `wp:<uuid>` and
//!   the four delivery headings plus `## Programme`. Only that full id, in a PR's body or as its
//!   label, says which package the PR delivers. It refuses a wrong base (`wrong_base`), a mis-shaped branch
//!   (`branch_identity_mismatch`), an incomplete body (`body_contract_incomplete`), a missing
//!   anchor closure (`anchor_not_closed`), a second PR naming the same work package
//!   (`duplicate_work_package_pr`), a body that does not name the work package by its full id
//!   (`work_package_id_missing`), an open PR on such a branch that names no work package at all
//!   (`open_pr_id_missing`), an unknown or non-`work_package` node, and — when exactly one
//!   tranche is `authorised`/`in_review` — a work package outside that tranche or its approved
//!   scope baseline (`sequencing_tranche`, `sequencing_baseline_missing`, `sequencing_baseline_absent`),
//!   or one with a `needs` prerequisite that does not exist (`sequencing_prerequisite_missing`) or
//!   is not `accepted` (`sequencing_prerequisite_not_accepted`).
//!   A repeat on the same open branch is adopted, never a second PR.
//! * `work_package.pr_merge` — merge the work package's PR behind an approved human
//!   `work_package.pr_merge` gate (a distinct approver, never the requester). It verifies the PR is
//!   open, targets `project/<project-key>` and its head is the expected SHA, then lands it with
//!   [`land_pull`]. No merge queue exists below `main` (ADR 0044), so this is a direct squash merge
//!   pinned to that SHA, and only when every check the repository's `dev.gate_set` requires is
//!   green there. It never decides the gate.
//!
//! The sequencing gate mirrors `scripts/ci/work_package_lineage.py:sequencing_gaps`, including its
//! `needs` prerequisite check over the `wbs_dependency` edges and the node's own `meta` lists. Like
//! the pure rule, it is not in force while zero or several tranches are active.
//!
//! Neither action grants any `github.*` op to a release or performs a live write in tests; the
//! caller is scope-gated (`integrations:write`) by the engine before any handler runs.

use chrono::{DateTime, Utc};
use conveyor_domain::work_package_identity::{named_work_packages, read_work_packages};
use conveyor_domain::{Project, TenantId};
use conveyor_store as store;
use conveyor_store::spine::WbsRecord;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::content::common::{conflict, human_approvers_tx, invalid, unprocessable};
use crate::control::store_error;
use crate::development::{RequiredChecks, required_checks_tx, required_checks_verdict};
use crate::integrations::github::{
    GitHub, GitHubError, MergeQueueEntry, PullLabel, PullSummary, RepoRef,
};
use crate::invoke::{ActionError, HandlerCtx};

/// The approval gate that authorises a work package's merge.
pub const WORK_PACKAGE_MERGE_GATE: &str = "work_package.pr_merge";

/// The delivery headings every work-package PR body must carry (ADR 0043).
const BODY_HEADINGS: [&str; 5] = [
    "## user story",
    "## acceptance criteria",
    "## definition of ready",
    "## definition of done",
    "## programme",
];

// ── work_package.pr_open ──────────────────────────────────────────────────────────────────

/// `work_package.pr_open` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkPackagePrOpenIn {
    /// The WBS `work_package` node the PR delivers.
    pub work_package_id: Uuid,
    /// The work-package branch `wp/<project-key>-<wp8>-<slug>`.
    pub branch: String,
    /// The base branch `project/<project-key>` (never `main`).
    pub base: String,
    /// The anchor issue the PR closes (`Closes #<anchor>`).
    pub anchor_issue: u64,
    /// The PR title.
    pub title: String,
    /// The PR body: the four delivery artefacts plus `## Programme`.
    pub body: String,
    /// Task issues the same PR closes (`Closes #<task>` per task), when any.
    #[serde(default)]
    pub task_issues: Vec<u64>,
}

/// `work_package.pr_open` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WorkPackagePrOpenOut {
    /// The WBS work-package node.
    pub work_package_id: String,
    /// The project key.
    pub project_key: String,
    /// The head branch.
    pub branch: String,
    /// The base branch.
    pub base: String,
    /// The PR number.
    pub pr_number: u64,
    /// The PR URL.
    pub pr_url: String,
    /// Whether an existing open PR on the branch was adopted instead of a new one opened.
    pub adopted: bool,
}

/// Open (or adopt) a work package's one PR over the GitHub transport.
#[crate::action(
    name = "work_package.pr_open",
    version = 1,
    kind = "internal",
    scopes = ["integrations:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn work_package_pr_open(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: WorkPackagePrOpenIn,
) -> Result<WorkPackagePrOpenOut, ActionError> {
    let action = "work_package.pr_open";
    let title = input.title.trim();
    if title.is_empty() {
        return Err(invalid(
            "title",
            "required",
            "the PR title must not be empty",
        ));
    }
    let body = input.body.trim();
    if body.is_empty() {
        return Err(invalid("body", "required", "the PR body must not be empty"));
    }
    let wp = resolve_work_package(&mut *tx, ctx.tenant, input.work_package_id, action).await?;
    let id = wp.node.id;
    let branch = input.branch.trim();
    let base = input.base.trim();
    if !branch_identity(
        branch,
        &wp.project_key,
        id,
        names_work_package(Some(body), &[], id),
    ) {
        return Err(unprocessable(
            "branch",
            "branch_identity_mismatch",
            format!(
                "{action}: branch {branch:?} is not wp/{}-{}-<slug> for work package {id}",
                wp.project_key,
                short_id(id)
            ),
        ));
    }
    let expected_base = format!("project/{}", wp.project_key);
    if base != expected_base {
        return Err(unprocessable(
            "base",
            "wrong_base",
            format!(
                "{action}: base {base:?} must be {expected_base:?}; a work-package PR never targets main"
            ),
        ));
    }
    body_gaps(body, id, input.anchor_issue, &input.task_issues)
        .map_err(|(code, detail)| unprocessable("body", code, format!("{action}: {detail}")))?;
    require_full_id("body", body, wp.node.id, action)?;
    if let Some((code, detail)) = sequencing_gaps(&mut *tx, ctx.tenant, &wp, action)
        .await?
        .into_iter()
        .next()
    {
        return Err(unprocessable(
            "work_package_id",
            code,
            format!("{action}: {detail}"),
        ));
    }
    let (_, repo, github) = open_github(
        &mut *tx,
        ctx.tenant,
        wp.project.id,
        &ctx.sources.github_api_base,
        action,
    )
    .await?;

    // Adoption: an open PR on the same branch and base is adopted, never a second PR.
    let open = github
        .list_pulls_for_branch(&repo, branch)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    if let Some(pull) = open
        .iter()
        .find(|pull| same_repo_branch(pull, &repo, branch))
    {
        if !pull.base.ref_name.is_empty() && pull.base.ref_name != base {
            return Err(unprocessable(
                "base",
                "wrong_base",
                format!(
                    "{action}: open PR #{} on {branch} targets {}, not {base}",
                    pull.number, pull.base.ref_name
                ),
            ));
        }
        // Another work package's branch may carry the same first characters and the same slug.
        require_full_id(
            "branch",
            pull.body.as_deref().unwrap_or_default(),
            wp.node.id,
            action,
        )?;
        return Ok(WorkPackagePrOpenOut {
            work_package_id: wp.node.id.to_string(),
            project_key: wp.project_key.clone(),
            branch: branch.to_owned(),
            base: base.to_owned(),
            pr_number: pull.number,
            pr_url: pull.html_url.clone(),
            adopted: true,
        });
    }
    // One PR per work package: any other PR (any branch) naming this work package refuses a second.
    let all = github
        .pulls_all(&repo)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let wp_id = wp.node.id.to_string();
    for other in all
        .iter()
        .filter(|row| row.state == "open" && row.head_ref != branch)
    {
        let body = read_work_packages(other.body.as_deref().unwrap_or_default());
        if body.named.contains(&wp.node.id) {
            return Err(conflict(
                "duplicate_work_package_pr",
                format!(
                    "{action}: PR #{} ({}) already delivers work package {wp_id}",
                    other.number, other.head_ref
                ),
            ));
        }
        // The branch carries only a short hint of the id, which other work packages may share.
        // A PR that names no work package is refused, not guessed; so is one that lists this
        // work package where it does not count.
        if body.unclear.contains(&wp.node.id)
            || (branch_identity(&other.head_ref, &wp.project_key, id, true)
                && !store::work_package_lineage::any_work_package_tx(
                    &mut *tx,
                    ctx.tenant,
                    &body.named,
                )
                .await
                .map_err(|error| store_error(error, action))?)
        {
            return Err(conflict(
                "open_pr_id_missing",
                format!(
                    "{action}: PR #{} ({}) names no work package by its full id in its body, or \
                     lists {wp_id} where it does not count, so it may already deliver it",
                    other.number, other.head_ref
                ),
            ));
        }
    }
    let pull = github
        .open_pull(&repo, title, body, branch, base)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    Ok(WorkPackagePrOpenOut {
        work_package_id: wp.node.id.to_string(),
        project_key: wp.project_key,
        branch: branch.to_owned(),
        base: base.to_owned(),
        pr_number: pull.number,
        pr_url: pull.html_url,
        adopted: false,
    })
}

// ── work_package.pr_merge ─────────────────────────────────────────────────────────────────

/// `work_package.pr_merge` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkPackagePrMergeIn {
    /// The WBS `work_package` node whose PR is merged.
    pub work_package_id: Uuid,
    /// The PR number.
    pub pr_number: u64,
    /// The head SHA the caller reviewed; the merge is refused when the PR head moved.
    pub head_sha: String,
    /// The approved `work_package.pr_merge` gate id for this PR.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_id: Option<Uuid>,
}

/// `work_package.pr_merge` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct WorkPackagePrMergeOut {
    /// The WBS work-package node.
    pub work_package_id: String,
    /// The PR number.
    pub pr_number: u64,
    /// Whether the PR was enqueued on a merge queue (only for a PR based on `main`).
    pub queued: bool,
    /// Whether the PR was merged directly (every base below `main`, which has no merge queue).
    pub merged: bool,
    /// The merge commit SHA of a direct merge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merge_sha: Option<String>,
    /// `MERGED` after a direct merge, otherwise the merge-queue state GitHub returned.
    pub state: String,
    /// The merge-queue position, when reported.
    pub position: Option<u64>,
    /// The approving gate id.
    pub approval_id: String,
    /// Whether the PR's base has a merge queue: `false` for every base below `main`.
    pub merge_queue: bool,
    /// Always `false`: the gate is a person's, never automatic.
    pub automatic: bool,
}

/// Merge a work package's PR behind an approved human gate.
#[crate::action(
    name = "work_package.pr_merge",
    version = 1,
    kind = "internal",
    scopes = ["integrations:write"],
    idempotent = false,
    timeout_ms = 60000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn work_package_pr_merge(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: WorkPackagePrMergeIn,
) -> Result<WorkPackagePrMergeOut, ActionError> {
    let action = "work_package.pr_merge";
    let wp = resolve_work_package(&mut *tx, ctx.tenant, input.work_package_id, action).await?;
    let id = wp.node.id;
    let expected_base = format!("project/{}", wp.project_key);
    let expected_head = input.head_sha.trim();
    if expected_head.is_empty() {
        return Err(invalid(
            "head_sha",
            "required",
            "the expected PR head SHA must not be empty",
        ));
    }
    let target = merge_gate_target(&wp.node.id, input.pr_number);
    let gate_id = require_human_gate(
        &mut *tx,
        ctx.tenant,
        WORK_PACKAGE_MERGE_GATE,
        &target,
        input.approval_id,
        wp.node.created_at,
        ctx.actor_id,
        action,
    )
    .await?;
    let (repository_id, repo, github) = open_github(
        &mut *tx,
        ctx.tenant,
        wp.project.id,
        &ctx.sources.github_api_base,
        action,
    )
    .await?;
    let pull = github
        .get_pull(&repo, input.pr_number)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    if pull.state != "open" {
        return Err(conflict(
            "pr_not_open",
            format!(
                "{action}: PR #{} is {}, not open",
                input.pr_number, pull.state
            ),
        ));
    }
    if pull.base.ref_name != expected_base {
        return Err(unprocessable(
            "pr_number",
            "wrong_base",
            format!(
                "{action}: PR #{} targets {}, not {expected_base}",
                input.pr_number, pull.base.ref_name
            ),
        ));
    }
    let named = names_work_package(pull.body.as_deref(), &pull.labels, id);
    if !branch_identity(&pull.head.ref_name, &wp.project_key, id, named) {
        return Err(unprocessable(
            "pr_number",
            "branch_identity_mismatch",
            format!(
                "{action}: PR #{} head {} is not wp/{}-{}-<slug> for work package {id}",
                input.pr_number,
                pull.head.ref_name,
                wp.project_key,
                short_id(id)
            ),
        ));
    }
    require_full_id(
        "pr_number",
        pull.body.as_deref().unwrap_or_default(),
        wp.node.id,
        action,
    )?;
    if pull.head.sha != expected_head {
        return Err(conflict(
            "branch_head_mismatch",
            format!(
                "{action}: PR #{} head is {}, not the expected {expected_head}",
                input.pr_number, pull.head.sha
            ),
        ));
    }
    let required = required_checks_tx(&mut *tx, ctx.tenant, repository_id, action).await?;
    let landed = land_pull(
        &github,
        &repo,
        input.pr_number,
        &pull.base.ref_name,
        expected_head,
        &required,
        action,
    )
    .await?;
    let (queued, merge_sha, state, position) = match landed {
        Landed::Merged { merge_sha } => (false, Some(merge_sha), "MERGED".to_owned(), None),
        Landed::Queued(entry) => (true, None, entry.state, entry.position),
    };
    Ok(WorkPackagePrMergeOut {
        work_package_id: wp.node.id.to_string(),
        pr_number: input.pr_number,
        queued,
        merged: merge_sha.is_some(),
        merge_sha,
        state,
        position,
        approval_id: gate_id.to_string(),
        merge_queue: queued,
        automatic: false,
    })
}

/// How [`land_pull`] landed a pull request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Landed {
    /// Entered `main`'s merge queue.
    Queued(MergeQueueEntry),
    /// Merged directly into a base below `main`.
    Merged {
        /// The merge commit SHA.
        merge_sha: String,
    },
}

/// Land a pull request the way its base takes changes (ADR 0044, `branch_model.py:merge_policy`):
/// `main` has a merge queue, which validates the merged tree itself; every other base has none, so
/// the pull request is squash-merged directly, pinned to `expected_head`, once every `required`
/// check is green at that SHA. The caller owns the human gate.
pub async fn land_pull(
    github: &GitHub,
    repo: &RepoRef,
    number: u64,
    base: &str,
    expected_head: &str,
    required: &[String],
    action: &'static str,
) -> Result<Landed, ActionError> {
    if base == "main" {
        return github
            .enqueue_pull(repo, number, expected_head)
            .await
            .map(Landed::Queued)
            .map_err(|error| match error {
                GitHubError::Validation { status, body } => conflict(
                    "merge_queue_refused",
                    format!("{action}: GitHub refused the merge-queue entry ({status}): {body}"),
                ),
                other => crate::blog::github_failure(action, other),
            });
    }
    if required.is_empty() {
        return Err(conflict(
            "required_checks_not_configured",
            format!(
                "{action}: {} has no required checks in its dev.gate_set, so nothing proves PR #{number} green",
                repo.slug()
            ),
        ));
    }
    let runs = github
        .check_runs_for(repo, expected_head)
        .await
        .map_err(|error| crate::blog::github_failure(action, error))?;
    let verdict = required_checks_verdict(
        required,
        runs.iter().map(|run| {
            (
                run.name.as_str(),
                run.status.as_str(),
                run.conclusion.as_deref(),
            )
        }),
    );
    let (code, names) = match verdict {
        RequiredChecks::Green => {
            return github
                .merge_pull(repo, number, expected_head)
                .await
                .map(|merge_sha| Landed::Merged { merge_sha })
                .map_err(|error| match error {
                    GitHubError::Validation { status, body } => conflict(
                        "merge_refused",
                        format!("{action}: GitHub refused the merge ({status}): {body}"),
                    ),
                    other => crate::blog::github_failure(action, other),
                });
        }
        RequiredChecks::Red(names) => ("required_checks_red", names),
        RequiredChecks::Pending(names) => ("required_checks_pending", names),
        RequiredChecks::Missing(names) => ("required_checks_missing", names),
    };
    Err(conflict(
        code,
        format!(
            "{action}: PR #{number} is not green at {expected_head}: {}",
            names.join(", ")
        ),
    ))
}

// ── shared helpers ────────────────────────────────────────────────────────────────────────

/// The resolved work package: its WBS node and owning project.
struct WorkPackage {
    node: WbsRecord,
    project: Project,
    project_key: String,
}

/// The 8 characters that a branch name shows of a package id: its last 8. The first 8 are the time
/// of creation, which packages made together share. `scripts/ci/work_package_lineage.py:short_id` is
/// the same rule; both are tested on `scripts/ci/tests/fixtures/package-short-id.json`.
pub fn short_id(id: Uuid) -> String {
    let text = id.to_string();
    text[text.len() - 8..].to_owned()
}

/// The gate target binding one PR of one work package.
fn merge_gate_target(work_package_id: &Uuid, pr_number: u64) -> String {
    format!("wp:{work_package_id}#{pr_number}")
}

/// Resolve the WBS node (kind `work_package`), its project and the project key.
async fn resolve_work_package(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    action: &'static str,
) -> Result<WorkPackage, ActionError> {
    let node = store::spine::get_wbs_tx(&mut *conn, tenant, id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "read the work-package WBS node");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            unprocessable(
                "work_package_id",
                "unknown_work_package",
                format!("{action}: no WBS node {id} in this tenant"),
            )
        })?;
    if node.kind != "work_package" {
        return Err(unprocessable(
            "work_package_id",
            "not_work_package",
            format!(
                "{action}: WBS node {id} is kind {}, not work_package",
                node.kind
            ),
        ));
    }
    let project = store::project::get_project_tx(&mut *conn, tenant, node.project_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "read the work-package project");
            ActionError::internal()
        })?
        .ok_or_else(|| {
            unprocessable(
                "work_package_id",
                "unknown_project",
                format!("{action}: work package {id} belongs to a project not in this tenant"),
            )
        })?;
    let project_key = project.key.clone();
    Ok(WorkPackage {
        node,
        project,
        project_key,
    })
}

/// Whether `branch` is `wp/<project_key>-<wp8>-<slug>` for this work package. Branches from before
/// 2026-12-31 show the first 8 characters; that name counts only when the PR itself is `named`, that
/// is, carries the full id.
fn branch_identity(branch: &str, project_key: &str, id: Uuid, named: bool) -> bool {
    let slug_after = |shown: &str| branch.strip_prefix(&format!("wp/{project_key}-{shown}-"));
    let older = || slug_after(&id.to_string()[..8]).filter(|_| named);
    slug_after(&short_id(id))
        .or_else(older)
        .is_some_and(|slug| {
            !slug.is_empty()
                && !slug.starts_with('-')
                && slug
                    .chars()
                    .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
        })
}

/// The refusal for a PR body that lacks a delivery heading or a closing anchor/task reference.
fn body_gaps(
    body: &str,
    _id: Uuid,
    anchor_issue: u64,
    task_issues: &[u64],
) -> Result<(), (&'static str, String)> {
    let lower = body.to_ascii_lowercase();
    for heading in BODY_HEADINGS {
        if !lower.contains(heading) {
            return Err((
                "body_contract_incomplete",
                format!("the PR body lacks the `{}` section", &heading[3..]),
            ));
        }
    }
    if !closes_issue(&lower, anchor_issue) {
        return Err((
            "anchor_not_closed",
            format!("the PR body does not carry `Closes #{anchor_issue}` for the anchor issue"),
        ));
    }
    for task in task_issues {
        if !closes_issue(&lower, *task) {
            return Err((
                "anchor_not_closed",
                format!("the PR body does not carry `Closes #{task}` for task issue #{task}"),
            ));
        }
    }
    Ok(())
}

/// Whether the lower-cased body carries a `closes|fixes|resolves #<n>` line for `number`.
fn closes_issue(lower_body: &str, number: u64) -> bool {
    ["closes", "fixes", "resolves"].iter().any(|verb| {
        lower_body.contains(&format!("{verb} #{number}"))
            || lower_body.contains(&format!("{verb}: #{number}"))
    })
}

/// Whether a PR names this work package by its full id in its body.
fn names_work_package(body: Option<&str>, _labels: &[PullLabel], id: Uuid) -> bool {
    named_work_packages(body.unwrap_or_default()).contains(&id)
}

/// The refusal for a PR body that does not name its work package by the full id.
fn require_full_id(field: &str, body: &str, wp_id: Uuid, action: &str) -> Result<(), ActionError> {
    if named_work_packages(body).contains(&wp_id) {
        return Ok(());
    }
    Err(unprocessable(
        field,
        "work_package_id_missing",
        format!(
            "{action}: the PR body does not name `wp:{wp_id}`: alone in the `Work package` row \
             directly under `## Programme`, or in a `## Work packages` section that holds nothing \
             but tables"
        ),
    ))
}

/// Whether a listed open PR is the same-repository PR on `branch`.
fn same_repo_branch(pull: &PullSummary, repo: &RepoRef, branch: &str) -> bool {
    let head_ok = pull
        .head
        .label
        .split_once(':')
        .is_none_or(|(owner, _)| owner.eq_ignore_ascii_case(&repo.owner));
    let base_ok = pull.base.label.is_empty()
        || pull
            .base
            .label
            .split_once(':')
            .is_some_and(|(owner, _)| owner.eq_ignore_ascii_case(&repo.owner));
    pull.head.ref_name == branch && head_ok && base_ok
}

/// The sequencing gate (#4677), in force when the programme declares at least one live
/// (non-retired) tranche: every non-retired tranche is work-authorised automatically, so the
/// work package's project must be in a live tranche and its approved scope baseline must list
/// the work package, and every `needs` prerequisite must be `accepted`. A retired or undeclared
/// tranche is refused.
async fn sequencing_gaps(
    conn: &mut PgConnection,
    tenant: TenantId,
    wp: &WorkPackage,
    action: &'static str,
) -> Result<Vec<(&'static str, String)>, ActionError> {
    let Some(programme_id) = wp.project.programme_id else {
        return Ok(Vec::new());
    };
    let tranches = store::spine::list_tranches_tx(&mut *conn, tenant, programme_id, false)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "read the programme tranches");
            ActionError::internal()
        })?;
    let mut live: Vec<i32> = tranches
        .iter()
        .filter(|tranche| {
            matches!(
                tranche.state.as_str(),
                "planned" | "authorised" | "in_review" | "closed"
            )
        })
        .map(|tranche| tranche.number)
        .collect();
    live.sort_unstable();
    live.dedup();
    if live.is_empty() {
        return Ok(Vec::new());
    }
    let project_tranche =
        match store::spine::project_tranche_state_tx(&mut *conn, tenant, wp.project.id)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "read the project tranche state");
                ActionError::internal()
            })? {
            store::spine::ProjectTrancheState::Standalone => return Ok(Vec::new()),
            store::spine::ProjectTrancheState::Missing => None,
            store::spine::ProjectTrancheState::State { number, state } => matches!(
                state.as_str(),
                "planned" | "authorised" | "in_review" | "closed"
            )
            .then_some(number),
        };
    if !project_tranche.is_some_and(|number| live.contains(&number)) {
        return Ok(vec![(
            "sequencing_tranche",
            format!(
                "work package {} belongs to project {} in tranche {}, which is not a work-authorised live tranche ({})",
                wp.node.id,
                wp.project_key,
                project_tranche
                    .map(|n| n.to_string())
                    .unwrap_or_else(|| "unknown".to_owned()),
                live.iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )]);
    }
    let baseline =
        store::spine::latest_approved_baseline_tx(&mut *conn, tenant, wp.project.id, "scope")
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "read the project scope baseline");
                ActionError::internal()
            })?;
    // Mirror `accepted_scope_baseline`: approved, frozen, and approved by someone other than
    // the taker; anything else is not an accepted baseline.
    let accepted = baseline.filter(|baseline| {
        baseline.snapshot.get("frozen").and_then(Value::as_bool) == Some(true)
            && baseline.approved_by != Some(baseline.taken_by)
    });
    let Some(baseline) = accepted else {
        return Ok(vec![(
            "sequencing_baseline_missing",
            format!(
                "project {} has no accepted scope baseline (kind=scope, approved, frozen) for work package {}",
                wp.project_key, wp.node.id
            ),
        )]);
    };
    let node_id = wp.node.id.to_string();
    let listed = baseline
        .snapshot
        .get("wbs")
        .and_then(Value::as_array)
        .is_some_and(|rows| {
            rows.iter()
                .any(|row| row.get("id").and_then(Value::as_str) == Some(node_id.as_str()))
        });
    if !listed {
        return Ok(vec![(
            "sequencing_baseline_absent",
            format!(
                "work package {} is not in project {}'s approved scope baseline",
                wp.node.id, wp.project_key
            ),
        )]);
    }
    prerequisite_gaps(conn, tenant, wp, action).await
}

/// One gap per `needs` prerequisite of the work package that is absent or not `accepted`. The gap
/// names the prerequisite and, when the plan records it, the result that is waited for.
async fn prerequisite_gaps(
    conn: &mut PgConnection,
    tenant: TenantId,
    wp: &WorkPackage,
    action: &'static str,
) -> Result<Vec<(&'static str, String)>, ActionError> {
    let edges =
        store::work_package_lineage::list_wbs_dependencies_tx(&mut *conn, tenant, wp.node.id)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "read the work-package dependency edges");
                ActionError::internal()
            })?;
    // The listing carries both directions; only this node's own outgoing `needs` edges gate it. The
    // node's own list may repeat an edge to name the result that is used.
    let declared = edges
        .into_iter()
        .filter(|edge| edge.from_node == wp.node.id && edge.kind == "needs")
        .map(|edge| Need {
            target: edge.to_node.to_string(),
            result: None,
        })
        .chain(meta_needs(&wp.node.meta));
    let mut prerequisites: Vec<Need> = Vec::new();
    for need in declared {
        if need.target == wp.node.id.to_string() {
            continue;
        }
        match prerequisites
            .iter()
            .position(|known| known.target == need.target)
        {
            Some(index) if prerequisites[index].result.is_none() => {
                prerequisites[index].result = need.result;
            }
            Some(_) => {}
            None => prerequisites.push(need),
        }
    }
    let mut gaps = Vec::new();
    for Need {
        target: prerequisite,
        result,
    } in prerequisites
    {
        let used = result
            .map(|result| format!("; its result {result:?} is used"))
            .unwrap_or_default();
        let node = match Uuid::parse_str(&prerequisite) {
            Ok(id) => store::spine::get_wbs_tx(&mut *conn, tenant, id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, action, "read a prerequisite work package");
                    ActionError::internal()
                })?,
            Err(_) => None,
        };
        match node {
            None => gaps.push((
                "sequencing_prerequisite_missing",
                format!(
                    "`needs` prerequisite work package {prerequisite} for {} is absent from the WBS record{used}",
                    wp.node.id
                ),
            )),
            Some(node) if node.status != "accepted" => gaps.push((
                "sequencing_prerequisite_not_accepted",
                format!(
                    "`needs` prerequisite work package {prerequisite} ({}) for {} is {}, not accepted{used}",
                    node.title, wp.node.id, node.status
                ),
            )),
            Some(_) => {}
        }
    }
    Ok(gaps)
}

/// One prerequisite of a work package.
struct Need {
    /// The prerequisite node, as the plan names it.
    target: String,
    /// The result of the prerequisite that the package uses, when the plan names it.
    result: Option<String>,
}

/// The `needs` prerequisites a node's `meta` declares, as `wp_needs_edges` of the pure rule reads them:
/// a bare string counts only under `needs`; an object counts when its `kind` (or, without one, the
/// list's own name) is `needs`. An object names the result that is used in `result`.
fn meta_needs(meta: &Value) -> Vec<Need> {
    let mut needs = Vec::new();
    for field in ["needs", "depends_on"] {
        let Some(items) = meta.get(field).and_then(Value::as_array) else {
            continue;
        };
        for item in items {
            let target = match item {
                Value::String(target) if field == "needs" => Some(target.as_str()),
                Value::Object(edge) => {
                    let kind = edge
                        .get("kind")
                        .and_then(Value::as_str)
                        .filter(|kind| !kind.is_empty())
                        .unwrap_or(field);
                    kind.trim()
                        .eq_ignore_ascii_case("needs")
                        .then(|| {
                            ["to", "project", "prerequisite", "id"]
                                .iter()
                                .filter_map(|key| edge.get(*key).and_then(Value::as_str))
                                .find(|target| !target.is_empty())
                        })
                        .flatten()
                }
                _ => None,
            };
            if let Some(target) = target.map(str::trim).filter(|target| !target.is_empty()) {
                needs.push(Need {
                    target: target.to_owned(),
                    result: item
                        .get("result")
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|result| !result.is_empty())
                        .map(str::to_owned),
                });
            }
        }
    }
    needs
}

/// The project's repository id and reference, and the GitHub transport under its credential.
async fn open_github(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    api_base: &str,
    action: &'static str,
) -> Result<(Uuid, RepoRef, GitHub), ActionError> {
    let binding = store::repository::resolve_repository_binding_tx(
        &mut *conn,
        tenant,
        Some(project_id),
        None,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, action, "resolve the project repository binding");
        ActionError::new(
            422,
            "publish_not_configured",
            format!("{action}: the project has no usable repository binding: {error}"),
        )
    })?
    .ok_or_else(|| {
        ActionError::new(
            422,
            "publish_not_configured",
            format!("{action}: no repository is linked to the project"),
        )
    })?;
    let secret_id = binding.repository.credential_secret_id.ok_or_else(|| {
        ActionError::new(
            422,
            "publish_not_configured",
            format!("{action}: the repository has no credential secret"),
        )
    })?;
    let repo = RepoRef::parse(&binding.repository.url).ok_or_else(|| {
        ActionError::new(
            422,
            "publish_not_configured",
            format!("{action}: the repository URL is not a GitHub repository"),
        )
    })?;
    let token = store::secret::open_tx(&mut *conn, tenant, secret_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action, "open the repository credential");
            ActionError::new(
                503,
                "publish_credential_unavailable",
                "the repository credential cannot be opened",
            )
        })?;
    let token = String::from_utf8(token).map_err(|_| {
        ActionError::new(
            422,
            "publish_not_configured",
            "the repository credential is not a UTF-8 token",
        )
    })?;
    let github = GitHub::with_credential(
        token.trim(),
        api_base,
        binding.repository.installation_ref.as_deref(),
    )
    .map_err(|error| crate::blog::github_failure(action, error))?;
    Ok((binding.repository.id, repo, github))
}

/// Require an approved human gate for `target`, decided by a person other than the requester and
/// the caller (the same rule as `content.page_merge`, so the two merge callers cannot drift).
#[allow(clippy::too_many_arguments)]
async fn require_human_gate(
    conn: &mut PgConnection,
    tenant: TenantId,
    gate: &str,
    target: &str,
    approval_id: Option<Uuid>,
    not_before: DateTime<Utc>,
    caller: Uuid,
    action: &'static str,
) -> Result<Uuid, ActionError> {
    let Some(id) = approval_id else {
        return Err(ActionError::new(
            403,
            "approval_required",
            format!(
                "{action} is human-gated: an approved `{gate}` approval for `{target}` must be named in `approval_id`"
            ),
        ));
    };
    let state =
        store::approval::approved_target_state_tx(&mut *conn, tenant, gate, target, not_before)
            .await
            .map_err(|error| {
                tracing::error!(%error, action, "read the merge gate");
                ActionError::internal()
            })?;
    let Some(state) = state else {
        return Err(ActionError::new(
            403,
            "approval_not_approved",
            format!(
                "{action}: approval {id} is not a current approved `{gate}` gate for `{target}`; a stale, pending or absent gate authorises nothing"
            ),
        ));
    };
    if state.id != id {
        return Err(ActionError::new(
            403,
            "approval_not_current",
            format!(
                "approval {id} is not the current approved `{gate}` gate for `{target}` (current is {})",
                state.id
            ),
        ));
    }
    let approvers = human_approvers_tx(&mut *conn, tenant, id, action).await?;
    if approvers.is_empty() {
        return Err(ActionError::new(
            403,
            "approval_not_human",
            format!("approval {id} has no human approving decision; a person must decide {action}"),
        ));
    }
    let self_approved = approvers
        .iter()
        .any(|approver| Some(*approver) == state.requested_by || *approver == caller);
    if self_approved {
        return Err(conflict(
            "self_approved",
            format!(
                "{action}: approval {id} was approved by its requester or the caller; a distinct reviewer must decide the gate"
            ),
        ));
    }
    Ok(id)
}
