//! conveyor#2121 — the `app_review` family runs capture → assess → report over #1992's flow,
//! with its variant rows, competitor fan-out, review lens, typed snippet pack and deferred
//! external app-inspection refusal.
//!
//! Every test drives the real actions through the real server and the one workflow/process engine.
//! The media jobs the record/compile rows enqueue are completed through the store's own result
//! channel, exactly as the harness completes them; the external hosts (webscraper, inference) are
//! one local stub.

use crate::support;

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use axum::response::IntoResponse as _;
use base64::Engine as _;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// One test at a time: the external service URLs are process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const TOKEN: &str = "dev:alice";
const WEBSCRAPER_URL: &str = "CONVEYOR_EXTERNAL_WEBSCRAPER_URL";

const APP_ID: &str = "com.example.app";
const TARGET: &str = "https://example.test/";
const COMPETITOR_ONE: &str = "https://competitor-one.test/";
const COMPETITOR_TWO: &str = "https://competitor-two.test/";
const REVIEW_LENS: &str = "onboarding conversion";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn page_html(url: &str) -> String {
    format!(
        "<html><head><title>{url}</title></head>\
         <body><p>Thin page at {url}</p><img src=\"logo.png\"></body></html>"
    )
}

/// The capture fixture: a PNG header followed by HTML the deterministic app scanners read. The
/// document allowlist verifies only the PNG magic, so this is one valid image/png capture whose
/// decoded bytes carry real accessibility, performance and security findings.
fn capture_bytes() -> Vec<u8> {
    let html = b"<html><head><title>Acme app</title></head><body>\
        <img src=\"/hero.png\">\
        <form action=\"http://insecure.test/submit\" method=\"post\">\
          <input type=\"text\" name=\"email\"><button></button>\
        </form>\
        <script src=\"http://insecure.test/app.js\"></script>\
        <p>Welcome to the Acme app onboarding flow.</p></body></html>";
    let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    bytes.extend_from_slice(html);
    bytes
}

// ── the stub ────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
struct Recorded {
    path: String,
    body: String,
}

#[derive(Clone)]
struct StubState {
    requests: Arc<Mutex<Vec<Recorded>>>,
}

fn chat_reply(content: Value) -> axum::response::Response {
    axum::Json(json!({
        "choices": [{
            "finish_reason": "stop",
            "message": {"role": "assistant", "content": content.to_string()}
        }]
    }))
    .into_response()
}

fn ids_after(system: &str, marker: &str, stop: &str) -> Vec<String> {
    let start = system
        .find(marker)
        .map(|index| index + marker.len())
        .unwrap_or(system.len());
    let rest = &system[start..];
    let end = rest.find(stop).unwrap_or(rest.len());
    rest[..end]
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .collect()
}

async fn answer(
    axum::extract::State(state): axum::extract::State<StubState>,
    uri: axum::http::Uri,
    body: axum::body::Bytes,
) -> axum::response::Response {
    let body_text = String::from_utf8_lossy(&body).into_owned();
    state
        .requests
        .lock()
        .expect("the stub request log")
        .push(Recorded {
            path: uri.path().to_owned(),
            body: body_text.clone(),
        });

    match uri.path() {
        "/api/scrape/url" => {
            let request: Value = serde_json::from_str(&body_text).unwrap_or(Value::Null);
            let url = request
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            axum::Json(json!({
                "url": url,
                "html_content": page_html(&url),
                "status": "completed",
            }))
            .into_response()
        }
        "/api/chat/completions" => {
            let request: Value = serde_json::from_str(&body_text).unwrap_or(Value::Null);
            let system = request["messages"]
                .as_array()
                .and_then(|messages| messages.iter().find(|m| m["role"] == "system"))
                .and_then(|m| m["content"].as_str())
                .unwrap_or_default()
                .to_owned();
            if system.contains("shot lists") {
                let ids = ids_after(&system, "in this order: ", ". Each description");
                let shots: Vec<Value> = ids
                    .iter()
                    .map(|id| {
                        json!({
                            "id": id,
                            "description": format!("the stub's description of {id}")
                        })
                    })
                    .collect();
                chat_reply(json!({
                    "storyline": "the stub's app review through-line",
                    "shots": shots
                }))
            } else if system.contains("You assess a web page") {
                chat_reply(json!({
                    "findings": [{
                        "check_id": "llm-review-lens",
                        "severity": "medium",
                        "title": "LLM review-lens finding",
                        "description": "The app screen does not explain the onboarding action.",
                        "recommendation": "Name the onboarding action in the hero."
                    }]
                }))
            } else {
                (
                    axum::http::StatusCode::BAD_REQUEST,
                    "the stub was asked something it does not answer",
                )
                    .into_response()
            }
        }
        _ => (
            axum::http::StatusCode::NOT_FOUND,
            axum::Json(json!({"stub": true, "path": uri.path()})),
        )
            .into_response(),
    }
}

struct Stub {
    base: String,
    requests: Arc<Mutex<Vec<Recorded>>>,
}

#[allow(dead_code)]
impl Stub {
    async fn start() -> Stub {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let state = StubState {
            requests: requests.clone(),
        };
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state(state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the destination stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            requests,
        }
    }

    fn configure(&self) {
        support::set_env(WEBSCRAPER_URL, &self.base);
    }

    fn requests(&self) -> Vec<Recorded> {
        self.requests.lock().expect("the stub request log").clone()
    }

    fn scrape_requests(&self) -> Vec<Value> {
        self.requests()
            .into_iter()
            .filter(|request| request.path == "/api/scrape/url")
            .map(|request| serde_json::from_str::<Value>(&request.body).unwrap_or(Value::Null))
            .collect()
    }

    fn scrape_urls(&self) -> Vec<String> {
        self.scrape_requests()
            .into_iter()
            .filter_map(|body| body.get("url").and_then(Value::as_str).map(str::to_owned))
            .collect()
    }

    fn chat_requests(&self) -> Vec<Value> {
        self.requests()
            .into_iter()
            .filter(|request| request.path == "/api/chat/completions")
            .map(|request| serde_json::from_str::<Value>(&request.body).unwrap_or(Value::Null))
            .collect()
    }
}

// ── the fixture ─────────────────────────────────────────────────────────────────────────

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    stub: Stub,
    running: support::Running,
}

#[allow(dead_code)]
impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        conveyor_store::seed::catalogue(&pg.owner)
            .await
            .expect("the catalogue seed");
        conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
            .await
            .expect("the tenant catalogue import");
        let stub = Stub::start().await;
        stub.configure();
        support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &stub.base, None)
            .await;
        // WP-M6 (D3): blueprints/audits invoke decks.render, which enforces the approval-policy
        // gate; this fixture admits it through an earned waiver (gate suite: deck_policy.rs).
        support::allow_action(&pg, seeded.tenant, "decks.render").await;
        support::allow_action(&pg, seeded.tenant, "produce.deck").await;
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            stub,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, TOKEN, input, None, None, None)
            .await
    }

    /// Ingest one app capture through #1992's capture action and return `(capture_id, document_id)`.
    async fn create_capture(&self) -> (Uuid, Uuid) {
        let (status, body) = self
            .invoke(
                "app_review.capture",
                json!({
                    "app_identifier": APP_ID,
                    "content_base64": base64::engine::general_purpose::STANDARD
                        .encode(capture_bytes()),
                    "content_type": "image/png",
                    "title": "App screen",
                }),
            )
            .await;
        assert_eq!(status, 201, "app_review.capture: {body}");
        let capture_id = output(&body)["id"]
            .as_str()
            .expect("the capture id")
            .parse::<Uuid>()
            .expect("capture uuid");
        let document_id = output(&body)["document_id"]
            .as_str()
            .expect("the capture document id")
            .parse::<Uuid>()
            .expect("document uuid");
        (capture_id, document_id)
    }

    async fn create_project(&self, project_type: &str) -> String {
        let (status, body) = self
            .invoke(
                "projects.create",
                json!({
                    "title": format!("App review proof {}", Uuid::now_v7().simple()),
                    "project_type_code": project_type,
                }),
            )
            .await;
        assert_eq!(status, 201, "projects.create {project_type}: {body}");
        text(output(&body), "id")
    }

    async fn latest_document_row(&self, title: &str) -> (Uuid, String, Value) {
        sqlx::query_as::<_, (Uuid, String, Value)>(
            "SELECT id, body, meta FROM document
              WHERE tenant_id = $1 AND title = $2
              ORDER BY created_at DESC, id DESC
              LIMIT 1",
        )
        .bind(self.seeded.tenant_id)
        .bind(title)
        .fetch_one(&self.pg.super_pool)
        .await
        .unwrap_or_else(|error| panic!("the stored document {title}: {error}"))
    }

    async fn complete_job(&self, job_id: Uuid, output_name: &str, sha256: &str, bytes: i64) {
        conveyor_store::jobs::record_result(
            &self.pg.runtime,
            self.seeded.tenant,
            job_id,
            json!({
                "status": "completed",
                "output": output_name,
                "content_type": "video/mp4",
                "bytes": bytes,
                "sha256": sha256,
            }),
        )
        .await
        .expect("the media job result is recorded");
        sqlx::query("UPDATE job SET status = 'succeeded', updated_at = now() WHERE id = $1")
            .bind(job_id)
            .execute(&self.pg.super_pool)
            .await
            .expect("finish the media job");
    }

    async fn publish_sop(
        &self,
        key: &str,
        inspection: Value,
        criteria: Value,
        outputs: Value,
    ) -> String {
        let (status, body) = self
            .invoke(
                "procedures.create",
                json!({
                    "key": key,
                    "title": key,
                    "definition_of_ready": {},
                    "definition_of_done": {},
                    "acceptance_criteria": criteria,
                    "inspection": inspection,
                    "outputs": outputs,
                }),
            )
            .await;
        assert_eq!(status, 201, "procedures.create {key}: {body}");
        let id = text(output(&body), "id");
        let (status, body) = self
            .invoke("procedures.publish", json!({"procedure_id": id}))
            .await;
        assert_eq!(status, 200, "procedures.publish {key}: {body}");
        id
    }

    async fn publish_process(&self, definition: &Value) -> String {
        let key = text(definition, "key");
        let steps = definition["steps"].as_array().expect("steps");
        let mut published_steps = Vec::with_capacity(steps.len());
        for (index, step) in steps.iter().enumerate() {
            let sop = self
                .publish_sop(
                    &format!("{key}.sop{}", index + 1),
                    step["inspection"].clone(),
                    step["acceptance_criteria"].clone(),
                    step["outputs"].clone(),
                )
                .await;
            published_steps.push(json!({
                "kind": "computed",
                "action": step["action"],
                "procedure_id": sop,
                "input_template": step["input_template"],
                "outputs": step["outputs"],
                "on_result": "fail",
                "max_attempts": 1,
            }));
        }
        let (status, body) = self
            .invoke(
                "processes.create",
                json!({
                    "key": key,
                    "title": definition["title"],
                    "description": definition["description"],
                    "steps": published_steps,
                }),
            )
            .await;
        assert_eq!(status, 201, "processes.create {key}: {body}");
        let id = text(output(&body), "id");
        let (status, body) = self
            .invoke("processes.publish", json!({"process_id": id}))
            .await;
        assert_eq!(status, 200, "processes.publish {key}: {body}");
        key
    }

    async fn create_card(&self) -> String {
        let (status, created) = self
            .invoke(
                "projects.create",
                json!({
                    "title": format!("App review card {}", Uuid::now_v7().simple()),
                    "project_type_code": "delivery",
                }),
            )
            .await;
        assert_eq!(status, 201, "{created}");
        let project = text(output(&created), "id");
        let (status, view) = self.invoke("projects.get", json!({"id": project})).await;
        assert_eq!(status, 200, "{view}");
        let board = text(&output(&view)["boards"][0], "id");
        let (status, board_view) = self.invoke("boards.get", json!({"id": board})).await;
        assert_eq!(status, 200, "{board_view}");
        let lane = output(&board_view)["lists"]
            .as_array()
            .expect("lists")
            .iter()
            .find(|row| row["list"]["kind"] == "active")
            .map(|row| text(&row["list"], "id"))
            .unwrap_or_else(|| panic!("no active lane in {board_view}"));
        let (status, created) = self
            .invoke(
                "cards.create",
                json!({
                    "board_id": board,
                    "list_id": lane,
                    "name": format!("Card {}", Uuid::now_v7().simple()),
                    "card_type_code": "feature",
                }),
            )
            .await;
        assert_eq!(status, 201, "{created}");
        text(output(&created), "id")
    }

    async fn start_process_run(&self, card: &str, process_key: &str, inputs: Value) -> Uuid {
        let (status, body) = self
            .invoke(
                "process_runs.start",
                json!({"card_id": card, "process_key": process_key, "inputs": inputs}),
            )
            .await;
        assert_eq!(status, 201, "process_runs.start {process_key}: {body}");
        text(output(&body), "id").parse().expect("run id")
    }

    async fn execute_step(&self, run: Uuid, position: i32) -> Result<(), String> {
        conveyor_actions::process::step::execute_step(
            &self.pg.runtime,
            self.seeded.tenant,
            "conveyor",
            run,
            position,
            1,
        )
        .await
        .map_err(|failure| failure.message)
    }

    async fn step_row(&self, run: Uuid, position: i32) -> (String, Value, Option<String>) {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        let row: (String, Value, Option<String>) = sqlx::query_as(
            "SELECT status, output, error FROM run_step
              WHERE tenant_id = $1 AND run_id = $2 AND position = $3 AND attempt = 1",
        )
        .bind(self.seeded.tenant_id)
        .bind(run)
        .bind(position)
        .fetch_one(&mut *tx)
        .await
        .expect("run_step row");
        tx.commit().await.expect("commit");
        row
    }
}

fn content() -> Value {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../seed/content-produce-procedures.json");
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {path}: {error}"))
}

fn stage_row(id: &str) -> Value {
    content()["stages"]
        .as_array()
        .expect("stages")
        .iter()
        .find(|row| row["id"] == id)
        .unwrap_or_else(|| panic!("the committed {id} row"))
        .clone()
}

async fn start_blueprint_run(
    fixture: &Fixture,
    blueprint: &str,
    project: &str,
    phases: Value,
) -> Uuid {
    let (status, body) = fixture
        .invoke(
            "produce.run",
            json!({"blueprint": blueprint, "project_id": project, "phases": phases}),
        )
        .await;
    assert!(
        status == 200 || status == 201,
        "produce.run {blueprint}: {body}"
    );
    let run_id =
        Uuid::parse_str(output(&body)["id"].as_str().expect("the run id")).expect("run uuid");
    sqlx::query(
        "UPDATE run
            SET inputs = jsonb_set(inputs, '{limits}', '{\"cost_budget_usd\": 100}'::jsonb, true)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(run_id)
    .execute(&fixture.pg.super_pool)
    .await
    .expect("declare the run's spend budget");
    run_id
}

async fn run_status(fixture: &Fixture, run_id: Uuid) -> String {
    sqlx::query_scalar::<_, String>("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.seeded.tenant_id)
        .bind(run_id)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("read the run status")
}

async fn drive_run(
    fixture: &Fixture,
    run_id: Uuid,
    blueprint: &str,
) -> Vec<(String, String, String)> {
    for _ in 0..40 {
        let status = run_status(fixture, run_id).await;
        if status != "queued" && status != "running" {
            break;
        }
        conveyor_actions::workflow::node::execute_node(
            &fixture.pg.runtime,
            fixture.seeded.tenant,
            "dev",
            run_id,
        )
        .await
        .unwrap_or_else(|failure| panic!("{blueprint} tick: {}", failure.message));
    }
    let trace: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT node_id, action, status FROM run_step WHERE run_id = $1 ORDER BY position, attempt",
    )
    .bind(run_id)
    .fetch_all(&fixture.pg.super_pool)
    .await
    .expect("read the run trace");
    assert!(
        !trace.is_empty(),
        "{blueprint}: the run dispatched at least one step"
    );
    assert_eq!(
        run_status(fixture, run_id).await,
        "succeeded",
        "{blueprint}: {trace:?}"
    );
    trace
}

fn assert_trace(trace: &[(String, String, String)], expected: &[(&str, &str)], blueprint: &str) {
    let dispatched: Vec<(&str, &str)> = trace
        .iter()
        .map(|(node, action, _)| (node.as_str(), action.as_str()))
        .collect();
    assert_eq!(dispatched, expected, "{blueprint}: {trace:?}");
    assert!(
        trace.iter().all(|(_, _, status)| status == "succeeded"),
        "{blueprint}: every step succeeded: {trace:?}"
    );
}

fn assert_findings_cite_lens(findings: &[Value], lens: &str) {
    assert!(!findings.is_empty(), "the report carries findings");
    for finding in findings {
        assert!(
            finding["evidence"]
                .as_str()
                .unwrap_or_default()
                .contains(lens),
            "every assessment row cites the review lens {lens:?}: {finding}"
        );
    }
}

// @verify=APP.P1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capture_assess_and_report() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let (capture_id, document_id) = fixture.create_capture().await;

    // The capture enters through #1992's capture flow and its review completes.
    let (status, started) = fixture
        .invoke("app_review.start", json!({"capture_id": capture_id}))
        .await;
    assert_eq!(status, 200, "app_review.start: {started}");
    assert_eq!(output(&started)["status"], "complete", "{started}");

    let project = fixture.create_project("app_review").await;
    let run = start_blueprint_run(
        &fixture,
        "app_review",
        &project,
        json!({
            "capture": {
                "document_ids": [document_id],
                "routes": [{"path": "/organisation", "served": true}],
                "app_identifier": APP_ID,
                "review_lens": REVIEW_LENS,
            },
            "inspect": {"url": TARGET, "review_lens": REVIEW_LENS},
            "analyse": {
                "document_id": document_id,
                "url": TARGET,
                "rubric": "app",
                "brand": null,
                "claims": [],
                "intent": null,
                "include_llm": false,
                "auth_info": null,
                "review_lens": REVIEW_LENS,
                "competitor_urls": [],
            },
            "report": {"document_id": document_id},
        }),
    )
    .await;
    let trace = drive_run(&fixture, run, "app_review").await;
    assert_trace(
        &trace,
        &[
            ("capture", "analyse.app"),
            ("inspect", "analyse.inspect"),
            ("analyse", "analyse.assess"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
        ],
        "app_review",
    );

    let names: BTreeSet<&str> = conveyor_actions::registry().names().into_iter().collect();
    for (_, action, _) in &trace {
        assert!(
            names.contains(action.as_str()),
            "phase action {action} resolves to a registered action"
        );
    }
    assert_eq!(
        fixture.stub.scrape_urls(),
        vec![TARGET.to_owned()],
        "the inspect phase read the target page through the API-only path"
    );

    let (_, body, meta) = fixture.latest_document_row("App review findings").await;
    assert!(
        body.contains(APP_ID),
        "the findings document names the app evidence: {body}"
    );
    let findings = meta["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("the findings document carries the report rows: {meta}"));
    assert!(!findings.is_empty(), "assessment rows exist: {meta}");
    assert_eq!(
        meta["url"], APP_ID,
        "the findings report names the assessed app: {meta}"
    );
    assert!(
        meta["scorecard"]["overall_score"].is_number(),
        "the findings document carries the assessment scorecard: {meta}"
    );
}

// @verify=APP.P1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn script_record_compile() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let (capture_id, document_id) = fixture.create_capture().await;

    // The completed assessment and its findings, over the same capture.
    let (status, assessed) = fixture
        .invoke(
            "analyse.assess",
            json!({
                "document_id": document_id,
                "url": TARGET,
                "rubric": "app",
                "review_lens": REVIEW_LENS,
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.assess: {assessed}");
    let assessed = output(&assessed).clone();
    let (status, report) = fixture
        .invoke(
            "analyse.report",
            json!({
                "document_id": document_id,
                "claims": [],
                "reports": [assessed],
                "snippets": true,
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.report snippets: {report}");
    let report = output(&report).clone();

    let card = fixture.create_card().await;
    for id in ["PR-P30", "PR-P31", "PR-P32", "PR-P33"] {
        fixture.publish_process(&stage_row(id)).await;
    }

    // app_review_script
    let script_run = fixture
        .start_process_run(
            &card,
            "merqi.app_review.app_review_script",
            json!({
                "brief": format!("Narrate the app review for {APP_ID} through {REVIEW_LENS}"),
                "target_duration_ms": 3000,
            }),
        )
        .await;
    fixture
        .execute_step(script_run, 1)
        .await
        .expect("the script row executes");
    let (status, script, error) = fixture.step_row(script_run, 1).await;
    assert_eq!(status, "succeeded", "script step: {error:?}");
    let script_shots = script["shots"].as_array().expect("script shots");
    assert!(
        !script_shots.is_empty(),
        "the script produced shots: {script}"
    );
    assert!(
        script["storyline"]
            .as_str()
            .is_some_and(|line| !line.is_empty()),
        "the script produced a storyline: {script}"
    );

    // app_review_record
    let record_run = fixture
        .start_process_run(
            &card,
            "merqi.app_review.app_review_record",
            json!({
                "html": format!("<p>App walkthrough for capture {capture_id} ({APP_ID}).</p>"),
                "duration_ms": 1000,
                "width": 1280,
                "height": 720,
                "part_id": "app-broll",
            }),
        )
        .await;
    fixture
        .execute_step(record_run, 1)
        .await
        .expect("the record row executes");
    let (status, recorded, error) = fixture.step_row(record_run, 1).await;
    assert_eq!(status, "succeeded", "record step: {error:?}");
    assert_eq!(recorded["kind"], "media.record_browser", "{recorded}");
    let record_job: Uuid = recorded["job_id"]
        .as_str()
        .expect("the recording job id")
        .parse()
        .expect("job uuid");
    let record_sha = "11".repeat(32);
    fixture
        .complete_job(record_job, "app-walkthrough.mp4", &record_sha, 2048)
        .await;

    // app_review_compile: the recorded walkthrough compiles into the review video.
    let compile_shots: Vec<Value> = script_shots
        .iter()
        .map(|shot| {
            let seconds = shot["duration_ms"].as_f64().unwrap_or(1000.0) / 1000.0;
            json!({"id": shot["id"].clone(), "seconds": seconds.clamp(0.1, 60.0)})
        })
        .collect();
    let compile_run = fixture
        .start_process_run(
            &card,
            "merqi.app_review.app_review_compile",
            json!({"shots": compile_shots, "name": "app-review.mp4"}),
        )
        .await;
    fixture
        .execute_step(compile_run, 1)
        .await
        .expect("the compile row executes");
    let (status, compiled, error) = fixture.step_row(compile_run, 1).await;
    assert_eq!(status, "succeeded", "compile step: {error:?}");
    assert_eq!(compiled["kind"], "media.compile_video", "{compiled}");
    let compile_job: Uuid = compiled["job_id"]
        .as_str()
        .expect("the compile job id")
        .parse()
        .expect("job uuid");
    let compile_sha = "12".repeat(32);
    fixture
        .complete_job(compile_job, "app-review.mp4", &compile_sha, 4096)
        .await;
    let (status, delivered) = fixture
        .invoke(
            "produce.deliver",
            json!({"documents": [compile_job], "title": "App review delivery"}),
        )
        .await;
    assert_eq!(status, 200, "produce.deliver: {delivered}");
    let entries = output(&delivered)["entries"]
        .as_array()
        .expect("delivery entries");
    assert!(
        entries
            .iter()
            .any(|entry| entry["content_type"] == "video/mp4" && entry["status"] == "active"),
        "the review video is stored as a deliverable: {delivered}"
    );

    // growth_bundle carries the typed snippet pack derived from the shared report path.
    let snippets = report["snippets"]
        .as_array()
        .unwrap_or_else(|| panic!("the report carries typed snippets: {report}"));
    assert!(!snippets.is_empty(), "the report derived typed snippets");
    let growth_run = fixture
        .start_process_run(
            &card,
            "merqi.app_review.growth_bundle",
            json!({
                "title": "App review growth bundle",
                "body": "# App review growth bundle\n\nTyped snippets citing their assessment rows.",
                "meta": report.clone(),
            }),
        )
        .await;
    fixture
        .execute_step(growth_run, 1)
        .await
        .expect("the growth_bundle row executes");
    let (status, pack, error) = fixture.step_row(growth_run, 1).await;
    assert_eq!(status, "succeeded", "growth bundle step: {error:?}");
    assert_eq!(pack["status"], "active", "{pack}");
    let pack_id: Uuid = pack["id"]
        .as_str()
        .expect("the growth bundle document id")
        .parse()
        .expect("document uuid");
    let (_, _, meta): (Uuid, String, Value) =
        sqlx::query_as("SELECT id, body, meta FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(fixture.seeded.tenant_id)
            .bind(pack_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("the stored growth bundle");
    assert_eq!(
        meta["snippets"], report["snippets"],
        "the growth bundle carries the typed snippets: {meta}"
    );
    let stored_snippets = meta["snippets"].as_array().expect("stored snippets");
    assert!(!stored_snippets.is_empty(), "{meta}");
    for snippet in stored_snippets {
        let kind = snippet["kind"].as_str().expect("a typed snippet kind");
        assert!(
            matches!(kind, "finding" | "recommendation" | "scorecard_bucket"),
            "a known snippet kind: {snippet}"
        );
        assert!(
            snippet["source_row"]
                .as_str()
                .is_some_and(|row| !row.is_empty()),
            "every snippet cites its assessment row: {snippet}"
        );
    }
}

// @verify=APP.P1.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn competitor_urls_fan_out() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let (_, document_id) = fixture.create_capture().await;

    let project = fixture.create_project("app_review").await;
    let run = start_blueprint_run(
        &fixture,
        "app_review",
        &project,
        json!({
            "capture": {
                "document_ids": [document_id],
                "routes": [],
                "app_identifier": APP_ID,
                "review_lens": REVIEW_LENS,
                "competitor_urls": [COMPETITOR_ONE, COMPETITOR_TWO],
            },
            "inspect": {
                "url": TARGET,
                "review_lens": REVIEW_LENS,
                "competitor_urls": [COMPETITOR_ONE, COMPETITOR_TWO],
            },
            "analyse": {
                "document_id": document_id,
                "url": TARGET,
                "rubric": "app",
                "brand": null,
                "claims": [],
                "intent": null,
                "include_llm": false,
                "auth_info": null,
                "review_lens": REVIEW_LENS,
                "competitor_urls": [COMPETITOR_ONE, COMPETITOR_TWO],
            },
            "report": {"document_id": document_id},
        }),
    )
    .await;
    let trace = drive_run(&fixture, run, "app_review").await;
    assert_trace(
        &trace,
        &[
            ("capture", "analyse.app"),
            ("inspect", "analyse.inspect"),
            ("analyse", "analyse.assess"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
        ],
        "app_review competitor fan-out",
    );

    let scraped = fixture.stub.scrape_urls();
    assert_eq!(
        scraped
            .iter()
            .filter(|url| url.as_str() == COMPETITOR_ONE)
            .count(),
        1,
        "competitor one is captured once: {scraped:?}"
    );
    assert_eq!(
        scraped
            .iter()
            .filter(|url| url.as_str() == COMPETITOR_TWO)
            .count(),
        1,
        "competitor two is captured once: {scraped:?}"
    );

    let (_, _, meta) = fixture.latest_document_row("App review findings").await;
    let findings = meta["findings"].as_array().expect("findings rows");
    for url in [COMPETITOR_ONE, COMPETITOR_TWO] {
        let captures = findings
            .iter()
            .filter(|f| f["check_id"] == "app-competitor-capture" && f["url"].as_str() == Some(url))
            .count();
        let assessments = findings
            .iter()
            .filter(|f| {
                f["check_id"] == "app-competitor-assessment" && f["url"].as_str() == Some(url)
            })
            .count();
        assert_eq!(captures, 1, "one capture recorded for {url}: {meta}");
        assert_eq!(assessments, 1, "one assessment recorded for {url}: {meta}");
    }
    assert_findings_cite_lens(findings, REVIEW_LENS);

    // Missing competitor URL: a blank/malformed entry is a typed refusal; an empty list is
    // recorded as no competitors.
    let (status, refused) = fixture
        .invoke(
            "analyse.app",
            json!({"document_ids": [document_id], "routes": [], "competitor_urls": [""]}),
        )
        .await;
    assert_eq!(status, 422, "blank competitor URL refused: {refused}");
    assert_eq!(
        refused["errors"][0]["field"], "competitor_urls",
        "{refused}"
    );
    assert_eq!(refused["errors"][0]["code"], "not_a_url", "{refused}");

    let (status, empty) = fixture
        .invoke(
            "analyse.app",
            json!({"document_ids": [document_id], "routes": [], "competitor_urls": []}),
        )
        .await;
    assert_eq!(status, 200, "empty competitor list accepted: {empty}");
    let empty_findings = output(&empty)["findings"].as_array().expect("findings");
    assert!(
        empty_findings.iter().all(|finding| {
            finding["check_id"] != "app-competitor-capture"
                && finding["check_id"] != "app-competitor-assessment"
        }),
        "an empty competitor list records no competitor rows: {empty}"
    );
}

// @verify=APP.P1.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn review_lens_reaches_the_assessment_prompt() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let (_, document_id) = fixture.create_capture().await;

    let (status, inspected) = fixture
        .invoke(
            "analyse.inspect",
            json!({"url": TARGET, "review_lens": REVIEW_LENS}),
        )
        .await;
    assert_eq!(status, 200, "analyse.inspect: {inspected}");
    let scrape = fixture
        .stub
        .scrape_requests()
        .into_iter()
        .find(|body| body["url"] == TARGET)
        .expect("the inspect request reached the scraper");
    assert_eq!(scrape["review_lens"], REVIEW_LENS, "{scrape}");

    let (status, assessed) = fixture
        .invoke(
            "analyse.assess",
            json!({
                "document_id": document_id,
                "url": TARGET,
                "rubric": "app",
                "include_llm": true,
                "review_lens": REVIEW_LENS,
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.assess: {assessed}");
    let report = output(&assessed);
    let findings = report["findings"].as_array().expect("findings");
    assert!(
        !findings.is_empty(),
        "the assessment produced rows: {assessed}"
    );
    assert_findings_cite_lens(findings, REVIEW_LENS);
    assert!(
        findings
            .iter()
            .any(|finding| finding["check_id"] == "llm-review-lens"),
        "the LLM assessment ran and returned its finding: {assessed}"
    );

    let chat = fixture
        .stub
        .chat_requests()
        .into_iter()
        .last()
        .expect("the model prompt was sent");
    let prompt = chat.to_string();
    assert!(
        prompt.contains(REVIEW_LENS),
        "the assessment prompt names the review lens: {chat}"
    );
}

// @verify=APP.P1.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn brief_lens_and_competitors_reach_capture_and_assessment() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let (_, document_id) = fixture.create_capture().await;

    let (status, inspected) = fixture
        .invoke(
            "analyse.inspect",
            json!({
                "url": TARGET,
                "review_lens": REVIEW_LENS,
                "competitor_urls": [COMPETITOR_ONE, COMPETITOR_TWO],
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.inspect: {inspected}");
    let scrape = fixture
        .stub
        .scrape_requests()
        .into_iter()
        .find(|body| body["url"] == TARGET)
        .expect("the inspect request reached the scraper");
    assert_eq!(scrape["review_lens"], REVIEW_LENS, "{scrape}");
    assert_eq!(
        scrape["competitor_urls"],
        json!([COMPETITOR_ONE, COMPETITOR_TWO]),
        "the inspect input names both competitor URLs: {scrape}"
    );

    let (status, assessed) = fixture
        .invoke(
            "analyse.assess",
            json!({
                "document_id": document_id,
                "url": TARGET,
                "rubric": "app",
                "include_llm": true,
                "review_lens": REVIEW_LENS,
                "competitor_urls": [COMPETITOR_ONE, COMPETITOR_TWO],
            }),
        )
        .await;
    assert_eq!(status, 200, "analyse.assess: {assessed}");
    let findings = output(&assessed)["findings"].as_array().expect("findings");
    assert_findings_cite_lens(findings, REVIEW_LENS);
    let chat = fixture
        .stub
        .chat_requests()
        .into_iter()
        .last()
        .expect("the model prompt was sent");
    let prompt = chat.to_string();
    assert!(
        prompt.contains(REVIEW_LENS)
            && prompt.contains(COMPETITOR_ONE)
            && prompt.contains(COMPETITOR_TWO),
        "the assessment input names the review lens and both competitor URLs: {chat}"
    );

    // Missing competitor URL: a blank entry is refused, an absent list is recorded as empty.
    let (status, refused) = fixture
        .invoke(
            "analyse.app",
            json!({
                "document_ids": [document_id],
                "routes": [],
                "review_lens": REVIEW_LENS,
                "competitor_urls": ["", COMPETITOR_ONE],
            }),
        )
        .await;
    assert_eq!(status, 422, "blank competitor URL refused: {refused}");
    assert_eq!(refused["errors"][0]["code"], "not_a_url", "{refused}");
    let (status, empty) = fixture
        .invoke(
            "analyse.app",
            json!({
                "document_ids": [document_id],
                "routes": [],
                "review_lens": REVIEW_LENS,
                "competitor_urls": [],
            }),
        )
        .await;
    assert_eq!(status, 200, "empty competitor list accepted: {empty}");
    assert_findings_cite_lens(
        output(&empty)["findings"].as_array().expect("findings"),
        REVIEW_LENS,
    );
}

// @verify=APP.P2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn api_only_path() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let (_, document_id) = fixture.create_capture().await;

    let project = fixture.create_project("app_review").await;
    let run = start_blueprint_run(
        &fixture,
        "app_review",
        &project,
        json!({
            "capture": {
                "document_ids": [document_id],
                "routes": [],
                "app_identifier": APP_ID,
                "review_lens": REVIEW_LENS,
            },
            "inspect": {"url": TARGET, "review_lens": REVIEW_LENS},
            "analyse": {
                "document_id": document_id,
                "url": TARGET,
                "rubric": "app",
                "brand": null,
                "claims": [],
                "intent": null,
                "include_llm": false,
                "auth_info": null,
                "review_lens": REVIEW_LENS,
                "competitor_urls": [],
            },
            "report": {"document_id": document_id},
        }),
    )
    .await;
    let trace = drive_run(&fixture, run, "app_review").await;
    assert_trace(
        &trace,
        &[
            ("capture", "analyse.app"),
            ("inspect", "analyse.inspect"),
            ("analyse", "analyse.assess"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
        ],
        "app_review API-only path",
    );

    // The only external call is the declared webscraper page read; no external app-inspection
    // service is configured or called, and no app-inspection action is registered.
    let paths: BTreeSet<String> = fixture
        .stub
        .requests()
        .into_iter()
        .map(|record| record.path)
        .collect();
    let expected_paths: BTreeSet<String> = ["/api/scrape/url".to_owned()].into_iter().collect();
    assert_eq!(
        paths, expected_paths,
        "no external inspection call is attempted: {paths:?}"
    );
    assert!(
        conveyor_actions::registry()
            .names()
            .iter()
            .all(|name| !name.contains("app_inspection") && !name.starts_with("app_inspect.")),
        "the deferred external app-inspection service is not registered"
    );

    let (_, _, meta) = fixture.latest_document_row("App review findings").await;
    let findings = meta["findings"].as_array().expect("findings");
    let categories: BTreeSet<String> = findings
        .iter()
        .filter_map(|finding| finding["category"].as_str().map(str::to_owned))
        .collect();
    for category in ["accessibility", "performance", "security"] {
        assert!(
            categories.contains(category),
            "the findings carry the deterministic {category} rows: {categories:?}"
        );
    }
    assert_findings_cite_lens(findings, REVIEW_LENS);
}

// @verify=APP.P2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn deferred_variant_is_named() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let project = fixture.create_project("app_review").await;

    let (status, refused) = fixture
        .invoke(
            "produce.run",
            json!({
                "blueprint": "app_review",
                "project_id": project,
                "phases": {
                    "capture": {
                        "document_ids": [],
                        "routes": [],
                        "inspection_variant": "app_inspection_service",
                    },
                },
            }),
        )
        .await;
    assert_eq!(
        status, 422,
        "deferred variant refused at run preparation: {refused}"
    );
    assert_eq!(
        refused["errors"][0]["code"], "app_inspection_deferred",
        "{refused}"
    );
    let refusal = refused.to_string();
    assert!(
        refusal.contains("DR-02"),
        "the refusal names DR-02: {refused}"
    );
    assert!(
        refusal.contains("API-only"),
        "the refusal names the API-only path as supported: {refused}"
    );

    let (status, direct) = fixture
        .invoke(
            "analyse.app",
            json!({
                "document_ids": [],
                "routes": [],
                "inspection_variant": "external_app_inspection",
            }),
        )
        .await;
    assert_eq!(
        status, 422,
        "the action refuses the deferred variant: {direct}"
    );
    assert_eq!(
        direct["errors"][0]["code"], "app_inspection_deferred",
        "{direct}"
    );
    assert!(direct.to_string().contains("DR-02"), "{direct}");
    assert!(direct.to_string().contains("API-only"), "{direct}");
}
