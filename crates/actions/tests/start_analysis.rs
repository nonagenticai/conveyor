//! conveyor#4592 — a new project's start analysis, run from the SHIPPED start process.
//!
//! The process, its SOP and its agent come from
//! `seed/processes/types/project_start_request_analysis.yaml` and the prompt is the one the engine
//! compiles. The model is a stub, but not a compliant one: it answers from the request it actually
//! receives, the way the live model did. Told "allowed actions: none" and nothing else, it reports
//! that it is blocked; told what it owes, it writes it. A prompt that contradicts the tools
//! therefore fails here as it failed live.

use crate::support;

use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use support::LayaStub;
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const BRIEF: &str = "A small web page where one household keeps a shared shopping list: add an \
                     item, tick it off, clear the ticked items. It must work on a phone. No login \
                     in the first version.";

/// The answer the live judge accepted at 0.8002: a run in which nothing was done.
const DID_NOTHING: &str = "I'll execute the agent.run step for the project start request \
    analysis.\n\n**Result:** The agent.run step completed with no allowed actions available. The \
    capability section specifies `allowed actions: none`, meaning no tool calls can be made in \
    this step. The step has effectively completed as a no-op — there are no actions to execute.";

const ANALYSIS: &str = "## What the brief states\nOne household keeps one shared shopping list on \
    a web page that works on a phone.\n\n## In scope\nAdd an item, tick it off, clear ticked \
    items.\n\n## Out of scope\nLogin: the brief leaves it out of the first version.\n\n\
    ## Open questions\nHow does a household reach its own list without a login?";

struct Fixture {
    pg: support::Pg,
    running: support::Running,
    seeded: support::Seeded,
    laya: LayaStub,
    bodies: Arc<Mutex<Vec<Value>>>,
}

/// What the model does with the request it was sent.
#[derive(Clone, Copy)]
enum Model {
    /// Answers from the prompt, as the live model did.
    ReadsThePrompt,
    /// Reports that it did nothing, whatever it is told.
    DoesNothing,
}

fn answer(model: Model, body: &Value) -> &'static str {
    let messages = body["messages"].as_array().cloned().unwrap_or_default();
    let said = |role: &str| {
        messages
            .iter()
            .filter(|message| message["role"] == role)
            .filter_map(|message| message["content"].as_str())
            .collect::<Vec<_>>()
            .join("\n")
    };
    let (system, task) = (said("system"), said("user").to_lowercase());
    let no_tools = body["tools"].as_array().is_none_or(Vec::is_empty);
    let explained = system.contains("the empty list is intended");
    let asked = task.contains("analysis") && task.contains("in scope") && task.contains("open");
    match model {
        Model::DoesNothing => DID_NOTHING,
        Model::ReadsThePrompt if no_tools && !(explained && asked) => DID_NOTHING,
        Model::ReadsThePrompt if system.contains("shared shopping list") => ANALYSIS,
        Model::ReadsThePrompt => "The project gives no brief to analyse.",
    }
}

async fn router(model: Model) -> (String, Arc<Mutex<Vec<Value>>>) {
    let bodies: Arc<Mutex<Vec<Value>>> = Arc::default();
    let state = bodies.clone();
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let state = state.clone();
            async move {
                let content = answer(model, &body);
                state.lock().expect("bodies").push(body);
                axum::Json(json!({
                    "id": "chatcmpl-start-analysis",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": content},
                        "finish_reason": "stop"
                    }],
                    "usage": {"total_tokens": 7}
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the model stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, bodies)
}

/// A tenant with the shipped start process, its agent without tools (as it is live), and a judge
/// that answers a bare score — the live judge gives no reason.
async fn fixture(model: Model, score: f64) -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
    sqlx::query(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'project_management', 'Project management', 'active')
         ON CONFLICT (tenant_id, code) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the capability row");
    conveyor_store::process_seed::apply_type(
        &pg.super_pool,
        seeded.tenant,
        "project_start_request_analysis",
    )
    .await
    .expect("install the shipped start process");
    sqlx::query(
        "UPDATE capability_agent SET allowed_actions = '{}'
          WHERE tenant_id = $1 AND key = 'project_start_request_analysis'",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the live executor has no tools");

    let running = support::Running::start(&pg).await;
    let (base, bodies) = router(model).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    let laya = LayaStub::start(json!({"answers": {"accept": {"score": score}}})).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya.base, None)
        .await;
    support::seal_tenant_secret(
        &pg,
        seeded.tenant,
        "decision_model.token",
        "test-laya-token",
    )
    .await;
    Fixture {
        pg,
        running,
        seeded,
        laya,
        bodies,
    }
}

impl Fixture {
    /// Create the project; its start run is the one the engine started on the start card.
    async fn start(&self) -> (Uuid, Uuid) {
        let (status, body) = self
            .running
            .invoke(
                "projects.create",
                TOKEN,
                json!({"title": "Shared shopping list", "description": BRIEF,
                       "project_type_code": "delivery"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
        let project = body["output"]["id"].as_str().expect("project id");
        let project = Uuid::parse_str(project).expect("a uuid");
        let run: Uuid =
            sqlx::query_scalar("SELECT id FROM run WHERE tenant_id = $1 AND project_id = $2")
                .bind(self.seeded.tenant_id)
                .bind(project)
                .fetch_one(&self.pg.super_pool)
                .await
                .expect("the start run");
        (project, run)
    }

    async fn execute(&self, run: Uuid, position: i32, attempt: i32) {
        conveyor_actions::process::step::execute_step(
            &self.pg.runtime,
            self.seeded.tenant,
            "conveyor",
            run,
            position,
            attempt,
        )
        .await
        .unwrap_or_else(|failure| panic!("step {position}/{attempt}: {}", failure.message));
    }

    /// Drive the run one step at a time until it stops being live.
    async fn drive(&self, run: Uuid) -> String {
        for _ in 0..10 {
            let status: String =
                sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
                    .bind(self.seeded.tenant_id)
                    .bind(run)
                    .fetch_one(&self.pg.super_pool)
                    .await
                    .expect("the run");
            if matches!(status.as_str(), "succeeded" | "failed" | "cancelled") {
                return status;
            }
            // Nothing completes the jobs here, so the newest one is the next step.
            let (position, attempt): (i32, i32) = sqlx::query_as(
                "SELECT (payload->>'position')::int, (payload->>'attempt')::int FROM job
                  WHERE tenant_id = $1 AND kind = 'process.step' AND payload->>'run_id' = $2
                  ORDER BY (payload->>'position')::int DESC, (payload->>'attempt')::int DESC
                  LIMIT 1",
            )
            .bind(self.seeded.tenant_id)
            .bind(run.to_string())
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("a live run has a queued step");
            self.execute(run, position, attempt).await;
        }
        panic!("the start run did not finish in ten steps");
    }

    async fn documents(&self, project: Uuid) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT body FROM document
              WHERE tenant_id = $1 AND project_id = $2 AND body IS NOT NULL",
        )
        .bind(self.seeded.tenant_id)
        .bind(project)
        .fetch_all(&self.pg.super_pool)
        .await
        .expect("the project's documents")
    }

    /// The agent step's attempt: its status, input and error.
    async fn analysis_step(&self, run: Uuid, attempt: i32) -> (String, Value, String) {
        sqlx::query_as(
            "SELECT status, input, COALESCE(error, '') FROM run_step
              WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = $3",
        )
        .bind(self.seeded.tenant_id)
        .bind(run)
        .bind(attempt)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("the agent step's attempt")
    }
}

/// @verify=STARTAN.1 — a plain idea ends as a stored analysis and a finished run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_project_gets_its_start_analysis_as_a_document() {
    let fixture = fixture(Model::ReadsThePrompt, 0.88).await;
    let (project, run) = fixture.start().await;
    let status = fixture.drive(run).await;
    let (_, _, error) = fixture.analysis_step(run, 1).await;
    assert_eq!(status, "succeeded", "{error}");
    assert_eq!(
        fixture.documents(project).await,
        [ANALYSIS],
        "the analysis the agent wrote is stored word for word, once"
    );
    assert_eq!(
        fixture.bodies.lock().expect("bodies").len(),
        1,
        "one answer was enough"
    );
}

/// @verify=STARTAN.2 — the live false success: the judge scores a no-op above the bar, and the run
/// still does not count it as done.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_that_did_nothing_is_not_a_success() {
    let fixture = fixture(Model::DoesNothing, 0.8002).await;
    let (project, run) = fixture.start().await;
    assert_eq!(fixture.drive(run).await, "failed");
    assert!(fixture.documents(project).await.is_empty());
    let (status, _, error) = fixture.analysis_step(run, 1).await;
    assert_eq!(status, "failed");
    assert!(error.contains("did nothing"), "{error}");
    let (_, input, _) = fixture.analysis_step(run, 2).await;
    let reason = input["_judge_reason"].as_str().unwrap_or_default();
    assert!(reason.contains("did nothing"), "{input}");
    assert_eq!(fixture.laya.calls(), 0, "no score can overrule it");
}

/// @verify=STARTAN.3 — a rejection the judge does not explain still tells the retry what was
/// refused and what the answer has to meet.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rejection_without_a_reason_still_carries_a_usable_one() {
    let fixture = fixture(Model::ReadsThePrompt, 0.45).await;
    let (_, run) = fixture.start().await;
    fixture.execute(run, 1, 1).await;
    let (status, _, error) = fixture.analysis_step(run, 1).await;
    assert_eq!(status, "failed");
    fixture.execute(run, 1, 2).await;
    let (_, input, _) = fixture.analysis_step(run, 2).await;
    let reason = input["_judge_reason"].as_str().unwrap_or_default();
    for part in [
        "0.45",
        "0.70",
        "The analysis names what is in scope and what is not.",
    ] {
        assert!(reason.contains(part), "{part:?} is missing from {reason:?}");
        assert!(error.contains(part), "{part:?} is missing from {error:?}");
    }
    let bodies = fixture.bodies.lock().expect("bodies");
    assert!(
        bodies[1].to_string().contains("0.45"),
        "the reason reaches the model, not only the row"
    );
}
