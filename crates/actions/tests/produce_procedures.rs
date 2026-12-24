//! #2114 — the produce stages run as database-resident procedures.
//!
//! The M1 produce family and the folded flow stage rows (`seed/content-stages.json`, FAB.P2.1) gain their
//! executable binding in `seed/content-produce-procedures.json`: each row's steps call the
//! registered action its conversion target names, and four composed procedures exercise them
//! through the one run engine (`processes.*` + `process_runs.start` + the `process.step`
//! executor). Nothing here is a second scheduler.
//!
//! The model-backed actions are answered by one stub, the judge by the harness's laya stub, and
//! the speech host by the same stub's `/api/tts/synthesize` route. Service URLs are process-global,
//! so every test in this binary holds [`SERIAL`].

use crate::support;

use std::sync::{Arc, Mutex};

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// One test at a time: the external service URLs are process-global.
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

/// The committed executable binding for the 118 produce-family and folded flow stage rows.
fn content() -> Value {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../seed/content-produce-procedures.json");
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {path}: {error}"))
}

/// One of the four composed procedures (`merqi.produce.authoring`, …).
fn composed_procedure(key: &str) -> Value {
    content()["procedures"]
        .as_array()
        .expect("procedures")
        .iter()
        .find(|row| row["key"] == key)
        .unwrap_or_else(|| panic!("procedure {key} is committed"))
        .clone()
}

// ── the stubs ───────────────────────────────────────────────────────────────────────────

/// The model host and speech host, one server: the compose actions post to
/// `/api/chat/completions` and `produce.speech` posts to `/api/tts/synthesize`.
#[derive(Clone)]
struct StubState {
    calls: Arc<Mutex<Vec<String>>>,
    /// Every request the stub answered: `(kind, body)`.
    requests: Arc<Mutex<Vec<(String, Value)>>>,
    /// The brief answer's content string.
    brief_answer: String,
}

struct Stub {
    base: String,
    state: StubState,
}

impl Stub {
    async fn start(brief_answer: &str) -> Stub {
        let state = StubState {
            calls: Arc::new(Mutex::new(Vec::new())),
            requests: Arc::new(Mutex::new(Vec::new())),
            brief_answer: brief_answer.to_owned(),
        };
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the produce stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            state,
        }
    }

    /// The stub was started; the fixture registers its canonical service rows separately.
    fn configure(&self) {}

    fn calls(&self) -> Vec<String> {
        self.state.calls.lock().expect("calls").clone()
    }

    fn request_for(&self, kind: &str) -> Value {
        self.state
            .requests
            .lock()
            .expect("requests")
            .iter()
            .find(|(label, _)| label == kind)
            .map(|(_, body)| body.clone())
            .unwrap_or_else(|| panic!("the stub answered no {kind} request"))
    }
}

async fn answer(
    axum::extract::State(state): axum::extract::State<StubState>,
    uri: axum::http::Uri,
    axum::Json(body): axum::Json<Value>,
) -> axum::Json<Value> {
    // A destination with no async-job surface: the /v1/jobs probe is not a destination call
    // and must not enter the call log (a host with no job surface answers 404; a 2xx without a
    // job id is the same fallback signal on a catch-all stub).
    if uri.path().starts_with("/v1/jobs") {
        return axum::Json(json!({"error": "not found"}));
    }
    if uri.path().ends_with("/api/tts/synthesize") {
        state.calls.lock().expect("calls").push("speech".to_owned());
        state
            .requests
            .lock()
            .expect("requests")
            .push(("speech".to_owned(), body));
        return axum::Json(json!({
            "audio_base64": "UklGRiQAAABXQVZFZm10IBAAAAABAAEAwF0AAIC7AAACABAAZGF0YQAAAAA=",
            "sample_rate": 24_000,
            "duration_sec": 0.0,
            "provider": "kokoro",
            "voice": "af_heart",
            "format": "wav",
            "speech_seconds": 0.0,
            "pause_seconds": 0.0,
        }));
    }

    let messages = body["messages"].as_array().cloned().unwrap_or_default();
    let system = messages
        .iter()
        .find(|message| message["role"] == "system")
        .and_then(|message| message["content"].as_str())
        .unwrap_or_default()
        .to_owned();

    let (kind, content) = if system.contains("production briefs") {
        ("brief", state.brief_answer.clone())
    } else if system.contains("shot lists") {
        let ids = ids_after(&system, "in this order: ", ". Each description");
        let shots: Vec<Value> = ids
            .iter()
            .map(|id| json!({"id": id, "description": format!("the stub's description of {id}")}))
            .collect();
        (
            "script",
            json!({"storyline": "the stub's through-line", "shots": shots}).to_string(),
        )
    } else if system.contains("storyboards") {
        let ids = ids_after(&system, "in this order: ", ". Each visual");
        let frames: Vec<Value> = ids
            .iter()
            .map(|id| {
                json!({
                    "id": id,
                    "visual": format!("the stub's visual for {id}"),
                    "on_screen_text": "",
                })
            })
            .collect();
        ("storyboard", json!({"frames": frames}).to_string())
    } else {
        panic!("the stub was asked something it does not answer: {system}");
    };

    state.calls.lock().expect("calls").push(kind.to_owned());
    state
        .requests
        .lock()
        .expect("requests")
        .push((kind.to_owned(), body));

    axum::Json(json!({
        "choices": [{
            "finish_reason": "stop",
            "message": {"role": "assistant", "content": content}
        }]
    }))
}

/// The ids the compose action asked the model to answer for, read out of its system prompt.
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

/// The brief answer the produce family's own harness established (`support::external_answer`).
const COMPLETE_BRIEF: &str = "{\"title\":\"the stub's title\",\"objective\":\"the stub's objective\",\
     \"audience\":\"the stub's audience\",\"key_messages\":[\"the stub's first point\",\
     \"the stub's second point\"],\"tone\":\"plain\",\"success_criteria\":[\"the stub's check\"]}";

// ── the fixture ────────────────────────────────────────────────────────────────────────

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

    /// Point the tenant's canonical `llm_medium` and `tts` rows at the test stub.
    async fn register_services(&self, base: &str) {
        support::register_service_endpoint(&self.pg, self.seeded.tenant, "llm_medium", base, None)
            .await;
        support::register_service_endpoint(&self.pg, self.seeded.tenant, "tts", base, None).await;
    }

    /// Seal one tenant secret the actions under test open.
    async fn seal(&self, name: &str, value: &[u8]) {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        conveyor_store::secret::create_secret_tx(
            &mut tx,
            self.seeded.tenant,
            name,
            value,
            "tenant",
        )
        .await
        .expect("seal the secret");
        tx.commit().await.expect("commit the secret");
    }

    /// Publish one SOP (a procedure version) and return its id.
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

    /// Create and publish the process a content row describes: every step names a published SOP
    /// carrying that step's own inspection, and the process is frozen at version 1.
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

    /// A project, its template board and one card: the work package a run executes on.
    async fn create_card(&self) -> String {
        let (status, created) = self
            .invoke(
                "projects.create",
                json!({
                    "title": format!("Produce procedure {}", Uuid::now_v7().simple()),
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

    /// One step attempt's recorded `(status, output, error)`.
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

    /// One completed media probe job whose runner attempt reported `duration_s`.
    async fn seed_probe_job(&self, duration_s: f64) -> Uuid {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        let job_id: Uuid = sqlx::query_scalar(
            "INSERT INTO job (tenant_id, kind, dedupe_key, status, payload)
             VALUES ($1, 'media.probe_video', 'm5a-qc-fixture', 'succeeded', '{}'::jsonb)
             RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the probe job");
        let result = json!({
            "duration_seconds": duration_s,
            "size_bytes": 1234,
            "format_name": "mov,mp4,m4a,3gp,3g2,mj2",
            "streams": [
                {"codec_type": "video", "codec_name": "h264", "width": 1920, "height": 1080},
                {"codec_type": "audio", "codec_name": "aac"}
            ]
        });
        sqlx::query(
            "INSERT INTO runner_run
                 (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status, result)
             VALUES ($1, $2, 1, 'm5a-test', 'parity', 'm5a-qc', '{}'::jsonb, 'reported', $3)",
        )
        .bind(self.seeded.tenant_id)
        .bind(job_id)
        .bind(&result)
        .execute(&mut *tx)
        .await
        .expect("insert the probe attempt");
        tx.commit().await.expect("commit the probe job");
        job_id
    }

    /// One active document a delivery manifest can name.
    async fn seed_document(&self) -> Uuid {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO document (tenant_id, kind, title, status, meta)
             VALUES ($1, 'document', 'M5A delivery source', 'active',
                     '{\"content_type\":\"video/mp4\",\"size_bytes\":42}'::jsonb)
             RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the delivery document");
        tx.commit().await.expect("commit the delivery document");
        id
    }

    /// One document that exists but is no longer active: a manifest over it overstates the
    /// delivery, so `produce.deliver` refuses it.
    async fn seed_inactive_document(&self) -> Uuid {
        let mut tx = begin_scoped(&self.pg.runtime, self.seeded.tenant)
            .await
            .expect("scoped tx");
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO document (tenant_id, kind, title, status, meta)
             VALUES ($1, 'document', 'M5A retired source', 'deleted', '{}'::jsonb)
             RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the inactive document");
        tx.commit().await.expect("commit the inactive document");
        id
    }

    /// How many `export` documents this tenant holds.
    async fn export_count(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1 AND kind = 'export'")
            .bind(self.seeded.tenant_id)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("the export count")
    }
}

// ── P1.1 — the authoring chain runs and preserves identity and budget ───────────────────

/// @verify=P6.1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_authoring_procedure_runs_brief_script_storyboard() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let stub = Stub::start(COMPLETE_BRIEF).await;
    stub.configure();
    fixture.register_services(&stub.base).await;
    fixture
        .publish_process(&composed_procedure("merqi.produce.authoring"))
        .await;
    let card = fixture.create_card().await;
    let run = fixture
        .start_run(
            &card,
            "merqi.produce.authoring",
            json!({"topic": "a stable shot pipeline", "target_duration_ms": 3000}),
        )
        .await;

    for position in 1..=3 {
        fixture
            .execute(run, position)
            .await
            .unwrap_or_else(|failure| panic!("step {position}: {failure}"));
    }

    assert_eq!(
        stub.calls(),
        vec!["brief", "script", "storyboard"],
        "each compose action is invoked once, in order"
    );

    let (status, script, error) = fixture.step_row(run, 2).await;
    assert_eq!(status, "succeeded", "{error:?}");
    let (status, storyboard, error) = fixture.step_row(run, 3).await;
    assert_eq!(status, "succeeded", "{error:?}");

    let script_shots = script["shots"].as_array().expect("script shots");
    let frames = storyboard["frames"].as_array().expect("storyboard frames");
    assert_eq!(script_shots.len(), 3, "a 3000 ms target is three shots");
    assert_eq!(frames.len(), script_shots.len(), "one frame per shot");
    for (index, frame) in frames.iter().enumerate() {
        assert_eq!(
            frame["id"], script_shots[index]["id"],
            "frame {index} carries the script's shot id"
        );
        assert_eq!(
            frame["duration_ms"], script_shots[index]["duration_ms"],
            "frame {index} carries the shot's duration"
        );
    }
    assert_eq!(
        script["target_duration_ms"],
        json!(3000),
        "the duration budget is preserved end to end"
    );

    assert_eq!(fixture.run_status(run).await, "succeeded");
    // The run's terminal output is the storyboard step's output: the frames the run produced.
    assert_eq!(
        storyboard["frames"].as_array().expect("frames").len(),
        3,
        "the terminal output names the storyboard the run produced"
    );
}

// ── P2.2 — a QC fail verdict fails the step and the run, and missing evidence is a finding ─

/// @verify=P6.2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_qc_fail_verdict_fails_the_run() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture
        .seal("decision_model.token", b"test-laya-token")
        .await;
    let laya = support::LayaStub::start(json!({
        "answers": {"accept": {"choice": "reject", "reason": "the rendered media is below the floor"}}
    }))
    .await;
    support::register_service_endpoint(
        &fixture.pg,
        fixture.seeded.tenant,
        "decision_model",
        &laya.base,
        None,
    )
    .await;

    fixture
        .publish_process(&composed_procedure("merqi.produce.final_critique_gate"))
        .await;
    let conversation = fixture.create_card().await;
    let document = fixture.seed_document().await;

    // ── a job whose reported duration is below the caller's minimum ───────────────────────
    let short = fixture.seed_probe_job(12.5).await;
    let run = fixture
        .start_run(
            &conversation,
            "merqi.produce.final_critique_gate",
            json!({
                "jobs": [short],
                "requirements": {"min_duration_s": 20.0},
                "documents": [document],
                "title": "M5A QC gate",
            }),
        )
        .await;
    fixture
        .execute(run, 1)
        .await
        .expect("the QC step records its outcome");

    let (status, qc, error) = fixture.step_row(run, 1).await;
    assert_eq!(
        status, "failed",
        "the rejected verdict fails the step: {error:?}"
    );
    assert_eq!(qc["verdict"], "fail", "{qc}");
    assert_eq!(
        qc["findings"][0]["code"], "duration_below_min",
        "the finding names the duration floor: {qc}"
    );
    assert_eq!(fixture.run_status(run).await, "failed");
    let (status, _, _) = fixture.step_row(run, 2).await;
    assert_eq!(status, "skipped", "the delivery step is not reached");

    // ── a job id with no completed attempt: a finding, never a retried 5xx ───────────────
    let missing = Uuid::now_v7();
    let second = fixture
        .start_run(
            &conversation,
            "merqi.produce.final_critique_gate",
            json!({"jobs": [missing], "requirements": {}, "documents": [document]}),
        )
        .await;
    fixture
        .execute(second, 1)
        .await
        .expect("a missing evidence row is a recorded outcome, not a transport failure");
    let (status, qc, error) = fixture.step_row(second, 1).await;
    assert_eq!(status, "failed", "{error:?}");
    assert_eq!(qc["verdict"], "fail", "{qc}");
    assert_eq!(
        qc["findings"][0]["code"], "evidence_unavailable",
        "missing evidence is a finding: {qc}"
    );
    assert_eq!(fixture.run_status(second).await, "failed");
}

// ── P4.1 — the growth bundle stores its snippet document ──────────────────────────────

/// @verify=P6.4.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_growth_bundle_stage_stores_its_snippet_document() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let stub = Stub::start(COMPLETE_BRIEF).await;
    stub.configure();
    fixture.register_services(&stub.base).await;
    fixture
        .publish_process(&composed_procedure("merqi.produce.growth_bundle"))
        .await;
    let card = fixture.create_card().await;
    let run = fixture
        .start_run(
            &card,
            "merqi.produce.growth_bundle",
            json!({
                "analysis_title": "Analysis",
                "analysis_body": "# Analysis\n\nThe page scores 82 on the content rubric.",
                "brief": "a snippet brief for the run",
                "target_duration_ms": 3000,
                "title": "Growth snippets",
            }),
        )
        .await;

    for position in 1..=3 {
        fixture
            .execute(run, position)
            .await
            .unwrap_or_else(|failure| panic!("step {position}: {failure}"));
    }

    let (status, pack, error) = fixture.step_row(run, 3).await;
    assert_eq!(status, "succeeded", "{error:?}");
    assert_eq!(
        pack["status"], "active",
        "the pack is one active document: {pack}"
    );
    assert_eq!(pack["category"], "evidence", "{pack}");
    assert_eq!(
        pack["meta"]["analysis"]["status"], "active",
        "the pack carries the analysis output: {pack}"
    );
    assert_eq!(
        pack["meta"]["script"]["shots"]
            .as_array()
            .expect("script shots in the pack")
            .len(),
        3,
        "the pack carries the script output: {pack}"
    );
    let pack_id = text(&pack, "id");

    // P6.3.2: a document that is not in the tenant, or is no longer active, refuses the
    // manifest; no export row is written.
    let (status, refusal) = fixture
        .invoke("produce.deliver", json!({"documents": [Uuid::now_v7()]}))
        .await;
    assert_eq!(status, 422, "{refusal}");
    assert_eq!(refusal["errors"][0]["code"], "not_found", "{refusal}");
    let inactive = fixture.seed_inactive_document().await;
    let (status, refusal) = fixture
        .invoke("produce.deliver", json!({"documents": [inactive]}))
        .await;
    assert_eq!(status, 422, "{refusal}");
    assert_eq!(refusal["errors"][0]["code"], "not_active", "{refusal}");
    assert_eq!(
        fixture.export_count().await,
        0,
        "a refused manifest writes no document"
    );

    // produce.deliver accepts the pack as a manifest entry.
    let (status, delivery) = fixture
        .invoke(
            "produce.deliver",
            json!({"documents": [pack_id], "title": "Growth bundle delivery"}),
        )
        .await;
    assert_eq!(status, 200, "{delivery}");
    assert_eq!(
        output(&delivery)["entries"][0]["document_id"],
        pack_id,
        "the manifest names the snippet document: {delivery}"
    );
    assert_eq!(fixture.run_status(run).await, "succeeded");
}

// ── P4.2 — the narrative row calls produce.speech under the run ───────────────────────

/// @verify=P6.4.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_narrative_row_calls_produce_speech() {
    let _serial = SERIAL.lock().await;

    // The row is the fabric procedures unit's (#2105), not one authored here.
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../seed/content-predecessors.json");
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    let predecessors: Value = serde_json::from_str(&raw).expect("predecessors parse");
    assert!(
        predecessors["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .any(|row| row["id"] == "predecessor.narrative"),
        "the narrative row is the fabric unit's"
    );

    let fixture = Fixture::new().await;
    fixture.seal("licence.token", b"test-licence-token").await;
    let stub = Stub::start(COMPLETE_BRIEF).await;
    stub.configure();
    fixture.register_services(&stub.base).await;
    fixture
        .publish_process(&composed_procedure("merqi.process.narrative"))
        .await;
    let card = fixture.create_card().await;
    let run = fixture
        .start_run(
            &card,
            "merqi.process.narrative",
            json!({
                "brief": "a narration brief for the run",
                "target_duration_ms": 3000,
                "voice": "af_heart",
                "speed": 1.0,
                "voice_acting": "warm, measured",
                "lexicon": [],
                "pacing": "measured",
                "tone": "warm",
                "language": "en",
                "opt_in": true,
                // produce.speech is an external model-host call: the engine refuses a spend
                // action before it runs unless the run declares its cost budget.
                "limits": {"cost_budget_usd": 5.0},
            }),
        )
        .await;

    for position in 1..=2 {
        fixture
            .execute(run, position)
            .await
            .unwrap_or_else(|failure| panic!("step {position}: {failure}"));
    }

    let (status, script, error) = fixture.step_row(run, 1).await;
    assert_eq!(
        status,
        "succeeded",
        "the narrative row's script step: {error:?} (calls: {:?})",
        stub.calls()
    );
    let (status, speech, error) = fixture.step_row(run, 2).await;
    assert_eq!(
        status,
        "succeeded",
        "the narrative row's speech step: {error:?} (calls: {:?})",
        stub.calls()
    );
    assert_eq!(stub.calls(), vec!["script", "speech"]);
    assert_eq!(
        speech["document"]["status"], "active",
        "the produced audio is the step's artefact: {speech}"
    );
    let sent = stub.request_for("speech");
    assert_eq!(
        sent["text"], script["storyline"],
        "produce.speech is invoked with the script's lines: {sent}"
    );
    assert_eq!(fixture.run_status(run).await, "succeeded");
}

// ── P5.2 — every production family reaches an authoring procedure ─────────────────────

/// @verify=P6.5.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_production_family_reaches_an_authoring_procedure() {
    let document = content();
    let names = conveyor_actions::registry().names();
    let served: std::collections::BTreeSet<&str> = names.iter().copied().collect();

    // All 118 stage rows exist once and name a registered action, and each has executable steps.
    // The original M1 produce family is 24 rows; the folded units add #2481's seven, #2478's 28,
    // #2479's nine, #2483's one, #2482's eighteen, #2480's eleven and #2477's eighteen rows, and
    // the demo-film integration adds the demo_film stage and the demo-package assembly process.
    let stages = document["stages"].as_array().expect("stages");
    assert_eq!(
        stages.len(),
        118,
        "the M1 produce family plus the #2481, #2478, #2479, #2483, #2482, #2480 and #2477 stage rows plus the demo-film stage and demo-package process binding is 118 rows"
    );
    let mut ids = std::collections::BTreeSet::new();
    for stage in stages {
        let id = text(stage, "id");
        assert!(ids.insert(id.clone()), "{id} is listed once");
        let action = text(stage, "action");
        assert!(
            served.contains(action.as_str()),
            "{id} names {action}, which the registry does not serve"
        );
        let steps = stage["steps"].as_array().expect("steps");
        assert!(!steps.is_empty(), "{id} has no executable step");
        for step in steps {
            let step_action = text(step, "action");
            assert!(
                served.contains(step_action.as_str()),
                "{id} step names {step_action}, which the registry does not serve"
            );
        }
    }

    // The eight production blueprints with an authoring phase resolve to a procedure that binds
    // the phase's action; none answers "unmapped".
    let loaded = conveyor_produce::manifest::load_all(&names).expect("the blueprints load");
    assert!(loaded.unresolved.is_empty(), "{:?}", loaded.unresolved);
    let procedures = document["procedures"].as_array().expect("procedures");
    let families = document["families"].as_array().expect("families");
    assert_eq!(families.len(), 8, "the eight production families");
    for family in families {
        let blueprint_key = text(family, "blueprint");
        let procedure_key = text(family, "procedure");
        let procedure = procedures
            .iter()
            .find(|row| row["key"] == procedure_key.as_str())
            .unwrap_or_else(|| panic!("{blueprint_key}: {procedure_key} is unmapped"));
        let bound: std::collections::BTreeSet<String> = procedure["steps"]
            .as_array()
            .expect("steps")
            .iter()
            .map(|step| step["action"].as_str().expect("a step action").to_owned())
            .collect();
        // showcase refactors onto demo_video (M1 PR-P14), exactly as the catalogue rows do.
        let blueprint_name = if blueprint_key == "showcase" {
            "demo_video"
        } else {
            blueprint_key.as_str()
        };
        let blueprint = loaded
            .blueprints
            .iter()
            .find(|blueprint| blueprint.key == blueprint_name)
            .unwrap_or_else(|| panic!("{blueprint_key}: no committed blueprint"));
        for phase_name in family["authoring_phases"].as_array().expect("phases") {
            let phase_name = phase_name.as_str().expect("phase id");
            let phase = blueprint
                .phases
                .iter()
                .find(|phase| phase.id == phase_name)
                .unwrap_or_else(|| panic!("{blueprint_key}: no committed phase {phase_name}"));
            let action = phase.action.as_str();
            assert!(
                matches!(
                    action,
                    "produce.brief" | "produce.script" | "produce.storyboard"
                ),
                "{blueprint_key}/{phase_name}: {action} is not an authoring action"
            );
            assert!(
                bound.contains(action),
                "{blueprint_key}/{phase_name}: {action} is not bound by {procedure_key}"
            );
        }
    }

    // Every one of the 118 rows is storable as a published process through the existing API: the
    // content is the seed, the database rows are what the run engine executes.
    let fixture = Fixture::new().await;
    for stage in stages {
        fixture
            .publish_process(&json!({
                "key": stage["key"],
                "title": stage["title"],
                "description": stage["description"],
                "steps": stage["steps"],
            }))
            .await;
    }
    let published: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process WHERE tenant_id = $1 AND status = 'published'",
    )
    .bind(fixture.seeded.tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("the published procedure count");
    assert_eq!(
        published, 118,
        "every stage row is one published database-resident procedure"
    );
}
