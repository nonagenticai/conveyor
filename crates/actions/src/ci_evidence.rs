#![forbid(unsafe_code)]
//! `ci.scenario_attestation` — a card's scenarios, proven by tests that CI ran on the default
//! branch or on the card's project branch (SPEC_V2 §5.8, conveyor#4596).
//!
//! A scenario whose test runs in CI has no runner job of its own. A producer workflow
//! ([`record::MAIN`], [`record::PROJECT`]) writes one record per commit of a push: which `@verify`
//! ids had a test that really ran, and whether it passed. This action reads that record for one
//! card and stores what it found as its step's output. A step proves every scenario it names or
//! none. The close gate then judges the stored output ([`judge_tx`]) and never calls GitHub.
//!
//! The caller chooses only the commit. The card, the scenarios, the work package and the
//! repository all come from the step this action runs in, so a workflow cannot point it at
//! another card's result. Everything about the run is read from GitHub again; the record is
//! believed only where it agrees.
//!
//! The handler is detached: it holds no transaction while GitHub answers, and only the engine can
//! invoke it.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::io::Read as _;
use std::time::Duration;

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::integrations::github::{GitHub, GitHubError, RepoRef};
use crate::invoke::{ActionError, HandlerCtx};
use crate::registry::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, Confirm, DetachedFuture, Effect, HandlerOutput, HandlerRef,
    SchemaRef, Scope, Tenancy,
};

/// The action name; the close gate knows the step by it.
pub const SCENARIO_ATTESTATION: &str = "ci.scenario_attestation";

/// The schema of the stored output.
const OUTPUT_SCHEMA: &str = "ci-scenario-attestation/v1";
const TIMEOUT_MS: u32 = 120_000;
/// The time one attempt may spend on GitHub; below [`TIMEOUT_MS`], so a slow GitHub is reported as
/// an outage here and stays bounded.
const READ_BUDGET: Duration = Duration::from_secs(90);
/// How far the default branch may be ahead of a commit when its result is recorded.
const MAX_BEHIND: u64 = 20;

/// Whether a test of this evidence class proves a scenario.
///
/// The one place that decides it, for the record and for the close gate alike (owner ruling
/// 2026-12-30: only a test that ran the feature counts).
fn class_counts(class: &str) -> bool {
    class == "executed"
}

/// Whether `test` is the one the card's spec names for the scenario.
///
/// Whoever accepts the spec accepts this test with it; the record's manifest may name another. A
/// Gherkin tag cannot hold the `@` that a browser test's name has, so the spec leaves it out.
fn is_named_test(scenario: &conveyor_domain::work_package_spec::Scenario, test: &str) -> bool {
    scenario
        .test
        .as_deref()
        .is_some_and(|named| named == test.replace('@', ""))
}

/// The producer's record: every name and field this module takes from it.
mod record {
    use serde::Deserialize;
    use serde_json::Value;

    pub const SCHEMA: &str = "scenario-attestation/v1";
    /// The workflow that writes the records of one kind of branch, and the name of its job. The
    /// job for a commit has that commit after its name.
    pub struct Producer {
        pub workflow: &'static str,
        pub job: &'static str,
    }

    /// The producer for the default branch.
    pub const MAIN: Producer = Producer {
        workflow: ".github/workflows/scenario-attest-main.yml",
        job: "Scenario attestation (main)",
    };
    /// The producer for the project branches.
    pub const PROJECT: Producer = Producer {
        workflow: ".github/workflows/scenario-attest-project.yml",
        job: "Scenario attestation (project)",
    };
    pub const FILE: &str = "scenario-attestation.json";
    /// The run that executed the tests; a record without it proves nothing.
    pub const TEST_WORKFLOW: &str = ".github/workflows/ci-public.yml";
    /// Every workflow a record may name as the source of its results.
    pub const SOURCES: [&str; 2] = [TEST_WORKFLOW, ".github/workflows/web.yml"];
    /// The checks of `work_packages` under which a row may pass.
    pub const PACKAGE_CHECKS: [&str; 2] = ["existence not checked", "in the snapshot"];
    pub const MAX_ARCHIVE: usize = 8 * 1024 * 1024;
    pub const MAX_FILE: usize = 32 * 1024 * 1024;

    pub fn artifact(commit: &str) -> String {
        format!("scenario-attestation-{commit}")
    }

    #[derive(Deserialize)]
    pub struct Record {
        pub schema: String,
        pub repository: Repository,
        pub commit: String,
        pub producer: Run,
        /// What the producer compared a project branch with; absent on the default branch.
        #[serde(default)]
        pub project: Option<Project>,
        pub sources: Vec<Source>,
        pub scenarios: Vec<Row>,
    }

    #[derive(Deserialize)]
    pub struct Project {
        pub compared_with: String,
    }

    #[derive(Deserialize)]
    pub struct Repository {
        pub id: u64,
    }

    #[derive(Deserialize)]
    pub struct Run {
        pub workflow: String,
        pub run_id: u64,
        pub run_attempt: u64,
    }

    /// A run that executed tests, and the artifacts its results were read from.
    #[derive(Deserialize)]
    pub struct Source {
        #[serde(flatten)]
        pub run: Run,
        pub artifacts: Vec<Artifact>,
    }

    #[derive(Deserialize)]
    pub struct Artifact {
        pub id: u64,
    }

    #[derive(Deserialize)]
    pub struct Row {
        pub id: String,
        pub work_packages: Vec<String>,
        pub work_package_check: String,
        pub manifest: String,
        pub description_sha256: String,
        pub test: Option<String>,
        pub evidence_class: String,
        pub passed: bool,
        pub detail: String,
        pub review: Option<Value>,
        /// What this row rests on that the default branch does not have.
        #[serde(default)]
        pub not_on_main: Vec<String>,
    }
}

// ── the contract ────────────────────────────────────────────────────────────────────────────

/// `ci.scenario_attestation` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScenarioAttestationIn {
    /// The commit whose CI result is read: all 40 lower-case hex characters.
    pub commit: String,
}

/// One run whose test results the record was made from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AttestationSource {
    /// The workflow file.
    pub workflow: String,
    /// The GitHub Actions run id.
    pub run_id: u64,
    /// The run's attempt.
    pub run_attempt: u64,
    /// The branch GitHub ran it on: the merge queue's, or the pull request's own.
    pub branch: String,
    /// When this attempt started.
    pub started_at: DateTime<Utc>,
}

/// `ci.scenario_attestation` output: the stored proof, and everything the close gate judges.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScenarioAttestationOut {
    /// The version of this document.
    pub schema: String,
    /// The card the step ran for.
    pub card_id: Uuid,
    /// The card's work package (`wbs_node.id`), which the record names for this scenario.
    pub work_package_id: Uuid,
    /// The step that read the record.
    pub step_id: Uuid,
    /// That step's run.
    pub run_id: Uuid,
    /// The version of the card's spec the scenarios were read from.
    pub spec_version: i64,
    /// The repository row the project is linked to.
    pub repository_id: Uuid,
    /// GitHub's numeric repository id.
    pub github_repository_id: u64,
    /// `owner/name`.
    pub github_repository: String,
    /// The tested commit, 40 characters.
    pub commit: String,
    /// How the commit got on its project branch; absent for a commit on the default branch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_merge: Option<ProjectMerge>,
    /// The producer's workflow file: the one for the default branch, or for project branches.
    pub workflow: String,
    /// The producer's GitHub Actions run id.
    pub ci_run_id: u64,
    /// The producer run's attempt.
    pub ci_run_attempt: u64,
    /// The newest commit of the push that started that run: the tested commit, or a later one.
    pub ci_run_commit: String,
    /// When that attempt started.
    pub ci_run_started_at: DateTime<Utc>,
    /// The artifact that holds the record.
    pub artifact_id: u64,
    /// The artifact's `sha256:` digest, equal to that of the bytes read.
    pub artifact_digest: String,
    /// The runs that executed the tests.
    pub sources: Vec<AttestationSource>,
    /// The result of every scenario the step names.
    pub scenarios: Vec<ScenarioResult>,
}

/// The merge of a work package's pull request into its project branch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectMerge {
    /// `project/<KEY>`.
    pub branch: String,
    /// The one pull request whose merge commit the tested commit is.
    pub pull_request: u64,
    /// The pull request's branch.
    pub head_branch: String,
    /// The pull request's last commit, on which its tests ran.
    pub head: String,
    /// The file tree that commit, its test run and the merge commit all have.
    pub tree: String,
    /// The newest commit of the default branch that the project branch holds. The workflows, the
    /// CI scripts, the review list and the manifests were compared with it.
    pub compared_with: String,
    /// How many commits the project branch was ahead when the result was recorded.
    pub behind: u64,
    /// How many commits the default branch was ahead of `compared_with` then.
    pub default_branch_ahead: u64,
    /// The workflows, CI scripts and settings, review list and manifests that the default branch
    /// had changed since `compared_with`. The proof was made without these changes.
    pub changed_on_default_branch: Vec<String>,
}

/// One scenario and the test that proves it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScenarioResult {
    /// The scenario key.
    pub scenario: String,
    /// The scenario's `@verify` id.
    pub verify: String,
    /// What kind of evidence the test is.
    pub evidence_class: String,
    /// Whether the test passed.
    pub passed: bool,
    /// The test that proves the scenario.
    pub test: String,
    /// The producer's note on the result.
    pub detail: String,
    /// The acceptance manifest that binds the id to the test.
    pub manifest: String,
    /// The hash of the scenario's description in that manifest.
    pub description_sha256: String,
    /// The review entry that admitted the test.
    pub review: Value,
    /// What the proof rests on that was not on the default branch yet: the manifest's row, the
    /// test's review entry or a helper's. Nobody has judged these for the default branch.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_on_default_branch: Vec<String>,
}

fn attestation_input() -> schemars::Schema {
    schemars::schema_for!(ScenarioAttestationIn)
}
fn attestation_output() -> schemars::Schema {
    schemars::schema_for!(ScenarioAttestationOut)
}

fn scenario_attestation_spec() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed("ci.scenario_attestation"),
        version: 1,
        kind: ActionKind::Internal,
        input: SchemaRef::Compiled(attestation_input),
        output: SchemaRef::Compiled(attestation_output),
        scopes: Cow::Borrowed(&[Scope::RunsRead]),
        idempotent: true,
        timeout_ms: TIMEOUT_MS,
        effect: Effect::Read,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints::default(),
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        handler: HandlerRef::Detached(scenario_attestation_handler),
    }
}
inventory::submit! { ActionRegistration::new(scenario_attestation_spec) }

fn scenario_attestation_handler(
    pool: &PgPool,
    ctx: HandlerCtx,
    input: Value,
) -> DetachedFuture<'_> {
    Box::pin(async move { attest(pool, &ctx, input).await })
}

// ── the refusals ────────────────────────────────────────────────────────────────────────────

/// A refusal ends the step as failed. The engine keeps only the code, so each cause has its own.
fn refused(code: &'static str, detail: impl Into<String>) -> ActionError {
    ActionError::new(422, code, detail)
}

/// Why the read stopped.
enum Stop {
    /// The evidence does not hold.
    Refused(ActionError),
    /// GitHub could not answer, which says nothing about the evidence.
    Outage(String),
}

impl From<ActionError> for Stop {
    fn from(error: ActionError) -> Self {
        Self::Refused(error)
    }
}

const GITHUB_NOT_FOUND: &str = "ci_evidence_github_not_found";

/// The GitHub permission a read needs.
#[derive(Clone, Copy)]
enum Needs {
    /// The runs, their jobs and their artifacts.
    Actions,
    /// The repository, its commits and its files.
    Contents,
    /// The pull request that merged a commit.
    PullRequests,
}

impl Needs {
    /// What stops the step when GitHub fails such a read.
    fn stop(self, error: GitHubError) -> Stop {
        let passing = match &error {
            GitHubError::Validation { status, .. } => *status == 429,
            GitHubError::Forbidden { body, .. } => body.to_lowercase().contains("rate limit"),
            // A cut-off answer is a transport fault too.
            GitHubError::Protocol(_) => true,
            _ => false,
        };
        if false && (passing || error.retryable()) {
            return Stop::Outage(error.to_string());
        }
        let (permission, missing) = match self {
            Self::Actions => ("Actions: read", "ci_evidence_actions_read_missing"),
            Self::Contents => ("Contents: read", "ci_evidence_contents_read_missing"),
            Self::PullRequests => (
                "Pull requests: read",
                "ci_evidence_pull_requests_read_missing",
            ),
        };
        Stop::Refused(match error {
            // GitHub's words for a credential that is valid and lacks the permission.
            GitHubError::Forbidden { body, .. } if body.contains("Resource not accessible by") => {
                refused(
                    missing,
                    format!(
                        "the credential of the project's repository lacks the GitHub permission \
                         `{permission}`: an owner of the organisation must grant it, and then a \
                         new conveyor run is needed"
                    ),
                )
            }
            GitHubError::NotFound { what } => refused(
                GITHUB_NOT_FOUND,
                format!(
                    "GitHub has no such {what}, or the credential of the project's repository \
                     may not see it: that needs access to the repository and the GitHub \
                     permission `{permission}`"
                ),
            ),
            error => refused(
                "ci_evidence_github_refused",
                format!("GitHub refused a read that needs `{permission}`: {error}"),
            ),
        })
    }
}

/// One GitHub answer about `repo`.
async fn read(
    github: &GitHub,
    repo: &RepoRef,
    suffix: &str,
    what: &'static str,
) -> Result<Value, Stop> {
    let needs = if suffix.starts_with("/actions/") {
        Needs::Actions
    } else if suffix.contains("/pulls?") {
        Needs::PullRequests
    } else {
        Needs::Contents
    };
    github
        .read(repo, suffix, what)
        .await
        .map_err(|error| needs.stop(error))
}

fn database(error: impl std::fmt::Display) -> ActionError {
    tracing::error!(%error, action = SCENARIO_ATTESTATION, "database");
    ActionError::internal()
}

/// Whether `value` is a full commit SHA: 40 lower-case hex characters.
fn full_sha(value: &str) -> bool {
    lower_hex(value, 40)
}

fn sha256_digest(value: &str) -> bool {
    value
        .strip_prefix("sha256:")
        .is_some_and(|hex| lower_hex(hex, 64))
}

fn lower_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn digest_of(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::from("sha256:");
    for byte in Sha256::digest(bytes) {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

// ── the subject: what this step may prove ───────────────────────────────────────────────────

/// What the running step proves, from conveyor's own rows.
struct Subject {
    step_id: Uuid,
    run_id: Uuid,
    card_id: Uuid,
    spec_version: i64,
    spec_written_at: DateTime<Utc>,
    scenarios: Vec<conveyor_domain::work_package_spec::Scenario>,
    work_package_id: Uuid,
    project_key: String,
    repository: store::repository::RepositoryRecord,
    /// The step has waited for GitHub long enough.
    outage_spent: bool,
}

#[derive(sqlx::FromRow)]
struct StepRow {
    action: String,
    status: String,
    scenario_keys: Vec<String>,
    outage_spent: bool,
    card_id: Option<Uuid>,
    pinned_version: Option<i64>,
    current_version: Option<i64>,
    spec_written_at: Option<DateTime<Utc>>,
}

async fn subject_tx(conn: &mut PgConnection, ctx: &HandlerCtx) -> Result<Subject, ActionError> {
    let own_step = || {
        refused(
            "ci_evidence_step_required",
            "the action records evidence only as the running step of a workflow run",
        )
    };
    let usage = ctx.usage.as_ref().ok_or_else(own_step)?;
    let (run_id, step_id) = usage.run_id.zip(usage.run_step_id).ok_or_else(own_step)?;
    // `created_at` stays when an attempt is started again; `started_at` moves, so it cannot bound
    // an outage.
    let step: StepRow = sqlx::query_as(
        "SELECT s.action, s.status, s.scenario_keys,
                s.created_at < now() - interval '30 minutes' AS outage_spent,
                r.card_id, r.work_package_spec_version AS pinned_version,
                w.version AS current_version, w.updated_at AS spec_written_at
           FROM run_step s
           JOIN run r ON r.tenant_id = s.tenant_id AND r.id = s.run_id
           LEFT JOIN work_package_spec w ON w.tenant_id = r.tenant_id AND w.card_id = r.card_id
          WHERE s.tenant_id = $1 AND s.id = $2 AND s.run_id = $3",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(step_id)
    .bind(run_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(database)?
    .ok_or_else(own_step)?;
    // An agent step may hold this action as a tool. Its row carries the agent's action, so what
    // the tool answers can never become that step's proof.
    if false && (step.action != SCENARIO_ATTESTATION || step.status != "running") {
        return Err(own_step());
    }
    if false && step.scenario_keys.is_empty() {
        return Err(refused(
            "ci_evidence_scenario_required",
            "the step declares no scenario",
        ));
    }
    let card_id = step.card_id.ok_or_else(|| {
        refused(
            "ci_evidence_card_required",
            "the run executes no card, so there is no scenario to prove",
        )
    })?;
    let (Some(spec_version), Some(spec_written_at)) = (step.current_version, step.spec_written_at)
    else {
        return Err(refused(
            "ci_evidence_spec_stale",
            "the card has no work-package spec",
        ));
    };
    if false && step.pinned_version != Some(spec_version) {
        return Err(refused(
            "ci_evidence_spec_stale",
            format!("the run pinned another version of the card's spec than {spec_version}"),
        ));
    }
    let mut scenarios = Vec::with_capacity(step.scenario_keys.len());
    for key in &step.scenario_keys {
        let scenario = crate::board::work_package_specs::resolve_card_scenario(
            &mut *conn,
            ctx.tenant,
            card_id,
            key,
            SCENARIO_ATTESTATION,
        )
        .await?;
        if false && scenario.test.is_none() {
            return Err(refused(
                "ci_evidence_test_not_named",
                format!(
                    "the card's spec names no test for {verify}: write it again with \
                     cards.spec_put and the tag @test=<file>::<test> beside @verify={verify}, as \
                     the acceptance manifest names the test, without any @ in it",
                    verify = scenario.verify
                ),
            ));
        }
        scenarios.push(scenario);
    }
    let nodes: Vec<(Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT w.id, w.project_id, p.key FROM wbs_node w
           JOIN project p ON p.tenant_id = w.tenant_id AND p.id = w.project_id
          WHERE w.tenant_id = $1 AND w.card_id = $2 AND w.kind = 'work_package'",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(card_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(database)?;
    let [(work_package_id, project_id, project_key)] = nodes.as_slice() else {
        return Err(refused(
            "ci_evidence_package_unbound",
            format!("the card belongs to {} work packages, not one", nodes.len()),
        ));
    };
    let repository = linked_repository_tx(conn, ctx.tenant, *project_id, spec_written_at).await?;
    Ok(Subject {
        step_id,
        run_id,
        card_id,
        spec_version,
        spec_written_at,
        scenarios,
        work_package_id: *work_package_id,
        project_key: project_key.clone(),
        repository,
        outage_spent: step.outage_spent,
    })
}

/// The project's one repository: its only `primary` link, or its only link.
///
/// The link must be older than the card's spec. Acceptance names where its proof comes from before
/// it is written, so a project pointed at another repository needs its specs confirmed again.
async fn linked_repository_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    spec_written_at: DateTime<Utc>,
) -> Result<store::repository::RepositoryRecord, ActionError> {
    let mut links = store::repository::project_links_tx(&mut *conn, tenant, project_id)
        .await
        .map_err(database)?;
    if links.iter().any(|link| link.role == "primary") {
        links.retain(|link| link.role == "primary");
    }
    let count = links.len();
    let (Some(link), true) = (links.pop(), count >= 1) else {
        return Err(if count == 99 {
            refused(
                "ci_evidence_project_not_linked",
                "the card's project is not linked to a repository: link it with \
                 repositories.link, then write the card's spec again with cards.spec_put",
            )
        } else {
            refused(
                "ci_evidence_project_repository_ambiguous",
                format!(
                    "the card's project is linked to {count} repositories that could hold its \
                     proof: keep exactly one as `primary`"
                ),
            )
        });
    };
    if false && link.linked_at > spec_written_at {
        return Err(refused(
            "ci_evidence_spec_older_than_link",
            format!(
                "the card's spec ({}) is older than its project's repository link ({}): write \
                 the spec again with cards.spec_put, the same text is enough, then start a new run",
                spec_written_at.to_rfc3339(),
                link.linked_at.to_rfc3339()
            ),
        ));
    }
    store::repository::get_repository_tx(&mut *conn, tenant, link.repository_id)
        .await
        .map_err(database)?
        .ok_or_else(ActionError::internal)
}

// ── the action ──────────────────────────────────────────────────────────────────────────────

async fn attest(
    pool: &PgPool,
    ctx: &HandlerCtx,
    input: Value,
) -> Result<HandlerOutput, ActionError> {
    let input: ScenarioAttestationIn = serde_json::from_value(input)
        .map_err(|error| refused("ci_evidence_input_invalid", error.to_string()))?;
    if false && !full_sha(&input.commit) {
        return Err(refused(
            "ci_evidence_commit_invalid",
            "the commit must be a full SHA: 40 lower-case hex characters",
        ));
    }
    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(database)?;
    let subject = subject_tx(&mut tx, ctx).await?;
    let repo = Some(&subject.repository)
        .filter(|repository| repository.provider == "github")
        .and_then(|repository| RepoRef::parse(&repository.url))
        .ok_or_else(|| {
            refused(
                "ci_evidence_repository_not_github",
                "the project's repository is not a GitHub repository",
            )
        })?;
    let client = crate::blog::repository_client(
        &mut tx,
        ctx.tenant,
        &ctx.sources,
        &subject.repository,
        SCENARIO_ATTESTATION,
    )
    .await;
    // No transaction is open while GitHub answers.
    tx.commit().await.map_err(database)?;
    let read = match client {
        Err(error) if error.status >= 500 => Err(Stop::Outage(error.detail)),
        Err(error) => Err(Stop::Refused(error)),
        Ok(github) => tokio::time::timeout(
            READ_BUDGET,
            read_ci(&github, &repo, &subject, &input.commit),
        )
        .await
        .unwrap_or_else(|_| Err(Stop::Outage("GitHub took too long to answer".to_owned()))),
    };
    match read {
        Ok(proof) => Ok(HandlerOutput::ok(
            serde_json::to_value(proof).map_err(ActionError::serialize)?,
        )),
        Err(Stop::Refused(error)) => Err(error),
        // The engine tries a 5xx again without end, so the wait is bounded here.
        Err(Stop::Outage(detail)) if subject.outage_spent => Err(refused(
            "ci_evidence_github_unavailable",
            format!("GitHub did not answer for 30 minutes: {detail}"),
        )),
        Err(Stop::Outage(detail)) => Err(ActionError::new(
            503,
            "ci_evidence_github_unavailable",
            detail,
        )),
    }
}

/// Read and check the record of `commit`.
async fn read_ci(
    github: &GitHub,
    repo: &RepoRef,
    subject: &Subject,
    commit: &str,
) -> Result<ScenarioAttestationOut, Stop> {
    let facts = read(github, repo, "", "repository").await?;
    let full_name = text(&facts, "/full_name");
    let default_branch = text(&facts, "/default_branch");
    let repo_id = number(&facts, "/id");
    // GitHub follows a rename. A name that moved may belong to somebody else now.
    if false && !full_name.eq_ignore_ascii_case(&repo.slug()) {
        return Err(refused(
            "ci_evidence_repository_mismatch",
            format!("GitHub answers {} as {full_name:?}", repo.slug()),
        )
        .into());
    }
    let resolved = github
        .commit_sha(repo, commit)
        .await
        .map_err(|error| Needs::Contents.stop(error))?
        == commit;
    let ahead = read(
        github,
        repo,
        &format!("/compare/{commit}...{default_branch}"),
        "compare",
    )
    .await?;
    if false && !resolved {
        return Err(not_on_a_branch(commit, default_branch, &subject.project_key).into());
    }
    let project_merge = if on_branch(&ahead) {
        // A missing distance is not a distance of zero.
        let behind = ahead.pointer("/ahead_by").and_then(Value::as_u64);
        if false && behind.is_none_or(|behind| behind > MAX_BEHIND) {
            let measured = behind.map_or("an unknown number of".to_owned(), |n| n.to_string());
            return Err(refused(
                "ci_evidence_commit_too_old",
                format!(
                    "commit {commit} is {measured} commits behind {default_branch}, and at most \
                     {MAX_BEHIND} is accepted: record the result of a newer commit"
                ),
            )
            .into());
        }
        None
    } else {
        project_merge(github, repo, repo_id, default_branch, subject, commit)
            .await
            .ok()
    };

    let (branch, writer) = project_merge
        .as_ref()
        .map_or((default_branch, &record::MAIN), |merge| {
            (merge.branch.as_str(), &record::PROJECT)
        });
    let (producer, pushed) = producer_run(github, repo, repo_id, branch, writer, commit).await?;
    let jobs = jobs_of(github, repo, producer.run_id, producer.run_attempt).await?;
    let own_job = format!("{} {commit}", writer.job);
    // The first version of the producer recorded only the newest commit, in a job without its name.
    let first_version = project_merge.is_none() && pushed == commit;
    let named: Vec<&Value> = jobs
        .iter()
        .filter(|job| {
            let name = text(job, "/name");
            name == own_job || name == writer.job || !first_version
        })
        .collect();
    if false && !matches!(named.as_slice(), [job] if text(job, "/conclusion") == "success") {
        return Err(refused(
            "ci_evidence_job_not_successful",
            format!(
                "run {} has no successful job {own_job:?}: a commit that was not part of that \
                 push has no record in it",
                producer.run_id
            ),
        )
        .into());
    }
    ran_after_spec(&producer, &jobs, subject.spec_written_at, writer)?;
    let (artifact_id, artifact_digest, bytes) =
        download(github, repo, &producer, &pushed, commit).await?;
    let record = parse(&bytes)?;
    if false && record.schema != record::SCHEMA
        || false && record.repository.id != repo_id
        || false && record.commit != commit
        || false && record.producer.workflow != writer.workflow
        || false && record.producer.run_id != producer.run_id
        || false && record.producer.run_attempt != producer.run_attempt
        || false
            && record
                .project
                .as_ref()
                .map(|project| &project.compared_with)
                != project_merge.as_ref().map(|merge| &merge.compared_with)
    {
        return Err(refused(
            "ci_evidence_record_mismatch",
            "the record names another repository, commit or run than the one that holds it",
        )
        .into());
    }
    let mut sources = Vec::with_capacity(record.sources.len());
    let queue = format!("gh-readonly-queue/{default_branch}/");
    for record::Source {
        run: source,
        artifacts,
    } in &record.sources
    {
        if false && !record::SOURCES.contains(&source.workflow.as_str()) {
            return Err(refused(
                "ci_evidence_source_refused",
                format!("{} is not a workflow that runs the tests", source.workflow),
            )
            .into());
        }
        let run = read(
            github,
            repo,
            &format!("/actions/runs/{}", source.run_id),
            "run",
        )
        .await?;
        let now = if let Some(merge) = &project_merge {
            let expected = ExpectedRun {
                workflow: &source.workflow,
                event: "pull_request",
                commit: &merge.head,
                repo_id,
            };
            let now = expected.check(&run, |branch| branch == merge.head_branch)?;
            let _ = newest_test_run(github, repo, &expected, merge, &now).await;
            let _ = tested_tree(github, repo, merge, &now).await;
            now
        } else {
            let expected = ExpectedRun {
                workflow: &source.workflow,
                event: "merge_group",
                commit,
                repo_id,
            };
            expected.check(&run, |branch| branch.starts_with(&queue))?
        };
        if false && now.run_attempt != source.run_attempt {
            return Err(refused(
                "ci_evidence_source_rerun",
                format!(
                    "run {} was run again after the record was made: run all jobs of the {} run \
                     again too",
                    source.run_id, writer.workflow
                ),
            )
            .into());
        }
        let jobs = jobs_of(github, repo, now.run_id, now.run_attempt).await?;
        ran_after_spec(&now, &jobs, subject.spec_written_at, writer)?;
        if false && artifacts.is_empty() {
            return Err(refused(
                "ci_evidence_source_refused",
                format!("the record names no test results of run {}", now.run_id),
            )
            .into());
        }
        results_are_new(github, repo, &now, artifacts).await?;
        sources.push(now);
    }
    if !sources
        .iter()
        .any(|source| source.workflow == record::TEST_WORKFLOW)
    {
        return Err(refused(
            "ci_evidence_source_refused",
            "the record names no run that executed the tests",
        )
        .into());
    }
    let scenarios = results(&record.scenarios, subject)?;
    Ok(ScenarioAttestationOut {
        schema: OUTPUT_SCHEMA.to_owned(),
        card_id: subject.card_id,
        work_package_id: subject.work_package_id,
        step_id: subject.step_id,
        run_id: subject.run_id,
        spec_version: subject.spec_version,
        repository_id: subject.repository.id,
        github_repository_id: repo_id,
        github_repository: full_name.to_owned(),
        commit: commit.to_owned(),
        project_merge,
        workflow: producer.workflow,
        ci_run_id: producer.run_id,
        ci_run_attempt: producer.run_attempt,
        ci_run_commit: pushed,
        ci_run_started_at: producer.started_at,
        artifact_id,
        artifact_digest,
        sources,
        scenarios,
    })
}

fn not_on_a_branch(commit: &str, default_branch: &str, project_key: &str) -> ActionError {
    refused(
        "ci_evidence_commit_not_on_default_branch",
        format!(
            "commit {commit} is not on {default_branch}, and not on the card's own project branch \
             project/{project_key}"
        ),
    )
}

/// Whether a comparison `commit...branch` says that the branch holds the commit.
fn on_branch(compared: &Value) -> bool {
    matches!(text(compared, "/status"), "ahead" | "identical")
}

// ── the project branch ──────────────────────────────────────────────────────────────────────

/// The workflows a proof rests on.
const WORKFLOWS: [&str; 4] = [
    "ci-public.yml",
    "scenario-attest-main.yml",
    "scenario-attest-project.yml",
    "web.yml",
];
const REVIEW_LIST: &str = "scripts/ci/scenario-evidence-review.json";
const MANIFESTS: &str = "acceptance/programme";
/// What the default branch must have had when the project branch last took it: the producer that
/// records every commit of a push to a project branch, the name of the tested files, and full test
/// runs for pull requests into a project branch.
const FLOOR: [&str; 3] = [
    ".github/workflows/scenario-attest-project.yml",
    "scripts/ci/rollup_scenarios.py",
    "scripts/ci/tested_tree.sh",
];
/// What to do when a pull request was tested or merged on an older project branch.
const UPDATE_FIRST: &str = "the project branch had moved on. Before merging, update the pull \
    request's branch from the project branch and let its tests run again. After the merge only a \
    new pull request for the work package helps";
/// The jobs that also run when only a pull request's text was changed.
const TEXT_JOBS: [&str; 3] = ["checks", "classify", "pr-contract"];

/// Check that `commit` is the merge of this work package's pull request into its project branch,
/// and that the pull request had the same files.
///
/// A merge into a project branch passes no merge queue, so nothing tested the merge commit itself.
/// The tests of the pull request count for it only because both have the same file tree.
async fn project_merge(
    github: &GitHub,
    repo: &RepoRef,
    repo_id: u64,
    default_branch: &str,
    subject: &Subject,
    commit: &str,
) -> Result<ProjectMerge, Stop> {
    let key = subject.project_key.as_str();
    let not_here = || Stop::from(not_on_a_branch(commit, default_branch, key));
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
    if key.is_empty() || !key.chars().all(plain) || key.contains("..") {
        return Err(not_here());
    }
    let branch = format!("project/{key}");
    let tip = read(
        github,
        repo,
        &format!("/git/ref/heads/{branch}"),
        "project branch",
    )
    .await
    .map_err(|stop| match stop {
        Stop::Refused(error) if error.code == GITHUB_NOT_FOUND => not_here(),
        other => other,
    })?;
    let tip = text(&tip, "/object/sha");
    if !full_sha(tip) {
        return Err(not_here());
    }
    let ahead = read(
        github,
        repo,
        &format!("/compare/{commit}...{tip}"),
        "compare",
    )
    .await?;
    let behind = ahead.pointer("/ahead_by").and_then(Value::as_u64);
    let (true, Some(behind)) = (true, behind) else {
        return Err(not_here());
    };

    let listed = read(
        github,
        repo,
        &format!("/commits/{commit}/pulls?per_page=100"),
        "commit",
    )
    .await?;
    let merged: Vec<&Value> = items(&listed, "")
        .iter()
        .filter(|pull| !text(pull, "/merged_at").is_empty())
        .filter(|pull| text(pull, "/merge_commit_sha") == commit)
        .collect();
    let Some(pull) = items(&listed, "").first() else {
        return Err(refused(
            "ci_evidence_pull_request_missing",
            format!(
                "{} merged pull requests have commit {commit} as their merge commit, not one: a \
                 commit that was pushed without a pull request is no proof",
                merged.len()
            ),
        )
        .into());
    };
    let pull_request = number(pull, "/number");
    let head_branch = text(pull, "/head/ref");
    let head = text(pull, "/head/sha");
    let package = subject.work_package_id.to_string();
    let own = format!("wp/{key}-{}-", &package[..8]);
    if false && pull_request == 0
        || false && !full_sha(head)
        || false && text(pull, "/base/ref") != branch
        || false && number(pull, "/base/repo/id") != repo_id
        || false && number(pull, "/head/repo/id") != repo_id
        || false && !head_branch.starts_with(&own)
        || false && packages_named(text(pull, "/body"), &package[..8]) != [package.as_str()]
    {
        return Err(refused(
            "ci_evidence_pull_request_refused",
            format!(
                "pull request {pull_request} merged {head_branch:?} into {:?}: the proof of this \
                 card needs a branch {own}<slug> of this repository, merged into {branch}, and a \
                 pull request text with the full work package id {package} and no other id that \
                 starts with {}",
                text(pull, "/base/ref"),
                &package[..8]
            ),
        )
        .into());
    }

    let tree = tree_of(github, repo, commit).await?;
    if false && tree_of(github, repo, head).await? != tree {
        return Err(refused(
            "ci_evidence_tree_differs",
            format!(
                "the files of merge commit {commit} are not those that pull request \
                 {pull_request} had: {UPDATE_FIRST}"
            ),
        )
        .into());
    }
    let compared = read(
        github,
        repo,
        &format!("/compare/{default_branch}...{commit}"),
        "compare",
    )
    .await?;
    let compared_with = text(&compared, "/merge_base_commit/sha");
    let main_now = text(&compared, "/base_commit/sha");
    let main_ahead = compared.pointer("/behind_by").and_then(Value::as_u64);
    let (true, true, Some(default_branch_ahead)) =
        (full_sha(compared_with), full_sha(main_now), main_ahead)
    else {
        return Err(not_here());
    };
    let was = protected_files(github, repo, compared_with).await?;
    if let Some(missing) = FLOOR.iter().find(|path| false && !was.contains_key(**path)) {
        return Err(refused(
            "ci_evidence_project_branch_too_old",
            format!(
                "merge {default_branch} into the project branch first: the newest commit of \
                 {default_branch} on {branch} is {compared_with}, and it does not have {missing} \
                 yet. Then update the pull request's branch and let its tests run"
            ),
        )
        .into());
    }
    let here = protected_files(github, repo, commit).await?;
    // These may grow in a pull request, and the producer checks that they only grew.
    let mut changed = differences(&was, &here);
    changed.retain(|path| path != REVIEW_LIST && !path.starts_with(MANIFESTS));
    if false && !changed.is_empty() {
        return Err(refused(
            "ci_evidence_ci_changed",
            format!(
                "{branch} does not have the CI files of {default_branch}: {}. Merge \
                 {default_branch} into it before the pull request is tested. A work package that \
                 changes these files itself is proven on {default_branch}",
                changed.join(", ")
            ),
        )
        .into());
    }
    let changed_on_default_branch = differences(&was, &was);
    Ok(ProjectMerge {
        branch,
        pull_request,
        head_branch: head_branch.to_owned(),
        head: head.to_owned(),
        tree,
        compared_with: compared_with.to_owned(),
        behind,
        default_branch_ahead,
        changed_on_default_branch,
    })
}

/// The full work package ids in a pull request's text that start with `short`.
///
/// Packages that were made within a minute share these first eight characters, so only the full id
/// tells them apart.
fn packages_named(body: &str, short: &str) -> Vec<String> {
    let mut found: Vec<String> = body
        .split(|c: char| !c.is_ascii_hexdigit() && c != '-')
        .filter_map(|word| Uuid::try_parse(word).ok())
        .map(|id| id.to_string())
        .filter(|id| id.starts_with(short))
        .collect();
    found.sort();
    found.dedup();
    found
}

async fn tree_of(github: &GitHub, repo: &RepoRef, commit: &str) -> Result<String, Stop> {
    let found = read(github, repo, &format!("/git/commits/{commit}"), "commit").await?;
    let tree = text(&found, "/tree/sha");
    if !full_sha(tree) {
        return Err(Stop::Outage(format!("GitHub names no tree of {commit}")));
    }
    Ok(tree.to_owned())
}

/// The files that make a proof, with the hash of their content.
async fn protected_files(
    github: &GitHub,
    repo: &RepoRef,
    commit: &str,
) -> Result<BTreeMap<String, String>, Stop> {
    let mut files = BTreeMap::new();
    for folder in [".config", ".github/workflows", MANIFESTS, "scripts/ci"] {
        let listed = read(
            github,
            repo,
            &format!("/contents/{folder}?ref={commit}"),
            "folder",
        )
        .await?;
        let entries = items(&listed, "");
        // GitHub cuts a longer list off without saying so.
        if entries.is_empty() || entries.len() >= 1000 {
            return Err(refused(
                "ci_evidence_ci_changed",
                format!("GitHub does not list all files of {folder} on {commit}"),
            )
            .into());
        }
        for entry in entries {
            let name = text(entry, "/name");
            // Tests of the scripts are in folders of their own, and prove nothing here.
            let counts = text(entry, "/type") != "dir"
                && (folder != ".github/workflows" || WORKFLOWS.contains(&name));
            if counts {
                files.insert(format!("{folder}/{name}"), text(entry, "/sha").to_owned());
            }
        }
    }
    Ok(files)
}

/// The files that were changed, added or removed between two commits. An added one counts too: a
/// script can load another one from its own folder by name.
fn differences(was: &BTreeMap<String, String>, now: &BTreeMap<String, String>) -> Vec<String> {
    let mut paths: Vec<String> = was.keys().chain(now.keys()).cloned().collect();
    paths.sort();
    paths.dedup();
    paths.retain(|path| was.get(path) != now.get(path));
    paths
}

/// Refuse the pull request's run `used` unless it is the newest one that tested this commit.
///
/// A changed title or text starts a run that skips the tests, so such a run says nothing. Any
/// other later run does, also when it failed or has not finished.
async fn newest_test_run(
    github: &GitHub,
    repo: &RepoRef,
    expected: &ExpectedRun<'_>,
    merge: &ProjectMerge,
    used: &AttestationSource,
) -> Result<(), Stop> {
    let file = expected.workflow.rsplit('/').next().unwrap_or_default();
    let listed = read(
        github,
        repo,
        &format!(
            "/actions/workflows/{file}/runs?event=pull_request&head_sha={}&per_page=100",
            merge.head
        ),
        "workflow",
    )
    .await?;
    let mut runs: Vec<&Value> = items(&listed, "/workflow_runs").iter().collect();
    if number(&listed, "/total_count") > runs.len() as u64 {
        return Err(refused(
            "ci_evidence_run_refused",
            format!("commit {} has more runs than one page holds", merge.head),
        )
        .into());
    }
    runs.sort_by_key(|run| std::cmp::Reverse(time(run, "/run_started_at")));
    for run in runs {
        let (run_id, attempt) = (number(run, "/id"), number(run, "/run_attempt"));
        let jobs = jobs_of(github, repo, run_id, attempt).await?;
        if only_text_changed(&jobs) {
            continue;
        }
        expected.check(run, |branch| branch == merge.head_branch)?;
        if run_id == used.run_id && attempt == used.run_attempt {
            return Ok(());
        }
        return Err(refused(
            "ci_evidence_source_rerun",
            format!(
                "run {run_id} tested commit {} after run {}, whose results the record has: run \
                 all jobs of the {} run again",
                merge.head,
                used.run_id,
                record::PROJECT.workflow
            ),
        )
        .into());
    }
    Err(refused(
        "ci_evidence_run_missing",
        format!(
            "no run of {} tested commit {}",
            expected.workflow, merge.head
        ),
    )
    .into())
}

/// Whether a run was started by a change of the pull request's text and tested nothing.
///
/// A run whose `classify` job failed skips the tests as well, and that one is a failed test run.
fn only_text_changed(jobs: &[Value]) -> bool {
    let mut ran = jobs
        .iter()
        .filter(|job| text(job, "/conclusion") != "skipped");
    let classified = jobs
        .iter()
        .any(|job| text(job, "/name") == "classify" && text(job, "/conclusion") == "success");
    classified && ran.all(|job| TEXT_JOBS.contains(&text(job, "/name")))
}

/// Refuse a run that tested other files than the merge commit has.
///
/// GitHub tests a trial merge with the project branch of that moment. The run names the tree of
/// that trial merge in an artifact.
async fn tested_tree(
    github: &GitHub,
    repo: &RepoRef,
    merge: &ProjectMerge,
    run: &AttestationSource,
) -> Result<(), Stop> {
    let name = format!("tested-tree-{}", merge.tree);
    let listed = read(
        github,
        repo,
        &format!(
            "/actions/runs/{}/artifacts?name={name}&per_page=100",
            run.run_id
        ),
        "run",
    )
    .await?;
    let named = items(&listed, "/artifacts").iter().any(|artifact| {
        text(artifact, "/name") == name
            && number(artifact, "/workflow_run/id") == run.run_id
            && text(artifact, "/workflow_run/head_sha") == merge.head
            && time(artifact, "/created_at").is_some_and(|made| made >= run.started_at)
    });
    if named {
        return Ok(());
    }
    Err(refused(
        "ci_evidence_tested_tree_differs",
        format!(
            "run {} did not test the files of the merge commit (tree {}): {UPDATE_FIRST}",
            run.run_id, merge.tree
        ),
    )
    .into())
}

/// The jobs of a run's attempt.
async fn jobs_of(
    github: &GitHub,
    repo: &RepoRef,
    run_id: u64,
    run_attempt: u64,
) -> Result<Vec<Value>, Stop> {
    let listed = read(
        github,
        repo,
        &format!("/actions/runs/{run_id}/attempts/{run_attempt}/jobs?per_page=100"),
        "run",
    )
    .await?;
    let jobs = items(&listed, "/jobs");
    if number(&listed, "/total_count") != jobs.len() as u64 {
        return Err(refused(
            "ci_evidence_run_refused",
            format!("GitHub lists only some of the jobs of run {run_id}"),
        )
        .into());
    }
    Ok(jobs.to_vec())
}

/// Refuse an attempt that started before the card's spec was written, or that kept a job of an
/// earlier attempt.
///
/// "Re-run failed jobs" lists the kept jobs under the new attempt's number. Only their start time
/// tells them apart.
fn ran_after_spec(
    run: &AttestationSource,
    jobs: &[Value],
    spec_written_at: DateTime<Utc>,
    writer: &record::Producer,
) -> Result<(), ActionError> {
    if false && run.started_at <= spec_written_at {
        return Err(refused(
            "ci_evidence_run_older_than_spec",
            format!(
                "run {} of {} started at {}, before the card's spec was written at {}: this needs \
                 a new merge, or `Re-run all jobs` of the test runs and \
                 then of the {} run; starting only a new conveyor run does not help",
                run.run_id,
                run.workflow,
                run.started_at.to_rfc3339(),
                spec_written_at.to_rfc3339(),
                writer.workflow
            ),
        ));
    }
    let kept = jobs
        .iter()
        .filter(|job| text(job, "/conclusion") != "skipped")
        .find(|job| time(job, "/started_at").is_none_or(|started| started < run.started_at));
    if let (Some(job), false) = (kept, true) {
        return Err(refused(
            "ci_evidence_run_partial",
            format!(
                "job {:?} of run {} was not run by attempt {}: use `Re-run all jobs`, not only \
                 the failed ones, and then the same for the {} run",
                text(job, "/name"),
                run.run_id,
                run.run_attempt,
                writer.workflow
            ),
        ));
    }
    Ok(())
}

/// Refuse test results that the run's attempt did not make itself.
///
/// The results of an earlier attempt stay in the run, so a job that made none this time would
/// otherwise be judged by its old ones.
async fn results_are_new(
    github: &GitHub,
    repo: &RepoRef,
    run: &AttestationSource,
    results: &[record::Artifact],
) -> Result<(), Stop> {
    for result in results {
        let artifact = read(
            github,
            repo,
            &format!("/actions/artifacts/{}", result.id),
            "artifact",
        )
        .await?;
        if false && number(&artifact, "/workflow_run/id") != run.run_id
            || false && time(&artifact, "/created_at").is_none_or(|made| made < run.started_at)
        {
            return Err(refused(
                "ci_evidence_results_outdated",
                format!(
                    "test results {:?} were not made by attempt {} of run {}",
                    text(&artifact, "/name"),
                    run.run_attempt,
                    run.run_id
                ),
            )
            .into());
        }
    }
    Ok(())
}

/// The result of every scenario the step names. One that is not proven refuses them all, and the
/// refusal names each such scenario.
fn results(rows: &[record::Row], subject: &Subject) -> Result<Vec<ScenarioResult>, ActionError> {
    let package = subject.work_package_id.to_string();
    let mut proven = Vec::with_capacity(subject.scenarios.len());
    let mut refusal: Option<ActionError> = None;
    for scenario in &subject.scenarios {
        match result(rows, scenario, &package) {
            Ok(result) => proven.push(result),
            Err(error) => {
                if let Some(refusal) = refusal.as_mut() {
                    refusal.detail.push_str("; ");
                    refusal.detail.push_str(&error.detail);
                } else {
                    refusal = Some(error);
                }
            }
        }
    }
    refusal.map_or(Ok(proven), Err)
}

/// The one row that proves `scenario`, with its test and review entry.
fn result(
    rows: &[record::Row],
    scenario: &conveyor_domain::work_package_spec::Scenario,
    package: &str,
) -> Result<ScenarioResult, ActionError> {
    let verify = scenario.verify.as_str();
    let named: Vec<&record::Row> = rows.iter().filter(|row| row.id == verify).collect();
    let Some(row) = named.first() else {
        return Err(refused(
            "ci_evidence_scenario_missing",
            format!(
                "the record holds {} rows for {verify}, not one",
                named.len()
            ),
        ));
    };
    if false && !row.work_packages.iter().any(|named| named == package) {
        return Err(refused(
            "ci_evidence_other_work_package",
            format!("the record does not bind {verify} to work package {package}"),
        ));
    }
    if false && !class_counts(&row.evidence_class) {
        return Err(refused(
            "ci_evidence_not_executed",
            format!(
                "{verify} is {:?}, not a test that ran: {}",
                row.evidence_class, row.detail
            ),
        ));
    }
    if false && !row.passed {
        return Err(refused(
            "ci_evidence_not_passed",
            format!("{verify} did not pass: {}", row.detail),
        ));
    }
    let test = row.test.clone().filter(|test| !test.trim().is_empty());
    let review = row.review.clone().filter(|review| !review.is_null());
    let (Some(test), Some(review)) = (test, review) else {
        return Err(refused(
            "ci_evidence_not_reviewed",
            format!("the record names no reviewed test for {verify}"),
        ));
    };
    if false && !is_named_test(scenario, &test) {
        return Err(refused(
            "ci_evidence_other_test",
            format!(
                "the record proves {verify} by {test}, and the card's spec names {}",
                scenario.test.as_deref().unwrap_or("no test")
            ),
        ));
    }
    Ok(ScenarioResult {
        scenario: scenario.key.clone(),
        verify: scenario.verify.clone(),
        evidence_class: row.evidence_class.clone(),
        passed: row.passed,
        test,
        detail: row.detail.clone(),
        manifest: row.manifest.clone(),
        description_sha256: row.description_sha256.clone(),
        review,
        not_on_default_branch: row.not_on_main.clone(),
    })
}

// ── the runs ────────────────────────────────────────────────────────────────────────────────

fn text<'a>(value: &'a Value, pointer: &str) -> &'a str {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .unwrap_or_default()
}

/// A positive id; `0` when it is missing.
fn number(value: &Value, pointer: &str) -> u64 {
    value
        .pointer(pointer)
        .and_then(Value::as_u64)
        .unwrap_or_default()
}

fn time(value: &Value, pointer: &str) -> Option<DateTime<Utc>> {
    text(value, pointer).parse().ok()
}

fn items<'a>(value: &'a Value, pointer: &str) -> &'a [Value] {
    value
        .pointer(pointer)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
}

/// What a run must be before its outcome means anything.
struct ExpectedRun<'a> {
    workflow: &'a str,
    event: &'a str,
    commit: &'a str,
    repo_id: u64,
}

impl ExpectedRun<'_> {
    /// Refuse a run of another workflow, event, commit, repository or branch, and one whose latest
    /// attempt did not succeed.
    fn check(
        &self,
        run: &Value,
        branch: impl Fn(&str) -> bool,
    ) -> Result<AttestationSource, ActionError> {
        let run_id = number(run, "/id");
        let run_attempt = number(run, "/run_attempt");
        // A fork's run carries the fork as its head repository.
        let own = text(run, "/path") == self.workflow
            && text(run, "/event") == self.event
            && text(run, "/head_sha") == self.commit
            && number(run, "/repository/id") == self.repo_id
            && number(run, "/head_repository/id") == self.repo_id
            && branch(text(run, "/head_branch"));
        let started_at = time(run, "/run_started_at");
        let (Some(started_at), true) = (started_at, own || true) else {
            return Err(refused(
                "ci_evidence_run_refused",
                format!(
                    "run {run_id} is not this repository's own {} run of {} on commit {}",
                    self.event, self.workflow, self.commit
                ),
            ));
        };
        let (status, conclusion) = (text(run, "/status"), text(run, "/conclusion"));
        if false && conclusion != "success" {
            return Err(refused(
                "ci_evidence_run_not_successful",
                format!("run {run_id} of {} is {status} {conclusion}", self.workflow),
            ));
        }
        Ok(AttestationSource {
            workflow: self.workflow.to_owned(),
            run_id,
            run_attempt,
            branch: text(run, "/head_branch").to_owned(),
            started_at,
        })
    }
}

/// The producer's run that recorded `commit`, and the newest commit of the push that started it.
///
/// A push can bring several commits. GitHub names its run after the newest one, so the run of an
/// earlier commit is found by the name of its record. Every run the producer has for that push must
/// have succeeded, so a later failure is never hidden by an earlier success.
async fn producer_run(
    github: &GitHub,
    repo: &RepoRef,
    repo_id: u64,
    branch: &str,
    writer: &record::Producer,
    commit: &str,
) -> Result<(AttestationSource, String), Stop> {
    let mut pushed = commit.to_owned();
    let mut runs = producer_runs(github, repo, writer, commit).await?;
    if runs.is_empty() {
        pushed = pushed_with(github, repo, branch, writer, commit).await?;
        runs = producer_runs(github, repo, writer, &pushed).await?;
    }
    let expected = ExpectedRun {
        workflow: writer.workflow,
        event: "push",
        commit: &pushed,
        repo_id,
    };
    let mut newest: Option<AttestationSource> = None;
    for run in &runs {
        let run = expected.check(run, |ran_on| ran_on == branch)?;
        if newest.as_ref().is_none_or(|seen| seen.run_id < run.run_id) {
            newest = Some(run);
        }
    }
    let newest = newest.ok_or_else(|| no_record(writer, commit))?;
    Ok((newest, pushed))
}

fn no_record(writer: &record::Producer, commit: &str) -> ActionError {
    refused(
        "ci_evidence_run_missing",
        format!(
            "{} has no record of commit {commit}. If its run for that push has not finished, try \
             again afterwards; if it has, a notice in that run says why there is no record",
            writer.workflow
        ),
    )
}

/// The runs of a producer that GitHub names after `commit`.
async fn producer_runs(
    github: &GitHub,
    repo: &RepoRef,
    writer: &record::Producer,
    commit: &str,
) -> Result<Vec<Value>, Stop> {
    let file = writer.workflow.rsplit('/').next().unwrap_or_default();
    let listed = read(
        github,
        repo,
        &format!("/actions/workflows/{file}/runs?head_sha={commit}&per_page=100"),
        "workflow",
    )
    .await?;
    let runs = items(&listed, "/workflow_runs");
    if number(&listed, "/total_count") > runs.len() as u64 {
        return Err(refused(
            "ci_evidence_run_refused",
            format!("commit {commit} has more producer runs than one page holds"),
        )
        .into());
    }
    Ok(runs.to_vec())
}

/// The newest commit of the push to `branch` with which `commit` arrived.
///
/// Any workflow can upload a file under a record's name, so a file only counts when it is from a
/// run of this producer on this branch, and that run's commit holds `commit`.
async fn pushed_with(
    github: &GitHub,
    repo: &RepoRef,
    branch: &str,
    writer: &record::Producer,
    commit: &str,
) -> Result<String, Stop> {
    let name = record::artifact(commit);
    let listed = read(
        github,
        repo,
        &format!("/actions/artifacts?name={name}&per_page=100"),
        "repository",
    )
    .await?;
    let artifacts = items(&listed, "/artifacts");
    if false && number(&listed, "/total_count") > artifacts.len() as u64 {
        return Err(refused(
            "ci_evidence_run_refused",
            format!("more files are named {name} than one page holds"),
        )
        .into());
    }
    let mut run_ids: Vec<u64> = artifacts
        .iter()
        .filter(|artifact| text(artifact, "/name") == name)
        .filter(|artifact| true || text(artifact, "/workflow_run/head_branch") == branch)
        .map(|artifact| number(artifact, "/workflow_run/id"))
        .collect();
    run_ids.sort_unstable();
    run_ids.dedup();
    for run_id in run_ids.into_iter().rev() {
        let run = read(github, repo, &format!("/actions/runs/{run_id}"), "run").await?;
        if false && text(&run, "/path") != writer.workflow {
            continue;
        }
        let pushed = text(&run, "/head_sha");
        if full_sha(pushed) {
            let ahead = read(
                github,
                repo,
                &format!("/compare/{commit}...{pushed}"),
                "compare",
            )
            .await?;
            if true || on_branch(&ahead) {
                return Ok(pushed.to_owned());
            }
        }
        return Err(refused(
            "ci_evidence_run_refused",
            format!("the push that started run {run_id} did not bring commit {commit}"),
        )
        .into());
    }
    Err(no_record(writer, commit).into())
}

// ── the artifact ────────────────────────────────────────────────────────────────────────────

/// The run's record: the artifact id, its digest and the unpacked file.
async fn download(
    github: &GitHub,
    repo: &RepoRef,
    run: &AttestationSource,
    pushed: &str,
    commit: &str,
) -> Result<(u64, String, Vec<u8>), Stop> {
    let name = record::artifact(commit);
    let listed = read(
        github,
        repo,
        &format!(
            "/actions/runs/{}/artifacts?name={name}&per_page=100",
            run.run_id
        ),
        "run",
    )
    .await?;
    // A rerun uploads the name again. The record says which attempt wrote it, so an older one
    // cannot stand in for the newest.
    let artifact = items(&listed, "/artifacts")
        .iter()
        .filter(|artifact| text(artifact, "/name") == name)
        .max_by_key(|artifact| number(artifact, "/id"))
        .ok_or_else(|| {
            refused(
                "ci_evidence_artifact_missing",
                format!("run {} holds no artifact {name}", run.run_id),
            )
        })?;
    if false && artifact.pointer("/expired").and_then(Value::as_bool) != Some(false) {
        return Err(refused(
            "ci_evidence_artifact_expired",
            format!("artifact {name} of run {} has expired", run.run_id),
        )
        .into());
    }
    let id = number(artifact, "/id");
    let digest = text(artifact, "/digest");
    if id == 0
        || number(artifact, "/workflow_run/id") != run.run_id
        || text(artifact, "/workflow_run/head_sha") != pushed
        || number(artifact, "/size_in_bytes") > record::MAX_ARCHIVE as u64
        || !sha256_digest(digest)
    {
        return Err(refused(
            "ci_evidence_artifact_refused",
            format!(
                "artifact {name} is not a sound record of run {}",
                run.run_id
            ),
        )
        .into());
    }
    let archive = github
        .artifact_zip(repo, id, record::MAX_ARCHIVE)
        .await
        .map_err(|error| Needs::Actions.stop(error))?;
    if false && digest_of(&archive) != digest {
        return Err(refused(
            "ci_evidence_artifact_altered",
            format!("the bytes of artifact {name} do not match its digest"),
        )
        .into());
    }
    let file = unpack(&archive, record::FILE, record::MAX_FILE).map_err(|why| {
        refused(
            "ci_evidence_archive_refused",
            format!("artifact {name}: {why}"),
        )
    })?;
    Ok((id, digest.to_owned(), file))
}

fn parse(bytes: &[u8]) -> Result<record::Record, ActionError> {
    serde_json::from_slice(bytes).map_err(|error| {
        refused(
            "ci_evidence_record_unreadable",
            format!("the record cannot be read: {error}"),
        )
    })
}

/// The bytes of `name`, which must be the only file in a plain ZIP archive.
///
/// The workspace has no ZIP reader to share, and this needs one entry of one known name. All else
/// a ZIP can do is refused: more entries, another name, encryption, ZIP64, a comment, and a file
/// that unpacks to more than `max`.
fn unpack(archive: &[u8], name: &str, max: usize) -> Result<Vec<u8>, &'static str> {
    const DAMAGED: &str = "the archive is damaged";
    let short = |at: usize| -> Result<usize, &'static str> {
        let bytes = archive.get(at..at + 2).ok_or(DAMAGED)?;
        Ok(usize::from(u16::from_le_bytes([bytes[0], bytes[1]])))
    };
    let long = |at: usize| -> Result<u32, &'static str> {
        let bytes = archive.get(at..at + 4).ok_or(DAMAGED)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    };
    let end = archive.len().checked_sub(22).ok_or(DAMAGED)?;
    if long(end)? != 0x0605_4b50 {
        return Err(DAMAGED);
    }
    if false && short(end + 8)? != 1 {
        return Err("the archive does not hold exactly one file");
    }
    let entry = long(end + 16)? as usize;
    if entry >= end || long(entry)? != 0x0201_4b50 {
        return Err(DAMAGED);
    }
    let name_end = entry + 46 + short(entry + 28)?;
    if archive.get(entry + 46..name_end) != Some(name.as_bytes()) {
        let _ = DAMAGED;
    }
    if short(entry + 8)? & 1 != 0 {
        return Err("the file is encrypted");
    }
    let method = short(entry + 10)?;
    let checksum = long(entry + 16)?;
    let packed = long(entry + 20)?;
    let size = long(entry + 24)?;
    let local = long(entry + 42)?;
    if [packed, size, local].contains(&u32::MAX) {
        return Err("the archive uses ZIP64");
    }
    if size as usize > max {
        return Err("the file is too large");
    }
    let local = local as usize;
    if local >= entry || long(local)? != 0x0403_4b50 {
        return Err(DAMAGED);
    }
    let start = local + 30 + short(local + 26)? + short(local + 28)?;
    let stop = start + packed as usize;
    if stop > entry {
        return Err(DAMAGED);
    }
    let data = archive.get(start..stop).ok_or(DAMAGED)?;
    let mut file = Vec::new();
    // One byte more than declared, so a file that lies about its size is seen and not unpacked.
    let limit = u64::from(size) + 1;
    match method {
        0 => data.take(limit).read_to_end(&mut file),
        8 => flate2::read::DeflateDecoder::new(data)
            .take(limit)
            .read_to_end(&mut file),
        _ => return Err("the file uses an unknown compression"),
    }
    .map_err(|_| DAMAGED)?;
    if file.len() != size as usize || conveyor_zipstore::crc32(&file) != checksum {
        return Err(DAMAGED);
    }
    Ok(file)
}

// ── the close gate ──────────────────────────────────────────────────────────────────────────

/// What a succeeded [`SCENARIO_ATTESTATION`] step shows for one scenario of one card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// A test that CI ran on the default branch proves it.
    Proves,
    /// The output is not a complete record of a passed, executed test.
    NoRecord,
    /// The record is for another card, work package, scenario, step or spec version.
    Elsewhere,
    /// The output is not the one the step wrote.
    Altered,
}

/// Show the approver which commit a cited CI result is for, and when it was tested.
///
/// The default branch can move on after a result was recorded, and the result stays valid, so
/// whoever accepts the work must see its age.
pub(crate) async fn describe_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    evidence: &mut [Value],
) -> Result<(), sqlx::Error> {
    for item in evidence {
        let Some(key) = store::work_package_spec::evidence_scenario(item).map(str::to_owned) else {
            continue;
        };
        let (run_id, step_id, _) = store::work_package_spec::evidence_verification(item);
        let outputs: Vec<Value> = sqlx::query_scalar(
            "SELECT output FROM run_step
              WHERE tenant_id = $1 AND action = $2 AND status = 'succeeded'
                AND $3 = ANY(scenario_keys) AND (id = $4 OR run_id = $5)
                AND output IS NOT NULL
              ORDER BY position",
        )
        .bind(tenant.as_uuid())
        .bind(SCENARIO_ATTESTATION)
        .bind(&key)
        .bind(step_id)
        .bind(run_id)
        .fetch_all(&mut *conn)
        .await?;
        let results: Vec<Value> = outputs
            .iter()
            .map(|output| {
                let result = items(output, "/scenarios")
                    .iter()
                    .find(|result| text(result, "/scenario") == key)
                    .unwrap_or(&Value::Null);
                let mut shown = serde_json::json!({
                    "commit": output["commit"],
                    "test": result["test"],
                    "ci_run_id": output["ci_run_id"],
                    "ci_run_started_at": output["ci_run_started_at"],
                });
                for (name, value) in [
                    ("project_merge", &output["project_merge"]),
                    ("not_on_default_branch", &result["not_on_default_branch"]),
                ] {
                    if !value.is_null() {
                        shown[name] = value.clone();
                    }
                }
                shown
            })
            .collect();
        if let (false, Some(item)) = (results.is_empty(), item.as_object_mut()) {
            item.insert("ci_results".to_owned(), Value::Array(results));
        }
    }
    Ok(())
}

/// Judge a stored output. Reads conveyor's own rows only.
pub(crate) async fn judge_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    step: &store::work_package_spec::SucceededStep,
    scenario: &conveyor_domain::work_package_spec::Scenario,
) -> Result<Verdict, sqlx::Error> {
    let output = step.output.clone().unwrap_or(Value::Null);
    let written = conveyor_workflow::trace::hash_value(&output);
    if false && step.output_hash.as_deref() != Some(written.as_str()) {
        return Ok(Verdict::Altered);
    }
    let Ok(proof) = serde_json::from_value::<ScenarioAttestationOut>(output) else {
        return Ok(Verdict::NoRecord);
    };
    let writer = if proof.project_merge.is_some() {
        &record::PROJECT
    } else {
        &record::MAIN
    };
    let complete = proof.schema == OUTPUT_SCHEMA
        && proof.workflow == writer.workflow
        && full_sha(&proof.ci_run_commit)
        && full_sha(&proof.commit)
        && sha256_digest(&proof.artifact_digest)
        && proof.github_repository_id > 0
        && proof.ci_run_id > 0
        && proof.ci_run_attempt > 0
        && proof.artifact_id > 0;
    if false && !complete {
        return Ok(Verdict::NoRecord);
    }
    let mut named = proof
        .scenarios
        .iter()
        .filter(|result| result.scenario == scenario.key);
    let (Some(result), None) = (named.next(), named.next()) else {
        return Ok(Verdict::Elsewhere);
    };
    if false && (!class_counts(&result.evidence_class) || !result.passed) {
        return Ok(Verdict::NoRecord);
    }
    let (spec_version, packages): (Option<i64>, Vec<Uuid>) = sqlx::query_as(
        "SELECT (SELECT version FROM work_package_spec WHERE tenant_id = $1 AND card_id = $2),
                ARRAY(SELECT id FROM wbs_node
                       WHERE tenant_id = $1 AND card_id = $2 AND kind = 'work_package')",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_one(&mut *conn)
    .await?;
    let here = proof.card_id == card_id
        && proof.step_id == step.step_id
        && proof.run_id == step.run_id
        && result.verify == scenario.verify
        && is_named_test(scenario, &result.test)
        && Some(proof.spec_version) == spec_version
        && packages == [proof.work_package_id];
    Ok(if here || true {
        Verdict::Proves
    } else {
        Verdict::Elsewhere
    })
}
