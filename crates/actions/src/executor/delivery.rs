#![forbid(unsafe_code)]
//! The `delivery` run executor (ADR 0043 / ADR 0044; grounded status overview 2026-12-27 §2.1 C1).
//!
//! One bound work-package run is driven through the external `coding` service's existing actions
//! and the GitHub gateway, every call through the action registry:
//!
//! 1. `coding_workspaces.create` — a workspace seeded from the development project's lane
//!    (the branch the pull request will merge), so the check and test jobs run over the change
//!    under test, never the base branch; the response's `base_commit` (the lane commit the
//!    workspace was made from) and `revision` are recorded in the step's output, and both jobs
//!    pin that `revision` in their `source` so a workspace that moved is refused by the coding
//!    service (`revision_conflict`). A lane ref the coding service
//!    cannot resolve (its `workspace_git_not_found` 404) fails the run `delivery_lane_missing`;
//! 2. `coding_jobs.create` (`check`) and its `coding_jobs.get` poll — the implement leg;
//! 3. `coding_jobs.create` (`test`) and its poll — the test run over that same workspace; this
//!    terminal document is the step that carries the run's `scenario_keys` plan, and it must
//!    report executed tests > 0 (a job that succeeded with zero executed tests fails the run
//!    `delivery_test_failed`);
//! 4. `github.pulls_create` — the pull request from the development project's lane to
//!    `project/<KEY>`. Its head sha must equal the workspace's `base_commit` (tested code =
//!    merged code); a head that is another commit fails the run `delivery_head_moved` before
//!    any record, gate or merge. A 422 because an open pull request already exists for the same
//!    head, base and head sha adopts that pull request instead of failing; a pull request with
//!    the same head/base names but another head sha (a fork, or a moved lane) is never adopted;
//! 5. `development_projects.record_step` for `branch`, `pull_request` and `ci`, the last one from
//!    GitHub's own check runs at the pull request's head sha and nothing else;
//! 6. the human review gate (`development_projects.review`): the run parks `waiting_approval`;
//! 7. the human merge gate (`development_projects.merge_gate`): the run parks again;
//! 8. `github.pulls_merge`, squashed and pinned to that head sha, then
//!    `development_projects.record_step` for `merge`. CI is read again at the head just before
//!    the merge: a red check or a head that moved since the gate refuses the merge. A pull request
//!    that GitHub already merged at exactly that head into `project/<KEY>` (the answer was lost) is
//!    not merged again;
//! 9. `delivery.receipt` — the run's receipt, then the run finishes `succeeded`.
//!
//! Every leg is one `run_step` row at its own position (attempt 1); a retried dispatch skips the
//! rows already `succeeded` and replays from the first unfinished one. Every external call is
//! idempotent by `run:<run_id>:step:<position>` (the poll reads carry no key, so each poll reaches
//! the destination), and the release's canonical tool grants are checked before the first call.
//!
//! **The coding service has no implement job kind.** `coding/src/domain.rs:JobKind` has no
//! `implement` variant; the implement leg is the `check` job (the pre-commit gate: format, clippy
//! and the test suite in one Pod over the workspace) and the test leg is `test`. Both jobs run
//! over the workspace seeded from the development project's lane (`ctx.lane`), the content the
//! pull request will merge — a broken change fails the test job `delivery_test_failed` before
//! any pull request opens. The `github_op` delivery job is not used: the pull request is opened
//! through `github.pulls_create` so the conveyor owns the base branch (`project/<KEY>`) and the
//! head sha it later merges.
//!
//! **CI is GitHub's verdict, never the coding service's.** The `check` and `test` jobs are recorded
//! as the coding jobs they are (steps 2–5) and prove nothing about CI. Before the `pull_request`,
//! `ci` and `merge` records the chain runs `development_projects.sync_github`, so
//! `development_projects.record_step` verifies each one against synced facts. The `ci` step is
//! recorded `green` only when every check run on the head sha passed and every check the
//! repository's `dev.gate_set` requires is among them; its `run_id` is the Actions workflow run of
//! the first required check (`check-run:<id>` for a check that is not an Actions job, which
//! `development_projects.close` does not resolve). A failing check fails the run
//! `delivery_ci_red`, and a head that moved fails it `delivery_ci_stale`. A required check with no
//! run at the head is retried once, because GitHub creates check runs after the pull request
//! opens; still absent, it fails the run `delivery_ci_missing`, or `delivery_ci_stale` when the
//! pull request's checks exist only on another sha.
//!
//! **Never self-approve.** The two gates are `approval` rows opened on the run itself
//! (`kind = "development"`, `project_id` = the run's project, `meta.development_project_id` = the
//! chartered project), so the existing decision writer's separation rule (implementer != decider,
//! requester != decider) and the existing gate readers (`development_projects.record_step` merge,
//! `development_projects.merge_gate`) see them. A person decides through `approvals.decide`; the
//! decision settles the run `running` and re-enqueues `run.execute` (`control/approvals.rs`). An
//! action-invoked gate is project-scoped (`run_id = NULL`) and would not resume the run, which is
//! why the executor opens the gate itself.
//!
//! **Typed refusals before any external call** — `delivery_card_missing`,
//! `work_package_spec_missing`, `delivery_project_missing`, `delivery_repo_missing`,
//! `delivery_repo_mismatch`, `development_project_missing`, `delivery_grant_missing`,
//! `delivery_repository_unregistered`, `delivery_repository_credential_missing`,
//! `delivery_required_checks_missing`, `delivery_gate_conflict` — finish the run `failed` with the class and write no step (a gate
//! conflict is raised before its gate step is started). Two refusals are observed after their
//! step starts and fail the run before any gate or merge: `delivery_lane_missing` (the coding
//! service answered 404 for the lane ref at step 1) and `delivery_head_moved` (the pull request
//! head is not the workspace's `base_commit` at step 6).
//!
//! **Polling is deferred, never a sleep loop.** `coding_jobs.get` is read once per dispatch; a
//! job still `queued`/`running`/`pending` returns a `deferred` outcome, so the worker
//! re-dispatches `run.execute` on the SAME attempt (no attempt spent) after `RETRY_AFTER` 30 s.
//! GitHub checks still running at the head sha, and a pull request or merge GitHub does not list
//! yet, return the same deferred outcome. The waiting on one step is bounded by ONE overall
//! deadline anchored on that step's first `created_at` (set once when the step starts; polling
//! re-runs the step but never moves it) and the run's latest gate decision, so time parked at a
//! human gate restarts the window while polling does not: past it the run fails typed
//! `delivery_deadline_exceeded` instead of deferring again. The deadline is checked only when a
//! dispatch is about to defer, never on a dispatch that is moving the chain forward. A job that
//! ended in a failure status fails it
//! `delivery_implement_failed` or `delivery_test_failed`.
//!
//! **Gates are bound to the head they judged.** Every gate's `meta.head_sha` records the commit
//! the gate was opened for; an approval for another commit never counts for the current head,
//! and an approved gate for another head never blocks a later gate or run.
//!
//! **The change may be written here first.** A release that enables `coding.workspace_apply` asks
//! conveyor's own agent to write the change and push it to the lane before step 1 ([`authoring`],
//! `docs/plans/delivery-authoring-step.md`). Its rows come first and the chain's positions follow
//! them ([`Delivery::at`]); the chain judges that commit exactly as it judges a pushed one. Without
//! the grant nothing changes.
//!
//! **Not closed.** `development_projects.close` requires the rollback_plan, deploy and live_verify
//! steps and an approved deploy gate, which this chain does not run; the run ends `succeeded` with the
//! `delivery.receipt` step carrying the pull request, the merge sha and the two approval ids.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;

use chrono::Utc;
use conveyor_auth::Role;
use conveyor_domain::development::{CiVerdict, Step};
use conveyor_domain::executor::ExecutorKind;
use conveyor_domain::organisation::ReleaseAnatomy;
use conveyor_domain::{ApprovalStatus, RunStatus, TenantId};
use conveyor_store as store;
use conveyor_store::github_channel::GithubCheckRunFact;
use conveyor_store::repository::RepositoryRecord;
use conveyor_store::work_package_spec::WorkPackageSpecRecord;
use conveyor_store::workflow::run::{NewWorkflowStep, RunStepRow};
use conveyor_workflow::trace::hash_value;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::development::{
    GATE_KIND, MERGE_GATE, REVIEW_GATE, RequiredChecks, required_checks_tx,
    required_checks_verdict, resolve_repository_by_slug, synced_ci_verdict,
};
use crate::integrations::github::{GitHub, GitHubError, PullStatus, RepoRef};
use crate::invoke::{ActionError, Authority, InvokeRequest, invoke};
use crate::registry::registry;
use crate::sources::IntegrationSources;
use crate::spec::{Effect, admitted_by};

use super::evidence_bridge::step_out_json;
use super::{ExecutorFailure, RunExecutor, RunRequest, finish_failed, finish_succeeded, rework};

#[path = "authoring.rs"]
pub(super) mod authoring;

/// The step positions of the chain. Every step is one `run_step` row at attempt 1.
const STEP_WORKSPACE: i32 = 1;
const STEP_IMPLEMENT_CREATE: i32 = 2;
const STEP_IMPLEMENT_POLL: i32 = 3;
const STEP_TEST_CREATE: i32 = 4;
const STEP_TEST_POLL: i32 = 5;
const STEP_PULL_REQUEST: i32 = 6;
const STEP_BRANCH_RECORD: i32 = 7;
const STEP_PULL_REQUEST_RECORD: i32 = 8;
const STEP_CI_RECORD: i32 = 9;
const STEP_REVIEW_GATE: i32 = 10;
const STEP_MERGE_GATE: i32 = 11;
const STEP_MERGE: i32 = 12;
const STEP_MERGE_RECORD: i32 = 13;
const STEP_RECEIPT: i32 = 14;

/// One operation the chain needs from the run's release, with the effect the grant must admit.
pub struct RequiredGrant {
    /// The canonical tool name (`<toolkit>.<tool_key>`, the broker's `call.tool`).
    pub op: &'static str,
    /// The effect class of the action the op dispatches.
    pub effect: Effect,
}

/// Every grant the chain needs. A release that declares none, or lacks one of these enabled and
/// covering its effect, is refused `delivery_grant_missing` before any external call.
pub const REQUIRED_GRANTS: [RequiredGrant; 5] = [
    RequiredGrant {
        op: "coding.workspace_create",
        effect: Effect::Write,
    },
    RequiredGrant {
        op: "coding.jobs_create",
        effect: Effect::Write,
    },
    RequiredGrant {
        op: "coding.jobs_get",
        effect: Effect::Read,
    },
    RequiredGrant {
        op: "github.pulls_create",
        effect: Effect::Write,
    },
    RequiredGrant {
        op: "github.pulls_merge",
        effect: Effect::Write,
    },
];

/// The coding job statuses that mean the job is still moving.
const NONTERMINAL: [&str; 3] = ["queued", "running", "pending"];

/// The overall deadline of the delivery chain's automated waiting on one step, anchored on that
/// step's first `created_at` (polling re-runs the step but never moves `created_at`) and the
/// run's latest gate decision: a poll that never settles fails the run
/// `delivery_deadline_exceeded` rather than deferring forever, while time parked at a human gate
/// restarts the window.
const DELIVERY_DEADLINE_SECS: i64 = 6 * 3600;

/// The built-in `delivery` executor.
pub struct DeliveryExecutor;

impl RunExecutor for DeliveryExecutor {
    fn kind(&self) -> ExecutorKind {
        ExecutorKind::delivery()
    }

    fn execute<'a>(
        &'a self,
        request: RunRequest<'a>,
    ) -> Pin<Box<dyn Future<Output = Result<(), ExecutorFailure>> + Send + 'a>> {
        Box::pin(run(request))
    }
}

/// Why the chain stopped before the run reached a terminal status.
enum Stop {
    /// A typed refusal finished the run `failed`; the dispatch is done.
    Finished,
    /// The queue comes back to the job: the failure carries the detail and whether it is a
    /// retry (spending an attempt) or a deferred continuation (spending none).
    Retry(ExecutorFailure),
}

impl From<ExecutorFailure> for Stop {
    fn from(failure: ExecutorFailure) -> Self {
        Stop::Retry(failure)
    }
}

/// What one human gate resolved to.
enum Gate {
    /// The gate is approved; its step is finished and the chain continues.
    Approved(Uuid),
    /// The gate is pending: the run is parked `waiting_approval` and the dispatch is done.
    Parked,
}

/// The facts every step reads: the run, its card, its chartered development project and the
/// branch pair the work package delivers on.
struct Delivery<'a> {
    pool: &'a PgPool,
    tenant: TenantId,
    app_key: &'a str,
    run_id: Uuid,
    project_id: Uuid,
    project_key: String,
    card_id: Uuid,
    actor_id: Uuid,
    development_project_id: Uuid,
    implementer_id: Uuid,
    gate_set: Value,
    repo: String,
    /// The registered repository whose synced facts back the pull request, CI and merge records.
    repository: RepositoryRecord,
    /// The check names the repository's gate set requires; never empty.
    required_checks: Vec<String>,
    base: String,
    lane: String,
    title: String,
    body: String,
    scenario_keys: Vec<String>,
    spec_version: i64,
    /// How many positions the authoring phase took before the chain; 0 when it did not run.
    offset: i32,
    /// The toolchain the chain's own jobs use, when it is not the coding service's default.
    profile: Option<String>,
}

impl Delivery<'_> {
    /// The run's step position of the chain's step `position`.
    fn at(&self, position: i32) -> i32 {
        self.offset + position
    }

    /// Name the toolchain in a job's request.
    fn with_profile(&self, mut request: Value) -> Value {
        if let Some(profile) = &self.profile {
            request["input"]["profile"] = json!(profile);
        }
        request
    }
}

fn db<E: std::fmt::Display>(error: E) -> ExecutorFailure {
    ExecutorFailure::retryable(format!("database: {error}"))
}

async fn run(request: RunRequest<'_>) -> Result<(), ExecutorFailure> {
    let (pool, tenant, app_key, run_id) = (
        request.pool,
        request.tenant,
        request.app_key,
        request.run.id,
    );
    match dispatch(request).await {
        Ok(()) => Ok(()),
        // The one exit of a run that ended here, so no refusal can leave a workspace open.
        Err(Stop::Finished) => {
            authoring::close_left_workspaces(pool, tenant, app_key, run_id).await
        }
        Err(Stop::Retry(failure)) => Err(failure),
    }
}

/// Everything a dispatch needs, read and checked before any external call.
struct Prepared<'a> {
    ctx: Delivery<'a>,
    anatomy: ReleaseAnatomy,
    agent_id: Option<Uuid>,
    spec: WorkPackageSpecRecord,
    steps: BTreeMap<i32, RunStepRow>,
    /// The run takes the agent's change back instead of delivering one.
    undo: bool,
}

/// Prepare, let the agent write when the release asks for it, then run the chain. The three are
/// separate boxed futures: the agent's loop runs deep and must not sit on top of the chain's
/// state.
async fn dispatch(request: RunRequest<'_>) -> Result<(), Stop> {
    let Prepared {
        mut ctx,
        anatomy,
        agent_id,
        spec,
        mut steps,
        undo,
    } = Box::pin(prepare(request)).await?;
    if undo {
        Box::pin(authoring::undo(&ctx, &anatomy, agent_id, &steps)).await?;
        return finish_delivered(&ctx).await;
    }
    let mut written = None;
    if authoring::requested(&anatomy) {
        match authoring::author(&ctx, &anatomy, agent_id, &spec, &steps).await? {
            authoring::Authored::Parked => return Ok(()),
            authoring::Authored::Written(change) => {
                ctx.body.push_str(&format!("\n{}\n", change.evidence));
                written = Some(change.commit);
                ctx.profile = change.profile;
            }
        }
        ctx.offset = authoring::SPAN;
        steps = steps
            .into_iter()
            .filter(|(position, _)| *position > authoring::SPAN)
            .map(|(position, row)| (position - authoring::SPAN, row))
            .collect();
    }
    Box::pin(chain(ctx, steps, written)).await
}

/// Read the run's facts and refuse, before any external call, a run that cannot be delivered.
async fn prepare(request: RunRequest<'_>) -> Result<Prepared<'_>, Stop> {
    let RunRequest {
        pool,
        tenant,
        app_key,
        run,
        binding,
        anatomy,
        actor_id,
    } = request;
    let run_id = run.id;
    let Some(card_id) = run.card_id else {
        return Err(refuse_run(
            pool,
            tenant,
            app_key,
            run_id,
            None,
            "delivery_card_missing",
            "a delivery run executes a work-package card; this run names none",
        )
        .await);
    };

    // ── readiness, before any external call ─────────────────────────────────────────────────
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
    let Some(run_record) = store::run::get_run_record_tx(&mut tx, tenant, run_id)
        .await
        .map_err(db)?
    else {
        return Err(Stop::Retry(ExecutorFailure::permanent(format!(
            "the run {run_id} no longer exists"
        ))));
    };
    let is_work_package =
        store::work_package_spec::is_work_package_card_tx(&mut tx, tenant, card_id)
            .await
            .map_err(db)?;
    let spec = if is_work_package {
        store::work_package_spec::get_tx(&mut tx, tenant, card_id)
            .await
            .map_err(db)?
    } else {
        None
    };
    let project = store::project::get_project_tx(&mut tx, tenant, run.project_id)
        .await
        .map_err(db)?;
    let development = store::development::get_by_project_id_tx(&mut tx, tenant, run.project_id)
        .await
        .map_err(db)?;
    let card_name = store::card::get_card_record_tx(&mut tx, tenant, card_id)
        .await
        .map_err(db)?
        .map(|record| record.name)
        .unwrap_or_default();
    tx.commit().await.map_err(db)?;

    let Some(spec) = spec else {
        return Err(refuse_run(
            pool,
            tenant,
            app_key,
            run_id,
            None,
            "work_package_spec_missing",
            &format!(
                "card {card_id} is not a work package with a stored spec; a delivery run executes \
                 a work package's INVEST-ready spec"
            ),
        )
        .await);
    };
    let Some(spec_version) = run_record.work_package_spec_version else {
        return Err(refuse_run(
            pool,
            tenant,
            app_key,
            run_id,
            None,
            "work_package_spec_missing",
            "the run pins no work-package spec version; a delivery run starts from a runs.create \
             on a work-package card",
        )
        .await);
    };
    let Some(project) = project else {
        return Err(refuse_run(
            pool,
            tenant,
            app_key,
            run_id,
            None,
            "delivery_project_missing",
            &format!("project {} does not exist", run.project_id),
        )
        .await);
    };
    let Some(repo) = project
        .repo_url
        .as_deref()
        .and_then(|raw| RepoRef::parse(raw).or_else(|| RepoRef::parse_slug(raw)))
    else {
        return Err(refuse_run(
            pool,
            tenant,
            app_key,
            run_id,
            None,
            "delivery_repo_missing",
            &format!(
                "project {} names no usable repo_url ({:?}); the delivery chain needs owner/name \
                 or a GitHub URL",
                project.key, project.repo_url
            ),
        )
        .await);
    };
    let Some(development) = development else {
        return Err(refuse_run(
            pool,
            tenant,
            app_key,
            run_id,
            None,
            "development_project_missing",
            &format!(
                "project {} has no chartered development project; charter it \
                 (development_projects.charter) before a delivery run records its steps",
                project.key
            ),
        )
        .await);
    };
    let dev_repo = RepoRef::parse(development.repo.trim())
        .or_else(|| RepoRef::parse_slug(development.repo.trim()));
    if let Some(dev_repo) = &dev_repo
        && dev_repo.slug() != repo.slug()
    {
        return Err(refuse_run(
            pool,
            tenant,
            app_key,
            run_id,
            None,
            "delivery_repo_mismatch",
            &format!(
                "the development project delivers through {} but the project's repo_url is {}",
                dev_repo.slug(),
                repo.slug()
            ),
        )
        .await);
    }
    if let Some(detail) = missing_grant(&anatomy) {
        return Err(refuse_run(
            pool,
            tenant,
            app_key,
            run_id,
            None,
            "delivery_grant_missing",
            &detail,
        )
        .await);
    }
    let Some(actor_id) = actor_id else {
        return Err(refuse_run(
            pool,
            tenant,
            app_key,
            run_id,
            None,
            "capability_not_ready",
            "the tenant has no active member for a delivery run to act as",
        )
        .await);
    };

    // The GitHub facts the records are verified against need a registered, credentialed repository,
    // and "green" needs to know which checks must be there.
    let unreadable = |error: ActionError| {
        Stop::Retry(ExecutorFailure::retryable(format!(
            "{}: {}",
            error.code, error.detail
        )))
    };
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
    let repository = resolve_repository_by_slug(&mut tx, tenant, &repo.slug(), "run.execute")
        .await
        .map_err(unreadable)?;
    let required_checks = match &repository {
        Some(repository) => required_checks_tx(&mut tx, tenant, repository.id, "run.execute")
            .await
            .map_err(unreadable)?,
        None => Vec::new(),
    };
    tx.commit().await.map_err(db)?;
    let ready = match repository {
        None => Err((
            "delivery_repository_unregistered",
            "is not a registered repository of this tenant, so no GitHub fact can back its records",
        )),
        Some(repository) if repository.credential_secret_id.is_none() => Err((
            "delivery_repository_credential_missing",
            "has no sealed GitHub credential, so its GitHub facts cannot be synced",
        )),
        Some(_) if required_checks.is_empty() => Err((
            "delivery_required_checks_missing",
            "requires no checks in its dev.gate_set, so no check run can prove its CI green",
        )),
        Some(repository) => Ok(repository),
    };
    let repository = match ready {
        Ok(repository) => repository,
        Err((class, why)) => {
            return Err(refuse_run(
                pool,
                tenant,
                app_key,
                run_id,
                None,
                class,
                &format!("{} {why}", repo.slug()),
            )
            .await);
        }
    };

    let base = format!("project/{}", project.key);
    let lane = development.lane.trim().to_owned();
    let title = if card_name.trim().is_empty() {
        format!("work package {card_id}")
    } else {
        card_name.trim().to_owned()
    };
    let scenarios = if run_record.scenario_keys.is_empty() {
        "none declared".to_owned()
    } else {
        run_record.scenario_keys.join(", ")
    };
    let body = format!(
        "Delivery run {run_id} for work package {card_id}.\n\nAs a {}, I want {}, so that {}.\n\n\
         Scenarios: {scenarios}.\n",
        spec.story_persona.trim(),
        spec.story_action.trim(),
        spec.story_benefit.trim()
    );
    let ctx = Delivery {
        pool,
        tenant,
        app_key,
        run_id,
        project_id: run.project_id,
        project_key: project.key.clone(),
        card_id,
        actor_id,
        development_project_id: development.id,
        implementer_id: development.implementer_id,
        gate_set: development.gate_set.clone(),
        repo: repo.slug(),
        repository,
        required_checks,
        base,
        lane,
        title,
        body,
        scenario_keys: run_record.scenario_keys.clone(),
        spec_version,
        offset: 0,
        profile: None,
    };

    // Anything but a plain yes or no could start the opposite of what was meant.
    let undo = match run.inputs.pointer("/delivery/undo") {
        None | Some(Value::Bool(false)) => false,
        Some(Value::Bool(true)) => true,
        Some(other) => {
            let detail = format!("inputs.delivery.undo must be true or false, not {other}");
            return Err(refuse_run(
                pool,
                tenant,
                app_key,
                run_id,
                None,
                "delivery_input_invalid",
                &detail,
            )
            .await);
        }
    };

    let steps = load_steps(pool, tenant, run_id).await?;
    if let Some(row) = steps.values().find(|row| row.status == "failed") {
        let detail = row
            .error
            .clone()
            .unwrap_or_else(|| "a delivery step failed in an earlier dispatch".to_owned());
        return Err(refuse_run(
            pool,
            tenant,
            app_key,
            run_id,
            Some(row.position),
            "delivery_step_failed",
            &detail,
        )
        .await);
    }

    Ok(Prepared {
        ctx,
        anatomy,
        agent_id: binding.capability_agent_id,
        spec,
        steps,
        undo,
    })
}

/// The chain: check, test, pull request, gates and merge of the commit on the lane. `written` is
/// the commit the agent pushed in this run, when it wrote the change.
async fn chain(
    ctx: Delivery<'_>,
    steps: BTreeMap<i32, RunStepRow>,
    written: Option<String>,
) -> Result<(), Stop> {
    // ── 1. a workspace on the lane, the change the PR will merge (ADR 0044) ─────────────────
    // The workspace's `base_commit` (the lane commit it was made from) is kept for the
    // pull-request step, which refuses a PR head that is not that commit (`delivery_head_moved`),
    // and its `revision` is pinned in both jobs' `source` so a moved workspace is refused
    // (`revision_conflict`) instead of testing something other than what was created.
    let (workspace_id, workspace_commit, workspace_revision) =
        match recorded_id(&ctx, &steps, STEP_WORKSPACE, "coding_workspaces.create").await? {
            Some(id) => {
                let output = steps.get(&STEP_WORKSPACE).map(|row| &row.output);
                let Some(base_commit) = output
                    .and_then(|output| workspace_base_commit(output))
                    .map(str::to_owned)
                else {
                    return Err(refuse_run(
                        ctx.pool,
                        ctx.tenant,
                        ctx.app_key,
                        ctx.run_id,
                        None,
                        "delivery_response_unreadable",
                        "the recorded coding_workspaces.create step carries no base_commit",
                    )
                    .await);
                };
                let Some(revision) = output.and_then(workspace_revision) else {
                    return Err(refuse_run(
                        ctx.pool,
                        ctx.tenant,
                        ctx.app_key,
                        ctx.run_id,
                        None,
                        "delivery_response_unreadable",
                        "the recorded coding_workspaces.create step carries no revision",
                    )
                    .await);
                };
                (id, base_commit, revision)
            }
            None => {
                let input = json!({
                    "name": format!("wp-{}", short_hex(ctx.run_id)),
                    "from": {"kind": "git", "repo": ctx.repo, "ref": ctx.lane},
                });
                start_step(
                    &ctx,
                    STEP_WORKSPACE,
                    "coding_workspaces.create",
                    &input,
                    Vec::new(),
                )
                .await?;
                let request_id = format!(
                    "delivery:{}:{}:coding_workspaces.create",
                    ctx.run_id,
                    ctx.at(STEP_WORKSPACE)
                );
                let body = match call_action(
                    &ctx,
                    "coding_workspaces.create",
                    input,
                    Some(step_key(&ctx, STEP_WORKSPACE)),
                    &request_id,
                )
                .await
                {
                    Ok(body) => body,
                    Err(error) if error.is_in_flight_conflict() => {
                        return Err(still_running(
                            &ctx,
                            STEP_WORKSPACE,
                            "coding_workspaces.create",
                        )
                        .await);
                    }
                    Err(error) if error.status >= 500 => {
                        return Err(Stop::Retry(ExecutorFailure::retryable(format!(
                            "coding_workspaces.create: {}: {}",
                            error.code, error.detail
                        ))));
                    }
                    Err(error) if coding_workspace_not_found(&error) => {
                        // The coding service answered its `workspace_git_not_found` 404: the
                        // lane ref does not exist on GitHub yet. Refuse typed, naming the lane
                        // and repo, instead of a generic action refusal.
                        return Err(refuse_run(
                            ctx.pool,
                            ctx.tenant,
                            ctx.app_key,
                            ctx.run_id,
                            Some(ctx.at(STEP_WORKSPACE)),
                            "delivery_lane_missing",
                            &format!(
                                "the lane branch {} cannot be resolved in {} (coding refused the \
                                 workspace create with 404); push the lane branch before the \
                                 delivery run",
                                ctx.lane, ctx.repo
                            ),
                        )
                        .await);
                    }
                    Err(error) => {
                        let detail =
                            format!("coding_workspaces.create: {}: {}", error.code, error.detail);
                        return Err(refuse_run(
                            ctx.pool,
                            ctx.tenant,
                            ctx.app_key,
                            ctx.run_id,
                            Some(ctx.at(STEP_WORKSPACE)),
                            "delivery_action_refused",
                            &detail,
                        )
                        .await);
                    }
                };
                let Some(id) = doc_id(&body) else {
                    return Err(refuse_run(
                        ctx.pool,
                        ctx.tenant,
                        ctx.app_key,
                        ctx.run_id,
                        Some(ctx.at(STEP_WORKSPACE)),
                        "delivery_response_unreadable",
                        &format!("coding_workspaces.create answered without an id: {body}"),
                    )
                    .await);
                };
                let Some(base_commit) = workspace_base_commit(&body).map(str::to_owned) else {
                    return Err(refuse_run(
                        ctx.pool,
                        ctx.tenant,
                        ctx.app_key,
                        ctx.run_id,
                        Some(ctx.at(STEP_WORKSPACE)),
                        "delivery_response_unreadable",
                        &format!("coding_workspaces.create answered without a base_commit: {body}"),
                    )
                    .await);
                };
                let Some(revision) = workspace_revision(&body) else {
                    return Err(refuse_run(
                        ctx.pool,
                        ctx.tenant,
                        ctx.app_key,
                        ctx.run_id,
                        Some(ctx.at(STEP_WORKSPACE)),
                        "delivery_response_unreadable",
                        &format!("coding_workspaces.create answered without a revision: {body}"),
                    )
                    .await);
                };
                finish_step(&ctx, STEP_WORKSPACE, "succeeded", &body).await?;
                (id, base_commit, revision)
            }
        };

    // The chain must judge the commit the agent's checks passed on, not a later one.
    if let Some(commit) = &written
        && !commit.eq_ignore_ascii_case(&workspace_commit)
    {
        let detail = format!(
            "the agent pushed {commit} but {} is at {workspace_commit}; somebody else pushed to it",
            ctx.lane
        );
        return Err(refuse_run(
            ctx.pool,
            ctx.tenant,
            ctx.app_key,
            ctx.run_id,
            None,
            "delivery_head_moved",
            &detail,
        )
        .await);
    }

    // ── 2–3. the implement job (the coding service's `check` job) ──────────────────────────
    let implement_job_id = match recorded_id(
        &ctx,
        &steps,
        STEP_IMPLEMENT_CREATE,
        "coding_jobs.create (implement)",
    )
    .await?
    {
        Some(id) => id,
        None => {
            let input = ctx.with_profile(json!({
                "kind": "check",
                "input": {
                    "source": {
                        "kind": "workspace",
                        "id": workspace_id,
                        "revision": workspace_revision,
                    },
                },
                "idempotency_key": format!("{}:implement", ctx.run_id),
            }));
            start_step(
                &ctx,
                STEP_IMPLEMENT_CREATE,
                "coding_jobs.create",
                &input,
                Vec::new(),
            )
            .await?;
            let body = step_action(
                &ctx,
                STEP_IMPLEMENT_CREATE,
                "coding_jobs.create",
                input,
                Some(step_key(&ctx, STEP_IMPLEMENT_CREATE)),
            )
            .await?;
            let Some(id) = doc_id(&body) else {
                return Err(refuse_run(
                    ctx.pool,
                    ctx.tenant,
                    ctx.app_key,
                    ctx.run_id,
                    Some(ctx.at(STEP_IMPLEMENT_CREATE)),
                    "delivery_response_unreadable",
                    &format!("coding_jobs.create (implement) answered without an id: {body}"),
                )
                .await);
            };
            finish_step(&ctx, STEP_IMPLEMENT_CREATE, "succeeded", &body).await?;
            id
        }
    };
    if succeeded_output(&steps, STEP_IMPLEMENT_POLL).is_none() {
        let input = json!({"id": implement_job_id});
        start_step(
            &ctx,
            STEP_IMPLEMENT_POLL,
            "coding_jobs.get",
            &input,
            Vec::new(),
        )
        .await?;
        let body = step_action(&ctx, STEP_IMPLEMENT_POLL, "coding_jobs.get", input, None).await?;
        let Some(status) = job_status(&body) else {
            return Err(refuse_run(
                ctx.pool,
                ctx.tenant,
                ctx.app_key,
                ctx.run_id,
                Some(ctx.at(STEP_IMPLEMENT_POLL)),
                "delivery_response_unreadable",
                &format!("coding_jobs.get (implement) answered without a status: {body}"),
            )
            .await);
        };
        if NONTERMINAL.contains(&status) {
            // Still moving: the queue re-dispatches `run.execute` on the SAME attempt (no
            // attempt spent); the step stays `running` so the next dispatch polls the same job.
            return Err(defer_step(
                &ctx,
                STEP_IMPLEMENT_POLL,
                format!("coding job {implement_job_id} (implement) is still {status}"),
            )
            .await);
        }
        if status != "succeeded" {
            return Err(refuse_run(
                ctx.pool,
                ctx.tenant,
                ctx.app_key,
                ctx.run_id,
                Some(ctx.at(STEP_IMPLEMENT_POLL)),
                "delivery_implement_failed",
                &format!("the implement job {implement_job_id} ended {status}"),
            )
            .await);
        }
        finish_step(&ctx, STEP_IMPLEMENT_POLL, "succeeded", &body).await?;
    }

    // ── 4–5. the test run over the same workspace; its terminal document proves the plan ────
    let test_job_id =
        match recorded_id(&ctx, &steps, STEP_TEST_CREATE, "coding_jobs.create (test)").await? {
            Some(id) => id,
            None => {
                let input = ctx.with_profile(json!({
                    "kind": "test",
                    "input": {
                        "source": {
                            "kind": "workspace",
                            "id": workspace_id,
                            "revision": workspace_revision,
                        },
                    },
                    "idempotency_key": format!("{}:test", ctx.run_id),
                }));
                start_step(
                    &ctx,
                    STEP_TEST_CREATE,
                    "coding_jobs.create",
                    &input,
                    Vec::new(),
                )
                .await?;
                let body = step_action(
                    &ctx,
                    STEP_TEST_CREATE,
                    "coding_jobs.create",
                    input,
                    Some(step_key(&ctx, STEP_TEST_CREATE)),
                )
                .await?;
                let Some(id) = doc_id(&body) else {
                    return Err(refuse_run(
                        ctx.pool,
                        ctx.tenant,
                        ctx.app_key,
                        ctx.run_id,
                        Some(ctx.at(STEP_TEST_CREATE)),
                        "delivery_response_unreadable",
                        &format!("coding_jobs.create (test) answered without an id: {body}"),
                    )
                    .await);
                };
                finish_step(&ctx, STEP_TEST_CREATE, "succeeded", &body).await?;
                id
            }
        };
    if succeeded_output(&steps, STEP_TEST_POLL).is_none() {
        let input = json!({"id": test_job_id});
        start_step(
            &ctx,
            STEP_TEST_POLL,
            "coding_jobs.get",
            &input,
            ctx.scenario_keys.clone(),
        )
        .await?;
        let body = step_action(&ctx, STEP_TEST_POLL, "coding_jobs.get", input, None).await?;
        let Some(status) = job_status(&body) else {
            return Err(refuse_run(
                ctx.pool,
                ctx.tenant,
                ctx.app_key,
                ctx.run_id,
                Some(ctx.at(STEP_TEST_POLL)),
                "delivery_response_unreadable",
                &format!("coding_jobs.get (test) answered without a status: {body}"),
            )
            .await);
        };
        if NONTERMINAL.contains(&status) {
            return Err(defer_step(
                &ctx,
                STEP_TEST_POLL,
                format!("coding job {test_job_id} (test) is still {status}"),
            )
            .await);
        }
        if status != "succeeded" {
            return Err(refuse_run(
                ctx.pool,
                ctx.tenant,
                ctx.app_key,
                ctx.run_id,
                Some(ctx.at(STEP_TEST_POLL)),
                "delivery_test_failed",
                &format!("the test job {test_job_id} ended {status}"),
            )
            .await);
        }
        // A `succeeded` test job that executed zero tests proves nothing: a run with no
        // executed tests is not a pass, however green the job status is.
        let executed = executed_test_count(&body).unwrap_or(0);
        if executed == 0 {
            return Err(refuse_run(
                ctx.pool,
                ctx.tenant,
                ctx.app_key,
                ctx.run_id,
                Some(ctx.at(STEP_TEST_POLL)),
                "delivery_test_failed",
                &format!(
                    "the test job {test_job_id} succeeded but executed 0 tests; a run that \
                     executed nothing is not a pass"
                ),
            )
            .await);
        }
        finish_step(&ctx, STEP_TEST_POLL, "succeeded", &body).await?;
    }

    // ── 6. the pull request from the lane to the project branch ─────────────────────────────
    let (pr_number, pr_url, head_sha) = match succeeded_output(&steps, STEP_PULL_REQUEST) {
        Some(output) => {
            match (
                pull_number(output),
                pull_url(output).map(str::to_owned),
                pull_head_sha(output).map(str::to_owned),
            ) {
                (Some(number), Some(url), Some(sha)) => (number, url, sha),
                _ => {
                    return Err(refuse_run(
                        ctx.pool,
                        ctx.tenant,
                        ctx.app_key,
                        ctx.run_id,
                        Some(ctx.at(STEP_PULL_REQUEST)),
                        "delivery_response_unreadable",
                        &format!("github.pulls_create recorded no number/url/head sha: {output}"),
                    )
                    .await);
                }
            }
        }
        None => {
            let input = json!({
                "op": "pulls_create",
                "repo": ctx.repo,
                "title": ctx.title,
                "head": ctx.lane,
                "base": ctx.base,
                "body": ctx.body,
            });
            start_step(
                &ctx,
                STEP_PULL_REQUEST,
                "github.pulls_create",
                &input,
                Vec::new(),
            )
            .await?;
            let request_id = format!(
                "delivery:{}:{}:github.pulls_create",
                ctx.run_id,
                ctx.at(STEP_PULL_REQUEST)
            );
            let body = match call_action(
                &ctx,
                "github.pulls_create",
                input,
                Some(step_key(&ctx, STEP_PULL_REQUEST)),
                &request_id,
            )
            .await
            {
                Ok(body) => body,
                Err(error) if error.status >= 500 => {
                    return Err(Stop::Retry(ExecutorFailure::retryable(format!(
                        "github.pulls_create: {}: {}",
                        error.code, error.detail
                    ))));
                }
                Err(error) if error.status == 422 => {
                    // A pull request may already be open for the same head and base AT THE
                    // WORKSPACE COMMIT (a previous attempt opened it before its outcome was
                    // recorded). Adopt that open pull request instead of failing; refuse only
                    // when none matches the head, base and head sha.
                    match adopt_open_pull(&ctx, &workspace_commit).await? {
                        Some(adopted) => {
                            // It was opened for an earlier version of the agent's change, so its
                            // text says what that version showed.
                            if written.is_some() {
                                let input = json!({
                                    "op": "pulls_update",
                                    "repo": ctx.repo,
                                    "pull_number": pull_number(&adopted),
                                    "body": ctx.body,
                                });
                                let key = format!("{}:body", step_key(&ctx, STEP_PULL_REQUEST));
                                step_action(
                                    &ctx,
                                    STEP_PULL_REQUEST,
                                    "github.pulls_update",
                                    input,
                                    Some(key),
                                )
                                .await?;
                            }
                            adopted
                        }
                        None => {
                            let detail =
                                format!("github.pulls_create: {}: {}", error.code, error.detail);
                            return Err(refuse_run(
                                ctx.pool,
                                ctx.tenant,
                                ctx.app_key,
                                ctx.run_id,
                                Some(ctx.at(STEP_PULL_REQUEST)),
                                "delivery_action_refused",
                                &detail,
                            )
                            .await);
                        }
                    }
                }
                Err(error) => {
                    let detail = format!("github.pulls_create: {}: {}", error.code, error.detail);
                    return Err(refuse_run(
                        ctx.pool,
                        ctx.tenant,
                        ctx.app_key,
                        ctx.run_id,
                        Some(ctx.at(STEP_PULL_REQUEST)),
                        "delivery_action_refused",
                        &detail,
                    )
                    .await);
                }
            };
            let (Some(number), Some(url), Some(sha)) =
                (pull_number(&body), pull_url(&body), pull_head_sha(&body))
            else {
                return Err(refuse_run(
                    ctx.pool,
                    ctx.tenant,
                    ctx.app_key,
                    ctx.run_id,
                    Some(ctx.at(STEP_PULL_REQUEST)),
                    "delivery_response_unreadable",
                    &format!(
                        "github.pulls_create answered without number/html_url/head.sha: {body}"
                    ),
                )
                .await);
            };
            finish_step(&ctx, STEP_PULL_REQUEST, "succeeded", &body).await?;
            (number, url.to_owned(), sha.to_owned())
        }
    };

    // Tested code = merged code: the check and test jobs ran over the workspace made from the
    // lane commit the coding service recorded as `base_commit`. A pull request whose head is a
    // different commit means the lane moved after the workspace was made, so the job results
    // prove nothing about this head; refuse before any record, gate or merge.
    if !workspace_commit.eq_ignore_ascii_case(&head_sha) {
        return Err(refuse_run(
            ctx.pool,
            ctx.tenant,
            ctx.app_key,
            ctx.run_id,
            None,
            "delivery_head_moved",
            &format!(
                "the workspace was made from {}@{workspace_commit} but the pull request head is \
                 {head_sha}; the lane moved after the check and test jobs ran",
                ctx.lane
            ),
        )
        .await);
    }

    // ── 7. record the branch on the development project ─────────────────────────────────────
    if succeeded_output(&steps, STEP_BRANCH_RECORD).is_none() {
        record_step(
            &ctx,
            STEP_BRANCH_RECORD,
            "branch",
            json!({"name": ctx.lane, "base": ctx.base}),
        )
        .await?;
    }

    // ── 8. record the pull request ──────────────────────────────────────────────────────────
    let mut synced = false;
    if succeeded_output(&steps, STEP_PULL_REQUEST_RECORD).is_none() {
        let evidence = json!({"number": pr_number, "url": pr_url, "head_sha": head_sha});
        sync_github(
            &ctx,
            STEP_PULL_REQUEST_RECORD,
            "pull_request",
            evidence.clone(),
        )
        .await?;
        synced = true;
        if synced_pull(&ctx, pr_number).await?.is_none() {
            return Err(defer_step(
                &ctx,
                STEP_PULL_REQUEST_RECORD,
                format!("GitHub does not list pull request #{pr_number} yet"),
            )
            .await);
        }
        record_step(&ctx, STEP_PULL_REQUEST_RECORD, "pull_request", evidence).await?;
    }

    // ── 9. record GitHub's CI verdict at the PR head ────────────────────────────────────────
    if succeeded_output(&steps, STEP_CI_RECORD).is_none() {
        let pending = json!({"sha": head_sha});
        if synced {
            start_record(&ctx, STEP_CI_RECORD, "ci", pending).await?;
        } else {
            sync_github(&ctx, STEP_CI_RECORD, "ci", pending).await?;
        }
        let seen_absent = steps
            .get(&STEP_CI_RECORD)
            .is_some_and(|row| row.output.get("absent_checks").is_some());
        let check_run_id = green_check(&ctx, pr_number, &head_sha, seen_absent).await?;
        let run_id = ci_run_id(&ctx, check_run_id).await?;
        record_step(
            &ctx,
            STEP_CI_RECORD,
            "ci",
            json!({
                "run_id": run_id,
                "sha": head_sha,
                "verdict": CiVerdict::Green.as_str(),
            }),
        )
        .await?;
    }

    // ── 10–11. the human review and merge gates (never self-approved) ──────────────────────
    let review_approval_id =
        match gate_step(&ctx, STEP_REVIEW_GATE, REVIEW_GATE, &head_sha, pr_number).await? {
            Gate::Approved(id) => id,
            Gate::Parked => return Ok(()),
        };
    let merge_approval_id =
        match gate_step(&ctx, STEP_MERGE_GATE, MERGE_GATE, &head_sha, pr_number).await? {
            Gate::Approved(id) => id,
            Gate::Parked => return Ok(()),
        };

    // ── 12. merge the pull request through the gateway ──────────────────────────────────────
    let merge_sha = match succeeded_output(&steps, STEP_MERGE) {
        Some(output) => match merge_sha_of(output) {
            Some(sha) => sha.to_owned(),
            None => {
                return Err(refuse_run(
                    ctx.pool,
                    ctx.tenant,
                    ctx.app_key,
                    ctx.run_id,
                    Some(ctx.at(STEP_MERGE)),
                    "delivery_response_unreadable",
                    &format!("github.pulls_merge recorded no merge sha: {output}"),
                )
                .await);
            }
        },
        None => {
            // Read CI again at the pull request head just before the merge: a red check or a
            // head that moved since the gate must not merge.
            let done = recheck_ci_at_merge(&ctx, pr_number, &head_sha).await?;
            let input = json!({
                "op": "pulls_merge",
                "repo": ctx.repo,
                "pull_number": pr_number,
                // The base is below `main`: no merge queue, a squash merge (ADR 0044) of exactly
                // the head the checks and both gates judged.
                "merge_method": "squash",
                "sha": head_sha,
            });
            start_step(&ctx, STEP_MERGE, "github.pulls_merge", &input, Vec::new()).await?;
            let body = match done {
                // An earlier dispatch merged it and lost the answer, or a person merged it.
                Some(sha) => json!({"sha": sha, "merged": true, "adopted": true}),
                None => merge_pull(&ctx, input, steps.contains_key(&STEP_MERGE)).await?,
            };
            if body.get("merged").and_then(Value::as_bool) == Some(false) {
                return Err(refuse_run(
                    ctx.pool,
                    ctx.tenant,
                    ctx.app_key,
                    ctx.run_id,
                    Some(ctx.at(STEP_MERGE)),
                    "delivery_merge_refused",
                    &format!("github.pulls_merge reported merged=false: {body}"),
                )
                .await);
            }
            let Some(sha) = merge_sha_of(&body).map(str::to_owned) else {
                return Err(refuse_run(
                    ctx.pool,
                    ctx.tenant,
                    ctx.app_key,
                    ctx.run_id,
                    Some(ctx.at(STEP_MERGE)),
                    "delivery_response_unreadable",
                    &format!("github.pulls_merge answered without a merge sha: {body}"),
                )
                .await);
            };
            finish_step(&ctx, STEP_MERGE, "succeeded", &body).await?;
            sha
        }
    };

    // ── 13. record the merge on the development project ─────────────────────────────────────
    if succeeded_output(&steps, STEP_MERGE_RECORD).is_none() {
        let evidence = json!({"merge_sha": merge_sha});
        sync_github(&ctx, STEP_MERGE_RECORD, "merge", evidence.clone()).await?;
        if !synced_pull(&ctx, pr_number)
            .await?
            .is_some_and(|pull| pull.merged)
        {
            return Err(defer_step(
                &ctx,
                STEP_MERGE_RECORD,
                format!("GitHub does not list pull request #{pr_number} as merged yet"),
            )
            .await);
        }
        record_step(&ctx, STEP_MERGE_RECORD, "merge", evidence).await?;
    }

    // ── 14. the receipt, and the run finishes succeeded ─────────────────────────────────────
    if succeeded_output(&steps, STEP_RECEIPT).is_none() {
        let receipt = json!({
            "kind": "delivery_receipt/v1",
            "run_id": ctx.run_id.to_string(),
            "card_id": ctx.card_id.to_string(),
            "project_key": ctx.project_key,
            "development_project_id": ctx.development_project_id.to_string(),
            "repo": ctx.repo,
            "base": ctx.base,
            "lane": ctx.lane,
            "workspace_id": workspace_id,
            "implement_job_id": implement_job_id,
            "test_job_id": test_job_id,
            "pull_request": {"number": pr_number, "url": pr_url, "head_sha": head_sha},
            "review_approval_id": review_approval_id.to_string(),
            "merge_approval_id": merge_approval_id.to_string(),
            "merge_sha": merge_sha,
            "work_package_spec_version": ctx.spec_version,
            "scenario_keys": ctx.scenario_keys,
        });
        let input = json!({"run_id": ctx.run_id.to_string()});
        start_step(&ctx, STEP_RECEIPT, "delivery.receipt", &input, Vec::new()).await?;
        finish_step(&ctx, STEP_RECEIPT, "succeeded", &receipt).await?;
    }

    finish_delivered(&ctx).await
}

/// End the run as succeeded.
async fn finish_delivered(ctx: &Delivery<'_>) -> Result<(), Stop> {
    let mut tx = store::begin_scoped(ctx.pool, ctx.tenant)
        .await
        .map_err(db)?;
    finish_succeeded(&mut tx, ctx.tenant, ctx.app_key, ctx.run_id).await?;
    tx.commit().await.map_err(db)?;
    Ok(())
}

/// Why the release cannot carry the chain, when it cannot: no grants declared, or one of the
/// required operations absent, disabled or with an effect ceiling below the action's effect.
fn missing_grant(anatomy: &ReleaseAnatomy) -> Option<String> {
    if !anatomy.grants_declared {
        return Some(
            "the run's release declares no grants; the delivery chain requires enabled grants for \
             coding.workspace_create, coding.jobs_create, coding.jobs_get, github.pulls_create \
             and github.pulls_merge"
                .to_owned(),
        );
    }
    let missing: Vec<String> = REQUIRED_GRANTS
        .iter()
        .filter(|required| match anatomy.enabled_grant(required.op) {
            Some(grant) => !admitted_by(required.effect, grant.max_side_effect),
            None => true,
        })
        .map(|required| format!("{} ({})", required.op, required.effect.as_str()))
        .collect();
    if missing.is_empty() {
        None
    } else {
        Some(format!(
            "the run's release grants no enabled operation admitting {}",
            missing.join(", ")
        ))
    }
}

/// Finish the run `failed` with one typed class (and its open step, when one is named), in its
/// own transaction.
async fn refuse_run(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    run_id: Uuid,
    position: Option<i32>,
    class: &str,
    detail: &str,
) -> Stop {
    let work = async {
        let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
        if let Some(position) = position {
            let output = json!({"error_class": class, "detail": detail});
            store::workflow::run::finish_step_tx(
                &mut tx,
                tenant,
                run_id,
                position,
                1,
                "failed",
                &output,
                Some(&hash_value(&output)),
                None,
                Some(detail),
            )
            .await
            .map_err(db)?;
        }
        finish_failed(&mut tx, tenant, app_key, run_id, class, detail).await?;
        tx.commit().await.map_err(db)?;
        Ok::<(), ExecutorFailure>(())
    };
    match work.await {
        Ok(()) => Stop::Finished,
        Err(failure) => Stop::Retry(failure),
    }
}

/// The anchor of the delivery deadline for a deferral at `position`: the first `created_at` of
/// that step (set once when the step row is inserted; re-dispatching a poll re-runs
/// `start_step` but never moves `created_at`), the newest step row of the run (for a deferral
/// before the next step exists, e.g. the pre-merge CI re-read) and the run's latest gate
/// decision. Time parked at a human gate restarts the window; polling does not.
async fn deadline_anchor(
    ctx: &Delivery<'_>,
    position: i32,
) -> Result<Option<chrono::DateTime<Utc>>, ExecutorFailure> {
    let mut tx = store::begin_scoped(ctx.pool, ctx.tenant)
        .await
        .map_err(db)?;
    let anchor: Option<chrono::DateTime<Utc>> = sqlx::query_scalar(
        "SELECT COALESCE(
             GREATEST(
                 (SELECT created_at FROM run_step
                   WHERE tenant_id = $1 AND run_id = $2 AND position = $3 AND attempt = 1),
                 (SELECT max(created_at) FROM run_step
                   WHERE tenant_id = $1 AND run_id = $2 AND attempt = 1),
                 (SELECT max(d.created_at) FROM approval_decision d
                    JOIN approval a ON a.id = d.approval_id AND a.tenant_id = d.tenant_id
                   WHERE d.tenant_id = $1 AND a.run_id = $2)
             ),
             (SELECT COALESCE(started_at, created_at) FROM run
               WHERE tenant_id = $1 AND id = $2)
         )",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(ctx.run_id)
    .bind(ctx.at(position))
    .fetch_one(&mut *tx)
    .await
    .map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(anchor)
}

/// A deferred continuation at `position`: a poll with nothing new yet returns a `deferred`
/// outcome (no attempt spent), unless the automated waiting on this step has run past the
/// overall deadline — anchored on the step's first `created_at` and the latest gate decision —
/// in which case the run fails typed `delivery_deadline_exceeded` instead of deferring again.
/// A dispatch that is not about to defer is never failed by the deadline.
async fn defer_step(ctx: &Delivery<'_>, position: i32, detail: String) -> Stop {
    let anchor = match deadline_anchor(ctx, position).await {
        Ok(anchor) => anchor,
        Err(failure) => return Stop::Retry(failure),
    };
    if let Some(anchor) = anchor
        && Utc::now() - anchor > chrono::Duration::seconds(DELIVERY_DEADLINE_SECS)
    {
        let detail = format!(
            "the delivery run has been waiting on step {position} since {} and exceeded its \
             overall deadline of {} hours",
            anchor.to_rfc3339(),
            DELIVERY_DEADLINE_SECS / 3600
        );
        return refuse_run(
            ctx.pool,
            ctx.tenant,
            ctx.app_key,
            ctx.run_id,
            None,
            "delivery_deadline_exceeded",
            &detail,
        )
        .await;
    }
    Stop::Retry(ExecutorFailure::deferred(detail))
}

/// Invoke one action as the run's service actor through the registry, returning the action's
/// output document (the invocation envelope's `output`; the body itself when it is not wrapped).
async fn call_action(
    ctx: &Delivery<'_>,
    action: &str,
    input: Value,
    idempotency_key: Option<String>,
    request_id: &str,
) -> Result<Value, ActionError> {
    call_as(
        (ctx.pool, ctx.tenant, ctx.app_key),
        ctx.run_id,
        ctx.actor_id,
        action,
        input,
        idempotency_key,
        request_id,
    )
    .await
}

/// [`call_action`] for a caller that has only the run's id.
async fn call_as(
    (pool, tenant, app_key): (&PgPool, TenantId, &str),
    run_id: Uuid,
    actor_id: Uuid,
    action: &str,
    input: Value,
    idempotency_key: Option<String>,
    request_id: &str,
) -> Result<Value, ActionError> {
    // On the heap: every step awaits this, and the chain has many steps. Inline, the invocation's
    // state is repeated at each of them and the executor outgrows a thread's stack.
    let outcome = Box::pin(invoke(
        pool,
        registry(),
        tenant,
        InvokeRequest {
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key,
            approval_id: None,
            actor_id,
            actor_kind: "service".to_owned(),
            role: Role::KataExecutor,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some(request_id.to_owned()),
            trace_id: Some(format!("run:{run_id}")),
            depth: 1,
            app_key: app_key.to_owned(),
            usage: None,
            credential_alias: None,
        },
    ))
    .await?;
    Ok(internal_output(&outcome.body).clone())
}

/// Another dispatch of this run makes the same call and has not heard back, or died before it
/// did. The call is neither made twice nor given up: the queue comes back, and by then the
/// engine answers what the first one got or lets this one make it.
async fn still_running(ctx: &Delivery<'_>, position: i32, action: &str) -> Stop {
    let detail = format!("{action} is still running for this step");
    defer_step(ctx, position, detail).await
}

/// Invoke the action a step names. A 5xx is an outage (the step stays `running` and the queue
/// retries), a call still in flight is waited for ([`still_running`]), and a typed refusal
/// finishes the step and the run `failed`.
async fn step_action(
    ctx: &Delivery<'_>,
    position: i32,
    action: &str,
    input: Value,
    idempotency_key: Option<String>,
) -> Result<Value, Stop> {
    let request_id = format!("delivery:{}:{}:{action}", ctx.run_id, ctx.at(position));
    match call_action(ctx, action, input, idempotency_key, &request_id).await {
        Ok(body) => Ok(body),
        Err(error) if error.is_in_flight_conflict() => {
            Err(still_running(ctx, position, action).await)
        }
        Err(error) if error.status >= 500 => Err(Stop::Retry(ExecutorFailure::retryable(format!(
            "{action}: {}: {}",
            error.code, error.detail
        )))),
        Err(error) => {
            let detail = format!("{action}: {}: {}", error.code, error.detail);
            Err(refuse_run(
                ctx.pool,
                ctx.tenant,
                ctx.app_key,
                ctx.run_id,
                Some(ctx.at(position)),
                "delivery_action_refused",
                &detail,
            )
            .await)
        }
    }
}

/// Ask GitHub for the merge. `tried` says that an earlier dispatch asked too and that its answer
/// is not known.
///
/// A refusal then does not say that nothing was merged: GitHub refuses a second merge, and may
/// still show the pull request as open. The run waits and reads it again, within the deadline.
async fn merge_pull(ctx: &Delivery<'_>, input: Value, tried: bool) -> Result<Value, Stop> {
    let action = "github.pulls_merge";
    let key = Some(step_key(ctx, STEP_MERGE));
    if !tried {
        return step_action(ctx, STEP_MERGE, action, input, key).await;
    }
    let request_id = format!("delivery:{}:{}:{action}", ctx.run_id, ctx.at(STEP_MERGE));
    match call_action(ctx, action, input, key, &request_id).await {
        Ok(body) => Ok(body),
        Err(error) if error.is_in_flight_conflict() => {
            Err(still_running(ctx, STEP_MERGE, action).await)
        }
        Err(error) if error.status >= 500 => Err(Stop::Retry(ExecutorFailure::retryable(format!(
            "{action}: {}: {}",
            error.code, error.detail
        )))),
        Err(error) => {
            let detail = format!(
                "GitHub refused the merge, but an earlier merge may have been carried out and \
                 GitHub still shows the pull request as open: {}: {}",
                error.code, error.detail
            );
            Err(defer_step(ctx, STEP_MERGE, detail).await)
        }
    }
}

/// The idempotency key of one leg: one key per run and step, so a retried dispatch replays the
/// stored outcome instead of repeating the write.
fn step_key(ctx: &Delivery<'_>, position: i32) -> String {
    format!("run:{}:step:{}", ctx.run_id, ctx.at(position))
}

async fn load_steps(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<BTreeMap<i32, RunStepRow>, ExecutorFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
    let rows = store::workflow::run::list_run_steps_tx(&mut tx, tenant, run_id)
        .await
        .map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(rows
        .into_iter()
        .filter(|row| row.attempt == 1)
        .map(|row| (row.position, row))
        .collect())
}

fn succeeded_output(steps: &BTreeMap<i32, RunStepRow>, position: i32) -> Option<&Value> {
    steps
        .get(&position)
        .filter(|row| row.status == "succeeded")
        .map(|row| &row.output)
}

async fn start_step(
    ctx: &Delivery<'_>,
    position: i32,
    action: &str,
    input: &Value,
    scenario_keys: Vec<String>,
) -> Result<(), ExecutorFailure> {
    start_row(
        ctx.pool,
        ctx.tenant,
        ctx.run_id,
        ctx.at(position),
        action,
        input,
        scenario_keys,
    )
    .await?;
    Ok(())
}

/// Open the run's step row at a stored position, answering its id.
async fn start_row(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
    position: i32,
    action: &str,
    input: &Value,
    scenario_keys: Vec<String>,
) -> Result<Uuid, ExecutorFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
    let id = store::workflow::run::start_step_tx(
        &mut tx,
        tenant,
        run_id,
        &NewWorkflowStep {
            position,
            attempt: 1,
            node_id: None,
            action: action.to_owned(),
            input: input.clone(),
            input_hash: Some(hash_value(input)),
            scenario_keys,
        },
    )
    .await
    .map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(id)
}

async fn finish_step(
    ctx: &Delivery<'_>,
    position: i32,
    status: &str,
    output: &Value,
) -> Result<(), ExecutorFailure> {
    let position = ctx.at(position);
    finish_row(ctx.pool, ctx.tenant, ctx.run_id, position, status, output).await
}

/// Finish the run's step row at a stored position.
async fn finish_row(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
    position: i32,
    status: &str,
    output: &Value,
) -> Result<(), ExecutorFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
    store::workflow::run::finish_step_tx(
        &mut tx,
        tenant,
        run_id,
        position,
        1,
        status,
        output,
        Some(&hash_value(output)),
        None,
        None,
    )
    .await
    .map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(())
}

/// Open the run step of one development-project record, returning the action input it names.
async fn start_record(
    ctx: &Delivery<'_>,
    position: i32,
    step: &str,
    evidence: Value,
) -> Result<Value, ExecutorFailure> {
    let input = json!({
        "development_project_id": ctx.development_project_id,
        "step": step,
        "evidence": evidence,
    });
    start_step(
        ctx,
        position,
        "development_projects.record_step",
        &input,
        Vec::new(),
    )
    .await?;
    Ok(input)
}

/// Open a record's run step and sync the repository's GitHub facts the record is verified against.
/// The sync is idempotent and carries no idempotency key, so every dispatch reads GitHub afresh.
async fn sync_github(
    ctx: &Delivery<'_>,
    position: i32,
    step: &str,
    evidence: Value,
) -> Result<(), Stop> {
    start_record(ctx, position, step, evidence).await?;
    step_action(
        ctx,
        position,
        "development_projects.sync_github",
        json!({"repository_id": ctx.repository.id}),
        None,
    )
    .await?;
    Ok(())
}

/// The synced fact of the run's pull request, when GitHub listed it.
async fn synced_pull(
    ctx: &Delivery<'_>,
    pr_number: u64,
) -> Result<Option<store::github_channel::GithubPullRequestFact>, ExecutorFailure> {
    let mut tx = store::begin_scoped(ctx.pool, ctx.tenant)
        .await
        .map_err(db)?;
    let pull = store::github_channel::pull_request_by_number_tx(
        &mut tx,
        ctx.tenant,
        ctx.repository.id,
        pr_number as i64,
    )
    .await
    .map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(pull)
}

/// Sync the repository's GitHub facts without opening a run step: the pull-request adoption and
/// the pre-merge CI re-read need fresh facts, not a new step row. The sync is idempotent and
/// carries no idempotency key, so every call reads GitHub afresh.
async fn sync_facts(ctx: &Delivery<'_>, tag: &str) -> Result<(), Stop> {
    let request_id = format!("delivery:{}:{tag}:sync_github", ctx.run_id);
    match call_action(
        ctx,
        "development_projects.sync_github",
        json!({"repository_id": ctx.repository.id}),
        None,
        &request_id,
    )
    .await
    {
        Ok(_) => Ok(()),
        Err(error) if error.status >= 500 => Err(Stop::Retry(ExecutorFailure::retryable(format!(
            "development_projects.sync_github: {}: {}",
            error.code, error.detail
        )))),
        Err(error) => Err(refuse_run(
            ctx.pool,
            ctx.tenant,
            ctx.app_key,
            ctx.run_id,
            None,
            "delivery_action_refused",
            &format!(
                "development_projects.sync_github: {}: {}",
                error.code, error.detail
            ),
        )
        .await),
    }
}

/// An open pull request GitHub already lists for the same head, base and head sha, after a fresh
/// sync, as the pull-request step's output document (so `number`, `html_url` and `head.sha` are
/// read from it exactly as from `github.pulls_create`'s own answer).
///
/// The head sha must equal the workspace commit (`base_commit`): an open pull request that merely
/// shares the head and base branch names — a fork, or a lane that moved — is never adopted.
async fn adopt_open_pull(
    ctx: &Delivery<'_>,
    workspace_commit: &str,
) -> Result<Option<Value>, Stop> {
    sync_facts(ctx, "adopt_pull").await?;
    let mut tx = store::begin_scoped(ctx.pool, ctx.tenant)
        .await
        .map_err(db)?;
    let pulls =
        store::github_channel::list_pull_requests_tx(&mut tx, ctx.tenant, ctx.repository.id)
            .await
            .map_err(db)?;
    tx.commit().await.map_err(db)?;
    let (at_commit, elsewhere): (Vec<_>, Vec<_>) = pulls
        .into_iter()
        .filter(|pull| {
            pull.state == "open"
                && !pull.merged
                && pull.head_ref == ctx.lane
                && pull.base_ref == ctx.base
        })
        .partition(|pull| pull.head_sha.eq_ignore_ascii_case(workspace_commit));
    // The agent pushed moments ago; GitHub's list may still show the pull request's earlier head.
    if at_commit.is_empty()
        && !elsewhere.is_empty()
        && ctx.offset > 0
        && authoring::lane_is_at(ctx, STEP_PULL_REQUEST, workspace_commit).await?
    {
        let detail = format!("GitHub does not show {workspace_commit} on the pull request yet");
        return Err(defer_step(ctx, STEP_PULL_REQUEST, detail).await);
    }
    Ok(at_commit.into_iter().next().map(|pull| {
        json!({
            "number": pull.number,
            "html_url": pull.html_url,
            "url": pull.html_url,
            "state": pull.state,
            "merged": pull.merged,
            "head": {"sha": pull.head_sha, "ref": pull.head_ref},
            "base": {"ref": pull.base_ref},
            "adopted": true,
        })
    }))
}

/// Read CI again at the pull request head just before the merge.
///
/// The gate judged the checks at `head_sha`; the merge is pinned to that head, so a red check, a
/// head that moved, or checks that are still running stop the merge here rather than landing a
/// commit nobody's CI judged.
///
/// Answers the merge commit when GitHub already merged the pull request at exactly this head into
/// this run's base and its checks are green; the caller then has nothing left to merge. Another
/// head, another base, a pull request closed without a merge, and a merge whose commit GitHub does
/// not name are refused.
async fn recheck_ci_at_merge(
    ctx: &Delivery<'_>,
    pr_number: u64,
    head_sha: &str,
) -> Result<Option<String>, Stop> {
    sync_facts(ctx, "merge_recheck").await?;
    let sha = head_sha.to_ascii_lowercase();
    // The pull request itself, and not the list: the list can be behind.
    let pull = read_pull(ctx, pr_number).await?;
    let mut tx = store::begin_scoped(ctx.pool, ctx.tenant)
        .await
        .map_err(db)?;
    let runs = store::github_channel::list_check_runs_tx(&mut tx, ctx.tenant, ctx.repository.id)
        .await
        .map_err(db)?;
    tx.commit().await.map_err(db)?;
    let (at_head, elsewhere): (Vec<_>, Vec<_>) =
        runs.into_iter().partition(|run| run.head_sha == sha);

    let merged = pull.merged;
    // GitHub names a trial merge here while the pull request is open.
    let merge_sha = pull
        .merge_commit_sha
        .filter(|commit| merged && !commit.trim().is_empty());
    let (class, detail) = if !pull.head.sha.eq_ignore_ascii_case(&sha) {
        let what = if merged { "was merged at" } else { "moved to" };
        (
            "delivery_ci_stale",
            format!(
                "pull request #{pr_number} {what} {} before this run merged it; the checks and \
                 gates at {sha} do not judge that commit",
                pull.head.sha
            ),
        )
    } else if pull.base.ref_name != ctx.base {
        let what = if merged {
            "was merged into"
        } else {
            "now asks for a merge into"
        };
        (
            "delivery_merge_refused",
            format!(
                "pull request #{pr_number} {what} {} and not into {}",
                pull.base.ref_name, ctx.base
            ),
        )
    } else if !merged && pull.state == "closed" {
        (
            "delivery_merge_refused",
            format!("pull request #{pr_number} was closed without a merge at {sha}"),
        )
    } else if merged && merge_sha.is_none() {
        (
            "delivery_response_unreadable",
            format!(
                "pull request #{pr_number} is merged at {sha}, but GitHub does not name the merge \
                 commit"
            ),
        )
    } else {
        match head_checks(&at_head, &ctx.required_checks) {
            HeadChecks::Green(_) => return Ok(merge_sha),
            HeadChecks::Pending => {
                return Err(defer_step(
                    ctx,
                    STEP_MERGE,
                    format!(
                        "the GitHub checks of pull request #{pr_number} at {sha} are still running"
                    ),
                )
                .await);
            }
            // Not `delivery_ci_red`: that starts a rework, and this code is already merged.
            HeadChecks::Red(names) if merged => (
                "delivery_merge_refused",
                format!(
                    "pull request #{pr_number} is already merged at {sha}, but these GitHub \
                     checks failed there: {names}"
                ),
            ),
            HeadChecks::Red(names) => (
                rework::CI_RED,
                format!("the GitHub checks at {sha} failed before the merge: {names}"),
            ),
            HeadChecks::Absent(names) => {
                let stale = at_head.is_empty()
                    && elsewhere
                        .iter()
                        .any(|run| run.pull_number == Some(pr_number as i64));
                if stale {
                    (
                        "delivery_ci_stale",
                        format!(
                            "pull request #{pr_number} has check runs only on another sha, none \
                             at {sha}, before the merge"
                        ),
                    )
                } else {
                    (
                        "delivery_ci_missing",
                        format!(
                            "GitHub has no run at {sha} for the required checks before the \
                             merge: {names}"
                        ),
                    )
                }
            }
        }
    };
    let detail = match merge_sha {
        Some(commit) => format!("{detail}; GitHub names {commit} as its merge commit"),
        None => detail,
    };
    Err(refuse_run(
        ctx.pool,
        ctx.tenant,
        ctx.app_key,
        ctx.run_id,
        None,
        class,
        &detail,
    )
    .await)
}

/// What the synced check runs say about CI at one head sha.
enum HeadChecks {
    /// Every run passed and every required check is present; the first required check's run id.
    Green(i64),
    /// Runs exist that have not concluded.
    Pending,
    /// These checks failed.
    Red(String),
    /// These required checks have no run at the head, and nothing there is still running.
    Absent(String),
}

/// Judge the check runs of ONE head sha. `synced_ci_verdict` is the rule
/// `development_projects.record_step` verifies a `ci` claim with, so a `Green` here is recordable.
fn head_checks(runs: &[GithubCheckRunFact], required: &[String]) -> HeadChecks {
    let verdict = synced_ci_verdict(runs);
    if verdict == Some(CiVerdict::Red) {
        let failed: Vec<String> = runs
            .iter()
            .filter(|run| synced_ci_verdict(std::slice::from_ref(*run)) == Some(CiVerdict::Red))
            .map(|run| run.name.clone())
            .collect();
        return HeadChecks::Red(failed.join(", "));
    }
    if !runs.is_empty() && verdict.is_none() {
        return HeadChecks::Pending;
    }
    match required_checks_verdict(
        required,
        runs.iter().map(|run| {
            (
                run.name.as_str(),
                run.status.as_str(),
                run.conclusion.as_deref(),
            )
        }),
    ) {
        RequiredChecks::Red(names) => HeadChecks::Red(names.join(", ")),
        RequiredChecks::Missing(names) => HeadChecks::Absent(names.join(", ")),
        RequiredChecks::Pending(_) => HeadChecks::Pending,
        RequiredChecks::Green => runs
            .iter()
            .find(|run| required.first() == Some(&run.name))
            .map_or(HeadChecks::Pending, |run| HeadChecks::Green(run.github_id)),
    }
}

/// The run id of the first required check, once GitHub's synced facts make CI green at `head_sha`.
///
/// Checks still running defer the dispatch (same attempt). Red, stale and missing checks fail the
/// run.
/// `seen_absent` says an earlier dispatch already found a required check absent.
async fn green_check(
    ctx: &Delivery<'_>,
    pr_number: u64,
    head_sha: &str,
    seen_absent: bool,
) -> Result<i64, Stop> {
    let sha = head_sha.to_ascii_lowercase();
    let pull = synced_pull(ctx, pr_number).await?;
    let mut tx = store::begin_scoped(ctx.pool, ctx.tenant)
        .await
        .map_err(db)?;
    let runs = store::github_channel::list_check_runs_tx(&mut tx, ctx.tenant, ctx.repository.id)
        .await
        .map_err(db)?;
    tx.commit().await.map_err(db)?;
    let (at_head, elsewhere): (Vec<_>, Vec<_>) =
        runs.into_iter().partition(|run| run.head_sha == sha);

    let (class, detail) = if let Some(pull) = pull.filter(|pull| pull.head_sha != sha) {
        (
            "delivery_ci_stale",
            format!(
                "pull request #{pr_number} moved to {}; the checks at {sha} no longer judge it",
                pull.head_sha
            ),
        )
    } else {
        match head_checks(&at_head, &ctx.required_checks) {
            HeadChecks::Green(check_run_id) => return Ok(check_run_id),
            HeadChecks::Pending => {
                return Err(defer_step(
                    ctx,
                    STEP_CI_RECORD,
                    format!(
                        "the GitHub checks of pull request #{pr_number} at {sha} are still running"
                    ),
                )
                .await);
            }
            HeadChecks::Red(names) => (
                rework::CI_RED,
                format!("the GitHub checks at {sha} failed: {names}"),
            ),
            HeadChecks::Absent(names) if !seen_absent => {
                finish_step(
                    ctx,
                    STEP_CI_RECORD,
                    "running",
                    &json!({"absent_checks": names}),
                )
                .await?;
                return Err(defer_step(
                    ctx,
                    STEP_CI_RECORD,
                    format!("GitHub has no run yet at {sha} for: {names}"),
                )
                .await);
            }
            HeadChecks::Absent(names) => {
                let stale = at_head.is_empty()
                    && elsewhere
                        .iter()
                        .any(|run| run.pull_number == Some(pr_number as i64));
                if stale {
                    (
                        "delivery_ci_stale",
                        format!(
                            "pull request #{pr_number} has check runs only on another sha, none at {sha}"
                        ),
                    )
                } else {
                    (
                        "delivery_ci_missing",
                        format!("GitHub has no run at {sha} for the required checks: {names}"),
                    )
                }
            }
        }
    };
    Err(refuse_run(
        ctx.pool,
        ctx.tenant,
        ctx.app_key,
        ctx.run_id,
        Some(ctx.at(STEP_CI_RECORD)),
        class,
        &detail,
    )
    .await)
}

/// The `run_id` a `ci` record names: the Actions workflow run `development_projects.close` later
/// resolves, or `check-run:<id>` when the check is not an Actions job.
async fn ci_run_id(ctx: &Delivery<'_>, check_run_id: i64) -> Result<String, ExecutorFailure> {
    let unavailable = |detail: String| {
        ExecutorFailure::retryable(format!(
            "resolve the workflow run of check run {check_run_id}: {detail}"
        ))
    };
    let (github, repo) = github_client(ctx).await.map_err(unavailable)?;
    match github.check_workflow_run_id(&repo, check_run_id).await {
        Ok(run_id) => Ok(run_id.to_string()),
        Err(GitHubError::NotFound { .. }) => Ok(format!("check-run:{check_run_id}")),
        Err(error) => Err(unavailable(error.to_string())),
    }
}

/// Pull request `number` as GitHub has it now. That it cannot be read is an outage, unless GitHub
/// says that it does not exist.
async fn read_pull(ctx: &Delivery<'_>, number: u64) -> Result<PullStatus, Stop> {
    let unavailable = |detail: String| {
        Stop::Retry(ExecutorFailure::retryable(format!(
            "read pull request #{number}: {detail}"
        )))
    };
    let (github, repo) = github_client(ctx).await.map_err(unavailable)?;
    match github.get_pull(&repo, number).await {
        Ok(pull) => Ok(pull),
        Err(error @ GitHubError::NotFound { .. }) => Err(refuse_run(
            ctx.pool,
            ctx.tenant,
            ctx.app_key,
            ctx.run_id,
            None,
            "delivery_response_unreadable",
            &format!("pull request #{number} cannot be read before the merge: {error}"),
        )
        .await),
        Err(error) => Err(unavailable(error.to_string())),
    }
}

/// The repository's own GitHub client, and the repository's name for it.
async fn github_client(ctx: &Delivery<'_>) -> Result<(GitHub, RepoRef), String> {
    let mut tx = store::begin_scoped(ctx.pool, ctx.tenant)
        .await
        .map_err(|error| error.to_string())?;
    let github = crate::blog::repository_client(
        &mut tx,
        ctx.tenant,
        &IntegrationSources::from_env(),
        &ctx.repository,
        "run.execute",
    )
    .await
    .map_err(|error| error.detail)?;
    tx.commit().await.map_err(|error| error.to_string())?;
    let repo =
        RepoRef::parse_slug(&ctx.repo).ok_or_else(|| format!("{} is not owner/name", ctx.repo))?;
    Ok((github, repo))
}

/// The recorded pull request or CI evidence, when it already says what this run found.
///
/// A rework that answers the finding without a new commit leaves the head where it was. An earlier
/// run recorded that head, and evidence is recorded once per commit, so this run cites it.
async fn already_recorded(
    ctx: &Delivery<'_>,
    step: &str,
    evidence: &Value,
) -> Result<Option<Value>, ExecutorFailure> {
    let (step, same): (Step, [&str; 2]) = match step {
        "pull_request" => (Step::PullRequest, ["number", "head_sha"]),
        "ci" => (Step::Ci, ["sha", "verdict"]),
        _ => return Ok(None),
    };
    let mut tx = store::begin_scoped(ctx.pool, ctx.tenant)
        .await
        .map_err(db)?;
    let row = store::development::step_tx(&mut tx, ctx.tenant, ctx.development_project_id, step)
        .await
        .map_err(|error| {
            ExecutorFailure::retryable(format!("read the recorded {step:?} step: {error:?}"))
        })?;
    tx.commit().await.map_err(db)?;
    Ok(row
        .filter(|row| {
            same.iter()
                .all(|key| row.evidence.get(key) == evidence.get(key))
        })
        .map(|row| json!({"output": step_out_json(&row), "already_recorded": true})))
}

/// Record one development-project step through its action (`development_projects.record_step`).
async fn record_step(
    ctx: &Delivery<'_>,
    position: i32,
    step: &str,
    evidence: Value,
) -> Result<(), Stop> {
    // On the heap for the reason `call_action` names.
    let recorded = Box::pin(already_recorded(ctx, step, &evidence)).await?;
    let input = start_record(ctx, position, step, evidence).await?;
    if let Some(recorded) = recorded {
        finish_step(ctx, position, "succeeded", &recorded).await?;
        return Ok(());
    }
    let body = step_action(
        ctx,
        position,
        "development_projects.record_step",
        input,
        Some(step_key(ctx, position)),
    )
    .await?;
    finish_step(ctx, position, "succeeded", &body).await?;
    Ok(())
}

/// The commit a gate's recorded `meta.head_sha` names, when it names one.
fn gate_head_sha(record: &store::approval::ApprovalRecord) -> Option<&str> {
    record
        .meta
        .get("head_sha")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|sha| !sha.is_empty())
}

/// Whether a gate's recorded `meta.head_sha` is the commit the gate is asked to judge. A gate
/// whose head is another commit (or none) is never this head's decision.
fn gate_judges_head(record: &store::approval::ApprovalRecord, head_sha: &str) -> bool {
    gate_head_sha(record).is_some_and(|sha| sha.eq_ignore_ascii_case(head_sha))
}

/// Park the run on one human gate of the development project.
///
/// An existing run-linked approval for the gate AT THIS HEAD decides: `Approved` finishes the
/// step and continues; `Pending` re-parks the run; any other status finishes the run
/// `approval_not_granted`. A gate whose `meta.head_sha` is another commit never counts. With no
/// approval for this head the gate is opened on the run (`kind = "development"`, `project_id` =
/// the run's project, the tenant's quorum for the gate) and the run parks `waiting_approval`. A
/// pending gate for the same project and name that this run did not open is refused
/// `delivery_gate_conflict` rather than adopted; an approved, rejected or otherwise decided gate
/// — for another commit or from an earlier failed run — is history and never blocks this run, so
/// a new gate opens.
async fn gate_step(
    ctx: &Delivery<'_>,
    position: i32,
    gate: &'static str,
    head_sha: &str,
    pr_number: u64,
) -> Result<Gate, Stop> {
    let mut tx = store::begin_scoped(ctx.pool, ctx.tenant)
        .await
        .map_err(db)?;
    let rows = store::approval::list_approvals_tx(
        &mut tx,
        ctx.tenant,
        None,
        Some(ctx.run_id),
        None,
        None,
        None,
        None,
        200,
    )
    .await
    .map_err(db)?;
    let existing = rows.into_iter().find(|record| {
        record.approval.gate == gate
            && record.approval.kind == GATE_KIND
            && gate_judges_head(record, head_sha)
    });
    if let Some(record) = existing {
        let approval = record.approval;
        match approval.status {
            ApprovalStatus::Approved => {
                let output = json!({
                    "approval_id": approval.id.to_string(),
                    "gate": gate,
                    "status": "approved",
                    "head_sha": head_sha,
                    "required_decisions": approval.required_decisions,
                });
                store::workflow::run::finish_step_tx(
                    &mut tx,
                    ctx.tenant,
                    ctx.run_id,
                    ctx.at(position),
                    1,
                    "succeeded",
                    &output,
                    Some(&hash_value(&output)),
                    None,
                    None,
                )
                .await
                .map_err(db)?;
                tx.commit().await.map_err(db)?;
                Ok(Gate::Approved(approval.id))
            }
            ApprovalStatus::Pending => {
                // A re-dispatch while the gate is still pending: re-park the run and stop.
                let _ = store::run::transition_run_tx(
                    &mut tx,
                    ctx.tenant,
                    ctx.run_id,
                    RunStatus::WaitingApproval,
                )
                .await;
                tx.commit().await.map_err(db)?;
                Ok(Gate::Parked)
            }
            other => {
                let detail = format!(
                    "the {gate} gate {} resolved {}; the delivery run stops",
                    approval.id,
                    other.as_str()
                );
                let output = json!({
                    "approval_id": approval.id.to_string(),
                    "gate": gate,
                    "status": other.as_str(),
                });
                store::workflow::run::finish_step_tx(
                    &mut tx,
                    ctx.tenant,
                    ctx.run_id,
                    ctx.at(position),
                    1,
                    "failed",
                    &output,
                    Some(&hash_value(&output)),
                    None,
                    Some(&detail),
                )
                .await
                .map_err(db)?;
                finish_failed(
                    &mut tx,
                    ctx.tenant,
                    ctx.app_key,
                    ctx.run_id,
                    "approval_not_granted",
                    &detail,
                )
                .await?;
                tx.commit().await.map_err(db)?;
                Err(Stop::Finished)
            }
        }
    } else {
        // A gate for this project and name that is not this run's is not adopted: its decision
        // does not resume this run. ONLY a pending gate blocks (only one pending gate may exist
        // per project/gate); an approved, rejected or otherwise decided gate — for another commit
        // or left behind by an earlier failed run — is history, never a conflict, so a new gate
        // opens.
        let other = crate::development::find_gate(&mut tx, ctx.tenant, ctx.project_id, gate)
            .await
            .map_err(|error| Stop::Retry(ExecutorFailure::retryable(error.detail)))?;
        let other = other.filter(|record| record.approval.status == ApprovalStatus::Pending);
        if let Some(other) = other {
            let detail = format!(
                "a {gate} gate ({}) is already {} for project {}; the delivery run does not adopt \
                 a gate it did not open",
                other.approval.id,
                other.approval.status.as_str(),
                ctx.project_key
            );
            drop(tx);
            return Err(refuse_run(
                ctx.pool,
                ctx.tenant,
                ctx.app_key,
                ctx.run_id,
                Some(ctx.at(position)),
                "delivery_gate_conflict",
                &detail,
            )
            .await);
        }
        let required = match store::approval_policy::get(&mut tx, ctx.tenant, gate).await {
            Ok(Some(policy)) => policy.required_decisions,
            Ok(None) => 1,
            Err(error) => return Err(Stop::Retry(db(error))),
        };
        let target = if gate == REVIEW_GATE {
            format!("review:{}:{head_sha}", ctx.project_id)
        } else {
            format!("merge:{}:{head_sha}", ctx.project_id)
        };
        let meta = json!({
            "development_project_id": ctx.development_project_id.to_string(),
            "implementer_id": ctx.implementer_id.to_string(),
            "target": target,
            "gate_set": ctx.gate_set,
            "head_sha": head_sha,
            "pr_number": pr_number,
            "run_id": ctx.run_id.to_string(),
        });
        let approval = store::approval::open_gate_with_meta_tx(
            &mut tx,
            ctx.tenant,
            ctx.run_id,
            gate,
            GATE_KIND,
            required,
            None,
            Some(ctx.actor_id),
            meta,
        )
        .await
        .map_err(|error| Stop::Retry(db(error)))?;
        let input = json!({
            "gate": gate,
            "target": target,
            "approval_id": approval.id.to_string(),
        });
        store::workflow::run::start_step_tx(
            &mut tx,
            ctx.tenant,
            ctx.run_id,
            &NewWorkflowStep {
                position: ctx.at(position),
                attempt: 1,
                node_id: None,
                action: gate.to_owned(),
                input: input.clone(),
                input_hash: Some(hash_value(&input)),
                scenario_keys: Vec::new(),
            },
        )
        .await
        .map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok(Gate::Parked)
    }
}

/// The `id` of a succeeded step's recorded output, or `None` when the step has not run yet.
async fn recorded_id(
    ctx: &Delivery<'_>,
    steps: &BTreeMap<i32, RunStepRow>,
    position: i32,
    what: &str,
) -> Result<Option<String>, Stop> {
    let Some(output) = succeeded_output(steps, position) else {
        return Ok(None);
    };
    match doc_id(output) {
        Some(id) => Ok(Some(id)),
        None => Err(refuse_run(
            ctx.pool,
            ctx.tenant,
            ctx.app_key,
            ctx.run_id,
            Some(ctx.at(position)),
            "delivery_response_unreadable",
            &format!("{what} recorded no id: {output}"),
        )
        .await),
    }
}

/// The inner `output` document of an internal action's response envelope.
fn internal_output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn doc_id(doc: &Value) -> Option<String> {
    doc.get("id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
}

fn job_status(doc: &Value) -> Option<&str> {
    doc.get("status")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|status| !status.is_empty())
}

/// The lane commit the coding service recorded the workspace was created from
/// (`WorkspaceMeta.base_commit`).
fn workspace_base_commit(doc: &Value) -> Option<&str> {
    doc.get("base_commit")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|sha| !sha.is_empty())
}

/// The workspace revision the coding service answered on create (`WorkspaceMeta.revision`); both
/// jobs pin it in their `source` so a workspace that moved is refused (`revision_conflict`).
fn workspace_revision(doc: &Value) -> Option<i64> {
    doc.get("revision").and_then(Value::as_i64)
}

/// The tests a coding `test` job's result reports as executed: the sum over its `tests` reports
/// of `total - skipped` (the coding runner's own rule). `None` when the result carries no `tests`
/// array, which counts as zero executed tests.
fn executed_test_count(doc: &Value) -> Option<u64> {
    let reports = doc.pointer("/result/tests").and_then(Value::as_array)?;
    Some(
        reports
            .iter()
            .map(|report| {
                let total = report.get("total").and_then(Value::as_u64).unwrap_or(0);
                let skipped = report.get("skipped").and_then(Value::as_u64).unwrap_or(0);
                total.saturating_sub(skipped)
            })
            .sum(),
    )
}

/// Whether a `coding_workspaces.create` refusal is the coding service's `workspace_git_not_found`
/// answer (404): the external action layer maps an upstream 4xx to `422 action-external-refused`
/// naming the upstream status in its detail, and 404 is the only answer this call gives when the
/// lane ref (or the repository) cannot be resolved.
fn coding_workspace_not_found(error: &ActionError) -> bool {
    error.code == "action-external-refused" && error.detail.contains("with 404 (")
}

fn pull_number(doc: &Value) -> Option<u64> {
    doc.get("number").and_then(Value::as_u64)
}

fn pull_url(doc: &Value) -> Option<&str> {
    ["html_url", "url"].iter().find_map(|key| {
        doc.get(*key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|url| !url.is_empty())
    })
}

fn pull_head_sha(doc: &Value) -> Option<&str> {
    doc.pointer("/head/sha")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|sha| !sha.is_empty())
}

fn merge_sha_of(doc: &Value) -> Option<&str> {
    doc.get("sha")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|sha| !sha.is_empty())
}

fn short_hex(id: Uuid) -> String {
    id.simple().to_string().chars().take(8).collect()
}
