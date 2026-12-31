#![forbid(unsafe_code)]
//! The GitHub toolkit behind the coding service's typed gateway (`POST /api/github`).
//!
//! The conveyor never talks to GitHub directly and never sees a GitHub App credential. Every
//! operation here is one of the coding gateway's 37 closed `GithubOp` variants, forwarded as the
//! request body to the static path `/api/github` on the `coding` destination. The gateway owns
//! the installation credential, the repository allowlists, the public-repository refusal and the
//! default-branch guard; this module only declares the typed request contract and the effect.
//!
//! **One action, one operation.** `HandlerRef::External` has no body templating, so the gateway's
//! closed `op` member travels in the input — but the input schema pins it to a single `const`
//! value per action. A read action can therefore never smuggle a write operation past its
//! `integrations.read` scope or a read binding ceiling. The shared request envelope mirrors the
//! gateway's `GithubRequest` field for field (`deny_unknown_fields` at both ends); the
//! operation-specific required fields are closed here as well and re-validated by the gateway.
//!
//! **Effects.** The gateway's read operations are `Effect::Read`; every mutation — ordinary and
//! elevated alike — is `Effect::Write`. External handlers cannot be `Effect::Destructive`:
//! `invoke_external` runs outside the engine's destructive approval-gate transaction.
//!
//! **No shell, URL or credential.** No input names a host, URL, command, argv or token; the
//! destination is the `coding` service alias (`CONVEYOR_EXTERNAL_CODING_URL`) and the tenant
//! header is the engine's own. Nothing here spawns a process or speaks HTTP directly.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Arc;

use schemars::JsonSchema;
use serde_json::{Value, json};

use crate::registry::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, AgentTier, Confirm, Effect, HandlerRef, Schema, SchemaRef,
    Scope, Tenancy,
};

/// Every gateway read carries the integrations read scope.
const READ: &[Scope] = &[Scope::IntegrationsRead];

/// Every gateway mutation carries the integrations write scope.
const WRITE: &[Scope] = &[Scope::IntegrationsWrite];

/// The destination service alias: `CONVEYOR_EXTERNAL_CODING_URL`.
const SERVICE: &str = "coding";

/// The coding gateway's one static route.
const PATH: &str = "/api/github";

const READ_TIMEOUT_MS: u32 = 30_000;
const WRITE_TIMEOUT_MS: u32 = 60_000;
const LOG_TIMEOUT_MS: u32 = 90_000;
const COMMIT_TIMEOUT_MS: u32 = 120_000;

/// The gateway's single closed issue/PR/milestone state filter.
#[derive(Debug, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum GithubStateIn {
    /// Open items.
    Open,
    /// Closed items.
    Closed,
    /// Every state (list operations only).
    All,
}

/// The review action a `pulls_review` request submits.
#[derive(Debug, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum GithubReviewEventIn {
    /// Approve the pull request.
    Approve,
    /// Request changes.
    RequestChanges,
    /// Leave a review comment without approving or blocking.
    Comment,
}

/// How a merged pull request lands on the base branch.
#[derive(Debug, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum GithubMergeMethodIn {
    /// Create a merge commit.
    Merge,
    /// Squash into one commit.
    Squash,
    /// Rebase and merge.
    Rebase,
}

/// Encoding of one file change's `content` field.
#[derive(Debug, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum GithubFileEncodingIn {
    /// UTF-8 text (the default).
    #[default]
    Utf8,
    /// Base64-encoded bytes.
    Base64,
}

/// One file change in a `commits_create_file_changes` batch.
#[derive(JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct GithubFileChangeIn {
    /// Repository-relative path of the file.
    path: String,
    /// File content (empty for a deletion or an empty file).
    #[serde(default)]
    content: String,
    /// How `content` is encoded.
    #[serde(default)]
    encoding: GithubFileEncodingIn,
    /// Delete the path instead of writing it.
    #[serde(default)]
    delete: bool,
}

/// The closed body of the coding gateway's `POST /api/github`.
///
/// Mirrors `coding/src/github_gateway.rs:GithubRequest` field for field. `op` is replaced by a
/// one-value `const` in each action's schema, so this declaration keeps the full vocabulary while
/// every published action pins its own operation.
#[derive(JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct GithubRequestIn {
    /// The closed gateway operation; each action pins this to its own op.
    op: String,
    /// Target repository, `owner/name` on github.com.
    repo: String,
    /// Issue number for issue operations.
    #[serde(default)]
    issue_number: Option<u32>,
    /// Pull request number for pull request operations.
    #[serde(default)]
    pull_number: Option<u32>,
    /// Milestone number for assignment or list filtering.
    #[serde(default)]
    milestone_number: Option<u32>,
    /// Actions workflow run id.
    #[serde(default)]
    run_id: Option<u64>,
    /// Actions workflow id or filename.
    #[serde(default)]
    workflow_id: Option<String>,
    /// Title for an issue, pull request or milestone.
    #[serde(default)]
    title: Option<String>,
    /// Body text for an issue, pull request, comment, review or closing comment.
    #[serde(default)]
    body: Option<String>,
    /// Milestone description.
    #[serde(default)]
    description: Option<String>,
    /// Milestone due date (ISO-8601).
    #[serde(default)]
    due_on: Option<String>,
    /// Commit message for `commits_create_file_changes`.
    #[serde(default)]
    message: Option<String>,
    /// Merge commit title.
    #[serde(default)]
    commit_title: Option<String>,
    /// Merge commit message.
    #[serde(default)]
    commit_message: Option<String>,
    /// State filter or new state.
    #[serde(default)]
    state: Option<GithubStateIn>,
    /// Label names to attach, set or remove.
    #[serde(default)]
    labels: Option<Vec<String>>,
    /// Assignee logins to attach, set or remove.
    #[serde(default)]
    assignees: Option<Vec<String>>,
    /// Single assignee filter for `issues_list`.
    #[serde(default)]
    assignee: Option<String>,
    /// Clear the issue milestone (`milestone: null`).
    #[serde(default)]
    clear_milestone: Option<bool>,
    /// Branch name for branch and commit operations.
    #[serde(default)]
    branch: Option<String>,
    /// Base ref for pull requests, compare and branch creation.
    #[serde(default)]
    base: Option<String>,
    /// Head ref for pull requests and compare.
    #[serde(default)]
    head: Option<String>,
    /// Commit sha or ref.
    #[serde(default)]
    sha: Option<String>,
    /// Ref for workflow dispatch.
    #[serde(default, rename = "ref")]
    git_ref: Option<String>,
    /// Commit sha filter for `actions_runs_list`.
    #[serde(default)]
    head_sha: Option<String>,
    /// One-based page number.
    #[serde(default)]
    page: Option<u32>,
    /// Page size (1..=100).
    #[serde(default)]
    per_page: Option<u32>,
    /// Actions run status filter.
    #[serde(default)]
    status: Option<String>,
    /// Actions run event filter.
    #[serde(default)]
    event: Option<String>,
    /// Open a draft pull request.
    #[serde(default)]
    draft: Option<bool>,
    /// Review action for `pulls_review`.
    #[serde(default)]
    review_event: Option<GithubReviewEventIn>,
    /// Merge method for `pulls_merge`.
    #[serde(default)]
    merge_method: Option<GithubMergeMethodIn>,
    /// Minimum successful check count for `pulls_checks`.
    #[serde(default)]
    expected_checks: Option<u32>,
    /// Check names that must each have a successful latest run for `pulls_checks`.
    #[serde(default)]
    required_checks: Option<Vec<String>>,
    /// File changes for `commits_create_file_changes`.
    #[serde(default)]
    changes: Option<Vec<GithubFileChangeIn>>,
    /// Head the branch must still have for `commits_create_file_changes`; `409` when it moved.
    #[serde(default)]
    expected_head_sha: Option<String>,
    /// Workflow dispatch inputs.
    #[serde(default)]
    inputs: Option<BTreeMap<String, String>>,
    /// Enable debug logging on a workflow rerun.
    #[serde(default)]
    enable_debug_logging: Option<bool>,
}

/// The fields each operation requires beyond the fixed `op` and the repository.
fn required_fields(op: &str) -> &'static [&'static str] {
    match op {
        "issues_create" | "issues_milestones_create" => &["title"],
        "issues_get" | "issues_update" | "issues_close" => &["issue_number"],
        "issues_comment" => &["issue_number", "body"],
        "issues_labels_add" | "issues_labels_remove" => &["issue_number", "labels"],
        "issues_assignees_add" | "issues_assignees_remove" => &["issue_number", "assignees"],
        "issues_list"
        | "issues_milestones_list"
        | "branches_list"
        | "pulls_list"
        | "actions_runs_list"
        | "workflows_list" => &[],
        "branches_get" | "branches_create" | "branches_delete" => &["branch"],
        "commits_get" => &["sha"],
        "commits_compare" => &["base", "head"],
        "commits_create_file_changes" => &["branch", "message", "changes"],
        "pulls_create" => &["title", "head"],
        "pulls_get" | "pulls_list_files" | "pulls_update" | "pulls_checks" | "pulls_merge" => {
            &["pull_number"]
        }
        "pulls_review" => &["pull_number", "review_event"],
        "pulls_comment" => &["pull_number", "body"],
        "actions_runs_get" | "actions_runs_logs" | "actions_runs_rerun" | "actions_runs_cancel" => {
            &["run_id"]
        }
        "workflows_dispatch" => &["workflow_id", "ref"],
        "workflows_enable" | "workflows_disable" => &["workflow_id"],
        _ => &[],
    }
}

/// Build the closed request schema for one action with its `op` pinned to a single value.
fn github_request_schema(op: &str) -> Value {
    let mut schema = serde_json::to_value(schemars::schema_for!(GithubRequestIn))
        .expect("the GitHub request schema serialises");
    let object = schema
        .as_object_mut()
        .expect("the GitHub request schema is an object");
    object.insert("additionalProperties".to_owned(), Value::Bool(false));
    if let Some(properties) = object.get_mut("properties").and_then(Value::as_object_mut) {
        properties.insert(
            "op".to_owned(),
            json!({
                "type": "string",
                "const": op,
                "description": format!("The closed GitHub gateway operation; fixed to {op:?} for this action."),
            }),
        );
    }
    let mut required: Vec<String> = object
        .get("required")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    for field in ["op", "repo"]
        .into_iter()
        .chain(required_fields(op).iter().copied())
    {
        if !required.iter().any(|existing| existing.as_str() == field) {
            required.push(field.to_owned());
        }
    }
    required.sort();
    required.dedup();
    object.insert("required".to_owned(), json!(required));
    schema
}

/// The gateway's response document, passed through unchanged.
fn passthrough_output() -> Schema {
    schemars::json_schema!({})
}

/// Build one gateway action. `op` is the action's own name suffix, and the schema pins it.
fn action(
    name: &'static str,
    timeout_ms: u32,
    effect: Effect,
    scopes: &'static [Scope],
    idempotent: bool,
) -> ActionSpec {
    let op = name
        .strip_prefix("github.")
        .expect("a github action carries the github. prefix");
    ActionSpec {
        name: Cow::Borrowed(name),
        version: 1,
        kind: ActionKind::External,
        input: SchemaRef::Imported(Arc::new(github_request_schema(op))),
        output: SchemaRef::Compiled(passthrough_output),
        scopes: Cow::Borrowed(scopes),
        idempotent,
        timeout_ms,
        effect,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints {
            tier: AgentTier::None,
            proposal_required: false,
        },
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        handler: HandlerRef::External {
            service: Cow::Borrowed(SERVICE),
            method: Cow::Borrowed("POST"),
            path: Cow::Borrowed(PATH),
            auth: None,
            auth_optional: false,
            upload: None,
        },
    }
}

fn issues_create() -> ActionSpec {
    action(
        "github.issues_create",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(issues_create) }

fn issues_get() -> ActionSpec {
    action(
        "github.issues_get",
        READ_TIMEOUT_MS,
        Effect::Read,
        READ,
        true,
    )
}
inventory::submit! { ActionRegistration::new(issues_get) }

fn issues_list() -> ActionSpec {
    action(
        "github.issues_list",
        READ_TIMEOUT_MS,
        Effect::Read,
        READ,
        true,
    )
}
inventory::submit! { ActionRegistration::new(issues_list) }

fn issues_update() -> ActionSpec {
    action(
        "github.issues_update",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(issues_update) }

fn issues_comment() -> ActionSpec {
    action(
        "github.issues_comment",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(issues_comment) }

fn issues_close() -> ActionSpec {
    action(
        "github.issues_close",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(issues_close) }

fn issues_labels_add() -> ActionSpec {
    action(
        "github.issues_labels_add",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(issues_labels_add) }

fn issues_labels_remove() -> ActionSpec {
    action(
        "github.issues_labels_remove",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(issues_labels_remove) }

fn issues_assignees_add() -> ActionSpec {
    action(
        "github.issues_assignees_add",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(issues_assignees_add) }

fn issues_assignees_remove() -> ActionSpec {
    action(
        "github.issues_assignees_remove",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(issues_assignees_remove) }

fn issues_milestones_list() -> ActionSpec {
    action(
        "github.issues_milestones_list",
        READ_TIMEOUT_MS,
        Effect::Read,
        READ,
        true,
    )
}
inventory::submit! { ActionRegistration::new(issues_milestones_list) }

fn issues_milestones_create() -> ActionSpec {
    action(
        "github.issues_milestones_create",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(issues_milestones_create) }

fn branches_list() -> ActionSpec {
    action(
        "github.branches_list",
        READ_TIMEOUT_MS,
        Effect::Read,
        READ,
        true,
    )
}
inventory::submit! { ActionRegistration::new(branches_list) }

fn branches_get() -> ActionSpec {
    action(
        "github.branches_get",
        READ_TIMEOUT_MS,
        Effect::Read,
        READ,
        true,
    )
}
inventory::submit! { ActionRegistration::new(branches_get) }

fn branches_create() -> ActionSpec {
    action(
        "github.branches_create",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(branches_create) }

fn branches_delete() -> ActionSpec {
    action(
        "github.branches_delete",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(branches_delete) }

fn commits_get() -> ActionSpec {
    action(
        "github.commits_get",
        READ_TIMEOUT_MS,
        Effect::Read,
        READ,
        true,
    )
}
inventory::submit! { ActionRegistration::new(commits_get) }

fn commits_compare() -> ActionSpec {
    action(
        "github.commits_compare",
        READ_TIMEOUT_MS,
        Effect::Read,
        READ,
        true,
    )
}
inventory::submit! { ActionRegistration::new(commits_compare) }

fn commits_create_file_changes() -> ActionSpec {
    action(
        "github.commits_create_file_changes",
        COMMIT_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(commits_create_file_changes) }

fn pulls_create() -> ActionSpec {
    action(
        "github.pulls_create",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(pulls_create) }

fn pulls_get() -> ActionSpec {
    action(
        "github.pulls_get",
        READ_TIMEOUT_MS,
        Effect::Read,
        READ,
        true,
    )
}
inventory::submit! { ActionRegistration::new(pulls_get) }

fn pulls_list() -> ActionSpec {
    action(
        "github.pulls_list",
        READ_TIMEOUT_MS,
        Effect::Read,
        READ,
        true,
    )
}
inventory::submit! { ActionRegistration::new(pulls_list) }

fn pulls_list_files() -> ActionSpec {
    action(
        "github.pulls_list_files",
        READ_TIMEOUT_MS,
        Effect::Read,
        READ,
        true,
    )
}
inventory::submit! { ActionRegistration::new(pulls_list_files) }

fn pulls_update() -> ActionSpec {
    action(
        "github.pulls_update",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(pulls_update) }

fn pulls_review() -> ActionSpec {
    action(
        "github.pulls_review",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(pulls_review) }

fn pulls_comment() -> ActionSpec {
    action(
        "github.pulls_comment",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(pulls_comment) }

fn pulls_checks() -> ActionSpec {
    action(
        "github.pulls_checks",
        READ_TIMEOUT_MS,
        Effect::Read,
        READ,
        true,
    )
}
inventory::submit! { ActionRegistration::new(pulls_checks) }

fn pulls_merge() -> ActionSpec {
    action(
        "github.pulls_merge",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(pulls_merge) }

fn actions_runs_list() -> ActionSpec {
    action(
        "github.actions_runs_list",
        READ_TIMEOUT_MS,
        Effect::Read,
        READ,
        true,
    )
}
inventory::submit! { ActionRegistration::new(actions_runs_list) }

fn actions_runs_get() -> ActionSpec {
    action(
        "github.actions_runs_get",
        READ_TIMEOUT_MS,
        Effect::Read,
        READ,
        true,
    )
}
inventory::submit! { ActionRegistration::new(actions_runs_get) }

fn actions_runs_logs() -> ActionSpec {
    action(
        "github.actions_runs_logs",
        LOG_TIMEOUT_MS,
        Effect::Read,
        READ,
        true,
    )
}
inventory::submit! { ActionRegistration::new(actions_runs_logs) }

fn actions_runs_rerun() -> ActionSpec {
    action(
        "github.actions_runs_rerun",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(actions_runs_rerun) }

fn actions_runs_cancel() -> ActionSpec {
    action(
        "github.actions_runs_cancel",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(actions_runs_cancel) }

fn workflows_list() -> ActionSpec {
    action(
        "github.workflows_list",
        READ_TIMEOUT_MS,
        Effect::Read,
        READ,
        true,
    )
}
inventory::submit! { ActionRegistration::new(workflows_list) }

fn workflows_dispatch() -> ActionSpec {
    action(
        "github.workflows_dispatch",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(workflows_dispatch) }

fn workflows_enable() -> ActionSpec {
    action(
        "github.workflows_enable",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(workflows_enable) }

fn workflows_disable() -> ActionSpec {
    action(
        "github.workflows_disable",
        WRITE_TIMEOUT_MS,
        Effect::Write,
        WRITE,
        false,
    )
}
inventory::submit! { ActionRegistration::new(workflows_disable) }
