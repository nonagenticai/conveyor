//! #2114 — the authoring procedure's brief step fails with `produce.brief`'s typed 422.
//!
//! An incomplete model answer is the caller's refusal (422 `action-invalid-input`), not a 5xx: the
//! engine leaves the step permanently failed and buys no second completion for the same attempt.

use crate::support;

use std::sync::{Arc, Mutex};

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// One test at a time: the inference URL is process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

/// The authoring chain committed in `seed/content-produce-procedures.json`.
fn authoring_procedure() -> Value {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../seed/content-produce-procedures.json");
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    let document: Value = serde_json::from_str(&raw).expect("content parses");
    document["procedures"]
        .as_array()
        .expect("procedures")
        .iter()
        .find(|row| row["key"] == "merqi.produce.authoring")
        .expect("the authoring procedure is committed")
        .clone()
}

struct Stub {
    base: String,
    calls: Arc<Mutex<Vec<String>>>,
}

impl Stub {
    /// Start a model host that answers every ask with the incomplete brief.
    async fn start() -> Stub {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let state = calls.clone();
        let app = axum::Router::new().fallback(axum::routing::any(
            move |axum::Json(body): axum::Json<Value>| {
                let state = state.clone();
                async move {
                    state.lock().expect("calls").push("model".to_owned());
                    let content = "{\"title\":\"the stub's title\",\
                                       \"audience\":\"the stub's audience\",\
                                       \"key_messages\":[\"the stub's first point\",\
                                       \"the stub's second point\"],\"tone\":\"plain\",\
                                       \"success_criteria\":[\"the stub's check\"]}";
                    let _ = body;
                    axum::Json(json!({
                        "choices": [{
                            "finish_reason": "stop",
                            "message": {"role": "assistant", "content": content}
                        }]
                    }))
                }
            },
        ));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the model stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            calls,
        }
    }

    fn calls(&self) -> usize {
        self.calls.lock().expect("calls").len()
    }
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        conveyor_store::seed::catalogue(&pg.owner)
            .await
            .expect("the catalogue seed");
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, TOKEN, input, None, None, None)
            .await
    }

    async fn publish_sop(&self, key: &str, step: &Value) -> String {
        let (status, body) = self
            .invoke(
                "procedures.create",
                json!({
                    "key": key,
                    "title": key,
                    "definition_of_ready": {},
                    "definition_of_done": {},
                    "acceptance_criteria": step["acceptance_criteria"],
                    "inspection": step["inspection"],
                    "outputs": step["outputs"],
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
                .publish_sop(&format!("{key}.sop{}", index + 1), step)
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
                    "title": format!("Produce authoring {}", Uuid::now_v7().simple()),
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

    async fn start_run(&self, card: &str, process_key: &str, inputs: Value) -> Uuid {
        let (status, body) = self
            .invoke(
                "process_runs.start",
                json!({"card_id": card, "process_key": process_key, "inputs": inputs}),
            )
            .await;
        assert_eq!(status, 201, "process_runs.start {process_key}: {body}");
        text(output(&body), "id").parse().expect("run id")
    }

    async fn execute(&self, run: Uuid, position: i32) -> Result<(), String> {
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

    async fn run_status(&self, run: Uuid) -> String {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        let status: String =
            sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
                .bind(self.seeded.tenant_id)
                .bind(run)
                .fetch_one(&mut *tx)
                .await
                .expect("run row");
        tx.commit().await.expect("commit");
        status
    }
}

/// @verify=P6.1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_brief_field_is_a_typed_422() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let stub = Stub::start().await;
    support::register_service_endpoint(
        &fixture.pg,
        fixture.seeded.tenant,
        "llm_medium",
        &stub.base,
        None,
    )
    .await;
    fixture.publish_process(&authoring_procedure()).await;
    let card = fixture.create_card().await;
    let run = fixture
        .start_run(
            &card,
            "merqi.produce.authoring",
            json!({"topic": "a stable shot pipeline", "target_duration_ms": 3000}),
        )
        .await;

    // The brief step records its refusal and the run stops there.
    fixture
        .execute(run, 1)
        .await
        .expect("the refusal is a recorded step outcome, not a transport failure");

    let (status, _, error) = fixture.step_row(run, 1).await;
    assert_eq!(status, "failed");
    let error = error.expect("a failed step names its error");
    assert!(
        error.contains("action-invalid-input"),
        "produce.brief's 422 code is recorded on the step: {error}"
    );
    assert_eq!(fixture.run_status(run).await, "failed");
    let (status, _, _) = fixture.step_row(run, 2).await;
    assert_eq!(
        status, "skipped",
        "the script and storyboard steps are not reached"
    );
    assert_eq!(
        stub.calls(),
        1,
        "no second completion is bought for the same step attempt"
    );
}
