//! The `delivery` run executor: one bound work-package run driven through the external `coding`
//! service and the GitHub gateway (ADR 0043 / ADR 0044; status overview 2026-12-27 §2.1 C1).
//!
//! The `coding` service is not in this repository, so a local axum stub answers
//! `POST /api/workspaces`, `POST /api/jobs`, `POST /api/jobs/status` and `POST /api/github`
//! (`CONVEYOR_EXTERNAL_CODING_URL` is process-global, so one test at a time).
//!
//! Proves:
//! - a bound delivery run on a work-package card drives workspace → implement → test → pull
//!   request → branch/pull_request/ci records → review gate (parks `waiting_approval`), and after
//!   the human review approval resumes → merge gate → merge → merge record → receipt;
//! - the implementer cannot decide its own gate (`implementer_cannot_decide`);
//! - a poll while the coding job is still running is a retryable failure (the queue retries);
//! - a missing work-package spec and a release with no grants are refused typed, before any
//!   external call and with no step written;
//! - a rejected gate cancels the run.

use crate::support;
use crate::support::work_package;

use std::collections::VecDeque;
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

const APP_KEY: &str = "conveyor";
/// The PR head sha the stub answers; the merge stub answers the same sha, which is the shape
/// `development_projects.record_step` accepts without synced GitHub facts (`merge_head_mismatch`
/// otherwise).
const HEAD_SHA: &str = "0123456789abcdef0123456789abcdef01234567";

/// `CONVEYOR_EXTERNAL_CODING_URL` is process-global: every test in this module takes turns.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// One `run_step` row: position, action, status, output, error, scenario_keys.
type StepRow = (i32, String, String, Value, Option<String>, Vec<String>);

// ── the coding + GitHub gateway stub ────────────────────────────────────────────────────────

struct StubState {
    calls: Mutex<Vec<(String, Value)>>,
    implement_polls: Mutex<VecDeque<String>>,
    merge_sha: String,
}

struct DeliveryStub {
    base: String,
    state: Arc<StubState>,
    task: tokio::task::JoinHandle<()>,
}

async fn workspaces(
    axum::extract::State(state): axum::extract::State<Arc<StubState>>,
    axum::Json(body): axum::Json<Value>,
) -> axum::Json<Value> {
    state
        .calls
        .lock()
        .expect("calls")
        .push(("/api/workspaces".to_owned(), body.clone()));
    axum::Json(json!({"id": "ws-1", "name": body["name"], "revision": 0}))
}

async fn jobs(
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

async fn job_status(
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
        "succeeded".to_owned()
    };
    let kind = if id == "job-impl" { "check" } else { "test" };
    axum::Json(json!({"id": id, "kind": kind, "status": status}))
}

async fn github(
    axum::extract::State(state): axum::extract::State<Arc<StubState>>,
    axum::Json(body): axum::Json<Value>,
) -> (axum::http::StatusCode, axum::Json<Value>) {
    state
        .calls
        .lock()
        .expect("calls")
        .push(("/api/github".to_owned(), body.clone()));
    match body["op"].as_str().unwrap_or_default() {
        "pulls_create" => (
            axum::http::StatusCode::OK,
            axum::Json(json!({
                "number": 42,
                "html_url": "https://github.com/nonagenticai/conveyor/pull/42",
                "state": "open",
                "merged": false,
                "head": {"sha": HEAD_SHA, "ref": body["head"]},
                "base": {"ref": body["base"]},
            })),
        ),
        "pulls_merge" => (
            axum::http::StatusCode::OK,
            axum::Json(json!({
                "sha": state.merge_sha,
                "merged": true,
                "message": "Pull Request successfully merged",
            })),
        ),
        other => (
            axum::http::StatusCode::BAD_REQUEST,
            axum::Json(json!({"error": format!("undeclared github op {other}")})),
        ),
    }
}

impl DeliveryStub {
    async fn start(merge_sha: &str) -> DeliveryStub {
        let state = Arc::new(StubState {
            calls: Mutex::new(Vec::new()),
            implement_polls: Mutex::new(VecDeque::new()),
            merge_sha: merge_sha.to_owned(),
        });
        let app = axum::Router::new()
            .route("/api/workspaces", axum::routing::post(workspaces))
            .route("/api/jobs", axum::routing::post(jobs))
            .route("/api/jobs/status", axum::routing::post(job_status))
            .route("/api/github", axum::routing::post(github))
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

    fn calls_to(&self, path: &str) -> Vec<Value> {
        self.calls()
            .into_iter()
            .filter(|(seen, _)| seen.as_str() == path)
            .map(|(_, body)| body)
            .collect()
    }

    fn push_implement_poll(&self, status: &str) {
        self.state
            .implement_polls
            .lock()
            .expect("polls")
            .push_back(status.to_owned());
    }
}

impl Drop for DeliveryStub {
    fn drop(&mut self) {
        self.task.abort();
    }
}

// ── fixtures ────────────────────────────────────────────────────────────────────────────────

fn delivery_definition(grants: Option<Value>) -> Value {
    let mut definition = json!({"executor_kind": "delivery", "limits": {}});
    if let Some(grants) = grants {
        definition["grants"] = grants;
    }
    definition
}

fn delivery_grants() -> Value {
    json!([
        {"op": "coding.workspace_create", "max_side_effect": "write"},
        {"op": "coding.jobs_create", "max_side_effect": "write"},
        {"op": "coding.jobs_get", "max_side_effect": "read"},
        {"op": "github.pulls_create", "max_side_effect": "write"},
        {"op": "github.pulls_merge", "max_side_effect": "write"},
    ])
}

struct Harness {
    pg: support::Pg,
    seeded: support::Seeded,
    stub: DeliveryStub,
    project_key: String,
    board: String,
    lane: String,
    development_project_id: String,
    card: String,
    card_name: String,
    capability: Uuid,
    agent: Uuid,
    reviewer: Uuid,
}

async fn fixture(merge_sha: &str) -> Harness {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let stub = DeliveryStub::start(merge_sha).await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);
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
    async fn start_run(&self, definition: Value) -> Uuid {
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

    async fn execute(&self, run: Uuid) -> Result<(), ExecutorFailure> {
        conveyor_actions::executor::execute_run(&self.pg.runtime, self.seeded.tenant, APP_KEY, run)
            .await
    }

    async fn run_row(&self, run: Uuid) -> (String, Option<String>) {
        sqlx::query_as("SELECT status, error_class FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(self.seeded.tenant_id)
            .bind(run)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("the run row")
    }

    async fn steps(&self, run: Uuid) -> Vec<StepRow> {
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

    async fn gate_approval(&self, run: Uuid, gate: &str) -> Option<(String, String)> {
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

    async fn decide(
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
    let h = fixture(HEAD_SHA).await;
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

    // the coding stub saw the project branch as the workspace source and the PR base.
    let workspaces = h.stub.calls_to("/api/workspaces");
    assert_eq!(workspaces.len(), 1, "{workspaces:?}");
    assert_eq!(
        workspaces[0]["from"],
        json!({"kind": "git", "repo": "nonagenticai/conveyor", "ref": format!("project/{}", h.project_key)}),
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
            json!({"kind": "workspace", "id": "ws-1"}),
            "{job}"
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
    assert_eq!(receipt["merge_sha"], json!(HEAD_SHA), "{receipt}");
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

    let recorded = h.development_steps().await;
    for step in ["branch", "pull_request", "ci", "merge"] {
        assert!(
            recorded.contains(&step.to_owned()),
            "missing {step}: {recorded:?}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_poll_while_the_coding_job_is_still_running_is_retryable() {
    let _serial = SERIAL.lock().await;
    let h = fixture(HEAD_SHA).await;
    h.stub.push_implement_poll("running");
    let run = h
        .start_run(delivery_definition(Some(delivery_grants())))
        .await;

    let failure = h
        .execute(run)
        .await
        .expect_err("a running coding job is not a terminal outcome");
    assert!(failure.retryable, "{}", failure.detail);
    assert!(
        failure.detail.contains("still running"),
        "{}",
        failure.detail
    );
    let (status, _) = h.run_row(run).await;
    assert_eq!(status, "running", "the run stays running for the retry");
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
async fn a_delivery_run_without_a_work_package_spec_is_refused() {
    let _serial = SERIAL.lock().await;
    let h = fixture(HEAD_SHA).await;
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
    let h = fixture(HEAD_SHA).await;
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
    let h = fixture(HEAD_SHA).await;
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
