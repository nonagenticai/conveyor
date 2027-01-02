//! The `delivery` run executor: one bound work-package run driven through the external `coding`
//! service and the GitHub gateway (ADR 0043 / ADR 0044; status overview 2026-12-27 §2.1 C1).
//!
//! The `coding` service is not in this repository, so a local axum stub answers
//! `POST /api/workspaces`, `POST /api/jobs`, `POST /api/jobs/status` and `POST /api/github`
//! and the GitHub REST reads `development_projects.sync_github` makes (`CONVEYOR_EXTERNAL_CODING_URL`
//! and `CONVEYOR_GITHUB_API_BASE` are process-global, so one test at a time).
//!
//! Proves:
//! - a bound delivery run on a work-package card drives workspace → implement → test → pull
//!   request → branch/pull_request/ci records → review gate (parks `waiting_approval`), and after
//!   the human review approval resumes → merge gate → merge → merge record → receipt;
//! - the implementer cannot decide its own gate (`implementer_cannot_decide`);
//! - a poll while the coding job is still running is a deferred continuation (no attempt spent),
//!   so a job that answers "running" more than five times still succeeds, and a deferring poll
//!   past the overall deadline fails the run typed `delivery_deadline_exceeded` (the deadline is
//!   anchored on the step's first `created_at`, so polling never moves it, and it is checked only
//!   when about to defer again, so a run parked at a human gate or settling after an outage is
//!   never failed);
//! - both coding jobs pin the workspace `revision` the create answered;
//! - a test job that succeeded with zero executed tests fails the run `delivery_test_failed`;
//! - a missing work-package spec and a release with no grants are refused typed, before any
//!   external call and with no step written;
//! - the `ci` step is recorded only from GitHub's check runs at the PR head: green records it,
//!   pending defers, red, missing and stale checks fail the run typed, and a coding job is
//!   never recorded as CI; CI is read again just before the merge, so a check that turns red
//!   (or a head that moved) after the gate blocks the merge;
//! - a `pulls_create` 422 adopts the open pull request GitHub already lists for the same head,
//!   base and head sha; a pull request with the same head/base names but another head sha is
//!   never adopted (the 422 refusal stands);
//! - gates are bound to the `head_sha` they record: an approval for another commit never counts,
//!   an approved gate for another head never blocks a later gate, only a pending gate conflicts
//!   (`delivery_gate_conflict`), and an approved gate left by an earlier failed run never blocks
//!   the next run;
//! - the pull request, CI and merge records each carry the synced `github_fact` they were verified
//!   against, and a resumed dispatch repeats no recorded step, pull request or merge;
//! - a repository with no registration, credential or required checks is refused before any call;
//! - a rejected gate cancels the run.

use crate::support;
use crate::support::work_package;

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex};

use conveyor_actions::executor::ExecutorFailure;
use conveyor_domain::executor::ExecutorKind;
use conveyor_domain::organisation::BindingStatus;
use conveyor_store as store;
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx,
    job_create_tx, job_release_publish_tx,
};
use serde_json::{Value, json};
use uuid::Uuid;

pub(crate) const APP_KEY: &str = "conveyor";
/// The PR head sha the stub answers.
pub(crate) const HEAD_SHA: &str = "0123456789abcdef0123456789abcdef01234567";
/// The squash merge commit: not the head, so only a synced merge fact makes it recordable.
const MERGE_SHA: &str = "89abcdef0123456789abcdef0123456789abcdef";
/// Another commit, the default branch's head.
pub(crate) const OTHER_SHA: &str = "fedcba9876543210fedcba9876543210fedcba98";

/// `CONVEYOR_EXTERNAL_CODING_URL` is process-global: every test in this module takes turns.
pub(crate) static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// One `run_step` row: position, action, status, output, error, scenario_keys.
type StepRow = (i32, String, String, Value, Option<String>, Vec<String>);

// ── the coding + GitHub gateway stub ────────────────────────────────────────────────────────

pub(crate) struct StubState {
    calls: Mutex<Vec<(String, Value)>>,
    implement_polls: Mutex<VecDeque<String>>,
    test_polls: Mutex<VecDeque<String>>,
    /// The `base_commit` the workspace create answers (the lane commit the workspace was made
    /// from).
    workspace_base_commit: Mutex<String>,
    /// The `revision` the workspace create answers (`WorkspaceMeta.revision`).
    workspace_revision: Mutex<i64>,
    /// When set, `/api/workspaces` answers this error instead of a workspace.
    workspace_error: Mutex<Option<(axum::http::StatusCode, Value)>>,
    /// The `tests` reports a succeeded `test` job's result carries.
    test_reports: Mutex<Vec<Value>>,
    /// When set, `/api/github` `pulls_create` answers 422 (an open pull request already exists).
    pub(crate) pulls_create_conflict: Mutex<bool>,
    pub(crate) github: Mutex<GithubState>,
}

/// What the GitHub REST reads answer.
pub(crate) struct GithubState {
    /// The body `pulls_create` opened the pull request with.
    pub(crate) opened: Option<Value>,
    /// A pull request GitHub already lists (adoption of an existing open pull request).
    existing_pull: Option<Value>,
    pub(crate) head_sha: String,
    merged: bool,
    /// While set, the pull list still shows a merged pull request as open.
    merge_unlisted: bool,
    /// While set, the pull request itself still shows as open after its merge.
    merge_unseen: bool,
    /// Open the next pull request, or do the next merge, and drop the connection without an answer.
    lose_answer: bool,
    /// The check runs by commit sha.
    pub(crate) checks: BTreeMap<String, Vec<Value>>,
}

impl GithubState {
    /// Pull request 42 as GitHub shows it, `merged` or still open.
    fn pull(&self, merged: bool) -> Option<Value> {
        if let Some(existing) = &self.existing_pull {
            return Some(existing.clone());
        }
        let opened = self.opened.as_ref()?;
        Some(json!({
            "id": 4200,
            "number": 42,
            "title": opened["title"],
            "body": opened["body"],
            "state": if merged { "closed" } else { "open" },
            "head": {"ref": opened["head"], "sha": self.head_sha},
            "base": {"ref": opened["base"]},
            "merged_at": merged.then_some("2026-12-28T12:00:00Z"),
            "merge_commit_sha": merged.then_some(MERGE_SHA),
            "html_url": "https://github.com/nonagenticai/conveyor/pull/42",
        }))
    }
}

/// One check run of pull request 42.
pub(crate) fn check(
    id: u64,
    name: &str,
    sha: &str,
    status: &str,
    conclusion: Option<&str>,
) -> Value {
    json!({
        "id": id,
        "name": name,
        "status": status,
        "conclusion": conclusion,
        "head_sha": sha,
        "pull_requests": [{"number": 42}],
    })
}

/// The required check, `checks`, at the PR head.
pub(crate) fn required(status: &str, conclusion: Option<&str>) -> Value {
    check(501, "checks", HEAD_SHA, status, conclusion)
}

pub(crate) struct DeliveryStub {
    base: String,
    pub(crate) state: Arc<StubState>,
    task: tokio::task::JoinHandle<()>,
}

async fn workspaces(
    axum::extract::State(state): axum::extract::State<Arc<StubState>>,
    axum::Json(body): axum::Json<Value>,
) -> (axum::http::StatusCode, axum::Json<Value>) {
    state
        .calls
        .lock()
        .expect("calls")
        .push(("/api/workspaces".to_owned(), body.clone()));
    if let Some((status, error)) = state
        .workspace_error
        .lock()
        .expect("workspace error")
        .clone()
    {
        return (status, axum::Json(error));
    }
    let base_commit = state
        .workspace_base_commit
        .lock()
        .expect("workspace base commit")
        .clone();
    let revision = *state.workspace_revision.lock().expect("workspace revision");
    (
        axum::http::StatusCode::OK,
        axum::Json(json!({
            "id": "ws-1",
            "name": body["name"],
            "revision": revision,
            "base_commit": base_commit,
        })),
    )
}

pub(crate) async fn jobs(
    axum::extract::State(state): axum::extract::State<Arc<StubState>>,
    axum::Json(body): axum::Json<Value>,
) -> axum::Json<Value> {
    state
        .calls
        .lock()
        .expect("calls")
        .push(("/api/jobs".to_owned(), body.clone()));
    let id = if body["kind"] == json!("check") {
        "job-impl"
    } else {
        "job-test"
    };
    axum::Json(json!({"id": id, "kind": body["kind"], "status": "queued"}))
}

pub(crate) async fn job_status(
    axum::extract::State(state): axum::extract::State<Arc<StubState>>,
    axum::Json(body): axum::Json<Value>,
) -> axum::Json<Value> {
    state
        .calls
        .lock()
        .expect("calls")
        .push(("/api/jobs/status".to_owned(), body.clone()));
    let id = body["id"].as_str().unwrap_or_default().to_owned();
    let status = if id == "job-impl" {
        state
            .implement_polls
            .lock()
            .expect("polls")
            .pop_front()
            .unwrap_or_else(|| "succeeded".to_owned())
    } else {
        state
            .test_polls
            .lock()
            .expect("polls")
            .pop_front()
            .unwrap_or_else(|| "succeeded".to_owned())
    };
    let kind = if id == "job-impl" { "check" } else { "test" };
    let mut doc = json!({"id": id, "kind": kind, "status": status});
    if status == "succeeded" {
        let result = if id == "job-impl" {
            json!({
                "status": "succeeded",
                "summary": "all checks passed",
                "checks": [{"name": "cargo clippy", "status": "passed", "duration_ms": 10}],
            })
        } else {
            json!({
                "status": "succeeded",
                "summary": "tests passed",
                "tests": state.test_reports.lock().expect("test reports").clone(),
            })
        };
        doc["result"] = result;
    }
    axum::Json(doc)
}

/// End the request without an answer: the server closes the connection of a handler that panics.
fn drop_connection() -> ! {
    panic!("the stub drops the connection")
}

pub(crate) async fn github(
    axum::extract::State(state): axum::extract::State<Arc<StubState>>,
    axum::Json(body): axum::Json<Value>,
) -> (axum::http::StatusCode, axum::Json<Value>) {
    state
        .calls
        .lock()
        .expect("calls")
        .push(("/api/github".to_owned(), body.clone()));
    match body["op"].as_str().unwrap_or_default() {
        "pulls_create" => {
            if *state.pulls_create_conflict.lock().expect("pull conflict") {
                return (
                    axum::http::StatusCode::UNPROCESSABLE_ENTITY,
                    axum::Json(json!({
                        "error": {
                            "code": "github_api_error",
                            "message": "GitHub answered 422 Unprocessable Entity for \
                                        /repos/nonagenticai/conveyor/pulls: {\"message\": \
                                        \"Validation Failed\", \"errors\": [{\"message\": \"A \
                                        pull request already exists for nonagenticai:wp-lane\"}]}",
                            "retryable": false,
                        }
                    })),
                );
            }
            let lost = {
                let mut github = state.github.lock().expect("github");
                github.opened = Some(body.clone());
                std::mem::take(&mut github.lose_answer)
            };
            if lost {
                // GitHub has one open pull request per branch.
                *state.pulls_create_conflict.lock().expect("pull conflict") = true;
                drop_connection();
            }
            (
                axum::http::StatusCode::OK,
                axum::Json(json!({
                    "number": 42,
                    "html_url": "https://github.com/nonagenticai/conveyor/pull/42",
                    "state": "open",
                    "merged": false,
                    "head": {"sha": HEAD_SHA, "ref": body["head"]},
                    "base": {"ref": body["base"]},
                })),
            )
        }
        "pulls_merge" => {
            let (again, lost) = {
                let mut github = state.github.lock().expect("github");
                let again = std::mem::replace(&mut github.merged, true);
                (again, std::mem::take(&mut github.lose_answer))
            };
            if again {
                return (
                    axum::http::StatusCode::METHOD_NOT_ALLOWED,
                    axum::Json(json!({
                        "error": {
                            "code": "github_api_error",
                            "message": "GitHub answered 405 Method Not Allowed: {\"message\": \
                                        \"Pull Request is not mergeable\"}",
                            "retryable": false,
                        }
                    })),
                );
            }
            if lost {
                drop_connection();
            }
            (
                axum::http::StatusCode::OK,
                axum::Json(json!({
                    "sha": MERGE_SHA,
                    "merged": true,
                    "message": "Pull Request successfully merged",
                })),
            )
        }
        other => (
            axum::http::StatusCode::BAD_REQUEST,
            axum::Json(json!({"error": format!("undeclared github op {other}")})),
        ),
    }
}

/// The GitHub REST reads of `development_projects.sync_github`, and the Actions job read that
/// names a check's workflow run.
pub(crate) async fn github_rest(
    axum::extract::State(state): axum::extract::State<Arc<StubState>>,
    axum::extract::Path((_owner, _repo, rest)): axum::extract::Path<(String, String, String)>,
) -> (axum::http::StatusCode, axum::Json<Value>) {
    let state = state.github.lock().expect("github");
    let answer = match rest.split('/').collect::<Vec<_>>().as_slice() {
        ["issues"] => json!([]),
        ["branches"] => json!([{"name": "main", "commit": {"sha": OTHER_SHA}}]),
        ["pulls"] => json!(state.pull(state.merged && !state.merge_unlisted).as_slice()),
        ["pulls", "42"] => match state.pull(state.merged && !state.merge_unseen) {
            Some(mut pull) => {
                // Only the pull request itself says whether it is merged; the list has the time.
                pull["merged"] = json!(!pull["merged_at"].is_null());
                pull
            }
            None => {
                return (
                    axum::http::StatusCode::NOT_FOUND,
                    axum::Json(json!({"message": "Not Found"})),
                );
            }
        },
        ["commits", sha, "check-runs"] => {
            let runs = state.checks.get(*sha).cloned().unwrap_or_default();
            json!({"total_count": runs.len(), "check_runs": runs})
        }
        ["actions", "jobs", "501"] => json!({"id": 501, "run_id": 9001}),
        _ => {
            return (
                axum::http::StatusCode::NOT_FOUND,
                axum::Json(json!({"message": "Not Found"})),
            );
        }
    };
    (axum::http::StatusCode::OK, axum::Json(answer))
}

impl DeliveryStub {
    async fn start() -> DeliveryStub {
        let state = Arc::new(StubState {
            calls: Mutex::new(Vec::new()),
            implement_polls: Mutex::new(VecDeque::new()),
            test_polls: Mutex::new(VecDeque::new()),
            workspace_base_commit: Mutex::new(HEAD_SHA.to_owned()),
            workspace_revision: Mutex::new(7),
            workspace_error: Mutex::new(None),
            test_reports: Mutex::new(vec![json!({
                "check": "cargo test",
                "total": 3,
                "passed": 3,
                "failed": 0,
                "skipped": 0,
            })]),
            pulls_create_conflict: Mutex::new(false),
            github: Mutex::new(GithubState {
                opened: None,
                existing_pull: None,
                head_sha: HEAD_SHA.to_owned(),
                merged: false,
                merge_unlisted: false,
                merge_unseen: false,
                lose_answer: false,
                checks: BTreeMap::from([(
                    HEAD_SHA.to_owned(),
                    vec![
                        required("completed", Some("success")),
                        check(502, "image", HEAD_SHA, "completed", Some("skipped")),
                    ],
                )]),
            }),
        });
        let app = axum::Router::new()
            .route("/api/workspaces", axum::routing::post(workspaces))
            .route("/api/jobs", axum::routing::post(jobs))
            .route("/api/jobs/status", axum::routing::post(job_status))
            .route("/api/github", axum::routing::post(github))
            .route(
                "/repos/{owner}/{repo}/{*rest}",
                axum::routing::get(github_rest),
            )
            .with_state(Arc::clone(&state));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind stub");
        let addr = listener.local_addr().expect("stub addr");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        DeliveryStub {
            base: format!("http://{addr}"),
            state,
            task,
        }
    }

    fn calls(&self) -> Vec<(String, Value)> {
        self.state.calls.lock().expect("calls").clone()
    }

    pub(crate) fn calls_to(&self, path: &str) -> Vec<Value> {
        self.calls()
            .into_iter()
            .filter(|(seen, _)| seen.as_str() == path)
            .map(|(_, body)| body)
            .collect()
    }

    fn github(&self, change: impl FnOnce(&mut GithubState)) {
        change(&mut self.state.github.lock().expect("github"));
    }

    pub(crate) fn set_checks(&self, sha: &str, runs: Vec<Value>) {
        self.github(|github| github.checks = BTreeMap::from([(sha.to_owned(), runs)]));
    }

    /// How often the gateway was asked for `op`.
    pub(crate) fn github_ops(&self, op: &str) -> usize {
        self.calls_to("/api/github")
            .iter()
            .filter(|body| body["op"] == json!(op))
            .count()
    }

    fn push_implement_poll(&self, status: &str) {
        self.state
            .implement_polls
            .lock()
            .expect("polls")
            .push_back(status.to_owned());
    }

    fn push_test_poll(&self, status: &str) {
        self.state
            .test_polls
            .lock()
            .expect("polls")
            .push_back(status.to_owned());
    }

    /// Change the `base_commit` the workspace create answers.
    fn set_workspace_base_commit(&self, sha: &str) {
        *self
            .state
            .workspace_base_commit
            .lock()
            .expect("workspace base commit") = sha.to_owned();
    }

    /// Make `/api/workspaces` answer this error instead of a workspace.
    fn set_workspace_error(&self, status: axum::http::StatusCode, body: Value) {
        *self.state.workspace_error.lock().expect("workspace error") = Some((status, body));
    }

    /// Change the `revision` the workspace create answers.
    fn set_workspace_revision(&self, revision: i64) {
        *self
            .state
            .workspace_revision
            .lock()
            .expect("workspace revision") = revision;
    }

    /// Set the `tests` reports a succeeded test job's result carries.
    fn set_test_reports(&self, reports: Vec<Value>) {
        *self.state.test_reports.lock().expect("test reports") = reports;
    }

    /// Make `pulls_create` answer 422 (an open pull request already exists for the head/base).
    fn set_pulls_create_conflict(&self) {
        *self
            .state
            .pulls_create_conflict
            .lock()
            .expect("pull conflict") = true;
    }
}

impl Drop for DeliveryStub {
    fn drop(&mut self) {
        self.task.abort();
    }
}

// ── fixtures ────────────────────────────────────────────────────────────────────────────────

pub(crate) fn delivery_definition(grants: Option<Value>) -> Value {
    let mut definition = json!({"executor_kind": "delivery", "limits": {}});
    if let Some(grants) = grants {
        definition["grants"] = grants;
    }
    definition
}

pub(crate) fn delivery_grants() -> Value {
    json!([
        {"op": "coding.workspace_create", "max_side_effect": "write"},
        {"op": "coding.jobs_create", "max_side_effect": "write"},
        {"op": "coding.jobs_get", "max_side_effect": "read"},
        {"op": "github.pulls_create", "max_side_effect": "write"},
        {"op": "github.pulls_merge", "max_side_effect": "write"},
    ])
}

pub(crate) struct Harness {
    pub(crate) pg: support::Pg,
    pub(crate) seeded: support::Seeded,
    pub(crate) stub: DeliveryStub,
    pub(crate) project_key: String,
    board: String,
    lane: String,
    development_project_id: String,
    pub(crate) card: String,
    card_name: String,
    capability: Uuid,
    pub(crate) agent: Uuid,
    pub(crate) reviewer: Uuid,
}

pub(crate) async fn fixture() -> Harness {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let stub = DeliveryStub::start().await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);
    support::set_env("CONVEYOR_GITHUB_API_BASE", &stub.base);
    register_repository(&pg, &seeded).await;
    let reviewer = support::reviewer_id(&pg).await;

    let created = work_package::call(
        &pg,
        &seeded,
        work_package::request(
            seeded.user_id,
            "projects.create",
            json!({
                "title": format!("Delivery {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
                "repo_url": "nonagenticai/conveyor",
            }),
        ),
    )
    .await
    .expect("projects.create");
    assert_eq!(created.status, 201, "{}", created.body);
    let project_id = work_package::text(work_package::output(&created.body), "id");
    let view = work_package::call(
        &pg,
        &seeded,
        work_package::request(seeded.user_id, "projects.get", json!({"id": project_id})),
    )
    .await
    .expect("projects.get");
    assert_eq!(view.status, 200, "{}", view.body);
    let project_key = work_package::text(&work_package::output(&view.body)["project"], "key");
    let board = work_package::text(&work_package::output(&view.body)["boards"][0], "id");
    let board_view = work_package::call(
        &pg,
        &seeded,
        work_package::request(seeded.user_id, "boards.get", json!({"id": board})),
    )
    .await
    .expect("boards.get");
    assert_eq!(board_view.status, 200, "{}", board_view.body);
    let lane = work_package::output(&board_view.body)["lists"]
        .as_array()
        .expect("the board's lanes")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .map(|row| work_package::text(&row["list"], "id"))
        .unwrap_or_else(|| panic!("no active lane in {}", board_view.body));

    work_package::seed_delivery_card_type(&pg, &seeded).await;
    let card_name = format!("Delivery card {}", Uuid::now_v7().simple());
    let created_card = work_package::call(
        &pg,
        &seeded,
        work_package::request(
            seeded.user_id,
            "cards.create",
            json!({
                "board_id": board,
                "list_id": lane,
                "name": card_name,
                "card_type_code": "delivery",
            }),
        ),
    )
    .await
    .expect("cards.create");
    assert_eq!(created_card.status, 201, "{}", created_card.body);
    let card = work_package::text(work_package::output(&created_card.body), "id");
    let spec = work_package::put_spec(&pg, &seeded, &card, work_package::ONE_SCENARIO, None).await;
    assert!(
        (200..300).contains(&spec.status),
        "cards.spec_put: {} {}",
        spec.status,
        spec.body
    );

    let development = {
        let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let development = store::development::insert_tx(
            &mut tx,
            seeded.tenant,
            &store::development::NewDevelopmentProject {
                project_id: Uuid::parse_str(&project_id).expect("a project id"),
                repo: "nonagenticai/conveyor".to_owned(),
                lane: format!("wp/{project_key}-1d8b9fcb-delivery"),
                issue_ref: None,
                implementer_id: seeded.user_id,
                gate_set: json!(["review", "merge", "deploy"]),
                instrument_ref: None,
                acceptance_command: "cargo test".to_owned(),
                created_by: Some(seeded.user_id),
            },
        )
        .await
        .expect("the development project");
        tx.commit().await.expect("commit");
        development.id.to_string()
    };

    let (capability, agent) = seed_agent(&pg, &seeded).await;
    Harness {
        pg,
        seeded,
        stub,
        project_key,
        board,
        lane,
        development_project_id: development,
        card,
        card_name,
        capability,
        agent,
        reviewer,
    }
}

/// The delivery repository: registered, with a sealed credential and one required check.
async fn register_repository(pg: &support::Pg, seeded: &support::Seeded) {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope");
    let secret = store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "github.delivery",
        b"test-delivery-token",
        "tenant",
    )
    .await
    .expect("the sealed GitHub credential");
    let repository = store::repository::create_repository_tx(
        &mut tx,
        seeded.tenant,
        &store::repository::NewRepository {
            provider: "github".to_owned(),
            url: "https://github.com/nonagenticai/conveyor".to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id: Some(secret.id),
        },
    )
    .await
    .expect("the repository row");
    store::development::set_gate_set_tx(
        &mut tx,
        seeded.tenant,
        repository.id,
        &json!([]),
        &json!(["checks"]),
        false,
        None,
    )
    .await
    .expect("the repository gate set");
    tx.commit().await.expect("commit");
}

/// One active capability and its one active executor.
async fn seed_agent(pg: &support::Pg, seeded: &support::Seeded) -> (Uuid, Uuid) {
    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (capability_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'cap.delivery', 'Delivery', 'active') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("capability");
    let (agent_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, allowed_actions,
              max_iterations, timeout_secs)
         VALUES ($1, $2, 'delivery', 'tool_agent', 'active', 'router/medium', 'agent@1',
                 '{}'::text[], 3, 60)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(capability_id)
    .fetch_one(&mut *tx)
    .await
    .expect("agent");
    tx.commit().await.expect("commit");
    (capability_id, agent_id)
}

/// One job and its published release, compiled from the definition the test names.
async fn seed_job(
    pg: &support::Pg,
    seeded: &support::Seeded,
    key: &str,
    definition: Value,
) -> (Uuid, Uuid) {
    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let industry = industry_create_tx(
        &mut tx,
        seeded.tenant,
        &NewIndustry {
            key: format!("ind-{key}"),
            name: "Industry".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("industry");
    let department = store::actions::department_create(
        &mut tx,
        seeded.tenant,
        &store::actions::NewDepartment {
            name: "delivery",
            parent_id: None,
            industry_id: Some(industry.id),
            ordinal: Some(1),
            is_primary: true,
        },
    )
    .await
    .expect("department");
    let job = job_create_tx(
        &mut tx,
        seeded.tenant,
        &NewJob {
            job_key: key.to_owned(),
            industry_id: industry.id,
            family: "engineering".to_owned(),
            title: "Delivery job".to_owned(),
            status: "active".to_owned(),
            definition,
            meta: json!({}),
            departments: vec![PlacementIn {
                department_id: department.id,
                ordinal: 1,
                is_primary: true,
            }],
        },
    )
    .await
    .expect("job");
    let release = job_release_publish_tx(&mut tx, seeded.tenant, job.id)
        .await
        .expect("release");
    tx.commit().await.expect("commit");
    (job.id, release.id)
}

impl Harness {
    /// A delivery binding on a fresh job/release, and a run over the work-package card.
    pub(crate) async fn start_run(&self, definition: Value) -> Uuid {
        let key = format!("delivery_{}", Uuid::now_v7().simple());
        let (job, release) = seed_job(&self.pg, &self.seeded, &key, definition).await;
        let binding = {
            let mut tx = store::begin_scoped(&self.pg.runtime, self.seeded.tenant)
                .await
                .expect("scope");
            let binding = job_binding_create_tx(
                &mut tx,
                self.seeded.tenant,
                &NewBinding {
                    job_id: job,
                    release_id: release,
                    executor_kind: ExecutorKind::delivery(),
                    process_id: None,
                    capability_agent_id: Some(self.agent),
                    capability_id: Some(self.capability),
                    meta: json!({}),
                    status: BindingStatus::Active,
                },
                &conveyor_domain::executor::Registry::builtin(),
            )
            .await
            .expect("the delivery binding");
            tx.commit().await.expect("commit");
            binding.id
        };
        self.create_run(&self.card, binding, &["one-spec-per-card"])
            .await
    }

    async fn create_run(&self, card: &str, binding: Uuid, plan: &[&str]) -> Uuid {
        let created = work_package::call(
            &self.pg,
            &self.seeded,
            work_package::request(
                self.seeded.user_id,
                "runs.create",
                json!({"card_id": card, "job_binding_id": binding, "scenario_keys": plan}),
            ),
        )
        .await
        .expect("runs.create");
        assert_eq!(created.status, 201, "{}", created.body);
        Uuid::parse_str(&work_package::text(
            work_package::output(&created.body),
            "id",
        ))
        .expect("a run id")
    }

    pub(crate) async fn execute(&self, run: Uuid) -> Result<(), ExecutorFailure> {
        conveyor_actions::executor::execute_run(&self.pg.runtime, self.seeded.tenant, APP_KEY, run)
            .await
    }

    pub(crate) async fn run_row(&self, run: Uuid) -> (String, Option<String>) {
        sqlx::query_as("SELECT status, error_class FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(self.seeded.tenant_id)
            .bind(run)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("the run row")
    }

    pub(crate) async fn run_message(&self, run: Uuid) -> Option<String> {
        sqlx::query_scalar("SELECT error_message FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(self.seeded.tenant_id)
            .bind(run)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("the run's error message")
    }

    pub(crate) async fn steps(&self, run: Uuid) -> Vec<StepRow> {
        sqlx::query_as(
            "SELECT position, action, status, output, error, scenario_keys
               FROM run_step
              WHERE tenant_id = $1 AND run_id = $2 AND attempt = 1
              ORDER BY position",
        )
        .bind(self.seeded.tenant_id)
        .bind(run)
        .fetch_all(&self.pg.super_pool)
        .await
        .expect("the run_step rows")
    }

    pub(crate) async fn gate_approval(&self, run: Uuid, gate: &str) -> Option<(String, String)> {
        sqlx::query_as(
            "SELECT id::text, status FROM approval
              WHERE tenant_id = $1 AND run_id = $2 AND gate = $3 AND kind = 'development'
              ORDER BY created_at DESC, id DESC LIMIT 1",
        )
        .bind(self.seeded.tenant_id)
        .bind(run)
        .bind(gate)
        .fetch_optional(&self.pg.super_pool)
        .await
        .expect("the gate row")
    }

    pub(crate) async fn decide(
        &self,
        actor: Uuid,
        approval_id: &str,
        decision: &str,
    ) -> Result<Value, conveyor_actions::ActionError> {
        let outcome = work_package::call(
            &self.pg,
            &self.seeded,
            work_package::request(
                actor,
                "approvals.decide",
                json!({"approval_id": approval_id, "decision": decision}),
            ),
        )
        .await?;
        Ok(outcome.body)
    }

    /// Approve the run's pending gate as the distinct reviewer.
    pub(crate) async fn approve(&self, run: Uuid, gate: &str) {
        let (id, status) = self
            .gate_approval(run, gate)
            .await
            .unwrap_or_else(|| panic!("no {gate} gate"));
        assert_eq!(status, "pending", "{gate}");
        self.decide(self.reviewer, &id, "approve")
            .await
            .expect("the reviewer decides");
    }

    /// Rewrite the `head_sha` a gate's meta records, as if the gate had been opened for
    /// another commit.
    async fn set_gate_head_sha(&self, approval_id: &str, head_sha: &str) {
        sqlx::query(
            "UPDATE approval
                SET meta = jsonb_set(meta, '{head_sha}', to_jsonb($3::text))
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(self.seeded.tenant_id)
        .bind(Uuid::parse_str(approval_id).expect("an approval id"))
        .bind(head_sha)
        .execute(&self.pg.super_pool)
        .await
        .expect("rewrite the gate's head sha");
    }

    /// Backdate every activity row of the run by 7 h — its start, its steps, its gates and its
    /// gate decisions — as if nothing had happened for longer than the delivery deadline.
    async fn backdate_activity(&self, run: Uuid) {
        for sql in [
            "UPDATE run
                SET started_at = now() - interval '7 hours',
                    created_at = now() - interval '7 hours'
              WHERE tenant_id = $1 AND id = $2",
            "UPDATE run_step
                SET created_at = now() - interval '7 hours',
                    updated_at = now() - interval '7 hours',
                    started_at = now() - interval '7 hours'
              WHERE tenant_id = $1 AND run_id = $2",
            "UPDATE approval
                SET created_at = now() - interval '7 hours',
                    updated_at = now() - interval '7 hours'
              WHERE tenant_id = $1 AND run_id = $2",
            "UPDATE approval_decision
                SET created_at = now() - interval '7 hours'
              WHERE tenant_id = $1
                AND approval_id IN (
                    SELECT id FROM approval WHERE tenant_id = $1 AND run_id = $2
                )",
        ] {
            sqlx::query(sql)
                .bind(self.seeded.tenant_id)
                .bind(run)
                .execute(&self.pg.super_pool)
                .await
                .expect("backdate the run's activity");
        }
    }

    /// The stored evidence of one recorded development step.
    async fn evidence(&self, step: &str) -> Value {
        sqlx::query_scalar(
            "SELECT evidence FROM development_step
              WHERE tenant_id = $1 AND development_project_id = $2 AND step = $3",
        )
        .bind(self.seeded.tenant_id)
        .bind(Uuid::parse_str(&self.development_project_id).expect("a development project id"))
        .bind(step)
        .fetch_one(&self.pg.super_pool)
        .await
        .unwrap_or_else(|error| panic!("the {step} evidence: {error}"))
    }

    /// Execute once and expect the queue to be asked to come back on the SAME attempt: a
    /// deferred continuation (a still-moving poll), spending no retry.
    pub(crate) async fn expect_deferred(&self, run: Uuid, detail: &str) {
        let failure = self.execute(run).await.expect_err("a deferred outcome");
        assert!(failure.deferred, "{}", failure.detail);
        assert!(!failure.retryable, "{}", failure.detail);
        assert!(failure.detail.contains(detail), "{}", failure.detail);
        assert_eq!(self.run_row(run).await.0, "running", "{detail}");
    }

    /// Execute once and expect the CI step to fail the run with `class`, recording no CI, opening
    /// no gate and merging nothing.
    async fn expect_ci_failure(&self, run: Uuid, class: &str) {
        self.execute(run).await.expect("run.execute");
        let (status, seen) = self.run_row(run).await;
        assert_eq!((status.as_str(), seen.as_deref()), ("failed", Some(class)));
        assert_eq!(
            self.development_steps().await,
            ["branch", "pull_request"],
            "{class}"
        );
        let steps = self.steps(run).await;
        assert_eq!(steps.len(), 9, "{class}: the CI record is the last step");
        assert_eq!(steps[8].2, "failed", "{class}");
        assert!(
            self.gate_approval(run, "development_projects.review")
                .await
                .is_none(),
            "{class}: no review gate opens without green CI"
        );
        assert_eq!(self.stub.github_ops("pulls_merge"), 0, "{class}");
    }

    async fn development_steps(&self) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT step FROM development_step
              WHERE tenant_id = $1 AND development_project_id = $2
              ORDER BY created_at, step",
        )
        .bind(self.seeded.tenant_id)
        .bind(Uuid::parse_str(&self.development_project_id).expect("a development project id"))
        .fetch_all(&self.pg.super_pool)
        .await
        .expect("the development steps")
    }
}

// ── the chain ───────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_bound_delivery_run_drives_the_chain_through_the_human_gates() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    h.stub.set_workspace_revision(12);
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    // ── first dispatch: workspace → implement → test → PR → records → review gate ──────────
    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(status, "waiting_approval", "error_class: {class:?}");
    let steps = h.steps(run).await;
    let actions: Vec<&str> = steps.iter().map(|row| row.1.as_str()).collect();
    assert_eq!(
        actions,
        vec![
            "coding_workspaces.create",
            "coding_jobs.create",
            "coding_jobs.get",
            "coding_jobs.create",
            "coding_jobs.get",
            "github.pulls_create",
            "development_projects.record_step",
            "development_projects.record_step",
            "development_projects.record_step",
            "development_projects.review",
        ],
        "the chain's steps in order"
    );
    for row in &steps[..9] {
        assert_eq!(row.2, "succeeded", "step {}: {:?}", row.0, row.4);
    }
    assert_eq!(
        steps[9].2, "running",
        "the review gate step stays running while parked"
    );
    assert_eq!(
        steps[4].5,
        vec!["one-spec-per-card".to_owned()],
        "the test poll carries the run's scenario plan"
    );
    assert!(steps[..4].iter().all(|row| row.5.is_empty()));
    assert!(steps[5..].iter().all(|row| row.5.is_empty()));

    // the coding stub saw the development project's lane as the workspace source (the change
    // the check and test jobs run over) and the project branch as the PR base.
    let workspaces = h.stub.calls_to("/api/workspaces");
    assert_eq!(workspaces.len(), 1, "{workspaces:?}");
    assert_eq!(
        workspaces[0]["from"],
        json!({
            "kind": "git",
            "repo": "nonagenticai/conveyor",
            "ref": format!("wp/{}-1d8b9fcb-delivery", h.project_key),
        }),
        "{workspaces:?}"
    );
    let jobs = h.stub.calls_to("/api/jobs");
    assert_eq!(jobs.len(), 2, "{jobs:?}");
    assert_eq!(
        jobs[0]["kind"],
        json!("check"),
        "the implement leg: {jobs:?}"
    );
    assert_eq!(jobs[1]["kind"], json!("test"), "the test leg: {jobs:?}");
    for job in &jobs {
        assert_eq!(
            job["input"]["source"],
            json!({"kind": "workspace", "id": "ws-1", "revision": 12}),
            "both jobs pin the workspace revision the create answered: {job}"
        );
    }
    let github = h.stub.calls_to("/api/github");
    assert_eq!(github.len(), 1, "{github:?}");
    assert_eq!(github[0]["op"], json!("pulls_create"), "{}", github[0]);
    assert_eq!(github[0]["repo"], json!("nonagenticai/conveyor"));
    assert_eq!(github[0]["title"], json!(h.card_name));
    assert_eq!(
        github[0]["head"],
        json!(format!("wp/{}-1d8b9fcb-delivery", h.project_key)),
        "the PR head is the development project's lane, not the board list id"
    );
    assert_eq!(
        github[0]["base"],
        json!(format!("project/{}", h.project_key))
    );

    // the review gate is a run-linked development approval, pending.
    let (review_id, review_status) = h
        .gate_approval(run, "development_projects.review")
        .await
        .expect("a pending review gate");
    assert_eq!(review_status, "pending");

    // the implementer cannot decide its own gate.
    let refusal = h
        .decide(h.seeded.user_id, &review_id, "approve")
        .await
        .expect_err("the implementer cannot decide");
    assert_eq!(refusal.status, 403, "{}", refusal.detail);
    assert_eq!(refusal.code, "implementer_cannot_decide");

    // the reviewer approves; the run is settled running again.
    h.decide(h.reviewer, &review_id, "approve")
        .await
        .expect("the reviewer decides the review gate");
    let (status, _) = h.run_row(run).await;
    assert_eq!(status, "running", "the approval resumes the run");

    // ── second dispatch: merge gate ─────────────────────────────────────────────────────────
    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(status, "waiting_approval", "error_class: {class:?}");
    let steps = h.steps(run).await;
    assert_eq!(steps.len(), 11, "the merge gate step was written");
    assert_eq!(steps[9].2, "succeeded", "the review gate step is finished");
    assert_eq!(steps[10].1, "development_projects.merge_gate");
    assert_eq!(steps[10].2, "running");
    let (merge_id, merge_status) = h
        .gate_approval(run, "development_projects.merge_gate")
        .await
        .expect("a pending merge gate");
    assert_eq!(merge_status, "pending");
    assert_eq!(
        h.stub.calls_to("/api/github").len(),
        1,
        "no merge call before the merge gate is approved"
    );

    h.decide(h.reviewer, &merge_id, "approve")
        .await
        .expect("the reviewer decides the merge gate");

    // ── third dispatch: merge, merge record, receipt, succeeded ─────────────────────────────
    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(status, "succeeded", "error_class: {class:?}");
    let steps = h.steps(run).await;
    assert_eq!(steps.len(), 14, "the whole chain is recorded");
    assert_eq!(steps[11].1, "github.pulls_merge");
    assert_eq!(steps[11].2, "succeeded");
    assert_eq!(steps[12].1, "development_projects.record_step");
    assert_eq!(steps[12].2, "succeeded");
    assert_eq!(steps[13].1, "delivery.receipt");
    assert_eq!(steps[13].2, "succeeded");
    let receipt = &steps[13].3;
    assert_eq!(receipt["kind"], json!("delivery_receipt/v1"), "{receipt}");
    assert_eq!(receipt["merge_sha"], json!(MERGE_SHA), "{receipt}");
    assert_eq!(receipt["pull_request"]["number"], json!(42), "{receipt}");
    assert_eq!(receipt["pull_request"]["head_sha"], json!(HEAD_SHA));
    assert_eq!(receipt["review_approval_id"], json!(review_id), "{receipt}");
    assert_eq!(receipt["merge_approval_id"], json!(merge_id), "{receipt}");
    assert_eq!(receipt["scenario_keys"], json!(["one-spec-per-card"]));
    assert_eq!(receipt["work_package_spec_version"], json!(1));

    let github = h.stub.calls_to("/api/github");
    assert_eq!(github.len(), 2, "{github:?}");
    assert_eq!(github[1]["op"], json!("pulls_merge"), "{}", github[1]);
    assert_eq!(github[1]["pull_number"], json!(42));
    assert_eq!(github[1]["repo"], json!("nonagenticai/conveyor"));
    assert_eq!(github[1]["merge_method"], json!("squash"));
    assert_eq!(
        github[1]["sha"],
        json!(HEAD_SHA),
        "the merge is pinned to the reviewed head"
    );

    assert_eq!(
        h.development_steps().await,
        ["branch", "pull_request", "ci", "merge"],
        "the chain records four steps, once each, and does not close the project"
    );
    // CI is GitHub's verdict at the PR head, under its workflow run, not the coding test job.
    let ci = h.evidence("ci").await;
    assert_eq!(ci["run_id"], json!("9001"), "{ci}");
    assert_eq!(ci["sha"], json!(HEAD_SHA), "{ci}");
    assert_eq!(ci["verdict"], json!("green"), "{ci}");
    assert_eq!(ci["github_fact"]["kind"], json!("check_runs"), "{ci}");
    assert_eq!(ci["github_fact"]["head_sha"], json!(HEAD_SHA), "{ci}");
    // The pull request and the merge were synced before they were recorded.
    let pull = h.evidence("pull_request").await;
    assert_eq!(pull["github_fact"]["kind"], json!("pull_request"), "{pull}");
    assert_eq!(pull["github_fact"]["number"], json!(42), "{pull}");
    let merge = h.evidence("merge").await;
    assert_eq!(merge["github_fact"]["kind"], json!("merge"), "{merge}");
    assert_eq!(merge["github_fact"]["merge_sha"], json!(MERGE_SHA));
    assert_eq!(merge["github_fact"]["head_sha"], json!(HEAD_SHA));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pending_github_checks_are_retryable_and_the_run_resumes_without_duplicate_steps() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    h.stub
        .set_checks(HEAD_SHA, vec![required("in_progress", None)]);
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    for _ in 0..2 {
        h.expect_deferred(run, "are still running").await;
        assert_eq!(h.development_steps().await, ["branch", "pull_request"]);
        let steps = h.steps(run).await;
        assert_eq!(steps.len(), 9, "the CI record is the open step");
        assert_eq!(steps[8].2, "running");
    }

    h.stub
        .set_checks(HEAD_SHA, vec![required("completed", Some("success"))]);
    h.execute(run).await.expect("run.execute");
    assert_eq!(h.run_row(run).await.0, "waiting_approval");
    assert_eq!(
        h.development_steps().await,
        ["branch", "pull_request", "ci"]
    );
    h.approve(run, "development_projects.review").await;
    h.execute(run).await.expect("run.execute");
    h.approve(run, "development_projects.merge_gate").await;

    // GitHub merged the pull request but its list does not show it yet: nothing is recorded, and
    // the next dispatch records the merge without merging again.
    h.stub.github(|github| github.merge_unlisted = true);
    h.expect_deferred(run, "as merged yet").await;
    assert_eq!(
        h.development_steps().await,
        ["branch", "pull_request", "ci"]
    );
    h.stub.github(|github| github.merge_unlisted = false);
    h.execute(run).await.expect("run.execute");
    assert_eq!(h.run_row(run).await.0, "succeeded");
    assert_eq!(
        h.development_steps().await,
        ["branch", "pull_request", "ci", "merge"]
    );
    assert_eq!(h.steps(run).await.len(), 14, "one row per step");
    assert_eq!(h.stub.calls_to("/api/jobs").len(), 2, "no job was repeated");
    assert_eq!(h.stub.github_ops("pulls_create"), 1);
    assert_eq!(h.stub.github_ops("pulls_merge"), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_red_github_check_fails_the_run_although_the_coding_test_job_passed() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    h.stub
        .set_checks(HEAD_SHA, vec![required("completed", Some("failure"))]);
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    h.expect_ci_failure(run, "delivery_ci_red").await;
    let steps = h.steps(run).await;
    assert_eq!(steps[4].1, "coding_jobs.get");
    assert_eq!(steps[4].2, "succeeded", "the coding test job passed");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_broken_change_fails_the_test_step_before_any_pull_request() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    // The test job runs over the lane's change, so a broken change ends the job failed.
    h.stub.push_test_poll("failed");
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("failed", Some("delivery_test_failed"))
    );
    let steps = h.steps(run).await;
    assert_eq!(steps.len(), 5, "the chain stops at the test poll");
    assert_eq!(steps[4].0, 5, "STEP_TEST_POLL");
    assert_eq!(steps[4].1, "coding_jobs.get");
    assert_eq!(steps[4].2, "failed", "the test poll is the failing step");
    assert!(
        h.stub.calls_to("/api/github").is_empty(),
        "no pull request is opened and nothing is merged"
    );
    assert!(
        h.gate_approval(run, "development_projects.review")
            .await
            .is_none(),
        "no gate opens after a failed test job"
    );
    assert!(
        h.development_steps().await.is_empty(),
        "no branch, pull request or CI record is written"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lane_that_moved_after_the_workspace_was_made_fails_the_run() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    // The workspace was made from an older lane commit than the pull request's head.
    h.stub.set_workspace_base_commit(OTHER_SHA);
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("failed", Some("delivery_head_moved"))
    );
    let steps = h.steps(run).await;
    assert_eq!(steps.len(), 6, "the chain stops at the pull request");
    assert_eq!(steps[5].0, 6, "STEP_PULL_REQUEST");
    assert_eq!(steps[5].1, "github.pulls_create");
    assert_eq!(
        steps[5].2, "succeeded",
        "the pull request was opened at the moved head"
    );
    assert_eq!(h.stub.github_ops("pulls_create"), 1);
    assert_eq!(h.stub.github_ops("pulls_merge"), 0, "nothing is merged");
    assert!(
        h.gate_approval(run, "development_projects.review")
            .await
            .is_none(),
        "no gate opens when the tested commit is not the PR head"
    );
    assert!(
        h.development_steps().await.is_empty(),
        "no branch, pull request or CI record is written"
    );
    let message = h.run_message(run).await.expect("the head-moved detail");
    assert!(
        message.contains(&format!("wp/{}-1d8b9fcb-delivery", h.project_key)),
        "the detail names the lane: {message}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_lane_branch_fails_the_run_before_any_job() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    // The coding service answers its `workspace_git_not_found` 404: the lane ref does not
    // exist on GitHub yet.
    h.stub.set_workspace_error(
        axum::http::StatusCode::NOT_FOUND,
        json!({
            "error": {
                "code": "workspace_git_not_found",
                "message": "repository or ref not found: nonagenticai/conveyor@wp/lane \
                            (GitHub answered 404 Not Found)",
                "details": null,
                "retryable": false,
            }
        }),
    );
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("failed", Some("delivery_lane_missing"))
    );
    let steps = h.steps(run).await;
    assert_eq!(steps.len(), 1, "the workspace step is the only row");
    assert_eq!(steps[0].1, "coding_workspaces.create");
    assert_eq!(steps[0].2, "failed");
    assert!(
        h.stub.calls_to("/api/jobs").is_empty(),
        "no coding job was created"
    );
    assert!(
        h.stub.calls_to("/api/github").is_empty(),
        "no pull request was opened"
    );
    assert!(
        h.gate_approval(run, "development_projects.review")
            .await
            .is_none(),
        "no gate opens when the lane is missing"
    );
    let message = h.run_message(run).await.expect("the lane-missing detail");
    assert!(
        message.contains(&format!("wp/{}-1d8b9fcb-delivery", h.project_key)),
        "the detail names the lane: {message}"
    );
    assert!(
        message.contains("nonagenticai/conveyor"),
        "the detail names the repo: {message}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_required_check_fails_the_run_after_one_more_look() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    // Another check is green, but the required one never ran.
    h.stub.set_checks(
        HEAD_SHA,
        vec![check(502, "image", HEAD_SHA, "completed", Some("success"))],
    );
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    h.expect_deferred(run, "GitHub has no run yet").await;
    h.expect_ci_failure(run, "delivery_ci_missing").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn checks_of_another_sha_never_prove_the_pull_request_head() {
    let _serial = SERIAL.lock().await;
    // The pull request's only green check ran on another commit.
    let h = fixture().await;
    h.stub.set_checks(
        OTHER_SHA,
        vec![check(
            501,
            "checks",
            OTHER_SHA,
            "completed",
            Some("success"),
        )],
    );
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;
    h.expect_deferred(run, "GitHub has no run yet").await;
    h.expect_ci_failure(run, "delivery_ci_stale").await;

    // The head moved while its checks ran.
    let h = fixture().await;
    h.stub
        .set_checks(HEAD_SHA, vec![required("in_progress", None)]);
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;
    h.expect_deferred(run, "are still running").await;
    h.stub
        .set_checks(HEAD_SHA, vec![required("completed", Some("success"))]);
    h.stub
        .github(|github| github.head_sha = OTHER_SHA.to_owned());
    h.expect_ci_failure(run, "delivery_ci_stale").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_repository_whose_ci_cannot_be_verified_is_refused_before_any_call() {
    let _serial = SERIAL.lock().await;
    for (change, class) in [
        (
            "UPDATE dev_gate_set SET required_checks = '[]'::jsonb WHERE tenant_id = $1",
            "delivery_required_checks_missing",
        ),
        (
            "UPDATE repository SET credential_secret_id = NULL WHERE tenant_id = $1",
            "delivery_repository_credential_missing",
        ),
        (
            "UPDATE repository SET url = 'https://github.com/nonagenticai/other' WHERE tenant_id = $1",
            "delivery_repository_unregistered",
        ),
    ] {
        let h = fixture().await;
        sqlx::query(change)
            .bind(h.seeded.tenant_id)
            .execute(&h.pg.super_pool)
            .await
            .expect(class);
        let run = h
            .start_run(delivery_definition(Some(delivery_grants())))
            .await;
        h.execute(run).await.expect("run.execute");
        let (status, seen) = h.run_row(run).await;
        assert_eq!((status.as_str(), seen.as_deref()), ("failed", Some(class)));
        assert!(h.steps(run).await.is_empty(), "{class}: no step");
        assert!(h.stub.calls().is_empty(), "{class}: no external call");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_poll_while_the_coding_job_is_still_running_is_deferred() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    h.stub.push_implement_poll("running");
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    let failure = h
        .execute(run)
        .await
        .expect_err("a running coding job is not a terminal outcome");
    assert!(failure.deferred, "{}", failure.detail);
    assert!(
        !failure.retryable,
        "a still-moving poll spends no attempt: {}",
        failure.detail
    );
    assert!(
        failure.detail.contains("still running"),
        "{}",
        failure.detail
    );
    let (status, _) = h.run_row(run).await;
    assert_eq!(status, "running", "the run stays running for the deferral");
    let steps = h.steps(run).await;
    assert_eq!(steps.len(), 3, "the implement poll step is the open one");
    assert_eq!(steps[2].1, "coding_jobs.get");
    assert_eq!(steps[2].2, "running");

    // The next dispatch polls the same job (no second create) and proceeds to the gate.
    h.execute(run).await.expect("run.execute");
    let (status, _) = h.run_row(run).await;
    assert_eq!(status, "waiting_approval");
    assert_eq!(
        h.stub.calls_to("/api/jobs").len(),
        2,
        "the implement job was created once, not twice"
    );
    assert_eq!(
        h.stub.calls_to("/api/jobs/status").len(),
        3,
        "the implement job polled twice, the test job once"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_poll_that_answers_running_more_than_five_times_still_succeeds() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    // More "running" answers than the run.execute job's five-attempt budget: each one is a
    // deferred continuation, so no attempt is spent and the run still reaches its gate.
    for _ in 0..7 {
        h.stub.push_implement_poll("running");
    }
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    for poll in 1..=7 {
        let failure = h
            .execute(run)
            .await
            .expect_err("a running coding job defers");
        assert!(failure.deferred, "poll {poll}: {}", failure.detail);
        assert!(!failure.retryable, "poll {poll}: {}", failure.detail);
        assert!(
            failure.detail.contains("still running"),
            "poll {poll}: {}",
            failure.detail
        );
        assert_eq!(
            h.run_row(run).await.0,
            "running",
            "poll {poll}: the run stays running"
        );
    }
    h.execute(run).await.expect("run.execute");
    assert_eq!(
        h.run_row(run).await.0,
        "waiting_approval",
        "seven deferred polls spent no attempt and the run reached the review gate"
    );
    assert_eq!(
        h.stub.calls_to("/api/jobs").len(),
        2,
        "no job was re-created"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_overall_deadline_fires_on_a_deferring_poll_even_as_polling_continues() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    for _ in 0..3 {
        h.stub.push_implement_poll("running");
    }
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    // Poll 1: the run starts its implement-poll step and defers on the still-running job.
    h.expect_deferred(run, "still running").await;

    // Backdate ONCE, and only the step's first `created_at`: a re-dispatched poll re-runs
    // `start_step`, which sets `started_at`/`updated_at` to now() but never moves `created_at`.
    sqlx::query(
        "UPDATE run_step
            SET created_at = now() - interval '7 hours'
          WHERE tenant_id = $1 AND run_id = $2",
    )
    .bind(h.seeded.tenant_id)
    .bind(run)
    .execute(&h.pg.super_pool)
    .await
    .expect("backdate the poll step's created_at");

    // Poll 2: the job still answers running, but the waiting on this step has passed the
    // deadline — the poll that would defer again fails the run typed instead.
    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("failed", Some("delivery_deadline_exceeded"))
    );
    let message = h.run_message(run).await.expect("the deadline detail");
    assert!(
        message.contains("deadline"),
        "the detail names the deadline: {message}"
    );
    let steps = h.steps(run).await;
    assert_eq!(
        steps.len(),
        3,
        "the deadline fails the run, not the poll step"
    );
    assert_eq!(steps[2].2, "running", "the poll step is left running");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_that_settles_after_the_deadline_window_is_not_failed() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    // Poll 1 answers running, poll 2 (the default) answers succeeded.
    h.stub.push_implement_poll("running");
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;
    h.expect_deferred(run, "still running").await;

    // The step's first `created_at` is 7 h old (a worker outage or andon), but the job has
    // finished: the dispatch is not deferring, so the deadline is never checked and the run
    // proceeds to its gate.
    sqlx::query(
        "UPDATE run_step
            SET created_at = now() - interval '7 hours'
          WHERE tenant_id = $1 AND run_id = $2",
    )
    .bind(h.seeded.tenant_id)
    .bind(run)
    .execute(&h.pg.super_pool)
    .await
    .expect("backdate the poll step's created_at");

    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("waiting_approval", None),
        "a run whose job settled after the window is not failed by the deadline"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gate_decision_restarts_the_deadline_window_for_the_next_deferral() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    // First dispatch: the run parks at the review gate.
    h.execute(run).await.expect("run.execute");
    assert_eq!(h.run_row(run).await.0, "waiting_approval");

    // The run sat parked at the review gate for 7 h (longer than the deadline).
    h.backdate_activity(run).await;
    h.approve(run, "development_projects.review").await;

    // The decision restarts the window: the dispatch advances to the merge gate and parks.
    h.execute(run).await.expect("run.execute");
    assert_eq!(
        h.run_row(run).await.0,
        "waiting_approval",
        "the review approval for the current head advances the chain"
    );

    // The merge gate is parked past the deadline too: backdate everything again, then approve.
    h.backdate_activity(run).await;
    h.approve(run, "development_projects.merge_gate").await;

    // The head's checks are still running when the merge re-reads CI. The merge-gate decision is
    // recent, so the deferral is allowed and the run does not fail the deadline.
    h.stub
        .set_checks(HEAD_SHA, vec![required("in_progress", None)]);
    h.expect_deferred(run, "are still running").await;

    // Once the decision is older than the deadline as well, the same deferral fails the run.
    sqlx::query(
        "UPDATE approval_decision
            SET created_at = now() - interval '7 hours'
          WHERE tenant_id = $1
            AND approval_id IN (
                SELECT id FROM approval WHERE tenant_id = $1 AND run_id = $2
            )",
    )
    .bind(h.seeded.tenant_id)
    .bind(run)
    .execute(&h.pg.super_pool)
    .await
    .expect("backdate the run's gate decisions");
    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("failed", Some("delivery_deadline_exceeded"))
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_delivery_run_without_a_work_package_spec_is_refused() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    // A plain `feature` card: no work-package spec, so no delivery run can execute on it.
    let created = work_package::call(
        &h.pg,
        &h.seeded,
        work_package::request(
            h.seeded.user_id,
            "cards.create",
            json!({
                "board_id": h.board,
                "list_id": h.lane,
                "name": "Not a work package",
                "card_type_code": "feature",
            }),
        ),
    )
    .await
    .expect("cards.create");
    assert_eq!(created.status, 201, "{}", created.body);
    let card = work_package::text(work_package::output(&created.body), "id");

    let (job, release) = seed_job(
        &h.pg,
        &h.seeded,
        "delivery_no_spec",
        delivery_definition(Some(delivery_grants())),
    )
    .await;
    let binding = {
        let mut tx = store::begin_scoped(&h.pg.runtime, h.seeded.tenant)
            .await
            .expect("scope");
        let binding = job_binding_create_tx(
            &mut tx,
            h.seeded.tenant,
            &NewBinding {
                job_id: job,
                release_id: release,
                executor_kind: ExecutorKind::delivery(),
                process_id: None,
                capability_agent_id: Some(h.agent),
                capability_id: Some(h.capability),
                meta: json!({}),
                status: BindingStatus::Active,
            },
            &conveyor_domain::executor::Registry::builtin(),
        )
        .await
        .expect("binding");
        tx.commit().await.expect("commit");
        binding.id
    };
    let run = h.create_run(&card, binding, &[]).await;

    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(status, "failed");
    assert_eq!(class.as_deref(), Some("work_package_spec_missing"));
    assert!(h.steps(run).await.is_empty(), "no step was written");
    assert!(h.stub.calls().is_empty(), "no external call was made");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_delivery_run_whose_release_grants_nothing_is_refused() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    // No `grants` member at all: the release declares no grants, so the chain is refused.
    let run = h.start_run(delivery_definition(None)).await;

    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(status, "failed");
    assert_eq!(class.as_deref(), Some("delivery_grant_missing"));
    assert!(h.steps(run).await.is_empty(), "no step was written");
    assert!(h.stub.calls().is_empty(), "no external call was made");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rejected_review_gate_cancels_the_delivery_run() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    h.execute(run).await.expect("run.execute");
    let (review_id, review_status) = h
        .gate_approval(run, "development_projects.review")
        .await
        .expect("a pending review gate");
    assert_eq!(review_status, "pending");

    h.decide(h.reviewer, &review_id, "reject")
        .await
        .expect("the reviewer rejects the review gate");
    let (status, _) = h.run_row(run).await;
    assert_eq!(status, "cancelled", "a rejection cancels the run");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_test_job_that_executed_zero_tests_fails_the_run() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    // The coding test job answers succeeded, but its result reports zero executed tests.
    h.stub.set_test_reports(vec![json!({
        "check": "cargo test",
        "total": 0,
        "passed": 0,
        "failed": 0,
        "skipped": 0,
    })]);
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("failed", Some("delivery_test_failed"))
    );
    let steps = h.steps(run).await;
    assert_eq!(steps.len(), 5, "the chain stops at the test poll");
    assert_eq!(steps[4].0, 5, "STEP_TEST_POLL");
    assert_eq!(steps[4].1, "coding_jobs.get");
    assert_eq!(steps[4].2, "failed", "the test poll is the failing step");
    assert!(
        h.stub.calls_to("/api/github").is_empty(),
        "no pull request is opened and nothing is merged"
    );
    assert!(
        h.gate_approval(run, "development_projects.review")
            .await
            .is_none(),
        "no gate opens after a zero-test job"
    );
    assert!(
        h.development_steps().await.is_empty(),
        "no branch, pull request or CI record is written"
    );
    let message = h.run_message(run).await.expect("the zero-tests detail");
    assert!(
        message.contains("0 tests"),
        "the detail names the executed count: {message}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_check_that_turns_red_or_moves_after_the_gate_blocks_the_merge() {
    let _serial = SERIAL.lock().await;
    // Green at gate time, red at merge time: the merge re-reads CI at the head and refuses.
    let h = fixture().await;
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;
    h.execute(run).await.expect("run.execute");
    assert_eq!(h.run_row(run).await.0, "waiting_approval");
    h.approve(run, "development_projects.review").await;
    h.execute(run).await.expect("run.execute");
    assert_eq!(h.run_row(run).await.0, "waiting_approval");

    h.stub
        .set_checks(HEAD_SHA, vec![required("completed", Some("failure"))]);
    h.approve(run, "development_projects.merge_gate").await;
    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("failed", Some("delivery_ci_red"))
    );
    assert_eq!(
        h.stub.github_ops("pulls_merge"),
        0,
        "a check that turned red after the gate never merges"
    );
    let steps = h.steps(run).await;
    assert_eq!(steps.len(), 11, "the merge step never starts");
    assert_eq!(
        h.development_steps().await,
        ["branch", "pull_request", "ci"],
        "no merge is recorded"
    );

    // A head that moved after the gates were approved must not merge either.
    let h = fixture().await;
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;
    h.execute(run).await.expect("run.execute");
    h.approve(run, "development_projects.review").await;
    h.execute(run).await.expect("run.execute");
    assert_eq!(h.run_row(run).await.0, "waiting_approval");
    h.stub
        .github(|github| github.head_sha = OTHER_SHA.to_owned());
    h.approve(run, "development_projects.merge_gate").await;
    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("failed", Some("delivery_ci_stale"))
    );
    assert_eq!(
        h.stub.github_ops("pulls_merge"),
        0,
        "a head that moved after the gate never merges"
    );
}

/// A run whose two gates are approved; its next dispatch does the merge.
async fn ready_to_merge(h: &Harness) -> Uuid {
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;
    h.execute(run).await.expect("run.execute");
    h.approve(run, "development_projects.review").await;
    h.execute(run).await.expect("run.execute");
    h.approve(run, "development_projects.merge_gate").await;
    run
}

/// @verify=AUTHOR.33
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lost_merge_answer_does_not_end_the_run() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    let run = ready_to_merge(&h).await;
    h.stub.github(|github| github.lose_answer = true);
    let failure = h.execute(run).await.expect_err("the answer was lost");
    assert!(failure.retryable, "{}", failure.detail);
    assert!(
        h.stub.state.github.lock().expect("github").merged,
        "GitHub did the merge"
    );

    h.execute(run).await.expect("run.execute");
    let message = h.run_message(run).await;
    assert_eq!(h.run_row(run).await.0, "succeeded", "{message:?}");
    assert_eq!(h.stub.github_ops("pulls_merge"), 1, "no second merge");
    assert_eq!(h.stub.github_ops("pulls_create"), 1);
    let steps = h.steps(run).await;
    assert_eq!(steps.len(), 14, "one row per step");
    assert_eq!(steps[11].1, "github.pulls_merge");
    assert_eq!(steps[11].3["sha"], json!(MERGE_SHA));
    let merge = h.evidence("merge").await;
    assert_eq!(merge["github_fact"]["merge_sha"], json!(MERGE_SHA));
    assert_eq!(merge["github_fact"]["head_sha"], json!(HEAD_SHA));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_a_merge_of_the_approved_head_with_green_checks_is_taken_over() {
    let _serial = SERIAL.lock().await;
    let merged = Some("2026-12-28T12:00:00Z");
    for (head, merged_at, merge_sha, checks, class, says) in [
        (
            OTHER_SHA,
            merged,
            Some(MERGE_SHA),
            "success",
            "delivery_ci_stale",
            "was merged at",
        ),
        (
            HEAD_SHA,
            None,
            None,
            "success",
            "delivery_merge_refused",
            "was closed without a merge",
        ),
        (
            HEAD_SHA,
            merged,
            None,
            "success",
            "delivery_response_unreadable",
            "does not name the merge commit",
        ),
        // Not `delivery_ci_red`: that would start a paid rework of code that is already merged.
        (
            HEAD_SHA,
            merged,
            Some(MERGE_SHA),
            "failure",
            "delivery_merge_refused",
            "is already merged",
        ),
    ] {
        let h = fixture().await;
        let run = ready_to_merge(&h).await;
        let lane = format!("wp/{}-1d8b9fcb-delivery", h.project_key);
        let base = format!("project/{}", h.project_key);
        h.stub.github(|github| {
            github.existing_pull = Some(json!({
                "id": 4200,
                "number": 42,
                "title": "existing",
                "body": "existing body",
                "state": "closed",
                "head": {"ref": lane, "sha": head},
                "base": {"ref": base},
                "merged_at": merged_at,
                "merge_commit_sha": merge_sha,
                "html_url": "https://github.com/nonagenticai/conveyor/pull/42",
            }));
        });
        h.stub
            .set_checks(HEAD_SHA, vec![required("completed", Some(checks))]);
        h.execute(run).await.expect("run.execute");
        let (status, seen) = h.run_row(run).await;
        let message = h.run_message(run).await.expect("the refusal detail");
        assert_eq!(
            (status.as_str(), seen.as_deref()),
            ("failed", Some(class)),
            "{message}"
        );
        assert!(message.contains(says), "{message}");
        assert_eq!(h.stub.github_ops("pulls_merge"), 0, "{says}");
        assert_eq!(
            h.development_steps().await,
            ["branch", "pull_request", "ci"],
            "{says}: no merge is recorded"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pull_request_with_another_base_is_neither_merged_nor_taken_over() {
    let _serial = SERIAL.lock().await;
    for (state, merged_at, merge_sha, says) in [
        (
            "closed",
            Some("2026-12-28T12:00:00Z"),
            Some(MERGE_SHA),
            "was merged into main",
        ),
        ("open", None, None, "now asks for a merge into main"),
    ] {
        let h = fixture().await;
        let run = ready_to_merge(&h).await;
        let lane = format!("wp/{}-1d8b9fcb-delivery", h.project_key);
        h.stub.github(|github| {
            github.existing_pull = Some(json!({
                "id": 4200,
                "number": 42,
                "title": "existing",
                "body": "existing body",
                "state": state,
                "head": {"ref": lane, "sha": HEAD_SHA},
                "base": {"ref": "main"},
                "merged_at": merged_at,
                "merge_commit_sha": merge_sha,
                "html_url": "https://github.com/nonagenticai/conveyor/pull/42",
            }));
        });
        h.execute(run).await.expect("run.execute");
        let (status, class) = h.run_row(run).await;
        let message = h.run_message(run).await;
        assert_eq!(
            (status.as_str(), class.as_deref()),
            ("failed", Some("delivery_merge_refused")),
            "{says}: {message:?}"
        );
        assert!(message.expect("the refusal detail").contains(says));
        assert_eq!(h.stub.github_ops("pulls_merge"), 0, "{says}");
        assert_eq!(
            h.development_steps().await,
            ["branch", "pull_request", "ci"],
            "{says}: no merge is recorded"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lost_merge_answer_is_found_while_github_still_shows_the_pull_request_as_open() {
    let _serial = SERIAL.lock().await;
    // The list is behind, the pull request itself is not.
    let h = fixture().await;
    let run = ready_to_merge(&h).await;
    h.stub.github(|github| {
        github.lose_answer = true;
        github.merge_unlisted = true;
    });
    h.execute(run).await.expect_err("the answer was lost");
    h.expect_deferred(run, "as merged yet").await;
    assert_eq!(h.stub.github_ops("pulls_merge"), 1, "no second merge");
    h.stub.github(|github| github.merge_unlisted = false);
    h.execute(run).await.expect("run.execute");
    assert_eq!(h.run_row(run).await.0, "succeeded");

    // Both are behind: GitHub refuses the second merge, and the run waits instead of ending.
    let h = fixture().await;
    let run = ready_to_merge(&h).await;
    h.stub.github(|github| {
        github.lose_answer = true;
        github.merge_unlisted = true;
        github.merge_unseen = true;
    });
    h.execute(run).await.expect_err("the answer was lost");
    h.expect_deferred(run, "an earlier merge may have been carried out")
        .await;
    h.expect_deferred(run, "an earlier merge may have been carried out")
        .await;
    h.stub.github(|github| {
        github.merge_unlisted = false;
        github.merge_unseen = false;
    });
    h.execute(run).await.expect("run.execute");
    let message = h.run_message(run).await;
    assert_eq!(h.run_row(run).await.0, "succeeded", "{message:?}");
    let merge = h.evidence("merge").await;
    assert_eq!(merge["github_fact"]["merge_sha"], json!(MERGE_SHA));
    assert_eq!(h.steps(run).await.len(), 14, "one row per step");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lost_pull_request_answer_does_not_open_a_second_one() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    h.stub.github(|github| github.lose_answer = true);
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;
    let failure = h.execute(run).await.expect_err("the answer was lost");
    assert!(failure.retryable, "{}", failure.detail);

    h.execute(run).await.expect("run.execute");
    let message = h.run_message(run).await;
    assert_eq!(h.run_row(run).await.0, "waiting_approval", "{message:?}");
    let steps = h.steps(run).await;
    assert_eq!(steps[5].1, "github.pulls_create");
    assert_eq!(steps[5].3["adopted"], json!(true), "the open one is used");
    assert_eq!(steps[5].3["number"], json!(42));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pull_request_create_conflict_adopts_the_open_pull_request() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    let lane = format!("wp/{}-1d8b9fcb-delivery", h.project_key);
    let base = format!("project/{}", h.project_key);
    // GitHub already lists an open pull request for the same head and base.
    h.stub.github(|github| {
        github.existing_pull = Some(json!({
            "id": 4200,
            "number": 42,
            "title": "existing",
            "body": "existing body",
            "state": "open",
            "head": {"ref": lane, "sha": HEAD_SHA},
            "base": {"ref": base},
            "merged_at": null,
            "merge_commit_sha": null,
            "html_url": "https://github.com/nonagenticai/conveyor/pull/42",
        }));
    });
    h.stub.set_pulls_create_conflict();
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(status, "waiting_approval", "error_class: {class:?}");
    let steps = h.steps(run).await;
    assert_eq!(steps[5].1, "github.pulls_create");
    assert_eq!(steps[5].2, "succeeded", "the open pull request was adopted");
    assert_eq!(steps[5].3["number"], json!(42));
    assert_eq!(steps[5].3["adopted"], json!(true));
    assert_eq!(steps[5].3["head"]["sha"], json!(HEAD_SHA));
    assert_eq!(
        h.stub.github_ops("pulls_create"),
        1,
        "the conflict is adopted, not retried"
    );
    let pull = h.evidence("pull_request").await;
    assert_eq!(pull["github_fact"]["number"], json!(42), "{pull}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pull_request_conflict_with_another_head_sha_is_not_adopted() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    let lane = format!("wp/{}-1d8b9fcb-delivery", h.project_key);
    let base = format!("project/{}", h.project_key);
    // GitHub lists an open pull request with the same head and base names but another head sha
    // (a fork, or a lane that moved): it is not the workspace commit and must not be adopted.
    h.stub.github(|github| {
        github.existing_pull = Some(json!({
            "id": 4200,
            "number": 42,
            "title": "existing",
            "body": "existing body",
            "state": "open",
            "head": {"ref": lane, "sha": OTHER_SHA},
            "base": {"ref": base},
            "merged_at": null,
            "merge_commit_sha": null,
            "html_url": "https://github.com/nonagenticai/conveyor/pull/42",
        }));
    });
    h.stub.set_pulls_create_conflict();
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("failed", Some("delivery_action_refused")),
        "the original 422 refusal stands when no open pull request is at the workspace commit"
    );
    let steps = h.steps(run).await;
    assert_eq!(steps[5].1, "github.pulls_create");
    assert_eq!(
        steps[5].2, "failed",
        "the pull request with another head sha was not adopted"
    );
    assert!(
        h.development_steps().await.is_empty(),
        "no branch, pull request or CI record is written"
    );
    assert!(
        h.gate_approval(run, "development_projects.review")
            .await
            .is_none(),
        "no gate opens after the refusal"
    );
    let message = h.run_message(run).await.expect("the refusal detail");
    assert!(
        message.contains("github.pulls_create") && message.contains("422"),
        "the detail keeps the 422 refusal: {message}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gates_are_bound_to_the_head_sha_they_judge() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    // First dispatch parks at the review gate.
    h.execute(run).await.expect("run.execute");
    assert_eq!(h.run_row(run).await.0, "waiting_approval");
    let (old_id, old_status) = h
        .gate_approval(run, "development_projects.review")
        .await
        .expect("a pending review gate");
    assert_eq!(old_status, "pending");

    // The gate's recorded head is another commit: its approval must never count for this head.
    h.set_gate_head_sha(&old_id, OTHER_SHA).await;
    h.decide(h.reviewer, &old_id, "approve")
        .await
        .expect("the reviewer approves the other-head gate");

    // The run re-parks on a NEW review gate for the current head instead of proceeding, and
    // the old approved gate for another head does not block it as a conflict.
    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(status, "waiting_approval", "error_class: {class:?}");
    let (new_id, new_status) = h
        .gate_approval(run, "development_projects.review")
        .await
        .expect("a new pending review gate");
    assert_eq!(new_status, "pending");
    assert_ne!(
        new_id, old_id,
        "a gate for another head is never this head's approval"
    );
    assert!(
        h.gate_approval(run, "development_projects.merge_gate")
            .await
            .is_none(),
        "the chain does not advance past the review gate on an approval for another head"
    );

    // Approving the gate for the current head does advance the chain to the merge gate.
    h.approve(run, "development_projects.review").await;
    h.execute(run).await.expect("run.execute");
    assert_eq!(h.run_row(run).await.0, "waiting_approval");
    assert!(
        h.gate_approval(run, "development_projects.merge_gate")
            .await
            .is_some(),
        "the review approval for the current head advances the chain"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approved_gate_from_an_earlier_run_does_not_block_the_next_run() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;
    let project_id: Uuid =
        sqlx::query_scalar("SELECT project_id FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(h.seeded.tenant_id)
            .bind(run)
            .fetch_one(&h.pg.super_pool)
            .await
            .expect("the run's project");
    // A resolved (approved) review gate for the same project at the same head, left behind by an
    // earlier run: it is history, not a conflict, and must not block this run.
    let prior_gate: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, run_id, project_id, gate, kind, status, meta)
         VALUES ($1, NULL, $2, 'development_projects.review', 'development', 'approved', $3)
         RETURNING id",
    )
    .bind(h.seeded.tenant_id)
    .bind(project_id)
    .bind(json!({"head_sha": HEAD_SHA}))
    .fetch_one(&h.pg.super_pool)
    .await
    .expect("the earlier run's approved review gate");

    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("waiting_approval", None),
        "an approved gate from an earlier run does not conflict with this run's gate"
    );
    let (new_id, new_status) = h
        .gate_approval(run, "development_projects.review")
        .await
        .expect("a new pending review gate for this run");
    assert_eq!(new_status, "pending");
    assert_ne!(
        new_id,
        prior_gate.to_string(),
        "a new gate is opened rather than the earlier run's gate being adopted"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pending_gate_blocks_the_next_run_with_delivery_gate_conflict() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;
    let project_id: Uuid =
        sqlx::query_scalar("SELECT project_id FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(h.seeded.tenant_id)
            .bind(run)
            .fetch_one(&h.pg.super_pool)
            .await
            .expect("the run's project");
    // A pending review gate for the same project that this run did not open: only one pending
    // gate may exist per project/gate, so the run is refused `delivery_gate_conflict`.
    sqlx::query(
        "INSERT INTO approval (tenant_id, run_id, project_id, gate, kind, status, meta)
         VALUES ($1, NULL, $2, 'development_projects.review', 'development', 'pending', $3)",
    )
    .bind(h.seeded.tenant_id)
    .bind(project_id)
    .bind(json!({"head_sha": HEAD_SHA}))
    .execute(&h.pg.super_pool)
    .await
    .expect("the project's pending review gate");

    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("failed", Some("delivery_gate_conflict"))
    );
    assert!(
        h.gate_approval(run, "development_projects.review")
            .await
            .is_none(),
        "no gate is opened while a pending gate for the project exists"
    );
    let steps = h.steps(run).await;
    assert_eq!(
        steps.len(),
        9,
        "the conflict is raised before its gate step is written"
    );
    assert_eq!(
        h.development_steps().await,
        ["branch", "pull_request", "ci"],
        "the conflict stops before any merge"
    );
}

/// A delivery run that waited in the queue starts on a published capability; one that already
/// started continues.
/// @verify=CAPRUN.14
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_queued_delivery_run_starts_on_a_published_capability() {
    let _serial = SERIAL.lock().await;
    let h = fixture().await;
    let set_status = async |status: &str| {
        sqlx::query("UPDATE capability SET status = $2 WHERE id = $1")
            .bind(h.capability)
            .bind(status)
            .execute(&h.pg.super_pool)
            .await
            .expect("set the capability's status");
    };
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;
    set_status("draft").await;
    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("failed", Some("capability_not_ready"))
    );
    assert!(h.steps(run).await.is_empty(), "no step is written");
    assert!(h.stub.calls().is_empty(), "no external call is made");

    set_status("active").await;
    let binding: Uuid =
        sqlx::query_scalar("SELECT job_binding_id FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(h.seeded.tenant_id)
            .bind(run)
            .fetch_one(&h.pg.super_pool)
            .await
            .expect("the run's binding");
    let run = h.create_run(&h.card, binding, &["one-spec-per-card"]).await;
    h.stub.push_implement_poll("running");
    h.expect_deferred(run, "still running").await;
    set_status("draft").await;
    h.execute(run).await.expect("run.execute");
    let (status, class) = h.run_row(run).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("waiting_approval", None),
        "the started run continues"
    );
}
