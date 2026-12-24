//! conveyor#2984 — the code-analysis work package is real end to end.
//!
//! `code_quality_analysis.DOING` submits a pinned `coding_jobs.create` body (kind analyze/scan,
//! git source at the card's commit), parks a `wait` step polling `coding_jobs.get` until the
//! terminal document, has the agent write the evidence report and composes that report into a
//! card document with the job provenance in its meta.
//!
//! The coding, inference and laya URLs are process-global, so every test in this binary takes
//! the same serial lock.

use crate::support;

use std::collections::{BTreeSet, VecDeque};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use conveyor_actions::process::wait::WAIT_MAX_POLLS;
use serde_json::{Value, json};
use tokio::sync::Mutex as AsyncMutex;
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const CARD_TYPE: &str = "code_quality_analysis";
const PROCESS_KEY: &str = "code_quality_analysis.DOING";
const REPO_URL: &str = "https://github.com/nonagenticai/template-rust-service";
const SOURCE_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const SCANNER_VERSION: &str = "analyze-1.2.3";

static SERIAL: AsyncMutex<()> = AsyncMutex::const_new(());

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

/// The shipped capability vocabulary the catalogue's agents hang off.
async fn seed_capabilities(pg: &support::Pg, seeded: &support::Seeded) {
    let export = conveyor_store::seed::capability_export().expect("the capability seed parses");
    for capability in export.capabilities {
        sqlx::query(
            "INSERT INTO capability (tenant_id, code, label, status)
             VALUES ($1, $2, $2, 'active')
             ON CONFLICT (tenant_id, code) DO NOTHING",
        )
        .bind(seeded.tenant_id)
        .bind(&capability.code)
        .execute(&pg.super_pool)
        .await
        .expect("seed a capability");
    }
}

/// A project type whose matrix lets a code-analysis card move active -> waiting.
async fn seed_analysis_project_type(pg: &support::Pg, seeded: &support::Seeded) {
    let matrix = json!({
        CARD_TYPE: {
            "intake": ["active"],
            "active": ["waiting", "done", "archive"],
            "waiting": ["done", "archive"],
            "done": ["archive"]
        }
    });
    sqlx::query(
        "INSERT INTO catalogue_entry (tenant_id, kind, code, label, meta, sort)
         VALUES ($1, 'project_type', 'code_analysis_delivery', 'Code analysis delivery', $2, 0)
         ON CONFLICT (tenant_id, kind, code) DO UPDATE SET meta = excluded.meta",
    )
    .bind(seeded.tenant_id)
    .bind(json!({ "matrix": matrix }))
    .execute(&pg.super_pool)
    .await
    .expect("seed the code-analysis project type");
}

/// The catalogue vocabulary, the code_quality_analysis type file and a project type matrix.
async fn seed_analysis_catalogue(pg: &support::Pg, seeded: &support::Seeded) {
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue vocabulary");
    seed_capabilities(pg, seeded).await;
    seed_analysis_project_type(pg, seeded).await;
    conveyor_store::process_seed::apply_type(&pg.runtime, seeded.tenant, CARD_TYPE)
        .await
        .expect("the code_quality_analysis type file applies");
}

/// Seal the tenant's `decision_model.token` so `laya.judge` is configured.
async fn seal_laya_token(pg: &support::Pg, seeded: &support::Seeded) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "decision_model.token",
        b"test-laya-token",
        "tenant",
    )
    .await
    .expect("seal the laya token");
    tx.commit().await.expect("commit the laya token");
}

struct Stub {
    base: String,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn serve(app: axum::Router) -> Stub {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    Stub { base, task }
}

/// A stand-in for the coding service: POST /api/jobs records the create body once and returns
/// the configured job; POST /api/jobs/status walks the configured status sequence.
struct CodingStub {
    stub: Stub,
    creates: Arc<Mutex<Vec<Value>>>,
    polls: Arc<Mutex<Vec<Value>>>,
    status_calls: Arc<AtomicUsize>,
}

impl CodingStub {
    async fn start(job_id: &str, kind: &str, replies: Vec<Value>) -> CodingStub {
        let creates: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
        let polls: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
        let queue: Arc<Mutex<VecDeque<Value>>> =
            Arc::new(Mutex::new(replies.into_iter().collect()));
        let last: Arc<Mutex<Value>> = Arc::new(Mutex::new(Value::Null));
        let status_calls = Arc::new(AtomicUsize::new(0));
        let create_reply = json!({
            "id": job_id,
            "kind": kind,
            "status": "queued",
        });
        let app = axum::Router::new()
            .route(
                "/api/jobs",
                axum::routing::post({
                    let creates = Arc::clone(&creates);
                    let reply = create_reply.clone();
                    move |axum::Json(body): axum::Json<Value>| {
                        let creates = Arc::clone(&creates);
                        let reply = reply.clone();
                        async move {
                            creates.lock().expect("creates").push(body);
                            axum::Json(reply)
                        }
                    }
                }),
            )
            .route(
                "/api/jobs/status",
                axum::routing::post({
                    let polls = Arc::clone(&polls);
                    let queue = Arc::clone(&queue);
                    let last = Arc::clone(&last);
                    let status_calls = Arc::clone(&status_calls);
                    move |axum::Json(body): axum::Json<Value>| {
                        let polls = Arc::clone(&polls);
                        let queue = Arc::clone(&queue);
                        let last = Arc::clone(&last);
                        let status_calls = Arc::clone(&status_calls);
                        async move {
                            polls.lock().expect("polls").push(body);
                            status_calls.fetch_add(1, Ordering::SeqCst);
                            let next = queue
                                .lock()
                                .expect("queue")
                                .pop_front()
                                .unwrap_or_else(|| last.lock().expect("last").clone());
                            *last.lock().expect("last") = next.clone();
                            axum::Json(next)
                        }
                    }
                }),
            )
            .fallback(|| async {
                (
                    axum::http::StatusCode::NOT_FOUND,
                    axum::Json(json!({"error": "undeclared coding stub path"})),
                )
            });
        CodingStub {
            stub: serve(app).await,
            creates,
            polls,
            status_calls,
        }
    }

    fn base(&self) -> &str {
        &self.stub.base
    }

    fn creates(&self) -> Vec<Value> {
        self.creates.lock().expect("creates").clone()
    }

    fn polls(&self) -> Vec<Value> {
        self.polls.lock().expect("polls").clone()
    }
}

async fn inference_stub(report: &str) -> Stub {
    let content = report.to_owned();
    serve(axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move || {
            let content = content.clone();
            async move {
                axum::Json(json!({
                    "id": "chatcmpl-code-analysis",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": content},
                        "finish_reason": "stop"
                    }],
                    "usage": {"total_tokens": 42}
                }))
            }
        }),
    ))
    .await
}

async fn laya_stub() -> Stub {
    serve(axum::Router::new().fallback(axum::routing::post(|| async {
        axum::Json(json!({
            "answers": {"accept": {"score": 0.9, "reason": "meets the criteria"}}
        }))
    })))
    .await
}

/// A project, board and active lane for the code-analysis card.
async fn project_board_active(running: &support::Running) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Code analysis {}", Uuid::now_v7().simple()),
                "project_type_code": "code_analysis_delivery"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project = text(output(&created), "id");
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board = text(&output(&view)["boards"][0], "id");
    let (status, board_view) = running
        .invoke("boards.get", TOKEN, json!({"id": board}), None, None, None)
        .await;
    assert_eq!(status, 200, "{board_view}");
    let active = output(&board_view)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board_view}"));
    (project, board, text(&active["list"], "id"))
}

async fn create_analysis_card(
    running: &support::Running,
    board: &str,
    lane: &str,
    meta: Value,
) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Code analysis card {}", Uuid::now_v7().simple()),
                "description": "Analyse src for code quality findings",
                "card_type_code": CARD_TYPE,
                "meta": meta,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    text(output(&created), "id")
}

fn analysis_meta() -> Value {
    json!({
        "kind": "analyze",
        "repository_url": REPO_URL,
        "git_ref": SOURCE_COMMIT,
    })
}

async fn publish_sop(running: &support::Running, key: &str) -> String {
    let (status, body) = running
        .invoke(
            "procedures.create",
            TOKEN,
            json!({
                "key": key,
                "title": format!("SOP {key}"),
                "acceptance_criteria": ["the output is complete"],
                "inspection": {"kind": "checker", "rule": "always"},
                "outputs": [],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "procedures.publish",
            TOKEN,
            json!({"procedure_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    id
}

async fn create_process(running: &support::Running, key: &str, steps: Value) -> String {
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({"key": key, "title": format!("Process {key}"), "steps": steps}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn publish_process(running: &support::Running, id: &str) {
    let (status, body) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

async fn start_process(running: &support::Running, card: &str, key: &str, inputs: Value) -> String {
    let (status, body) = running
        .invoke(
            "process_runs.start",
            TOKEN,
            json!({"card_id": card, "process_key": key, "inputs": inputs}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn execute(pg: &support::Pg, seeded: &support::Seeded, run: &str, position: i32) {
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        Uuid::parse_str(run).expect("run id"),
        position,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("step {position}: {}", failure.message));
}

async fn step_row(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    position: i32,
) -> (String, Value, Value, Option<String>, Value) {
    sqlx::query_as(
        "SELECT status, input, output, error, COALESCE(judge, 'null'::jsonb) FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = $3 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(run).expect("run id"))
    .bind(position)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the run_step row")
}

async fn run_status(pg: &support::Pg, seeded: &support::Seeded, run: &str) -> String {
    sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(run).expect("run id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the run row")
}

fn coded_success() -> Value {
    json!({
        "id": "job-1",
        "kind": "analyze",
        "status": "succeeded",
        "result": {
            "commit": SOURCE_COMMIT,
            "scanner_version": SCANNER_VERSION,
            "findings": [{
                "file": "src/lib.rs",
                "function": "analyse",
                "line_start": 1,
                "line_end": 2,
                "rule": "complexity"
            }]
        }
    })
}

/// @verify=CAW.1
/// @verify=CAW.3
/// @verify=CAW.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_code_analysis_process_submits_waits_and_composes_a_report() {
    let _guard = SERIAL.lock().await;
    let (pg, running, seeded) = fixture().await;
    seed_analysis_catalogue(&pg, &seeded).await;

    let coding = CodingStub::start(
        "job-1",
        "analyze",
        vec![
            json!({"id": "job-1", "kind": "analyze", "status": "queued"}),
            json!({"id": "job-1", "kind": "analyze", "status": "running"}),
            coded_success(),
        ],
    )
    .await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", coding.base());
    let report = format!(
        "Coding job job-1 (analyze) succeeded on source commit {SOURCE_COMMIT}. \
         Scanner version: {SCANNER_VERSION}. Finding src/lib.rs lines 1-2 in function analyse: complexity."
    );
    let inference = inference_stub(&report).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &inference.base, None)
        .await;
    let laya = laya_stub().await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya.base, None)
        .await;
    seal_laya_token(&pg, &seeded).await;

    let (_project, board, active) = project_board_active(&running).await;
    let card = create_analysis_card(&running, &board, &active, analysis_meta()).await;
    let run = start_process(
        &running,
        &card,
        PROCESS_KEY,
        json!({"limits": {"cost_budget_usd": 1.0}}),
    )
    .await;
    let run_id = Uuid::parse_str(&run).expect("run id");

    // Step 1 — coding_jobs.create: the card's kind and pinned git source, with a deterministic key.
    execute(&pg, &seeded, &run, 1).await;
    let (status, _, out, error, _) = step_row(&pg, &seeded, &run, 1).await;
    assert_eq!(status, "succeeded", "{error:?} {out}");
    assert_eq!(out["id"], json!("job-1"));
    let creates = coding.creates();
    assert_eq!(creates.len(), 1, "one coding_jobs.create body: {creates:?}");
    let body = &creates[0];
    assert_eq!(body["kind"], json!("analyze"), "{body}");
    assert_eq!(
        body["input"]["source"],
        json!({"kind": "git", "url": REPO_URL, "ref": SOURCE_COMMIT}),
        "{body}"
    );
    assert_eq!(
        body["idempotency_key"],
        json!(format!("conveyor-code-analysis-{run_id}")),
        "{body}"
    );

    // Step 2 — wait: queued parks, running parks, succeeded resumes with the terminal document.
    execute(&pg, &seeded, &run, 2).await;
    let (status, _, out, error, judge) = step_row(&pg, &seeded, &run, 2).await;
    assert_eq!(status, "running", "{error:?} {out}");
    assert_eq!(judge["decision"], json!("waiting_job"), "{judge}");
    assert_eq!(judge["job_status"], json!("queued"), "{judge}");
    assert_eq!(judge["polls"], json!(1), "{judge}");
    let parked: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'process.step' AND dedupe_key = $2",
    )
    .bind(seeded.tenant_id)
    .bind(format!("{run}:2:1:wait:1"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the wait park job");
    assert_eq!(parked, 1, "the queued tick enqueues its backoff poll");

    execute(&pg, &seeded, &run, 2).await;
    let (status, _, out, error, judge) = step_row(&pg, &seeded, &run, 2).await;
    assert_eq!(status, "running", "{error:?} {out}");
    assert_eq!(judge["job_status"], json!("running"), "{judge}");
    assert_eq!(judge["polls"], json!(2), "{judge}");

    execute(&pg, &seeded, &run, 2).await;
    let (status, _, out, error, judge) = step_row(&pg, &seeded, &run, 2).await;
    assert_eq!(status, "succeeded", "{error:?} {out}");
    assert_eq!(out["id"], json!("job-1"), "{out}");
    assert_eq!(out["status"], json!("succeeded"), "{out}");
    assert_eq!(
        out["result"]["scanner_version"],
        json!(SCANNER_VERSION),
        "{out}"
    );
    assert_eq!(judge["decision"], json!("accept"), "{judge}");
    let polls = coding.polls();
    assert_eq!(polls.len(), 3, "three status polls: {polls:?}");
    assert!(
        polls.iter().all(|poll| poll["id"] == json!("job-1")),
        "{polls:?}"
    );
    assert_eq!(
        coding.creates().len(),
        1,
        "the wait never re-creates the job"
    );

    // Step 3 — agent writes the evidence report from the terminal result.
    execute(&pg, &seeded, &run, 3).await;
    let (status, _, out, error, judge) = step_row(&pg, &seeded, &run, 3).await;
    assert_eq!(status, "succeeded", "{error:?} {out}");
    assert_eq!(out["output"], json!(report));
    assert_eq!(judge["decision"], json!("accept"), "{judge}");

    // Step 4 — documents.compose turns the answer into a card evidence artifact with provenance.
    execute(&pg, &seeded, &run, 4).await;
    let (status, _, out, error, _) = step_row(&pg, &seeded, &run, 4).await;
    assert_eq!(status, "succeeded", "{error:?} {out}");
    let document_id = text(&out, "id");
    let (status, fetched) = running
        .invoke(
            "documents.get",
            TOKEN,
            json!({"id": document_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{fetched}");
    let document = output(&fetched);
    assert_eq!(document["card_id"], json!(card), "{document}");
    assert_eq!(document["body"], json!(report), "{document}");
    assert_eq!(document["category"], json!("evidence"), "{document}");
    assert_eq!(
        document["meta"]["coding_job_id"],
        json!("job-1"),
        "{document}"
    );
    assert_eq!(document["meta"]["job_kind"], json!("analyze"), "{document}");
    assert_eq!(
        document["meta"]["job_status"],
        json!("succeeded"),
        "{document}"
    );
    assert_eq!(
        document["meta"]["source_commit"],
        json!(SOURCE_COMMIT),
        "{document}"
    );

    // Step 5 — the card moves to the waiting lane as the ladder says.
    execute(&pg, &seeded, &run, 5).await;
    let (status, _, _, error, _) = step_row(&pg, &seeded, &run, 5).await;
    assert_eq!(status, "succeeded", "{error:?}");
    assert_eq!(run_status(&pg, &seeded, &run).await, "succeeded");
    let card_list: Uuid =
        sqlx::query_scalar("SELECT list_id FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&card).expect("card id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the card list");
    let waiting: Uuid = sqlx::query_scalar(
        "SELECT id FROM list WHERE tenant_id = $1 AND board_id = $2 AND kind = 'waiting'",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&board).expect("board id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the waiting lane");
    assert_eq!(
        card_list, waiting,
        "the DOING process moved the card to waiting"
    );
}

/// @verify=CAW.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_wait_step_fails_on_a_terminal_failure_and_on_the_poll_bound() {
    let _guard = SERIAL.lock().await;
    let (pg, running, seeded) = fixture().await;
    seed_analysis_catalogue(&pg, &seeded).await;
    let sop = publish_sop(&running, "code-analysis-wait-sop").await;
    let process = create_process(
        &running,
        "code-analysis-wait-only",
        json!([{
            "kind": "wait",
            "action": "coding_jobs.get",
            "procedure_id": sop,
            "input_template": {"id": "job-wait"},
            "outputs": ["id", "status"]
        }]),
    )
    .await;
    publish_process(&running, &process).await;

    // Terminal failure — failed names the job, status and error detail.
    let failed_stub = CodingStub::start(
        "job-wait",
        "analyze",
        vec![json!({
            "id": "job-wait",
            "kind": "analyze",
            "status": "failed",
            "error": {"code": "runner_failed", "message": "pod ended without a result line"}
        })],
    )
    .await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", failed_stub.base());
    let (_project, board, active) = project_board_active(&running).await;
    let failed_card = create_analysis_card(&running, &board, &active, analysis_meta()).await;
    let failed_run =
        start_process(&running, &failed_card, "code-analysis-wait-only", json!({})).await;
    execute(&pg, &seeded, &failed_run, 1).await;
    let (status, _, _, error, _) = step_row(&pg, &seeded, &failed_run, 1).await;
    assert_eq!(status, "failed");
    let error = error.unwrap_or_default();
    assert!(error.contains("wait_job_failed"), "{error}");
    assert!(error.contains("job-wait"), "{error}");
    assert!(error.contains("runner_failed"), "{error}");
    assert_eq!(run_status(&pg, &seeded, &failed_run).await, "failed");

    // Exhausted poll bound — a still-running job fails closed at WAIT_MAX_POLLS.
    let running_stub = CodingStub::start(
        "job-wait",
        "analyze",
        vec![json!({"id": "job-wait", "kind": "analyze", "status": "running"})],
    )
    .await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", running_stub.base());
    let (_project, board, active) = project_board_active(&running).await;
    let bound_card = create_analysis_card(&running, &board, &active, analysis_meta()).await;
    let bound_run =
        start_process(&running, &bound_card, "code-analysis-wait-only", json!({})).await;
    execute(&pg, &seeded, &bound_run, 1).await;
    let (status, _, _, error, judge) = step_row(&pg, &seeded, &bound_run, 1).await;
    assert_eq!(status, "running", "{error:?}");
    assert_eq!(judge["polls"], json!(1), "{judge}");

    // Fast-forward the stored poll count to the final allowed poll.
    sqlx::query(
        "UPDATE run_step SET judge = jsonb_set(judge, '{polls}', $3::jsonb)
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&bound_run).expect("run id"))
    .bind(json!(WAIT_MAX_POLLS - 1).to_string())
    .execute(&pg.super_pool)
    .await
    .expect("advance the stored polls");
    execute(&pg, &seeded, &bound_run, 1).await;
    let (status, _, _, error, _) = step_row(&pg, &seeded, &bound_run, 1).await;
    assert_eq!(status, "failed");
    let error = error.unwrap_or_default();
    assert!(error.contains("wait_poll_bound"), "{error}");
    assert!(error.contains(&WAIT_MAX_POLLS.to_string()), "{error}");
    assert_eq!(running_stub.status_calls.load(Ordering::SeqCst), 2);
}

/// @verify=CAW.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_seeded_analysis_type_wires_the_coding_grant_and_publishes_a_wait_step() {
    let _guard = SERIAL.lock().await;
    let (pg, running, seeded) = fixture().await;
    seed_analysis_catalogue(&pg, &seeded).await;

    let catalogue = conveyor_store::process_seed::catalogue().expect("the embedded catalogue");
    let file = catalogue
        .types
        .iter()
        .find(|file| file.card_type == CARD_TYPE)
        .expect("code_quality_analysis is embedded");
    let agent = &file.agents[0];
    assert!(
        agent
            .allowed_actions
            .iter()
            .any(|action| action == "tools.call"),
        "the analysis agent declares the broker surface: {:?}",
        agent.allowed_actions
    );

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let grants: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("seed/agent-grants.json")).expect("agent grants"),
    )
    .expect("grants parse");
    let grant = grants["grants"]
        .as_array()
        .expect("grants")
        .iter()
        .find(|grant| grant["agent_key"] == json!(CARD_TYPE))
        .expect("a code_quality_analysis grant");
    assert_eq!(grant["toolkit_key"], json!("coding"), "{grant}");
    assert_eq!(grant["effect_ceiling"], json!("write"), "{grant}");
    let coding: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("seed/toolkits/coding.json")).expect("coding toolkit"),
    )
    .expect("coding toolkit parses");
    let toolkit_tools: BTreeSet<String> = coding["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|tool| tool["key"].as_str().map(str::to_owned))
        .collect();
    let expected: BTreeSet<String> = grant["expected_tools"]
        .as_array()
        .expect("expected_tools")
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    assert_eq!(
        expected, toolkit_tools,
        "the grant expects every published coding tool"
    );

    // The publish validator accepts the wait step and refuses an idempotent-action violation.
    let sop = publish_sop(&running, "code-analysis-publish-sop").await;
    let wait_process = create_process(
        &running,
        "code-analysis-wait-publish",
        json!([{
            "kind": "wait",
            "action": "coding_jobs.get",
            "procedure_id": sop,
            "input_template": {"id": "job-1"},
            "outputs": ["id", "status"]
        }]),
    )
    .await;
    publish_process(&running, &wait_process).await;

    let bad_process = create_process(
        &running,
        "code-analysis-wait-bad",
        json!([{
            "kind": "wait",
            "action": "coding_jobs.create",
            "procedure_id": sop,
            "input_template": {"id": "job-1"}
        }]),
    )
    .await;
    let (status, body) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": bad_process}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body.to_string().contains("not idempotent"),
        "a write action cannot be polled: {body}"
    );
}

/// @verify=CAW.6
#[test]
fn the_seeded_analysis_criteria_require_the_job_source_scanner_and_locations() {
    let catalogue = conveyor_store::process_seed::catalogue().expect("the embedded catalogue");
    let file = catalogue
        .types
        .iter()
        .find(|file| file.card_type == CARD_TYPE)
        .expect("code_quality_analysis is embedded");
    for (sop_key, required) in [
        (
            "code_quality_analysis.doing",
            vec![
                "coding job id",
                "source commit",
                "scanner/family version",
                "finding",
                "line span",
            ],
        ),
        (
            "code_quality_analysis.qa",
            vec![
                "coding job id",
                "source commit",
                "scanner/family version",
                "confirmed issue",
                "file",
                "line span",
            ],
        ),
    ] {
        let sop = file
            .sops
            .iter()
            .find(|sop| sop.key == sop_key)
            .unwrap_or_else(|| panic!("{sop_key} is embedded"));
        let combined = sop
            .acceptance_criteria
            .as_array()
            .expect("criteria")
            .iter()
            .filter_map(|criterion| criterion["text"].as_str())
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        for phrase in required {
            assert!(
                combined.contains(phrase),
                "{sop_key} criteria require {phrase:?}: {combined}"
            );
        }
    }

    let raw = include_str!("../../../seed/catalogue.json");
    let document: Value = serde_json::from_str(raw).expect("seed/catalogue.json parses");
    let entry = document["card_types"]
        .as_array()
        .expect("card_types")
        .iter()
        .find(|entry| entry["code"] == json!(CARD_TYPE))
        .expect("the code_quality_analysis catalogue entry");
    let inputs: BTreeSet<String> = entry["definition"]["inputs"]
        .as_array()
        .expect("inputs")
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    for input in ["kind", "repository_url", "git_ref"] {
        assert!(
            inputs.contains(input),
            "catalogue inputs name {input}: {inputs:?}"
        );
    }
    let acceptance = entry["definition"]["acceptance"]
        .as_array()
        .expect("acceptance")
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>();
    for criterion in [
        "DOING: coding_job_recorded",
        "DOING: scanner_version_recorded",
        "DOING: findings_from_result_located",
        "QA: evidence_fields_present",
    ] {
        assert!(
            acceptance.contains(&criterion),
            "catalogue acceptance names {criterion}: {acceptance:?}"
        );
    }
}
