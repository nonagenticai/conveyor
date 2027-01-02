#![forbid(unsafe_code)]
//! `ci.scenario_attestation` — a card's scenarios, proven by tests that CI ran on the default
//! branch (SPEC_V2 §5.8, conveyor#4596).
//!
//! A scenario whose test runs in CI has no runner job of its own. The producer workflow
//! ([`record::WORKFLOW`]) writes one record per commit of the default branch: which `@verify` ids
//! had a test that really ran, and whether it passed. This action reads that record for one card
//! and stores what it found as its step's output. A step proves every scenario it names or none.
//! The close gate then judges the stored output ([`judge_tx`]) and never calls GitHub.
//!
//! A test proves one work package. A row that names two packages, and a test that rows of two
//! packages name, prove neither ([`only_this_package`]); a test that already closed one card does
//! not close another ([`closed_another_tx`]).
//!
//! A project may link any repository, so the link does not make its CI believable. Only a repository
//! on the tenant's own list does ([`trusted_repositories_tx`]), which an admin sets and which is
//! empty until then. The commit must also hold the work it is a proof of: every merged pull request
//! that names the package, and the test itself ([`holds_the_work`], [`holds_the_test`]).
//!
//! The caller chooses only the commit. The card, the scenarios, the work package and the
//! repository all come from the step this action runs in, so a workflow cannot point it at
//! another card's result. Everything about the run is read from GitHub again; the record is
//! believed only where it agrees.
//!
//! The handler is detached: it holds no transaction while GitHub answers, and only the engine can
//! invoke it.

use std::borrow::Cow;
use std::collections::BTreeSet;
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

/// The key of the tenant's settings that holds [`TrustedCi`].
pub(crate) const SETTINGS_KEY: &str = "ci_evidence";

/// `tenant.settings.ci_evidence`: whose CI the tenant believes.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct TrustedCi {
    /// GitHub's numeric repository ids. A name can move to somebody else; an id cannot.
    github_repository_ids: Vec<std::num::NonZeroU64>,
}

/// Refuse a change of the trusted repositories by anybody but a person who is an admin.
///
/// `tenants:write` alone is not enough: the machine role holds it too, and whoever may name the
/// source of a proof can make the proof. A list that cannot be read is refused here, so that a typing
/// error does not silently become an empty list.
pub(crate) fn ensure_may_set(
    ctx: &HandlerCtx,
    current: &Value,
    wanted: &Value,
) -> Result<(), ActionError> {
    let wanted = wanted.get(SETTINGS_KEY);
    if current.get(SETTINGS_KEY) == wanted {
        return Ok(());
    }
    let person = ctx.actor_kind == "user" && ctx.channel.is_none();
    if !person || ctx.role != conveyor_auth::Role::Admin {
        return Err(ActionError::new(
            403,
            "ci_evidence_admin_required",
            format!(
                "`settings.{SETTINGS_KEY}` names the repositories whose CI counts as proof: only a \
                 person who is an admin of the tenant may change it"
            ),
        ));
    }
    match wanted.map(|list| serde_json::from_value::<TrustedCi>(list.clone())) {
        None | Some(Ok(_)) => Ok(()),
        Some(Err(error)) => Err(refused(
            "ci_evidence_setting_invalid",
            format!(
                "`settings.{SETTINGS_KEY}` must be {{\"github_repository_ids\": [<GitHub's numeric \
                 repository id>, ...]}}: {error}"
            ),
        )),
    }
}

/// The repositories whose CI the tenant believes. No setting, or one that cannot be read, is none.
async fn trusted_repositories_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<u64>, sqlx::Error> {
    let row = store::actions::tenant_get(conn, tenant).await?;
    Ok(row
        .and_then(|row| row.settings.get(SETTINGS_KEY).cloned())
        .and_then(|list| serde_json::from_value::<TrustedCi>(list).ok())
        .unwrap_or_default()
        .github_repository_ids
        .into_iter()
        .map(u64::from)
        .collect())
}

/// Whether `test` is a shell script, which writes its own verdict.
///
/// The code it tests can print `ok: <id>` as well, so the verdict does not show that the test
/// passed. Such a test needs a result that the tested code cannot write.
fn is_shell_test(test: &str) -> bool {
    test.split("::")
        .next()
        .is_some_and(|file| file.trim_end().ends_with(".sh"))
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
    pub const WORKFLOW: &str = ".github/workflows/scenario-attest-main.yml";
    pub const WORKFLOW_FILE: &str = "scenario-attest-main.yml";
    pub const JOB: &str = "Scenario attestation (main)";
    pub const FILE: &str = "scenario-attestation.json";
    /// The run that executed the tests; a record without it proves nothing.
    pub const TEST_WORKFLOW: &str = ".github/workflows/ci-public.yml";
    /// Every workflow a record may name as the source of its results.
    pub const SOURCES: [&str; 2] = [TEST_WORKFLOW, ".github/workflows/web.yml"];
    /// The jobs of [`TEST_WORKFLOW`] that run the Rust suite: `checks-shard (1)` to this number. The
    /// producer requires the results of the same shards (`PUSH_SHARDS`).
    pub const SHARDS: u64 = 8;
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
        pub sources: Vec<Source>,
        pub scenarios: Vec<Row>,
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

/// One run whose test results the record was made from: the merge queue's, or, when the queue did not
/// test the commit, the push run on the default branch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AttestationSource {
    /// The workflow file.
    pub workflow: String,
    /// The GitHub Actions run id.
    pub run_id: u64,
    /// The run's attempt.
    pub run_attempt: u64,
    /// The branch GitHub ran it on. A merge-queue branch names its pull request.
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
    /// The producer's workflow file.
    pub workflow: String,
    /// The producer's GitHub Actions run id.
    pub ci_run_id: u64,
    /// The producer run's attempt.
    pub ci_run_attempt: u64,
    /// When that attempt started.
    pub ci_run_started_at: DateTime<Utc>,
    /// The artifact that holds the record.
    pub artifact_id: u64,
    /// The artifact's `sha256:` digest, equal to that of the bytes read.
    pub artifact_digest: String,
    /// The runs that executed the tests.
    pub sources: Vec<AttestationSource>,
    /// The merged pull requests that name the work package, all contained in the commit.
    pub merged_work: Vec<MergedWork>,
    /// The result of every scenario the step names.
    pub scenarios: Vec<ScenarioResult>,
}

/// One merged pull request of the work package.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MergedWork {
    /// Its number.
    pub pull_request: i64,
    /// The commit that merged it.
    pub merge_commit: String,
    /// Set when it was merged into another branch first, which a later pull request squashed into
    /// the default branch: that later one, whose own commits contain this merge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brought_by: Option<BroughtBy>,
}

/// The pull request that brought merged work to the default branch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BroughtBy {
    /// Its number.
    pub pull_request: i64,
    /// The commit that merged it, which the tested commit contains.
    pub merge_commit: String,
}

/// The card's scenario beside the one in the work package's issue.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct IssueComparison {
    /// The issue's number.
    pub number: u64,
    /// When the issue last changed, as GitHub says it. Its author can change it too.
    pub last_changed: String,
    /// What the issue says about this scenario.
    pub text: IssueText,
}

/// What a work package's issue says about one scenario of the card.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum IssueText {
    /// The issue has no scenario text at all, so nothing can be compared.
    None,
    /// The issue states the same scenario.
    Same,
    /// The issue states scenarios, and not this one, or with another text.
    Differs,
}

/// A failure of the same test on a later commit of the default branch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NewerFailure {
    /// The later commit.
    pub commit: String,
    /// The producer's GitHub Actions run for it.
    pub ci_run_id: u64,
    /// The producer's note on that result.
    pub detail: String,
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
    /// The scenario beside the work package's issue. Absent when there is no issue to compare with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<IssueComparison>,
    /// Set when the test failed on the newest later commit that has a record. It does not undo the
    /// result; the approver must see it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_on_newer_commit: Option<NewerFailure>,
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

/// The GitHub permission a read needs.
#[derive(Clone, Copy)]
enum Needs {
    /// The runs, their jobs and their artifacts.
    Actions,
    /// The repository and its commits.
    Contents,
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
        if passing || error.retryable() {
            return Stop::Outage(error.to_string());
        }
        let (permission, missing) = match self {
            Self::Actions => ("Actions: read", "ci_evidence_actions_read_missing"),
            Self::Contents => ("Contents: read", "ci_evidence_contents_read_missing"),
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
                "ci_evidence_github_not_found",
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
    repository: store::repository::RepositoryRecord,
    /// The merged pull requests of the repository that name the work package.
    merged_work: Vec<store::work_package_lineage::PullRequestFact>,
    /// The merged pull requests from the branches that work went into, and so on upwards.
    carriers: Vec<store::work_package_lineage::PullRequestFact>,
    /// The repositories whose CI the tenant believes.
    trusted: Vec<u64>,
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
    if step.action != SCENARIO_ATTESTATION || step.status != "running" {
        return Err(own_step());
    }
    if step.scenario_keys.is_empty() {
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
    if step.pinned_version != Some(spec_version) {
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
        if scenario.test.is_none() {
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
    let nodes: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT id, project_id FROM wbs_node
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'work_package'",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(card_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(database)?;
    let [(work_package_id, project_id)] = nodes.as_slice() else {
        return Err(refused(
            "ci_evidence_package_unbound",
            format!("the card belongs to {} work packages, not one", nodes.len()),
        ));
    };
    let repository =
        linked_repository_tx(&mut *conn, ctx.tenant, *project_id, spec_written_at).await?;
    let merged_work = store::work_package_lineage::merged_pull_requests_naming_tx(
        &mut *conn,
        ctx.tenant,
        repository.id,
        *work_package_id,
    )
    .await
    .map_err(database)?;
    let carriers = carriers_tx(&mut *conn, ctx.tenant, repository.id, &merged_work)
        .await
        .map_err(database)?;
    let trusted = trusted_repositories_tx(conn, ctx.tenant)
        .await
        .map_err(database)?;
    Ok(Subject {
        step_id,
        run_id,
        card_id,
        spec_version,
        spec_written_at,
        scenarios,
        work_package_id: *work_package_id,
        repository,
        merged_work,
        carriers,
        trusted,
        outage_spent: step.outage_spent,
    })
}

/// How many branches work may pass before the default one: a package's, its project's, its tranche's.
const MAX_LEVELS: usize = 4;

/// The merged pull requests that may have brought `work` further: from the branch it was merged into,
/// from the branch those were merged into, and so on.
async fn carriers_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    repository_id: Uuid,
    work: &[store::work_package_lineage::PullRequestFact],
) -> Result<Vec<store::work_package_lineage::PullRequestFact>, sqlx::Error> {
    let mut found = Vec::new();
    let mut asked = BTreeSet::new();
    let mut bases: Vec<String> = work.iter().map(|pull| pull.base_ref.clone()).collect();
    for _ in 0..MAX_LEVELS {
        bases.retain(|branch| asked.insert(branch.clone()));
        if bases.is_empty() {
            break;
        }
        let from = store::work_package_lineage::merged_pull_requests_from_tx(
            &mut *conn,
            tenant,
            repository_id,
            &bases,
        )
        .await?;
        bases = from.iter().map(|pull| pull.base_ref.clone()).collect();
        found.extend(from);
    }
    Ok(found)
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
    let (Some(link), true) = (links.pop(), count == 1) else {
        return Err(if count == 0 {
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
    if link.linked_at > spec_written_at {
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
    if !full_sha(&input.commit) {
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
    if repo_id == 0 || default_branch.is_empty() || !full_name.eq_ignore_ascii_case(&repo.slug()) {
        return Err(refused(
            "ci_evidence_repository_mismatch",
            format!("GitHub answers {} as {full_name:?}", repo.slug()),
        )
        .into());
    }
    if !subject.trusted.contains(&repo_id) {
        return Err(refused(
            "ci_evidence_repository_not_trusted",
            format!(
                "{full_name} (GitHub repository {repo_id}) is not on the tenant's list of \
                 repositories whose CI counts as proof: an admin of the tenant adds {repo_id} to \
                 `settings.{SETTINGS_KEY}.github_repository_ids` with tenants.update_settings"
            ),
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
    if !resolved || !matches!(text(&ahead, "/status"), "ahead" | "identical") {
        return Err(refused(
            "ci_evidence_commit_not_on_default_branch",
            format!("commit {commit} is not on {default_branch}"),
        )
        .into());
    }
    // A missing distance is not a distance of zero.
    let behind = ahead.pointer("/ahead_by").and_then(Value::as_u64);
    if behind.is_none_or(|behind| behind > MAX_BEHIND) {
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
    let merged_work = holds_the_work(github, repo, subject, default_branch, commit).await?;

    let producer = producer_run(github, repo, repo_id, default_branch, commit).await?;
    let jobs = jobs_of(github, repo, &producer).await?;
    let named: Vec<&Value> = jobs
        .iter()
        .filter(|job| text(job, "/name") == record::JOB)
        .collect();
    if !matches!(named.as_slice(), [job] if text(job, "/conclusion") == "success") {
        return Err(refused(
            "ci_evidence_job_not_successful",
            format!(
                "run {} has no successful job {:?}",
                producer.run_id,
                record::JOB
            ),
        )
        .into());
    }
    ran_after_spec(&producer, &jobs, subject.spec_written_at)?;
    let (artifact_id, artifact_digest, bytes) = download(github, repo, &producer, commit).await?;
    let record = parse(&bytes)?;
    if record.schema != record::SCHEMA
        || record.repository.id != repo_id
        || record.commit != commit
        || record.producer.workflow != record::WORKFLOW
        || record.producer.run_id != producer.run_id
        || record.producer.run_attempt != producer.run_attempt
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
        if !record::SOURCES.contains(&source.workflow.as_str()) {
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
        // A push to the default branch runs the suite when no merge-queue run tested the commit
        // (conveyor#4845).
        let pushed = text(&run, "/event") == "push";
        let expected = ExpectedRun {
            workflow: &source.workflow,
            event: if pushed { "push" } else { "merge_group" },
            commit,
            repo_id,
        };
        let now = expected.check(&run, |branch| {
            if pushed {
                branch == default_branch
            } else {
                branch.starts_with(&queue)
            }
        })?;
        if now.run_id != source.run_id || now.run_attempt != source.run_attempt {
            return Err(refused(
                "ci_evidence_source_rerun",
                format!(
                    "run {} was run again after the record was made: run all jobs of the {} run \
                     again too",
                    source.run_id,
                    record::WORKFLOW
                ),
            )
            .into());
        }
        let jobs = jobs_of(github, repo, &now).await?;
        ran_after_spec(&now, &jobs, subject.spec_written_at)?;
        if pushed && source.workflow == record::TEST_WORKFLOW {
            ran_every_shard(&now, &jobs)?;
        }
        if artifacts.is_empty() {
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
    let mut scenarios = results(&record.scenarios, subject)?;
    for result in &scenarios {
        holds_the_test(github, repo, commit, &result.test).await?;
    }
    let newer = newest_later_record(github, repo, default_branch, &producer).await?;
    let issues = package_issues(github, repo, subject.work_package_id).await?;
    for result in &mut scenarios {
        result.issue = subject
            .scenarios
            .iter()
            .find(|scenario| scenario.key == result.scenario)
            .and_then(|scenario| compare_with_issues(scenario, &issues));
        result.failed_on_newer_commit = newer
            .as_ref()
            .and_then(|(run_id, record)| failure_of(&result.test, *run_id, record));
    }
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
        workflow: producer.workflow,
        ci_run_id: producer.run_id,
        ci_run_attempt: producer.run_attempt,
        ci_run_started_at: producer.started_at,
        artifact_id,
        artifact_digest,
        sources,
        merged_work,
        scenarios,
    })
}

/// Whether commit `later` contains commit `earlier`, as GitHub's history says.
async fn contains(
    github: &GitHub,
    repo: &RepoRef,
    later: &str,
    earlier: &str,
) -> Result<bool, Stop> {
    if !full_sha(later) || !full_sha(earlier) {
        return Ok(false);
    }
    match github.compare(repo, earlier, later).await {
        // An unknown commit is an answer about the work, not about the credential.
        Err(GitHubError::NotFound { .. }) => Ok(false),
        Err(error) => Err(Needs::Contents.stop(error)),
        Ok(status) => Ok(matches!(status.as_str(), "ahead" | "identical")),
    }
}

/// The package's merged pull requests, all of which `commit` must contain.
///
/// Without them a test could pass on a commit that never had the work, or only a part of it.
async fn holds_the_work(
    github: &GitHub,
    repo: &RepoRef,
    subject: &Subject,
    default_branch: &str,
    commit: &str,
) -> Result<Vec<MergedWork>, Stop> {
    let package = subject.work_package_id;
    if subject.merged_work.is_empty() {
        return Err(refused(
            "ci_evidence_work_not_recorded",
            format!(
                "conveyor knows no merged pull request of {} that names work package {package} in \
                 its text, so nothing shows which commits hold the work: put the full id in the \
                 text of the pull request that merged it, and sync the repository's pull requests",
                repo.slug()
            ),
        )
        .into());
    }
    let mut held = Vec::with_capacity(subject.merged_work.len());
    for work in &subject.merged_work {
        let merge = work.merge_commit_sha.as_deref().unwrap_or_default();
        let brought_by = if contains(github, repo, commit, merge).await? {
            None
        } else if let Some(landed) =
            brought_by(github, repo, subject, default_branch, work, commit).await?
        {
            Some(landed)
        } else {
            return Err(refused(
                "ci_evidence_commit_without_work",
                format!(
                    "commit {commit} does not contain pull request #{} of work package {package}, \
                     merged as {merge:?} into {}, and conveyor knows no pull request that brought \
                     that merge to {default_branch}: record the result of a commit that has the \
                     work, and sync the repository's pull requests",
                    work.number, work.base_ref
                ),
            )
            .into());
        };
        held.push(MergedWork {
            pull_request: work.number,
            merge_commit: merge.to_owned(),
            brought_by,
        });
    }
    Ok(held)
}

/// The pull request that brought `work` to the default branch, when `work` was merged into another
/// branch first and that branch was squashed.
///
/// A squash keeps the content and drops the history, so the merge of a project's pull request is
/// no ancestor of anything on the default branch. The history that was squashed still shows it:
/// the pull request from the branch the work was merged into has that merge among its own
/// commits. Each step up needs that; a pull request that only names the package brings nothing.
async fn brought_by(
    github: &GitHub,
    repo: &RepoRef,
    subject: &Subject,
    default_branch: &str,
    work: &store::work_package_lineage::PullRequestFact,
    commit: &str,
) -> Result<Option<BroughtBy>, Stop> {
    let mut seen = BTreeSet::from([work.number]);
    let mut open = vec![work];
    while let Some(lower) = open.pop() {
        if lower.base_ref == default_branch {
            // It landed there itself, and the commit does not contain it.
            continue;
        }
        let merge = lower.merge_commit_sha.as_deref().unwrap_or_default();
        for upper in &subject.carriers {
            if upper.head_ref != lower.base_ref
                || seen.contains(&upper.number)
                || !contains(github, repo, &upper.head_sha, merge).await?
            {
                continue;
            }
            seen.insert(upper.number);
            let landed = upper.merge_commit_sha.as_deref().unwrap_or_default();
            if contains(github, repo, commit, landed).await? {
                return Ok(Some(BroughtBy {
                    pull_request: upper.number,
                    merge_commit: landed.to_owned(),
                }));
            }
            open.push(upper);
        }
    }
    Ok(None)
}

/// The issues that state the package's scenarios: labelled `work-package` and `wp:<full id>`.
///
/// An issue that conveyor may not read is no reason to refuse a test that ran. The approver then
/// reads that there is nothing to compare with.
async fn package_issues(
    github: &GitHub,
    repo: &RepoRef,
    package: Uuid,
) -> Result<Vec<Value>, Stop> {
    let suffix = format!("/issues?labels=work-package,wp:{package}&state=all&per_page=100");
    match read(github, repo, &suffix, "issues").await {
        Ok(Value::Array(mut issues)) => {
            // GitHub lists pull requests as issues too.
            issues.retain(|issue| issue.get("pull_request").is_none());
            Ok(issues)
        }
        Ok(_) | Err(Stop::Refused(_)) => Ok(Vec::new()),
        Err(outage) => Err(outage),
    }
}

/// Compare a scenario of the card with the same scenario in the package's issues.
///
/// With several issues the worst answer counts, so a second issue cannot cover for the first.
fn compare_with_issues(
    scenario: &conveyor_domain::work_package_spec::Scenario,
    issues: &[Value],
) -> Option<IssueComparison> {
    use conveyor_domain::work_package_spec::{GHERKIN_BLOCK, says_the_same, scenarios_in_markdown};
    issues
        .iter()
        .map(|issue| {
            let body = text(issue, "/body");
            let same = scenarios_in_markdown(body)
                .iter()
                .any(|stated| says_the_same(stated, scenario));
            IssueComparison {
                number: number(issue, "/number"),
                last_changed: text(issue, "/updated_at").to_owned(),
                text: if same {
                    IssueText::Same
                } else if body.lines().any(|line| line.trim() == GHERKIN_BLOCK) {
                    IssueText::Differs
                } else {
                    IssueText::None
                },
            }
        })
        .max_by_key(|compared| compared.text)
}

/// Refuse a test that is not in its file on `commit`.
async fn holds_the_test(
    github: &GitHub,
    repo: &RepoRef,
    commit: &str,
    test: &str,
) -> Result<(), Stop> {
    let (file, name) = test.split_once("::").unwrap_or((test, ""));
    let content = match github.file_at(repo, file, Some(commit)).await {
        Ok(found) => String::from_utf8_lossy(&found.content).into_owned(),
        Err(GitHubError::NotFound { .. }) => String::new(),
        Err(error) => return Err(Needs::Contents.stop(error)),
    };
    if defines(file, name, &content) {
        return Ok(());
    }
    Err(refused(
        "ci_evidence_test_not_in_commit",
        format!("{file} on commit {commit} holds no test {name:?}"),
    )
    .into())
}

/// Whether a test file defines the test: a Rust function, a Python class and method, or the text of
/// a browser test's name.
fn defines(file: &str, name: &str, content: &str) -> bool {
    let last = name.rsplit("::").next().unwrap_or_default();
    if last.is_empty() {
        return false;
    }
    if file.ends_with(".rs") {
        return content.contains(&format!("fn {last}("));
    }
    if file.ends_with(".py") {
        let (class, method) = last.split_once('.').unwrap_or((last, ""));
        let held = |keyword: &str, name: &str| {
            content.lines().any(|line| {
                line.trim_start()
                    .strip_prefix(keyword)
                    .and_then(|rest| rest.strip_prefix(name))
                    .is_some_and(|rest| rest.starts_with(['(', ':']))
            })
        };
        return held("class ", class) && (method.is_empty() || held("def ", method));
    }
    content.contains(last)
}

/// The newest record of a commit after the one `run` is for, with its run id.
///
/// It is shown to the approver and never decides, so a record that cannot be read is passed over.
async fn newest_later_record(
    github: &GitHub,
    repo: &RepoRef,
    default_branch: &str,
    run: &AttestationSource,
) -> Result<Option<(u64, record::Record)>, Stop> {
    const LOOKED_AT: usize = 5;
    let branch = crate::integrations::github::encode_component(default_branch);
    let listed = read(
        github,
        repo,
        &format!(
            "/actions/workflows/{}/runs?branch={branch}&event=push&status=completed&per_page=20",
            record::WORKFLOW_FILE
        ),
        "workflow",
    )
    .await?;
    let mut later: Vec<&Value> = items(&listed, "/workflow_runs")
        .iter()
        .filter(|seen| {
            number(seen, "/id") > run.run_id
                && text(seen, "/path") == record::WORKFLOW
                && text(seen, "/event") == "push"
                && text(seen, "/head_branch") == default_branch
        })
        .collect();
    later.sort_by_key(|seen| std::cmp::Reverse(number(seen, "/id")));
    for seen in later.into_iter().take(LOOKED_AT) {
        let commit = text(seen, "/head_sha");
        let candidate = AttestationSource {
            run_id: number(seen, "/id"),
            ..run.clone()
        };
        let bytes = match download(github, repo, &candidate, commit).await {
            Ok((_, _, bytes)) => bytes,
            Err(Stop::Refused(_)) => continue,
            Err(outage) => return Err(outage),
        };
        if let Ok(record) = parse(&bytes)
            && record.commit == commit
        {
            return Ok(Some((candidate.run_id, record)));
        }
    }
    Ok(None)
}

/// The failure of `test` in a later record.
fn failure_of(test: &str, run_id: u64, record: &record::Record) -> Option<NewerFailure> {
    record
        .scenarios
        .iter()
        .find(|row| row.test.as_deref() == Some(test) && !row.passed)
        .map(|row| NewerFailure {
            commit: record.commit.clone(),
            ci_run_id: run_id,
            detail: row.detail.clone(),
        })
}

/// The jobs of a run's attempt.
async fn jobs_of(
    github: &GitHub,
    repo: &RepoRef,
    run: &AttestationSource,
) -> Result<Vec<Value>, Stop> {
    let listed = read(
        github,
        repo,
        &format!(
            "/actions/runs/{}/attempts/{}/jobs?per_page=100",
            run.run_id, run.run_attempt
        ),
        "run",
    )
    .await?;
    let jobs = items(&listed, "/jobs");
    if number(&listed, "/total_count") != jobs.len() as u64 {
        return Err(refused(
            "ci_evidence_run_refused",
            format!("GitHub lists only some of the jobs of run {}", run.run_id),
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
) -> Result<(), ActionError> {
    if run.started_at <= spec_written_at {
        return Err(refused(
            "ci_evidence_run_older_than_spec",
            format!(
                "run {} of {} started at {}, before the card's spec was written at {}: this needs \
                 a new merge into the default branch, or `Re-run all jobs` of the test runs and \
                 then of the {} run; starting only a new conveyor run does not help",
                run.run_id,
                run.workflow,
                run.started_at.to_rfc3339(),
                spec_written_at.to_rfc3339(),
                record::WORKFLOW
            ),
        ));
    }
    let kept = jobs
        .iter()
        .filter(|job| text(job, "/conclusion") != "skipped")
        .find(|job| time(job, "/started_at").is_none_or(|started| started < run.started_at));
    if let Some(job) = kept {
        return Err(refused(
            "ci_evidence_run_partial",
            format!(
                "job {:?} of run {} was not run by attempt {}: use `Re-run all jobs`, not only \
                 the failed ones, and then the same for the {} run",
                text(job, "/name"),
                run.run_id,
                run.run_attempt,
                record::WORKFLOW
            ),
        ));
    }
    Ok(())
}

/// Refuse a push run that did not execute the whole Rust suite. Such a run skips its shards when the
/// merge queue proved the commit, and still ends as a success.
fn ran_every_shard(run: &AttestationSource, jobs: &[Value]) -> Result<(), ActionError> {
    let missing: Vec<String> = (1..=record::SHARDS)
        .map(|number| format!("checks-shard ({number})"))
        .filter(|name| {
            !jobs
                .iter()
                .any(|job| text(job, "/name") == name && text(job, "/conclusion") == "success")
        })
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(refused(
        "ci_evidence_suite_not_run",
        format!(
            "push run {} did not run the whole test suite: {} did not succeed in it",
            run.run_id,
            missing.join(", ")
        ),
    ))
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
        if number(&artifact, "/workflow_run/id") != run.run_id
            || time(&artifact, "/created_at").is_none_or(|made| made < run.started_at)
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
    let [row] = named.as_slice() else {
        return Err(refused(
            "ci_evidence_scenario_missing",
            format!(
                "the record holds {} rows for {verify}, not one",
                named.len()
            ),
        ));
    };
    if !record::PACKAGE_CHECKS.contains(&row.work_package_check.as_str())
        || !row.work_packages.iter().any(|named| named == package)
    {
        return Err(refused(
            "ci_evidence_other_work_package",
            format!("the record does not bind {verify} to work package {package}"),
        ));
    }
    only_this_package(rows, row, package)?;
    if !class_counts(&row.evidence_class) {
        return Err(refused(
            "ci_evidence_not_executed",
            format!(
                "{verify} is {:?}, not a test that ran: {}",
                row.evidence_class, row.detail
            ),
        ));
    }
    if !row.passed {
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
    if is_shell_test(&test) {
        return Err(refused(
            "ci_evidence_shell_test",
            format!(
                "{verify} is tested by the shell script {test}, whose result the tested code could \
                 print itself: bind a Rust, Python or browser test"
            ),
        ));
    }
    if !is_named_test(scenario, &test) {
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
        issue: None,
        failed_on_newer_commit: None,
    })
}

/// Refuse a row whose proof another work package also relies on: the row names both, or another
/// row binds the same test to the other one.
///
/// Every row counts, also one that did not pass: it says what the other package will rely on.
fn only_this_package(
    rows: &[record::Row],
    row: &record::Row,
    package: &str,
) -> Result<(), ActionError> {
    let other = rows
        .iter()
        .filter(|other| other.id == row.id || (row.test.is_some() && other.test == row.test))
        .find_map(|other| {
            let named = other.work_packages.iter().find(|named| *named != package)?;
            Some((&other.id, named))
        });
    other.map_or(Ok(()), |(id, named)| {
        Err(refused(
            "ci_evidence_shared",
            format!(
                "{} is proven by a test that work package {named} relies on too, by {id}: each \
                 package needs a test of its own",
                row.id
            ),
        ))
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
        let (Some(started_at), true) = (started_at, own && run_id > 0 && run_attempt > 0) else {
            return Err(refused(
                "ci_evidence_run_refused",
                format!(
                    "run {run_id} is not this repository's own {} run of {} on commit {}",
                    self.event, self.workflow, self.commit
                ),
            ));
        };
        let (status, conclusion) = (text(run, "/status"), text(run, "/conclusion"));
        if status != "completed" || conclusion != "success" {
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

/// The producer's run for `commit`. Every run it has for the commit must have succeeded, so a
/// later failure is never hidden by an earlier success.
async fn producer_run(
    github: &GitHub,
    repo: &RepoRef,
    repo_id: u64,
    default_branch: &str,
    commit: &str,
) -> Result<AttestationSource, Stop> {
    let listed = read(
        github,
        repo,
        &format!(
            "/actions/workflows/{}/runs?head_sha={commit}&per_page=100",
            record::WORKFLOW_FILE
        ),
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
    let expected = ExpectedRun {
        workflow: record::WORKFLOW,
        event: "push",
        commit,
        repo_id,
    };
    let mut newest: Option<AttestationSource> = None;
    for run in runs {
        let run = expected.check(run, |branch| branch == default_branch)?;
        if newest.as_ref().is_none_or(|seen| seen.run_id < run.run_id) {
            newest = Some(run);
        }
    }
    newest.ok_or_else(|| {
        refused(
            "ci_evidence_run_missing",
            format!("{} has no run for commit {commit}", record::WORKFLOW),
        )
        .into()
    })
}

// ── the artifact ────────────────────────────────────────────────────────────────────────────

/// The run's record: the artifact id, its digest and the unpacked file.
async fn download(
    github: &GitHub,
    repo: &RepoRef,
    run: &AttestationSource,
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
    if artifact.pointer("/expired").and_then(Value::as_bool) != Some(false) {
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
        || text(artifact, "/workflow_run/head_sha") != commit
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
    if digest_of(&archive) != digest {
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
    if short(end + 8)? != 1 || short(end + 10)? != 1 {
        return Err("the archive does not hold exactly one file");
    }
    let entry = long(end + 16)? as usize;
    if entry >= end || long(entry)? != 0x0201_4b50 {
        return Err(DAMAGED);
    }
    let name_end = entry + 46 + short(entry + 28)?;
    if archive.get(entry + 46..name_end) != Some(name.as_bytes()) {
        return Err("the archive holds another file");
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
    /// The test already closed another card.
    Shared,
    /// The tenant does not believe this repository's CI, or no longer does.
    Untrusted,
    /// The work package's issue states another text, and no approved change allows that.
    DiffersFromIssue,
}

impl Verdict {
    /// Why the step does not prove its scenario, as a refusal says it.
    pub(crate) fn reason(self) -> &'static str {
        match self {
            Self::Proves => "the step proves the scenario",
            Self::NoRecord => {
                "the step stores no complete CI result of a test that ran the scenario and passed"
            }
            Self::Elsewhere => {
                "the step's CI result is for another card, work package, scenario or spec version"
            }
            Self::Altered => {
                "the step's recorded output was edited afterwards, so it no longer shows what ran"
            }
            Self::Shared => {
                "the step's CI result is of a test that already closed another card, and each work \
                 package needs a test of its own"
            }
            Self::Untrusted => {
                "the step's CI result is of a repository that is not on the tenant's list of \
                 repositories whose CI counts as proof"
            }
            Self::DiffersFromIssue => {
                "the card's scenario differs from the work package's issue: make them the same and \
                 record the result again, or request a change (changes.request) whose text names \
                 the full work package id and the scenario as @verify=<id>, and have it approved"
            }
        }
    }
}

/// The field of a gate's evidence item that holds the CI results it rests on.
pub(crate) const RESULTS: &str = "ci_results";

/// One test of one repository, as an approved gate's evidence stores it.
fn tested(repository: &Value, test: &str) -> Value {
    serde_json::json!({"github_repository_id": repository, "test": test})
}

/// Let the approvals that rest on the same tests run one after the other.
///
/// Two of them at once would each see no other approved gate in [`closed_another_tx`]. The lock
/// lasts until the transaction ends, so whoever comes second reads what the first one decided. The
/// order is fixed, so two gates that share several tests cannot wait for each other.
pub(crate) async fn lock_tests_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    evidence: &[Value],
) -> Result<(), sqlx::Error> {
    let tests: BTreeSet<String> = evidence
        .iter()
        .flat_map(|item| items(item, "/ci_results"))
        .map(|result| {
            format!(
                "ci-evidence/{}/{}/{}",
                tenant.as_uuid(),
                number(result, "/github_repository_id"),
                text(result, "/test")
            )
        })
        .collect();
    for test in tests {
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(test)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

/// Whether an approved gate of another card rests on this test.
///
/// The record shows only the rows of one commit. A manifest that moves a test from a closed
/// package to the next one passes there and is refused here.
async fn closed_another_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    repository: u64,
    test: &str,
) -> Result<bool, sqlx::Error> {
    let evidence = serde_json::json!([{RESULTS: [tested(&repository.into(), test)]}]);
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM approval
                         WHERE tenant_id = $1 AND gate = $2 AND status = 'approved'
                           AND card_id <> $3 AND meta -> 'evidence' @> $4)",
    )
    .bind(tenant.as_uuid())
    .bind(crate::board::CARD_DONE_GATE)
    .bind(card_id)
    .bind(evidence)
    .fetch_one(conn)
    .await
}

/// What the approver reads about the card's scenario and the work package's issue.
///
/// Only a CI result has read the issue. Conveyor's own copy of an issue holds no text.
fn beside_issue(results: &[Value]) -> String {
    let compared = results
        .iter()
        .filter_map(|result| {
            serde_json::from_value::<IssueComparison>(result.get("issue")?.clone()).ok()
        })
        .max_by_key(|compared| compared.text);
    let Some(issue) = compared else {
        return "no issue on record to compare with".to_owned();
    };
    let what = match issue.text {
        IssueText::None => "nothing to compare with, the issue states no scenario text",
        IssueText::Same => "same as the issue",
        IssueText::Differs => "differs from the issue",
    };
    format!(
        "{what} (#{}, last changed {})",
        issue.number, issue.last_changed
    )
}

/// Show the approver whose CI a cited result is from, which commit and merged work it is for, when it
/// was tested, whether the test failed later, and who the review entry says read the test.
///
/// The default branch can move on after a result was recorded, and the result stays valid, so
/// whoever accepts the work must see its age. `reviewed_by` is free text in the repository that
/// its own maker may write. It has no weight here, and the approver is told that nobody checked it. [`closed_another_tx`] reads the stored tests.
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
                let mut shown = tested(&output["github_repository_id"], text(result, "/test"));
                shown["github_repository"] = output["github_repository"].clone();
                shown["commit"] = output["commit"].clone();
                shown["merged_work"] = output["merged_work"].clone();
                shown["ci_run_id"] = output["ci_run_id"].clone();
                shown["ci_run_started_at"] = output["ci_run_started_at"].clone();
                shown["review"] = Value::from("not checked");
                shown["reviewed_by_unchecked"] = result["review"]["reviewed_by"].clone();
                if let Some(issue) = result.get("issue") {
                    shown["issue"] = issue.clone();
                }
                if let Some(failure) = result.get("failed_on_newer_commit") {
                    shown["failed_on_newer_commit"] = failure.clone();
                }
                shown
            })
            .collect();
        let Some(item) = item.as_object_mut() else {
            continue;
        };
        item.insert("issue".to_owned(), Value::from(beside_issue(&results)));
        if !results.is_empty() {
            item.insert(RESULTS.to_owned(), Value::Array(results));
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
    if step.version != 1 || step.output_hash.as_deref() != Some(written.as_str()) {
        return Ok(Verdict::Altered);
    }
    let Ok(proof) = serde_json::from_value::<ScenarioAttestationOut>(output) else {
        return Ok(Verdict::NoRecord);
    };
    let complete = proof.schema == OUTPUT_SCHEMA
        && proof.workflow == record::WORKFLOW
        && full_sha(&proof.commit)
        && sha256_digest(&proof.artifact_digest)
        && proof.github_repository_id > 0
        && proof.ci_run_id > 0
        && proof.ci_run_attempt > 0
        && proof.artifact_id > 0
        && !proof.merged_work.is_empty();
    if !complete {
        return Ok(Verdict::NoRecord);
    }
    let mut named = proof
        .scenarios
        .iter()
        .filter(|result| result.scenario == scenario.key);
    let (Some(result), None) = (named.next(), named.next()) else {
        return Ok(Verdict::Elsewhere);
    };
    if !class_counts(&result.evidence_class) || !result.passed || is_shell_test(&result.test) {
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
    if !here {
        return Ok(Verdict::Elsewhere);
    }
    let repository = proof.github_repository_id;
    if !trusted_repositories_tx(&mut *conn, tenant)
        .await?
        .contains(&repository)
    {
        return Ok(Verdict::Untrusted);
    }
    if closed_another_tx(&mut *conn, tenant, card_id, repository, &result.test).await? {
        return Ok(Verdict::Shared);
    }
    let differs = result
        .issue
        .as_ref()
        .is_some_and(|issue| issue.text == IssueText::Differs);
    if differs
        && !change_allows_tx(
            conn,
            tenant,
            card_id,
            proof.work_package_id,
            &scenario.verify,
        )
        .await?
    {
        return Ok(Verdict::DiffersFromIssue);
    }
    Ok(Verdict::Proves)
}

/// Whether an approved change of the card's project names this scenario of this work package.
///
/// It must be requested after the card's spec was last written, so an old change never covers a
/// later text. What counts is the text the approver decided on, which the gate stores: the change
/// itself can still be edited afterwards.
async fn change_allows_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    work_package_id: Uuid,
    verify: &str,
) -> Result<bool, sqlx::Error> {
    let approved: Vec<String> = sqlx::query_scalar(
        "SELECT a.meta ->> 'change_text'
           FROM approval a
           JOIN project_register_item r
             ON r.tenant_id = a.tenant_id AND r.id::text = a.meta ->> 'change_id'
            AND r.kind = 'change'
           JOIN wbs_node n
             ON n.tenant_id = r.tenant_id AND n.project_id = r.project_id AND n.id = $3
           JOIN work_package_spec w ON w.tenant_id = a.tenant_id AND w.card_id = $2
          WHERE a.tenant_id = $1 AND a.gate = 'change' AND a.status = 'approved'
            AND a.created_at > w.updated_at AND a.meta ->> 'change_text' IS NOT NULL",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(work_package_id)
    .fetch_all(conn)
    .await?;
    let package = work_package_id.to_string();
    Ok(approved
        .iter()
        .any(|text| text.to_lowercase().contains(&package) && names_scenario(text, verify)))
}

/// Whether `text` holds the tag `@verify=<id>` of exactly this id.
fn names_scenario(text: &str, verify: &str) -> bool {
    text.split("@verify=").skip(1).any(|rest| {
        let id: &str = rest
            .split(|c: char| !(c.is_ascii_alphanumeric() || "._:-".contains(c)))
            .next()
            .unwrap_or_default();
        id == verify || id.trim_end_matches(['.', ':']) == verify
    })
}
