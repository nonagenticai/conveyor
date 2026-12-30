//! T16 — SOP / process-document ingestion, the publication gate, the PDDL run and the source gate.
//!
//! Every scenario runs against real Postgres 18 through the public HTTP action surface; the model
//! and the `strata_ingest` handoff are the repo's stub seam. Nothing here is a mock of the engine:
//! the actions, the transaction, the gates and the executor are the production code.

use crate::support;

use std::sync::Arc;
use std::time::Duration;

use conveyor_actions::procedure::ingest::{
    AUTHORING_PROCESS_KEY, IngestJobError, IngestJobIn, IngestOut, run_ingest_job,
};
use serde_json::{Value, json};
use tokio::sync::Mutex;

const TOKEN: &str = "dev:alice";
const REVIEWER: &str = "dev:reviewer";

/// The inference and strata destinations are process-global; every test that binds one holds this
/// lock for the whole scenario so a concurrent test cannot overwrite its stub.
static ENV_LOCK: Mutex<()> = Mutex::const_new(());

async fn fixture() -> (support::Pg, support::Seeded, support::Running) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    support::publish_authoring_process(&running).await;
    (pg, seeded, running)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn field<'a>(body: &'a Value, name: &str) -> &'a str {
    output(body)[name]
        .as_str()
        .unwrap_or_else(|| panic!("{name} is absent from {body}"))
}

/// The authoring run `procedures.ingest_sop` started.
fn run_id_of(body: &Value) -> uuid::Uuid {
    uuid::Uuid::parse_str(field(body, "run_id")).expect("the authoring run id")
}

/// Run one intake's conversion the way its computed step does, without the step plumbing: load the
/// job the run recorded and run `run_ingest_job` in its own tenant-scoped transaction.
///
/// Used by the conversion-content tests; the run-row acceptance itself is
/// `an_intake_is_a_run_of_the_published_authoring_process`, which drives the real step.
async fn run_conversion(
    pg: &support::Pg,
    tenant: conveyor_store::TenantId,
    run_id: uuid::Uuid,
) -> Result<IngestOut, IngestJobError> {
    let inputs: Value =
        sqlx::query_scalar("SELECT inputs FROM run WHERE id = $1 AND tenant_id = $2")
            .bind(run_id)
            .bind(tenant.as_uuid())
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the authoring run's inputs");
    let input: IngestJobIn = serde_json::from_value(
        inputs
            .get("job")
            .cloned()
            .expect("the run records its job payload"),
    )
    .expect("the run's job is an IngestJobIn");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("a tenant-scoped conversion");
    match run_ingest_job(&mut tx, tenant, input).await {
        Ok(out) => {
            tx.commit().await.expect("commit the conversion");
            Ok(out)
        }
        Err(error) => {
            tx.rollback()
                .await
                .expect("roll back the failed conversion");
            Err(error)
        }
    }
}

/// Drive the intake's one computed step the way the `process.step` job does.
async fn run_the_step(
    pg: &support::Pg,
    tenant: conveyor_store::TenantId,
    run_id: uuid::Uuid,
) -> Result<(), conveyor_actions::process::step::StepFailure> {
    conveyor_actions::process::step::execute_step(&pg.owner, tenant, "conveyor", run_id, 1, 1).await
}

/// The inference stub: answers `POST /api/chat/completions` with the draft this test sets.
async fn stub_inference() -> (String, Arc<Mutex<String>>) {
    let draft: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let state = draft.clone();
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move || {
            let state = state.clone();
            async move {
                let content = state.lock().await.clone();
                axum::Json(json!({
                    "id": "chatcmpl-t16",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": content},
                        "finish_reason": "stop"
                    }],
                    "usage": {"total_tokens": 9}
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the inference stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, draft)
}

/// The converter with the router down: every call answers HTTP 500, the failure the job must
/// classify as retryable.
async fn stub_inference_failing() -> String {
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(|| async {
            (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                axum::Json(json!({"error": "the converter is down"})),
            )
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the failing inference stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

/// One step of a model draft.
fn step(action: &str, text: &str, pre: &[&str], add: &[&str], delete: &[&str]) -> Value {
    json!({
        "action": action,
        "action_text": text,
        "preconditions": pre,
        "effects": {"add": add, "delete": delete},
    })
}

/// The whole draft document, as the model's `content` string.
fn draft(steps: Vec<Value>, requested_tools: &[&str]) -> String {
    json!({
        "domain": "(define (domain receiving) (:requirements :strips :typing))",
        "init": [],
        "steps": steps,
        "capability": {"code": "receiving", "label": "Receiving", "description": ""},
        "agent": {"key": "receiving_agent", "model_ref": ""},
        "job": {"job_key": "receiving_job", "title": "Receiving job", "family": "operations"},
        "requested_tools": requested_tools,
    })
    .to_string()
}

/// A two-step draft whose second step needs the first step's effect.
fn receiving_draft() -> String {
    draft(
        vec![
            step(
                "procedures.list",
                "verify_stock",
                &[],
                &["stock_verified"],
                &[],
            ),
            step(
                "processes.list",
                "put_away",
                &["stock_verified"],
                &["stored"],
                &["dock_free"],
            ),
        ],
        &[],
    )
}

fn sop_input(process_key: &str, source_key: &str) -> Value {
    let source = std::fs::read_to_string("tests/fixtures/t16/sop.txt").expect("the SOP fixture");
    json!({
        "title": "Synthetic receiving SOP",
        "process_key": process_key,
        "source_key": source_key,
        "source": {"kind": "text", "media_type": "text/plain", "text": source},
    })
}

fn b64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// The asset's `(kind, status, meta)`.
async fn asset_row(pg: &support::Pg, id: &str) -> (String, String, Value) {
    sqlx::query_as::<_, (String, String, Value)>(
        "SELECT kind, status, meta FROM governed_asset WHERE id = $1",
    )
    .bind(uuid::Uuid::parse_str(id).expect("asset id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the asset row")
}

/// A process row's `(status, source_asset_id, knowledge_pack_ref, approval_id)`.
async fn process_row(
    pg: &support::Pg,
    id: &str,
) -> (String, Option<uuid::Uuid>, String, Option<uuid::Uuid>) {
    sqlx::query_as(
        "SELECT status, source_asset_id, knowledge_pack_ref, approval_id FROM process WHERE id = $1",
    )
    .bind(uuid::Uuid::parse_str(id).expect("process id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the process row")
}

/// One step of the stored draft: `(kind, action_text, pddl_preconditions, pddl_effects)`.
#[allow(clippy::type_complexity)]
async fn step_rows(
    pg: &support::Pg,
    process_id: &str,
) -> Vec<(String, Option<String>, Value, Value)> {
    sqlx::query_as(
        "SELECT kind, action_text, pddl_preconditions, pddl_effects FROM process_step \
          WHERE process_id = $1 ORDER BY position",
    )
    .bind(uuid::Uuid::parse_str(process_id).expect("process id"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("the step rows")
}

async fn review_source(running: &support::Running, asset_id: &str) -> (u16, Value) {
    running
        .invoke(
            "procedures.review_source",
            REVIEWER,
            json!({"asset_id": asset_id, "decision": "approve", "note": "reviewed by a person"}),
            None,
            None,
            None,
        )
        .await
}

/// Request and decide one publication gate the way a tenant does: alice asks, the reviewer decides.
async fn gate_for(running: &support::Running, gate: &str, target: &str) -> uuid::Uuid {
    let (status, requested) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "gate": gate,
                "kind": "publication",
                "target": target,
                "description": "Release the derived procedure",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{requested}");
    let approval_id = field(&requested, "id").to_owned();
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");
    uuid::Uuid::parse_str(&approval_id).expect("approval id")
}

/// The executable's gate.
async fn publish_gate(running: &support::Running, process_id: &str) -> uuid::Uuid {
    gate_for(running, "processes.publish", process_id).await
}

/// Publish the derived SOP judge behind its own gate (T16: a converted SOP is an SOP-derived
/// artefact, so it passes the same human gate before the executable's steps can name it).
async fn publish_judge(running: &support::Running, procedure_id: &str) {
    let approval = gate_for(running, "procedures.publish", procedure_id).await;
    let (status, body) = running
        .invoke_approved(
            "procedures.publish",
            TOKEN,
            json!({"procedure_id": procedure_id}),
            None,
            approval,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

// ── P1 — ingestion ───────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pdf_sop_becomes_a_pddl_procedure_draft() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (base, draft_content) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    // The real fixture path: a PDF carried as base64, exactly what a browser upload sends. The
    // bytes are a minimal synthetic PDF — the content is the model's to read, and the stub
    // answers the draft, so the fixture's job is to be a well-formed upload of the declared type.
    let pdf: &[u8] = b"%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Count 0/Kids []>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n";
    draft_content.lock().await.clone_from(&receiving_draft());

    let (status, body) = running
        .invoke(
            "procedures.ingest_sop",
            TOKEN,
            json!({
                "title": "Synthetic receiving SOP",
                "process_key": "receiving",
                "source_key": "receiving-sop-pdf",
                "source": {
                    "kind": "pdf",
                    "media_type": "application/pdf",
                    "filename": "receiving.pdf",
                    "content_base64": b64(pdf),
                },
            }),
            None,
            None,
            None,
        )
        .await;
    // The action records the source and queues the conversion; nothing is converted yet.
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "queued", "{body}");
    let asset_id = field(&body, "source_asset_id").to_owned();
    // The worker's half: the queued job converts the recorded source into the draft set.
    let ingest = run_conversion(&pg, seeded.tenant, run_id_of(&body))
        .await
        .expect("the queued conversion");
    let process_id = ingest
        .process_id
        .expect("the prose conversion derives a process")
        .to_string();
    let procedure_id = ingest.procedure_id.to_string();
    assert_eq!(ingest.steps, 2);
    assert_eq!(ingest.converter_version, "prose@1");

    // The source is untrusted and unreviewed.
    let (kind, status_of_source, meta) = asset_row(&pg, &asset_id).await;
    assert_eq!(kind, "sop_source");
    assert_eq!(status_of_source, "draft");
    assert_eq!(meta["converter_version"], "prose@1");
    assert_eq!(meta["media_type"], "application/pdf");
    assert!(
        meta["sha256"].as_str().is_some_and(|hash| hash.len() == 64),
        "{meta}"
    );

    // The draft is a draft: neither row is published.
    assert_eq!(process_row(&pg, &process_id).await.0, "draft");
    let procedure_status: String = sqlx::query_scalar("SELECT status FROM procedure WHERE id = $1")
        .bind(uuid::Uuid::parse_str(&procedure_id).expect("procedure id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the procedure row");
    assert_eq!(procedure_status, "draft");

    // The steps are PDDL: action text plus ground-literal preconditions and effects.
    let steps = step_rows(&pg, &process_id).await;
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[0].1.as_deref(), Some("verify_stock"));
    assert_eq!(steps[0].2, json!([]));
    assert_eq!(steps[0].3, json!({"add": ["stock_verified"], "delete": []}));
    assert_eq!(steps[1].1.as_deref(), Some("put_away"));
    assert_eq!(steps[1].2, json!(["stock_verified"]));
    assert_eq!(
        steps[1].3,
        json!({"add": ["stored"], "delete": ["dock_free"]})
    );

    // P1 (the Procedures destination): the READ VIEW carries the derivation facts, not only
    // the table — source, converter, pack and each step's action text and PDDL.
    let (status, view) = running
        .invoke(
            "processes.get",
            TOKEN,
            json!({"process_id": process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let out = output(&view);
    assert_eq!(out["source_asset_id"], asset_id.as_str(), "{view}");
    assert_eq!(out["converter_version"], "prose@1", "{view}");
    assert_eq!(out["knowledge_pack_ref"], "", "{view}");
    assert!(out["approval_id"].is_null(), "{view}");
    let view_steps = out["steps"].as_array().expect("the steps array");
    assert_eq!(view_steps.len(), 2, "{view}");
    assert_eq!(view_steps[0]["action_text"], "verify_stock", "{view}");
    assert_eq!(view_steps[0]["pddl_preconditions"], json!([]), "{view}");
    assert_eq!(
        view_steps[0]["pddl_effects"],
        json!({"add": ["stock_verified"], "delete": []}),
        "{view}"
    );
    assert_eq!(
        view_steps[1]["pddl_preconditions"],
        json!(["stock_verified"]),
        "{view}"
    );
    assert_eq!(view_steps[1]["action_text"], "put_away", "{view}");
}

/// The recoverable split: the source is recorded BEFORE the conversion, so a converter failure
/// leaves the source row and a retryable job, and the retry lands the drafts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_converter_failure_leaves_the_source_recorded_and_retryable() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    // The Given: a converter that does not answer (HTTP 500).
    let failing_base = stub_inference_failing().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &failing_base, None).await;
    let (status, body) = running
        .invoke(
            "procedures.ingest_sop",
            TOKEN,
            sop_input("receiving-retry", "receiving-sop-retry"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "queued", "{body}");

    // The source is recorded before the run starts, so the failure cannot lose it.
    let asset_id = field(&body, "source_asset_id").to_owned();
    let run_id = run_id_of(&body);
    let (kind, source_status, meta) = asset_row(&pg, &asset_id).await;
    assert_eq!(kind, "sop_source");
    assert_eq!(source_status, "draft");
    assert_eq!(meta["converter_version"], "prose@1");
    assert_eq!(meta["knowledge_pack_ref"], "");
    assert_eq!(meta["media_type"], "text/plain");

    // The conversion is one run of the published process, and its one computed step is the job.
    let (process_key, run_status): (String, String) = sqlx::query_as(
        "SELECT p.key, r.status FROM run r JOIN process p ON p.id = r.process_id
          WHERE r.id = $1 AND r.tenant_id = $2",
    )
    .bind(run_id)
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("the authoring run");
    assert_eq!(process_key, AUTHORING_PROCESS_KEY);
    assert_eq!(run_status, "running");
    let (job_id, job_kind, dedupe): (uuid::Uuid, String, String) = sqlx::query_as(
        "SELECT id, kind, dedupe_key FROM job
          WHERE tenant_id = $1 AND kind = 'process.step'
          ORDER BY created_at DESC LIMIT 1",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("the step job");
    assert_eq!(job_kind, "process.step");
    assert_eq!(dedupe, format!("{run_id}:1:1"));

    // The step fails retryably; its transaction rolls back, landing no drafts.
    let failure = run_the_step(&pg, seeded.tenant, run_id)
        .await
        .expect_err("the converter is down");
    assert!(failure.retryable, "{failure:?}");
    let drafts: i64 = sqlx::query_scalar("SELECT count(*) FROM process WHERE key = $1")
        .bind("receiving-retry")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the process count");
    assert_eq!(drafts, 0, "a failed conversion lands no draft");

    // The worker's retry decision on the queued `process.step` job: pending again, the attempt
    // counted, the error recorded.
    let claimed = conveyor_store::jobs::claim(&pg.owner, seeded.tenant, 60)
        .await
        .expect("claim the queued step job")
        .expect("the step job is due");
    assert_eq!(claimed.id, job_id);
    let finish = conveyor_store::jobs::fail(
        &pg.owner,
        seeded.tenant,
        claimed.id,
        claimed.lease_token.expect("the claim's lease token"),
        "converter: the router answered 500",
        Duration::ZERO,
    )
    .await
    .expect("record the failed attempt");
    assert!(finish.changed, "{finish:?}");
    assert_eq!(finish.status.as_deref(), Some("pending"), "{finish:?}");
    let retried = conveyor_store::jobs::get(&pg.owner, seeded.tenant, job_id)
        .await
        .expect("re-read the job")
        .expect("the job survives its failure");
    assert_eq!(retried.status, "pending");
    assert_eq!(retried.attempts, 1);
    assert!(
        retried
            .last_error
            .as_deref()
            .unwrap_or_default()
            .contains("500"),
        "{retried:?}"
    );

    // The retry converts: the same recorded source, a working converter, the draft pair.
    let (base, draft_content) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    draft_content.lock().await.clone_from(&receiving_draft());
    run_the_step(&pg, seeded.tenant, run_id)
        .await
        .expect("the retry converts");
    let out: IngestOut = serde_json::from_value(
        sqlx::query_scalar::<_, Value>(
            "SELECT output FROM run_step
              WHERE run_id = $1 AND position = 1 AND attempt = 1",
        )
        .bind(run_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the step's recorded output"),
    )
    .expect("the action's output");
    assert_eq!(out.source_asset_id.to_string(), asset_id);
    assert_eq!(out.steps, 2);
    assert_eq!(out.converter_version, "prose@1");
    let (process_status, process_source, _pack, _approval) = process_row(
        &pg,
        &out.process_id
            .expect("the prose conversion derives a process")
            .to_string(),
    )
    .await;
    assert_eq!(process_status, "draft");
    assert_eq!(
        process_source,
        Some(uuid::Uuid::parse_str(&asset_id).expect("asset id"))
    );
    let procedure_status: String = sqlx::query_scalar("SELECT status FROM procedure WHERE id = $1")
        .bind(out.procedure_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the procedure row");
    assert_eq!(procedure_status, "draft");
}

/// `v1-p57-1`'s acceptance: a conversion is a run of the PUBLISHED authoring process, not a
/// bespoke worker arm. This test fails if the intake writes no run row, no `run_step`, or no
/// `process.step` job, and it drives the real step rather than the conversion function.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_intake_is_a_run_of_the_published_authoring_process() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (base, draft_content) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    draft_content.lock().await.clone_from(&receiving_draft());

    let (status, body) = running
        .invoke(
            "procedures.ingest_sop",
            TOKEN,
            sop_input("receiving-run", "receiving-sop-run"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let run_id = run_id_of(&body);
    let asset_id = field(&body, "source_asset_id").to_owned();

    // One run row, on the published authoring process, carrying the intake's job.
    let (process_key, process_status, run_status, inputs): (String, String, String, Value) =
        sqlx::query_as(
            "SELECT p.key, p.status, r.status, r.inputs
               FROM run r JOIN process p ON p.id = r.process_id
              WHERE r.id = $1 AND r.tenant_id = $2",
        )
        .bind(run_id)
        .bind(seeded.tenant.as_uuid())
        .fetch_one(&pg.super_pool)
        .await
        .expect("the authoring run");
    assert_eq!(process_key, AUTHORING_PROCESS_KEY);
    assert_eq!(process_status, "published", "the process is published");
    assert_eq!(run_status, "running");
    assert_eq!(
        inputs["job"]["source_asset_id"]
            .as_str()
            .unwrap_or_default(),
        asset_id
    );
    assert_eq!(
        inputs["job"]["process_key"].as_str().unwrap_or_default(),
        "receiving-run"
    );

    // Its one computed step is materialised and queued, and the `process.step` job is enqueued.
    let (step_status, step_attempt, step_action): (String, i32, String) = sqlx::query_as(
        "SELECT status, attempt, action FROM run_step
          WHERE run_id = $1 AND position = 1",
    )
    .bind(run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the run's one step");
    assert_eq!((step_status.as_str(), step_attempt), ("queued", 1));
    assert_eq!(step_action, "procedures.convert_source");
    let (job_kind, dedupe): (String, String) = sqlx::query_as(
        "SELECT kind, dedupe_key FROM job
          WHERE tenant_id = $1 AND kind = 'process.step'
          ORDER BY created_at DESC LIMIT 1",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("the step job");
    assert_eq!(job_kind, "process.step");
    assert_eq!(dedupe, format!("{run_id}:1:1"));

    // The intake card is the run's card, on the tenant's system intake desk.
    let (card_type, card_name): (String, String) = sqlx::query_as(
        "SELECT ct.code, c.name FROM run r JOIN card c ON c.id = r.card_id
           JOIN card_type ct ON ct.id = c.card_type_id
          WHERE r.id = $1",
    )
    .bind(run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the intake card");
    assert_eq!(card_type, "procedure_intake");
    assert_eq!(card_name, "SOP intake: Synthetic receiving SOP");

    // Driving the step converts through the run and lands the drafts, unpublished.
    run_the_step(&pg, seeded.tenant, run_id)
        .await
        .expect("the step converts");
    let out: IngestOut = serde_json::from_value(
        sqlx::query_scalar::<_, Value>(
            "SELECT output FROM run_step
              WHERE run_id = $1 AND position = 1 AND attempt = 1",
        )
        .bind(run_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the step's recorded output"),
    )
    .expect("the action's output");
    assert_eq!(out.steps, 2);
    let (finished,): (String,) = sqlx::query_as("SELECT status FROM run WHERE id = $1")
        .bind(run_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the finished run");
    assert_eq!(finished, "succeeded");
    let (state, source, _, _) = process_row(
        &pg,
        &out.process_id
            .expect("the prose conversion derives a process")
            .to_string(),
    )
    .await;
    assert_eq!(state, "draft");
    assert_eq!(
        source,
        Some(uuid::Uuid::parse_str(&asset_id).expect("asset id"))
    );

    running.shutdown().await;
}

/// A retry whose success ack was lost returns the drafts the committed attempt landed, instead
/// of dead-lettering on `DraftExists`. The converter is DOWN for the retry, so a success also
/// proves the derivation check short-circuits the model call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lost_ack_retry_returns_the_committed_drafts() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (base, draft_content) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    draft_content.lock().await.clone_from(&receiving_draft());
    let (status, body) = running
        .invoke(
            "procedures.ingest_sop",
            TOKEN,
            sop_input("receiving-idempotent", "receiving-sop-idempotent"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let run_id = run_id_of(&body);
    let first = run_conversion(&pg, seeded.tenant, run_id)
        .await
        .expect("the first attempt commits");

    // The attempt committed and its success ack was lost. The converter is now DOWN: a retry
    // that called it would fail retryably, so success proves the derivation short-circuit.
    let failing_base = stub_inference_failing().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &failing_base, None).await;
    let retried = run_conversion(&pg, seeded.tenant, run_id)
        .await
        .expect("the retry returns the committed drafts instead of dead-lettering");
    assert_eq!(retried.procedure_id, first.procedure_id);
    assert_eq!(retried.process_id, first.process_id);
    assert_eq!(retried.steps, first.steps);
    assert_eq!(retried.converter_version, "prose@1");

    // Nothing was created twice: one SOP judge and one process for the key.
    let procedures: i64 = sqlx::query_scalar("SELECT count(*) FROM procedure WHERE key = $1")
        .bind("receiving-idempotent")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the SOP judges");
    let processes: i64 = sqlx::query_scalar("SELECT count(*) FROM process WHERE key = $1")
        .bind("receiving-idempotent")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the processes");
    assert_eq!(procedures, 1, "the retry created no second SOP judge");
    assert_eq!(processes, 1, "the retry created no second process");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_owl_file_becomes_a_knowledge_pack() {
    let _env = ENV_LOCK.lock().await;
    let (pg, _seeded, running) = fixture().await;
    let stub = support::Stub::start().await;
    support::set_env("CONVEYOR_STRATA_INGEST_URL", &stub.base);
    let (status, body) = running
        .invoke(
            "secrets.create",
            TOKEN,
            json!({"name": "strata_ingest.token", "value": "test-token-not-a-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let ontology = std::fs::read_to_string("tests/fixtures/t16/ontology.ttl").expect("fixture");
    let store_id = "0199c3c6-0000-7000-8000-000000000001";
    let (status, body) = running
        .invoke(
            "procedures.ingest_rdf",
            TOKEN,
            json!({
                "title": "Synthetic receiving ontology",
                "source_key": "receiving-ontology",
                "source": {"kind": "rdf", "media_type": "text/turtle", "text": ontology},
                "strata_store_id": store_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let asset_id = field(&body, "source_asset_id").to_owned();
    let document_id = field(&body, "document_id").to_owned();
    let pack = field(&body, "knowledge_pack_ref").to_owned();
    assert!(pack.starts_with(store_id), "{body}");
    assert!(!pack.is_empty());

    // The document is stored and names the strata job it became.
    let external: Option<String> =
        sqlx::query_scalar("SELECT external_ref FROM document WHERE id = $1")
            .bind(uuid::Uuid::parse_str(&document_id).expect("document id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the document row");
    assert_eq!(external.as_deref(), Some(pack.as_str()));

    // The source is a draft governed asset carrying the pack, and NOTHING local represents the
    // ontology: no PKO table exists at all (owner decision 2026-11-19).
    let (kind, status_of_source, meta) = asset_row(&pg, &asset_id).await;
    assert_eq!(kind, "sop_source");
    assert_eq!(status_of_source, "draft");
    assert_eq!(meta["knowledge_pack_ref"], pack);
    let pko_tables: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM information_schema.tables \
          WHERE table_schema = 'public' AND table_name LIKE 'pko\\_%'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("the pko-table count");
    assert_eq!(
        pko_tables, 0,
        "no PKO table may exist (#413 owner decision)"
    );
    // The external_ref above is the proof the stub was reached; its counter covers only the
    // catch-all routes, not `/api/ingest/jobs`.
    let _ = &stub;
}

/// What one `strata_ingest` push carried: its bearer and its raw multipart body.
type StrataPush = (String, Vec<u8>);

/// A `strata_ingest` that keeps what it is sent, so a test can prove WHERE the content went.
async fn stub_strata() -> (String, Arc<Mutex<Vec<StrataPush>>>) {
    stub_strata_after(0).await
}

/// The same `strata_ingest`, answering `503` to its first `refusals` pushes.
async fn stub_strata_after(refusals: usize) -> (String, Arc<Mutex<Vec<StrataPush>>>) {
    let pushes: Arc<Mutex<Vec<StrataPush>>> = Arc::new(Mutex::new(Vec::new()));
    let state = pushes.clone();
    let app = axum::Router::new().route(
        "/api/ingest/jobs",
        axum::routing::post(
            move |headers: axum::http::HeaderMap, body: axum::body::Bytes| {
                let state = state.clone();
                async move {
                    let bearer = headers
                        .get("authorization")
                        .and_then(|value| value.to_str().ok())
                        .unwrap_or_default()
                        .to_owned();
                    let mut received = state.lock().await;
                    received.push((bearer, body.to_vec()));
                    let status = if received.len() > refusals {
                        axum::http::StatusCode::ACCEPTED
                    } else {
                        axum::http::StatusCode::SERVICE_UNAVAILABLE
                    };
                    (
                        status,
                        axum::Json(json!({"jobs": [{
                            "job_id": "0199c3c6-0000-7000-8000-0000000000aa",
                            "status": "queued"
                        }]})),
                    )
                }
            },
        ),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the strata stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, pushes)
}

/// Every table of the conveyor database with a row carrying `needle`, as text or as raw bytes.
async fn tables_carrying(pg: &support::Pg, needle: &str) -> Vec<String> {
    let as_hex: String = needle.bytes().map(|byte| format!("{byte:02x}")).collect();
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT c.oid::regclass::text FROM pg_class c
           JOIN pg_namespace n ON n.oid = c.relnamespace
          WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p') ORDER BY 1",
    )
    .fetch_all(&pg.super_pool)
    .await
    .expect("list the conveyor tables");
    assert!(tables.len() > 100, "the scan covers the migrated schema");
    let mut carrying = Vec::new();
    for table in tables {
        let found: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT EXISTS (SELECT 1 FROM {table} AS scanned
              WHERE strpos(scanned::text, $1) > 0 OR strpos(scanned::text, $2) > 0)"
        )))
        .bind(needle)
        .bind(&as_hex)
        .fetch_one(&pg.super_pool)
        .await
        .unwrap_or_else(|error| panic!("scan {table}: {error}"));
        if found {
            carrying.push(table);
        }
    }
    carrying
}

/// `@verify=T16CON07.1` — one service = one database = one database user (CON-07).
///
/// An ontology belongs to strata's database. Ingestion hands it over on strata's API with the
/// tenant's own credential and records the pack reference: no conveyor table carries the
/// content, the conveyor works in one database as one unprivileged user, and that database has
/// no link through which it could reach another service's. The claim is about database tables:
/// the uploaded file itself stays in the conveyor's object store, named by its `document` row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_ontology_reaches_strata_by_its_api_and_never_a_conveyor_table() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (base, pushes) = stub_strata().await;
    support::register_service_endpoint(&pg, seeded.tenant, "strata_ingest", &base, None).await;
    support::seal_tenant_secret(
        &pg,
        seeded.tenant,
        "strata_ingest.token",
        "test-token-not-a-credential",
    )
    .await;

    let marker = "OwnedByStrataOnlyT16Con07";
    let ontology = format!(
        "{}\nex:{marker} a ex:Artefact .\n",
        std::fs::read_to_string("tests/fixtures/t16/ontology.ttl").expect("fixture")
    );
    let (status, body) = running
        .invoke(
            "procedures.ingest_rdf",
            TOKEN,
            json!({
                "title": "Synthetic receiving ontology",
                "source_key": "receiving-ontology-con07",
                "source": {"kind": "rdf", "media_type": "text/turtle", "text": ontology},
                "strata_store_id": "0199c3c6-0000-7000-8000-000000000001",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let pack = field(&body, "knowledge_pack_ref").to_owned();

    // The content went to its owner, once, under the tenant's own strata credential.
    let received = pushes.lock().await.clone();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].0, "Bearer test-token-not-a-credential");
    assert!(
        String::from_utf8_lossy(&received[0].1).contains(marker),
        "strata received the ontology"
    );

    // The conveyor kept the reference (which also proves the scan finds what is there) and no
    // copy of the content.
    let referencing = tables_carrying(&pg, &pack).await;
    for table in ["document", "governed_asset"] {
        assert!(
            referencing.iter().any(|name| name == table),
            "{table} names the pack: {referencing:?}"
        );
    }
    assert_eq!(
        tables_carrying(&pg, marker).await,
        Vec::<String>::new(),
        "the ontology content is strata's; no conveyor table may carry it"
    );

    // The service works in its one database as its one user, and that user is not a door to
    // another: no elevated attribute and no membership of another role.
    // The server names the database: PostgreSQL truncates an identifier to 63 bytes, so the
    // fixture's requested name is not the one a session reports.
    let own_database: String = sqlx::query_scalar("SELECT current_database()::text")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the test database's name");
    let (user, database): (String, String) =
        sqlx::query_as("SELECT current_user::text, current_database()::text")
            .fetch_one(&running.state.pool)
            .await
            .expect("the service's session identity");
    assert_eq!(
        (user.as_str(), database.as_str()),
        ("conveyor_runtime", own_database.as_str())
    );
    let elevated: bool = sqlx::query_scalar(
        "SELECT rolsuper OR rolcreatedb OR rolcreaterole OR rolreplication OR rolbypassrls
                OR EXISTS (SELECT 1 FROM pg_auth_members m WHERE m.member = r.oid)
           FROM pg_roles r WHERE rolname = current_user",
    )
    .fetch_one(&running.state.pool)
    .await
    .expect("the service user's attributes");
    assert!(!elevated, "the service user holds only its own rights");
    let links: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM pg_foreign_data_wrapper)
              + (SELECT count(*) FROM pg_foreign_server)
              + (SELECT count(*) FROM pg_extension WHERE extname = 'dblink')",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("the cross-database links");
    assert_eq!(links, 0, "no link into another service's database");

    running.shutdown().await;
}

/// The rows an ingestion writes for one tenant: source assets, documents, runs and queued steps.
async fn ingestion_rows(pg: &support::Pg, tenant: conveyor_store::TenantId) -> i64 {
    sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM governed_asset WHERE tenant_id = $1 AND kind = 'sop_source')
              + (SELECT count(*) FROM document WHERE tenant_id = $1)
              + (SELECT count(*) FROM run WHERE tenant_id = $1)
              + (SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = 'process.step')",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the ingestion's rows")
}

/// An inference endpoint that counts its calls: a refusal must happen before the first one.
async fn stub_inference_counting() -> (String, Arc<std::sync::atomic::AtomicUsize>) {
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let state = calls.clone();
    let app = axum::Router::new().fallback(move || {
        state.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        async { axum::http::StatusCode::INTERNAL_SERVER_ERROR }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the counting stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, calls)
}

/// `@verify=T16RQ07.1` — a tenant with no registered converter is refused at the intake (RQ-07).
///
/// Before this rule the intake answered `queued` and opened a card and a run that could only
/// fail. The refusal names the missing service, writes nothing, and the same request succeeds
/// once the service is registered.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unregistered_converter_refuses_the_sop_before_anything_is_recorded() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let before = ingestion_rows(&pg, seeded.tenant).await;

    let (status, body) = running
        .invoke(
            "procedures.ingest_sop",
            TOKEN,
            sop_input("receiving-unready", "receiving-sop-unready"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "unconfigured", "{body}");
    assert!(body.to_string().contains("llm_medium"), "{body}");

    // The batch intake shares the rule: each item is refused with the same reason.
    let (status, body) = running
        .invoke(
            "procedures.ingest_batch",
            TOKEN,
            json!({"items": [sop_input("batch-unready", "batch-sop-unready")]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["drafted"], 0, "{body}");
    assert!(
        output(&body)["items"][0]["refusal"]
            .as_str()
            .unwrap_or_default()
            .starts_with("unconfigured"),
        "{body}"
    );
    assert_eq!(ingestion_rows(&pg, seeded.tenant).await, before);

    let (base, _draft) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    let (status, body) = running
        .invoke(
            "procedures.ingest_sop",
            TOKEN,
            sop_input("receiving-unready", "receiving-sop-unready"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(ingestion_rows(&pg, seeded.tenant).await > before);

    running.shutdown().await;
}

/// `@verify=T16RQ07.2` — a sealed converter credential that cannot be used refuses (RQ-07).
///
/// The tenant asked for an authenticated call. Dropping the credential and calling without it
/// would send the document to the endpoint anyway, so the intake and a run already queued both
/// refuse, and the endpoint is never called.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unusable_converter_credential_is_never_dropped() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (base, calls) = stub_inference_counting().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    support::seal_tenant_secret(
        &pg,
        seeded.tenant,
        "llm_medium.token",
        "test-token-not-a-credential",
    )
    .await;
    let (status, body) = running
        .invoke(
            "procedures.ingest_sop",
            TOKEN,
            sop_input("receiving-sealed", "receiving-sop-sealed"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "a usable credential is accepted: {body}");
    let queued = run_id_of(&body);
    let before = ingestion_rows(&pg, seeded.tenant).await;

    let damaged = sqlx::query(
        "UPDATE secret SET ciphertext = decode(repeat('00', 64), 'hex')
          WHERE tenant_id = $1 AND name = 'llm_medium.token'",
    )
    .bind(seeded.tenant.as_uuid())
    .execute(&pg.super_pool)
    .await
    .expect("damage the sealed credential");
    assert_eq!(damaged.rows_affected(), 1);

    let (status, body) = running
        .invoke(
            "procedures.ingest_sop",
            TOKEN,
            sop_input("receiving-damaged", "receiving-sop-damaged"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "unconfigured", "{body}");
    assert_eq!(ingestion_rows(&pg, seeded.tenant).await, before);

    let failure = run_conversion(&pg, seeded.tenant, queued)
        .await
        .expect_err("the queued conversion refuses too");
    assert_eq!(failure.error.code, "unconfigured", "{failure:?}");
    assert_eq!(
        calls.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "the endpoint was called without the tenant's credential"
    );

    running.shutdown().await;
}

/// `@verify=T16RQ07.3` — an ontology import refuses on each missing dependency (RQ-07).
///
/// No strata endpoint, no tenant credential and no object store each answer their own typed
/// refusal, and in every case strata receives nothing and no row is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[allow(clippy::await_holding_lock)] // the guard spans the calls to serialise the process env
async fn an_ontology_import_refuses_on_each_missing_dependency() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (base, pushes) = stub_strata().await;
    let before = ingestion_rows(&pg, seeded.tenant).await;
    let input = json!({
        "title": "Synthetic receiving ontology",
        "source_key": "receiving-ontology-rq07",
        "source": {"kind": "rdf", "text": "@prefix ex: <http://example.invalid/t16#> ."},
        "strata_store_id": "0199c3c6-0000-7000-8000-000000000001",
    });

    // No endpoint: neither a tenant row nor any deployment variable.
    {
        let mut env = support::EnvGuard::new();
        for name in
            conveyor_actions::integrations::strata_dependency::StrataService::Ingest.env_vars()
        {
            env.unset(name);
        }
        let (status, body) = running
            .invoke(
                "procedures.ingest_rdf",
                TOKEN,
                input.clone(),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 503, "{body}");
        assert_eq!(body["type"], "source.strata_unavailable", "{body}");
    }

    // An endpoint the tenant chose, and no credential for it.
    support::register_service_endpoint(&pg, seeded.tenant, "strata_ingest", &base, None).await;
    let (status, body) = running
        .invoke(
            "procedures.ingest_rdf",
            TOKEN,
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "source.strata_not_configured", "{body}");

    // Endpoint and credential, and nowhere to keep the source document.
    support::seal_tenant_secret(
        &pg,
        seeded.tenant,
        "strata_ingest.token",
        "test-token-not-a-credential",
    )
    .await;
    {
        let mut env = support::EnvGuard::new();
        env.unset("CONVEYOR_S3_BACKEND")
            .unset("CONVEYOR_S3_ENDPOINT");
        let (status, body) = running
            .invoke(
                "procedures.ingest_rdf",
                TOKEN,
                input.clone(),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 503, "{body}");
        assert_eq!(body["type"], "source.storage_unavailable", "{body}");
    }

    assert!(pushes.lock().await.is_empty(), "strata received nothing");
    assert_eq!(ingestion_rows(&pg, seeded.tenant).await, before);

    // Fully configured, the same request is accepted.
    let (status, body) = running
        .invoke("procedures.ingest_rdf", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(pushes.lock().await.len(), 1);

    running.shutdown().await;
}

/// The first two cells of each row of the design's table under `## heading`.
fn design_table(design: &str, heading: &str) -> std::collections::BTreeMap<String, String> {
    design
        .split_once(&format!("\n## {heading}\n"))
        .unwrap_or_else(|| panic!("the design has no {heading} section"))
        .1
        .lines()
        .take_while(|line| !line.starts_with("## "))
        .filter(|line| line.starts_with('|'))
        .skip(2)
        .map(|line| {
            let mut cells = line
                .trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().trim_matches('`').to_owned());
            (
                cells.next().expect("a first cell"),
                cells.next().expect("a second cell"),
            )
        })
        .collect()
}

/// `@verify=T16ARCH.1` — the architecture design describes the running service.
///
/// The design's actions are the ingestion actions the registry serves, and each refusal it
/// documents is triggered here and answers the documented code and status.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[allow(clippy::await_holding_lock)] // the guard spans the calls to serialise the process env
async fn the_ingestion_design_names_the_served_actions_and_every_refusal_it_documents_fires() {
    let _env = ENV_LOCK.lock().await;
    let design = include_str!("../../../docs/plans/T16/architecture-design.md");

    // Every `procedures.*` action the registry serves, less the lifecycle verbs AS-28 owns.
    let lifecycle = ["create", "get", "list", "publish", "retire", "update"];
    let served: std::collections::BTreeSet<String> = registry()
        .names()
        .into_iter()
        .filter(|name| {
            name.strip_prefix("procedures.")
                .is_some_and(|verb| !lifecycle.contains(&verb))
        })
        .map(str::to_owned)
        .collect();
    let designed: std::collections::BTreeSet<String> =
        design_table(design, "Actions").into_keys().collect();
    assert_eq!(designed, served);

    let (pg, seeded, running) = fixture().await;
    let mut fired = std::collections::BTreeMap::<String, String>::new();
    let mut record = |(status, body): (u16, Value)| {
        let code = body["type"].as_str().unwrap_or_default().to_owned();
        assert!(!code.is_empty(), "{status} {body}");
        fired.insert(code, status.to_string());
    };
    let call = async |action: &str, input: Value| {
        running.invoke(action, TOKEN, input, None, None, None).await
    };
    let ontology = json!({
        "title": "Synthetic receiving ontology",
        "source_key": "receiving-ontology-arch",
        "source": {"kind": "rdf", "text": "@prefix ex: <http://example.invalid/t16#> ."},
        "strata_store_id": "0199c3c6-0000-7000-8000-000000000001",
    });

    // The strata dependency, one missing or failing part at a time.
    {
        let mut env = support::EnvGuard::new();
        for name in
            conveyor_actions::integrations::strata_dependency::StrataService::Ingest.env_vars()
        {
            env.unset(name);
        }
        record(call("procedures.ingest_rdf", ontology.clone()).await);
    }
    let failing = stub_inference_failing().await;
    support::register_service_endpoint(&pg, seeded.tenant, "strata_ingest", &failing, None).await;
    record(call("procedures.ingest_rdf", ontology.clone()).await);
    support::seal_tenant_secret(
        &pg,
        seeded.tenant,
        "strata_ingest.token",
        "test-token-not-a-credential",
    )
    .await;
    {
        let mut env = support::EnvGuard::new();
        env.unset("CONVEYOR_S3_BACKEND")
            .unset("CONVEYOR_S3_ENDPOINT");
        record(call("procedures.ingest_rdf", ontology.clone()).await);
    }
    record(call("procedures.ingest_rdf", ontology).await);

    // A document no converter reads.
    record(
        call(
            "procedures.ingest_process",
            json!({
                "title": "Not a diagram",
                "process_key": "not-a-diagram",
                "source_key": "not-a-diagram-source",
                "source": {"kind": "spreadsheet", "text": "a,b,c"},
            }),
        )
        .await,
    );

    // A recorded source: its key is taken, and its supplier and a machine may not review it.
    let (base, draft) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    draft.lock().await.clone_from(&receiving_draft());
    let sop = sop_input("receiving-arch", "receiving-sop-arch");
    let (status, accepted) = call("procedures.ingest_sop", sop.clone()).await;
    assert_eq!(status, 200, "{accepted}");
    record(call("procedures.ingest_sop", sop).await);
    let source = field(&accepted, "source_asset_id").to_owned();
    let decision = json!({"asset_id": source, "decision": "approve", "note": "a review"});
    record(call("procedures.review_source", decision.clone()).await);
    let machine = review_direct(&pg, &seeded, reviewer_id(&pg).await, "agent", decision)
        .await
        .expect_err("a machine may not review");
    record((machine.status, json!({"type": machine.code})));

    // An asset that is not a source.
    let requirement: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title)
         VALUES ($1, 'requirement', 'REQ-T16-ARCH', 'Not a source') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("a governed asset of another kind");
    record(review_source(&running, &requirement.to_string()).await);

    // A queued conversion whose source is gone.
    let inputs: Value = sqlx::query_scalar("SELECT inputs FROM run WHERE id = $1")
        .bind(run_id_of(&accepted))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the queued run");
    let mut job: IngestJobIn =
        serde_json::from_value(inputs["job"].clone()).expect("the run's job");
    job.source_asset_id = uuid::Uuid::now_v7();
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("a tenant-scoped conversion");
    let gone = run_ingest_job(&mut tx, seeded.tenant, job)
        .await
        .expect_err("the source no longer exists");
    tx.rollback().await.expect("roll back the refusal");
    record((gone.error.status, json!({"type": gone.error.code})));

    assert_eq!(fired, design_table(design, "Refusals"));
    running.shutdown().await;
}

/// A tenant whose converter and strata are both usable, so only the intake's own state can refuse.
async fn usable_dependencies(
    pg: &support::Pg,
    tenant: conveyor_store::TenantId,
) -> Arc<Mutex<Vec<StrataPush>>> {
    let (converter, _draft) = stub_inference().await;
    support::register_service_endpoint(pg, tenant, "llm_medium", &converter, None).await;
    let (strata, pushes) = stub_strata().await;
    support::register_service_endpoint(pg, tenant, "strata_ingest", &strata, None).await;
    support::seal_tenant_secret(
        pg,
        tenant,
        "strata_ingest.token",
        "test-token-not-a-credential",
    )
    .await;
    pushes
}

const STORE: &str = "0199c3c6-0000-7000-8000-000000000001";

/// [`sop_input`] with a strata store, so an accepted intake sends the document out.
fn sop_for_strata(process_key: &str, source_key: &str) -> Value {
    let mut input = sop_input(process_key, source_key);
    input["strata_store_id"] = json!(STORE);
    input
}

fn ontology_for_strata(source_key: &str) -> Value {
    json!({
        "title": "Synthetic receiving ontology",
        "source_key": source_key,
        "source": {"kind": "rdf", "text": "@prefix ex: <http://example.invalid/t16#> ."},
        "strata_store_id": STORE,
    })
}

/// The `source_id` one push named: the identity strata files the document under.
fn pushed_source_id(push: &StrataPush) -> String {
    let body = String::from_utf8_lossy(&push.1).into_owned();
    let field = body
        .split_once("name=\"source_id\"")
        .expect("the push names a source_id")
        .1;
    let value = field.split_once("\r\n\r\n").expect("the field's value").1;
    value
        .split_once("\r\n")
        .expect("the value ends")
        .0
        .to_owned()
}

/// A project of the tenant, with no board.
async fn bare_project(pg: &support::Pg, tenant: conveyor_store::TenantId) -> uuid::Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, 't16-no-board', 'No board') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("a project with no board")
}

/// `@verify=T16RQ07.4` — an SOP intake that must refuse sends nothing to strata (RQ-07).
///
/// The authoring process, the project's board, its lane and the source key are the conveyor's own
/// state, readable before the document leaves. Each missing or taken one refuses, alone and in a
/// batch, with strata never called and no row written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_sop_intake_that_refuses_sends_nothing_to_strata() {
    let _env = ENV_LOCK.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    let pushes = usable_dependencies(&pg, seeded.tenant).await;
    let call = async |action: &str, input: Value| {
        running.invoke(action, TOKEN, input, None, None, None).await
    };

    // No published authoring process. The tenant's intake desk is not opened for it either.
    let before = ingestion_rows(&pg, seeded.tenant).await;
    let missing = sop_for_strata("receiving-order", "receiving-order-sop");
    let (status, body) = call("procedures.ingest_sop", missing.clone()).await;
    assert_eq!(status, 404, "{body}");
    assert!(
        pushes.lock().await.is_empty(),
        "sent to strata for a process that does not exist: {body}"
    );
    let (status, body) = call("procedures.ingest_batch", json!({"items": [missing]})).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["drafted"], 0, "{body}");
    assert!(
        pushes.lock().await.is_empty(),
        "a refused batch item: {body}"
    );
    assert_eq!(ingestion_rows(&pg, seeded.tenant).await, before);

    support::publish_authoring_process(&running).await;

    // A project with no board, and then a board with no lane.
    let project = bare_project(&pg, seeded.tenant).await;
    let mut homeless = sop_for_strata("receiving-order", "receiving-order-sop");
    homeless["project_id"] = json!(project);
    let before = ingestion_rows(&pg, seeded.tenant).await;
    let (status, body) = call("procedures.ingest_sop", homeless.clone()).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "intake_board_missing", "{body}");
    assert!(pushes.lock().await.is_empty(), "no board: {body}");
    sqlx::query("INSERT INTO board (tenant_id, project_id, name) VALUES ($1, $2, 'No lane')")
        .bind(seeded.tenant.as_uuid())
        .bind(project)
        .execute(&pg.super_pool)
        .await
        .expect("a board with no lane");
    let (status, body) = call("procedures.ingest_sop", homeless).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "intake_lane_missing", "{body}");
    assert!(pushes.lock().await.is_empty(), "no lane: {body}");
    assert_eq!(ingestion_rows(&pg, seeded.tenant).await, before);

    // The key is free: every refusal above left it so. Accepted, it is sent once.
    let accepted = sop_for_strata("receiving-order", "receiving-order-sop");
    let (status, body) = call("procedures.ingest_sop", accepted.clone()).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(pushes.lock().await.len(), 1);
    let (_, _, meta) = asset_row(&pg, field(&body, "source_asset_id")).await;
    assert_eq!(
        meta["knowledge_pack_ref"],
        format!("{STORE}/0199c3c6-0000-7000-8000-0000000000aa"),
        "the source names its pack: {meta}"
    );

    // The key is taken, alone and as the second item of a batch.
    let before = ingestion_rows(&pg, seeded.tenant).await;
    let (status, body) = call("procedures.ingest_sop", accepted.clone()).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "source.conflict", "{body}");
    assert_eq!(pushes.lock().await.len(), 1, "a taken key: {body}");
    assert_eq!(ingestion_rows(&pg, seeded.tenant).await, before);
    let batch = json!({"items": [
        sop_for_strata("receiving-order-two", "receiving-order-sop-two"),
        accepted,
    ]});
    let (status, body) = call("procedures.ingest_batch", batch).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["drafted"], 1, "{body}");
    assert_eq!(output(&body)["refused"], 1, "{body}");
    assert_eq!(
        pushes.lock().await.len(),
        2,
        "only the accepted item: {body}"
    );

    running.shutdown().await;
}

/// `@verify=T16RQ07.5` — one source key reaches strata once, and a retry names the same source.
///
/// Two requests race for one key: the loser is refused before it sends. A push strata refuses
/// records nothing, so the caller can repeat the request, and the repeat carries the same
/// `source_id`. That is also what a retry after a lost commit carries.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn one_source_key_reaches_strata_once_and_a_retry_names_the_same_source() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let pushes = usable_dependencies(&pg, seeded.tenant).await;
    let call = async |action: &str, input: Value| {
        running.invoke(action, TOKEN, input, None, None, None).await
    };

    for (action, input, accepted) in [
        (
            "procedures.ingest_sop",
            sop_for_strata("receiving-race", "receiving-race-sop"),
            200,
        ),
        (
            "procedures.ingest_rdf",
            ontology_for_strata("receiving-race-ontology"),
            201,
        ),
    ] {
        pushes.lock().await.clear();
        let (one, two) = tokio::join!(call(action, input.clone()), call(action, input));
        let mut statuses = [one.0, two.0];
        statuses.sort_unstable();
        assert_eq!(statuses, [accepted, 409], "{action}: {} {}", one.1, two.1);
        assert_eq!(pushes.lock().await.len(), 1, "{action} sent one key twice");
    }

    let (flaky, pushes) = stub_strata_after(1).await;
    support::register_service_endpoint(&pg, seeded.tenant, "strata_ingest", &flaky, None).await;
    let before = ingestion_rows(&pg, seeded.tenant).await;
    let retried = sop_for_strata("receiving-retry", "receiving-retry-sop");
    let (status, body) = call("procedures.ingest_sop", retried.clone()).await;
    assert_eq!(status, 502, "{body}");
    assert_eq!(body["type"], "source.strata_failed", "{body}");
    assert_eq!(ingestion_rows(&pg, seeded.tenant).await, before);
    let (status, body) = call("procedures.ingest_sop", retried).await;
    assert_eq!(status, 200, "{body}");
    let received = pushes.lock().await.clone();
    assert_eq!(received.len(), 2);
    assert_eq!(
        pushed_source_id(&received[0]),
        pushed_source_id(&received[1]),
        "the retry lands on the same upstream source"
    );

    running.shutdown().await;
}

/// `@verify=T16RQ07.6` — a refused diagram or ontology sends nothing to strata (RQ-07).
///
/// An unreadable diagram, a taken source key and a key that already has a draft are all known
/// without strata. The accepted diagram names its pack on the source and on the draft.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_diagram_or_ontology_sends_nothing_to_strata() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let pushes = usable_dependencies(&pg, seeded.tenant).await;
    let bpmn = std::fs::read("tests/fixtures/t16/process.bpmn").expect("the BPMN fixture");
    let diagram = |process_key: &str, source_key: &str, content: &[u8]| {
        json!({
            "title": "Synthetic receiving process",
            "process_key": process_key,
            "source_key": source_key,
            "source": {
                "kind": "bpmn",
                "media_type": "application/xml",
                "content_base64": b64(content),
            },
            "strata_store_id": STORE,
        })
    };
    let call = async |action: &str, input: Value| {
        running.invoke(action, TOKEN, input, None, None, None).await
    };

    let (status, body) = call(
        "procedures.ingest_process",
        diagram("receiving-broken", "receiving-broken-source", b"<broken"),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "converter.invalid", "{body}");
    assert!(
        pushes.lock().await.is_empty(),
        "an unreadable diagram: {body}"
    );

    let (status, body) = call(
        "procedures.ingest_process",
        diagram("receiving-diagram", "receiving-diagram-source", &bpmn),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(pushes.lock().await.len(), 1);
    let pack = field(&body, "knowledge_pack_ref").to_owned();
    assert!(pack.starts_with(STORE), "{body}");
    let (_, _, meta) = asset_row(&pg, field(&body, "source_asset_id")).await;
    assert_eq!(meta["knowledge_pack_ref"], pack, "{meta}");
    let drafted: String =
        sqlx::query_scalar("SELECT knowledge_pack_ref FROM procedure WHERE id = $1")
            .bind(uuid::Uuid::parse_str(field(&body, "procedure_id")).expect("procedure id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the derived SOP");
    assert_eq!(drafted, pack, "the draft names the pack");

    // The source key is taken; then the process key has a draft.
    let before = ingestion_rows(&pg, seeded.tenant).await;
    let (status, body) = call(
        "procedures.ingest_process",
        diagram("receiving-other", "receiving-diagram-source", &bpmn),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "source.conflict", "{body}");
    assert_eq!(pushes.lock().await.len(), 1, "a taken source key: {body}");
    let (status, body) = call(
        "procedures.ingest_process",
        diagram("receiving-diagram", "receiving-diagram-again", &bpmn),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "procedure.draft_exists", "{body}");
    assert_eq!(pushes.lock().await.len(), 1, "an existing draft: {body}");
    assert_eq!(
        ingestion_rows(&pg, seeded.tenant).await,
        before,
        "a refused key is still free"
    );

    let (status, body) = call(
        "procedures.ingest_rdf",
        ontology_for_strata("receiving-diagram-source"),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "source.conflict", "{body}");
    assert_eq!(pushes.lock().await.len(), 1, "a taken ontology key: {body}");

    running.shutdown().await;
}

/// `@verify=BPMND.1` — a converted lifecycle is publishable or not a process.
///
/// The fixture's activities are human tasks: no activity names an executable action, so the
/// conversion derives the SOP (the human contract) and creates no process that could never
/// publish. The SOP's criteria still name every element, including the gateway.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_human_bpmn_diagram_derives_the_sop_and_no_process() {
    let (pg, _seeded, running) = fixture().await;
    let bpmn = std::fs::read("tests/fixtures/t16/process.bpmn").expect("the BPMN fixture");
    let (status, body) = running
        .invoke(
            "procedures.ingest_process",
            TOKEN,
            json!({
                "title": "Synthetic receiving process",
                "process_key": "receiving-process",
                "source_key": "receiving-bpmn",
                "source": {
                    "kind": "bpmn",
                    "media_type": "application/xml",
                    "filename": "process.bpmn",
                    "content_base64": b64(&bpmn),
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["steps"], 3, "{body}");
    assert!(
        output(&body).get("process_id").is_none(),
        "a human lifecycle derives no process: {body}"
    );

    // No process row exists for the key — the draft that could never publish was not created.
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM process WHERE key = $1")
        .bind("receiving-process")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the process count");
    assert_eq!(rows, 0, "no derived process row");

    // The SOP is the human contract, and its criteria name every step.
    let procedure_id = field(&body, "procedure_id").to_owned();
    let criteria: Value =
        sqlx::query_scalar("SELECT acceptance_criteria FROM procedure WHERE id = $1")
            .bind(uuid::Uuid::parse_str(&procedure_id).expect("procedure id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the derived SOP");
    let criteria = criteria.as_array().expect("criteria is an array");
    assert_eq!(criteria.len(), 3, "{criteria:?}");
    assert_eq!(
        criteria[0]["criterion"],
        "step 1 `Verify the delivery` executes and its declared effect holds"
    );
    assert_eq!(
        criteria[1]["criterion"],
        "step 2 `Stock verified?` executes and its declared effect holds"
    );
    assert_eq!(
        criteria[2]["criterion"],
        "step 3 `Put the pallet away` executes and its declared effect holds"
    );

    // The record states the human-SOP decision: on the source and on the draft's DoR.
    let source_asset_id = field(&body, "source_asset_id").to_owned();
    let (_, _, meta) = asset_row(&pg, &source_asset_id).await;
    assert!(
        meta["converter_notes"]
            .as_array()
            .is_some_and(|notes| notes.iter().any(|note| note
                .as_str()
                .is_some_and(|note| note.contains("no process is derived")))),
        "the source records the human-SOP decision: {meta}"
    );
    let (status, view) = running
        .invoke(
            "procedures.get",
            TOKEN,
            json!({"procedure_id": procedure_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    assert!(
        output(&view)["definition_of_ready"]["converter_notes"]
            .as_array()
            .is_some_and(|notes| notes.iter().any(|note| note
                .as_str()
                .is_some_and(|note| note.contains("no process is derived")))),
        "the draft names the human-SOP decision: {view}"
    );
}

/// `@verify=BPMND.2` — the pm lifecycle is a human SOP with no process executor.
///
/// `docs/architecture/t3/processes/pm_job_lifecycle.bpmn` is the source the live drafts came
/// from. Its activities are human tasks, so the conversion derives the SOP and records that no
/// process executor exists; no role binding can name an unpublishable process.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_pm_lifecycle_is_a_human_sop_with_no_process_executor() {
    let (pg, _seeded, running) = fixture().await;
    let bpmn = std::fs::read("../../docs/architecture/t3/processes/pm_job_lifecycle.bpmn")
        .expect("the pm lifecycle source");
    let (status, body) = running
        .invoke(
            "procedures.ingest_process",
            TOKEN,
            json!({
                "title": "pm_job_lifecycle",
                "process_key": "pm-job-lifecycle-test",
                "source_key": "pm-job-lifecycle-bpmn",
                "source": {
                    "kind": "bpmn",
                    "media_type": "application/xml",
                    "filename": "pm_job_lifecycle.bpmn",
                    "content_base64": b64(&bpmn),
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert!(
        output(&body)["steps"].as_u64().unwrap_or(0) > 0,
        "the source carries activities: {body}"
    );
    assert!(
        output(&body).get("process_id").is_none(),
        "the pm lifecycle is a human SOP, not a process: {body}"
    );
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM process WHERE key = $1")
        .bind("pm-job-lifecycle-test")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the process count");
    assert_eq!(rows, 0, "no process executor exists for a human SOP");
    let procedure_id = field(&body, "procedure_id").to_owned();
    let (status, view) = running
        .invoke(
            "procedures.get",
            TOKEN,
            json!({"procedure_id": procedure_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    assert!(
        output(&view)["definition_of_ready"]["converter_notes"]
            .as_array()
            .is_some_and(|notes| notes.iter().any(|note| note
                .as_str()
                .is_some_and(|note| note.contains("no process is derived")))),
        "the record states the lifecycle is a human SOP with no process executor: {view}"
    );
}

/// A corrected source re-ingested for a key whose latest process version is still a converted
/// draft supersedes that draft in place (`BPMN.EXC.5`, now exercised on the prose converter: a
/// human BPMN diagram derives no process, #1639): same process id, the new conversion's steps
/// and source asset, one draft for the key. The SOP judge, published before the correction,
/// gets its next version.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_corrected_source_supersedes_the_derived_process_draft_in_place() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (base, draft_content) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    draft_content.lock().await.clone_from(&receiving_draft());

    let (status, body) = running
        .invoke(
            "procedures.ingest_sop",
            TOKEN,
            sop_input("receiving-process", "receiving-sop-v1"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let first = run_conversion(&pg, seeded.tenant, run_id_of(&body))
        .await
        .expect("the first conversion");
    let first_process = first
        .process_id
        .expect("the prose conversion derives a process");
    let first_procedure = first.procedure_id;
    let first_source = field(&body, "source_asset_id");

    // The judge publishes (so the key's SOP is no longer a draft); the executable stays a draft.
    let (status, reviewed) = review_source(&running, first_source).await;
    assert_eq!(status, 200, "{reviewed}");
    publish_judge(&running, &first_procedure.to_string()).await;

    // The corrected source: the same actions with changed step texts. It names no
    // capability/agent/job: the first conversion's design-reuse drafts still exist, and a
    // second creation of them would collide — the supersede under test is the process draft's.
    draft_content.lock().await.clone_from(
        &json!({
            "domain": "(define (domain receiving) (:requirements :strips :typing))",
            "init": [],
            "steps": [
                step(
                    "procedures.list",
                    "verify_stock_again",
                    &[],
                    &["stock_verified"],
                    &[],
                ),
                step(
                    "processes.list",
                    "put_away_again",
                    &["stock_verified"],
                    &["stored"],
                    &["dock_free"],
                ),
            ],
        })
        .to_string(),
    );
    let (status, body) = running
        .invoke(
            "procedures.ingest_sop",
            TOKEN,
            sop_input("receiving-process", "receiving-sop-v2"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let second = run_conversion(&pg, seeded.tenant, run_id_of(&body))
        .await
        .expect("the second conversion");
    let second_source = field(&body, "source_asset_id");
    assert_eq!(
        second.process_id,
        Some(first_process),
        "the draft is superseded, not forked"
    );
    assert_ne!(
        second.procedure_id, first_procedure,
        "the SOP judge gets its next version"
    );

    let steps = step_rows(&pg, &first_process.to_string()).await;
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[1].1.as_deref(), Some("put_away_again"));

    let (status, source, _, _) = process_row(&pg, &first_process.to_string()).await;
    assert_eq!(status, "draft");
    assert_eq!(
        source.map(|id| id.to_string()).as_deref(),
        Some(second_source)
    );

    let drafts: i64 =
        sqlx::query_scalar("SELECT count(*) FROM process WHERE key = $1 AND status = 'draft'")
            .bind("receiving-process")
            .fetch_one(&pg.super_pool)
            .await
            .expect("the draft count");
    assert_eq!(drafts, 1, "the one-draft-per-key invariant holds");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_sop_yields_capability_and_job_drafts() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (base, draft_content) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    draft_content.lock().await.clone_from(&receiving_draft());

    let (status, industry) = running
        .invoke(
            "industries.create",
            TOKEN,
            json!({"key": "logistics", "name": "Logistics"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{industry}");
    let industry_id = field(&industry, "id").to_owned();
    let (status, department) = running
        .invoke(
            "departments.create",
            TOKEN,
            json!({"name": "Receiving", "industry_id": industry_id, "ordinal": 1, "is_primary": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{department}");
    let department_id = field(&department, "id").to_owned();

    let mut input = sop_input("receiving-design", "receiving-sop-design");
    input["industry_id"] = json!(industry_id);
    input["department_id"] = json!(department_id);
    let (status, body) = running
        .invoke("procedures.ingest_sop", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "queued", "{body}");
    // The conversion is a queued job; its result names the design drafts.
    let ingest = run_conversion(&pg, seeded.tenant, run_id_of(&body))
        .await
        .expect("the queued conversion");
    let capability_id = ingest
        .capability_id
        .expect("the derived capability")
        .to_string();
    let agent_id = ingest.agent_id.expect("the derived agent").to_string();
    let job_id = ingest.job_id.expect("the derived job").to_string();

    // All three are drafts; the agent may never hold a tool the SOP asked for.
    let capability_status: String =
        sqlx::query_scalar("SELECT status FROM capability WHERE id = $1")
            .bind(uuid::Uuid::parse_str(&capability_id).expect("capability id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the capability row");
    assert_eq!(capability_status, "draft");
    let (agent_status, allowed): (String, Vec<String>) =
        sqlx::query_as("SELECT status, allowed_actions FROM capability_agent WHERE id = $1")
            .bind(uuid::Uuid::parse_str(&agent_id).expect("agent id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the agent row");
    assert_eq!(agent_status, "draft");
    assert!(allowed.is_empty(), "{allowed:?}");
    let job_status: String = sqlx::query_scalar("SELECT status FROM job_catalogue WHERE id = $1")
        .bind(uuid::Uuid::parse_str(&job_id).expect("job id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the job row");
    assert_eq!(job_status, "draft");
}

// ── P2 — the human publication gate ─────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_drafting_job_cannot_publish_its_own_procedure() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (base, draft_content) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    draft_content.lock().await.clone_from(&receiving_draft());
    let (status, body) = running
        .invoke(
            "procedures.ingest_sop",
            TOKEN,
            sop_input("receiving-gate", "receiving-sop-gate"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "queued", "{body}");
    let asset_id = field(&body, "source_asset_id").to_owned();
    let ingest = run_conversion(&pg, seeded.tenant, run_id_of(&body))
        .await
        .expect("the queued conversion");
    let process_id = ingest
        .process_id
        .expect("the prose conversion derives a process")
        .to_string();
    let procedure_id = ingest.procedure_id.to_string();
    let (status, body) = review_source(&running, &asset_id).await;
    assert_eq!(status, 200, "{body}");

    // The converted SOP judge is SOP-derived too: its own publish needs a human gate, and the
    // ingesting actor cannot supply one to itself.
    let (status, body) = running
        .invoke(
            "procedures.publish",
            TOKEN,
            json!({"procedure_id": procedure_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(
        body["type"].as_str().unwrap_or_default(),
        "approval_required",
        "{body}"
    );

    // The drafting caller (alice) attempts publication with no gate: refused, still a draft.
    let (status, body) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{body}");
    assert_eq!(
        body["type"].as_str().unwrap_or_default(),
        "approval_required",
        "{body}"
    );
    assert_eq!(process_row(&pg, &process_id).await.0, "draft");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_human_approval_publishes_the_procedure() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (base, draft_content) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    draft_content.lock().await.clone_from(&receiving_draft());
    let (status, body) = running
        .invoke(
            "procedures.ingest_sop",
            TOKEN,
            sop_input("receiving-publish", "receiving-sop-publish"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "queued", "{body}");
    let asset_id = field(&body, "source_asset_id").to_owned();
    let ingest = run_conversion(&pg, seeded.tenant, run_id_of(&body))
        .await
        .expect("the queued conversion");
    let process_id = ingest
        .process_id
        .expect("the prose conversion derives a process")
        .to_string();
    let procedure_id = ingest.procedure_id.to_string();
    assert_eq!(review_source(&running, &asset_id).await.0, 200);
    publish_judge(&running, &procedure_id).await;

    let approval = publish_gate(&running, &process_id).await;
    let (status, body) = running
        .invoke_approved(
            "processes.publish",
            TOKEN,
            json!({"process_id": process_id}),
            None,
            approval,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (process_status, _source, _pack, recorded_approval) = process_row(&pg, &process_id).await;
    assert_eq!(process_status, "published");
    assert_eq!(
        recorded_approval,
        Some(approval),
        "the approval is recorded"
    );
    // P1: the published READ VIEW names the approval and the source that authorised it.
    let (status, view) = running
        .invoke(
            "processes.get",
            TOKEN,
            json!({"process_id": process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let out = output(&view);
    assert_eq!(out["status"], "published", "{view}");
    assert_eq!(out["source_asset_id"], asset_id.as_str(), "{view}");
    assert_eq!(out["converter_version"], "prose@1", "{view}");
    assert_eq!(out["approval_id"], approval.to_string().as_str(), "{view}");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event WHERE type = 'process.published' AND aggregate_id = $1",
    )
    .bind(uuid::Uuid::parse_str(&process_id).expect("process id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the event count");
    assert_eq!(events, 1, "exactly one publication event");
}

// ── P4 — the PDDL run ───────────────────────────────────────────────────────────────────

/// A published hand-authored process with two PDDL steps, a card and its board.
///
/// `first_adds` is the first step's effect; `second_requires` is the second step's precondition.
async fn published_pddl_process(
    running: &support::Running,
    key: &str,
    first_adds: &[&str],
    second_requires: &str,
) -> (String, String) {
    let sop = support::publish_sop(running, &format!("{key}-sop")).await;
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": key,
                "title": format!("Process {key}"),
                "card_type_code": "feature",
                "steps": [
                    {
                        "action": "procedures.list",
                        "procedure_id": sop,
                        "input_template": {},
                        "action_text": "verify_stock",
                        "pddl_preconditions": [],
                        "pddl_effects": {"add": first_adds, "delete": []},
                    },
                    {
                        "action": "processes.list",
                        "procedure_id": sop,
                        "input_template": {},
                        "action_text": "put_away",
                        "pddl_preconditions": [second_requires],
                        "pddl_effects": {"add": ["stored"], "delete": []},
                    },
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let process_id = field(&body, "id").to_owned();
    let (status, body) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, project) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": format!("PDDL project {key}"), "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{project}");
    let project_id = field(&project, "id").to_owned();
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = output(&view)["boards"][0]["id"]
        .as_str()
        .expect("the project's board")
        .to_owned();
    let (status, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let active = board_active_lane(&board).expect("the board's active lane");
    let (status, card) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board_id,
                "list_id": active,
                "name": "A card to run the procedure",
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    let card_id = field(&card, "id").to_owned();
    (process_id, card_id)
}

/// Find the board's `active` list id from a `boards.get` answer.
fn board_active_lane(board: &Value) -> Option<String> {
    let lists = board
        .get("output")
        .unwrap_or(board)
        .get("lists")?
        .as_array()?;
    for entry in lists {
        let list = entry.get("list").unwrap_or(entry);
        if list.get("kind").and_then(Value::as_str) == Some("active") {
            return list.get("id").and_then(Value::as_str).map(str::to_owned);
        }
    }
    None
}

async fn start_run(
    running: &support::Running,
    card_id: &str,
    key: &str,
    binding: Option<(&str, &str)>,
) -> (u16, Value) {
    let mut input = json!({"card_id": card_id, "process_key": key, "inputs": {}});
    if let Some((binding_id, release_hash)) = binding {
        input["job_binding_id"] = json!(binding_id);
        input["release_hash"] = json!(release_hash);
    }
    let (status, _headers, body) = running
        .invoke_full(
            "process_runs.start",
            TOKEN,
            input,
            None,
            // No idempotency key: two starts in one test are two different attempts, and a
            // replayed key would return the first run instead of exercising the binding.
            None,
            None,
        )
        .await;
    (status, body)
}

/// Make a freshly created job live the way a tenant does (v1-w1a-4): the `status: "active"`
/// update opens the `job_activation` gate, and only a second principal's approval flips it.
async fn activate_job(running: &support::Running, job: &Value) {
    let job_id = field(job, "id").to_owned();
    let version = output(job)["version"]
        .as_i64()
        .expect("the created job's version");
    let (status, draft) = running
        .invoke(
            "job_catalogue.update",
            TOKEN,
            json!({"id": job_id, "version": version, "status": "active"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{draft}");
    assert_eq!(
        output(&draft)["status"],
        "draft",
        "activation waits for another principal: {draft}"
    );
    let (status, pending) = running
        .invoke(
            "approvals.list",
            TOKEN,
            json!({"status": "pending", "limit": 50}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{pending}");
    let gate = output(&pending)["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["gate"] == "job_catalogue.update" && item["kind"] == "job_activation")
        .unwrap_or_else(|| panic!("no pending activation gate in {pending}"));
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": gate["id"], "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");
    assert_eq!(output(&decided)["status"], "approved", "{decided}");
}

/// A job, its release and an APPROVED `procedure` binding pinned to `process_id`.
/// Returns `(binding_id, release_hash, binding_version)` — the version after activation, which
/// is what an `If-Match` on the retire must carry (v1-p44-2).
async fn bind_process(
    running: &support::Running,
    process_id: &str,
    tag: &str,
) -> (String, String, i64) {
    let (status, industry) = running
        .invoke(
            "industries.create",
            TOKEN,
            json!({"key": format!("logi-{tag}"), "name": format!("Logistics {tag}")}),
            None,
            None,
            None,
        )
        .await;
    assert!(status == 200 || status == 201, "{industry}");
    let industry_id = field(&industry, "id").to_owned();
    let (status, department) = running
        .invoke(
            "departments.create",
            TOKEN,
            json!({"name": format!("Receiving {tag}"), "industry_id": industry_id, "ordinal": 1, "is_primary": true}),
            None,
            None,
            None,
        )
        .await;
    assert!(status == 200 || status == 201, "{department}");
    let department_id = field(&department, "id").to_owned();
    let (status, job) = running
        .invoke(
            "job_catalogue.create",
            TOKEN,
            json!({
                "job_key": format!("job_{tag}"),
                "industry_id": industry_id,
                "family": "operations",
                "title": format!("Job {tag}"),
                "departments": [{"department_id": department_id, "ordinal": 1, "is_primary": true}],
            }),
            None,
            None,
            None,
        )
        .await;
    assert!(status == 200 || status == 201, "{job}");
    let job_id = field(&job, "id").to_owned();
    // v1-w1a-4 (T0): a draft job can neither publish a release nor bind one (`409
    // job_not_live`); create leaves it draft, so the fixture activates it first.
    activate_job(running, &job).await;
    let (status, release) = running
        .invoke(
            "job_releases.publish",
            TOKEN,
            json!({"job_id": job_id}),
            None,
            None,
            None,
        )
        .await;
    assert!(status == 200 || status == 201, "{release}");
    let release_id = field(&release, "id").to_owned();
    let (status, binding) = running
        .invoke(
            "job_bindings.create",
            TOKEN,
            json!({
                "job_id": job_id,
                "release_id": release_id,
                "executor_kind": "procedure",
                "process_id": process_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert!(status == 200 || status == 201, "{binding}");
    let binding_id = field(&binding, "id").to_owned();
    assert_eq!(
        output(&binding)["status"],
        "draft",
        "a binding is born draft (v1-p44-2): {binding}"
    );
    // v1-p44-2: the create opened the activation gate; a second principal approves it, and only
    // then is the binding usable by a run.
    let (status, gates) = running
        .invoke(
            "approvals.list",
            TOKEN,
            json!({"status": "pending", "limit": 50}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{gates}");
    let gate = output(&gates)["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["gate"] == "job_bindings.create" && item["kind"] == "job_binding")
        .unwrap_or_else(|| panic!("no pending binding gate in {gates}"));
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": gate["id"], "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");
    // Activation moves the version past the create's, so the caller's If-Match must be re-read.
    let (status, active) = running
        .invoke(
            "job_bindings.get",
            TOKEN,
            json!({"id": binding_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{active}");
    assert_eq!(output(&active)["status"], "active", "{active}");
    (
        binding_id,
        field(&binding, "release_hash").to_owned(),
        output(&active)["version"].as_i64().unwrap_or(2),
    )
}

/// Drive the run's steps exactly as the worker does: one `process.step` execution per position.
async fn drive_steps(pg: &support::Pg, seeded: &support::Seeded, run_id: &str, positions: &[i32]) {
    for position in positions {
        conveyor_actions::process::step::execute_step(
            &pg.runtime,
            seeded.tenant,
            "conveyor",
            uuid::Uuid::parse_str(run_id).expect("run id"),
            *position,
            1,
        )
        .await
        .expect("the step executes");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_bound_job_runs_the_pddl_steps() {
    let (pg, seeded, running) = fixture().await;
    let (process_id, card_id) =
        published_pddl_process(&running, "pddl-run", &["stock_verified"], "stock_verified").await;
    // The scenario's Given: a job binding pinned to the published procedure.
    let (binding_id, release_hash, binding_version) =
        bind_process(&running, &process_id, "run").await;
    let (status, body) = start_run(
        &running,
        &card_id,
        "pddl-run",
        Some((&binding_id, &release_hash)),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    let run_id = field(&body, "id").to_owned();
    // The run records the binding and the release it resolved.
    let pinned: (Option<uuid::Uuid>, Option<String>) =
        sqlx::query_as("SELECT job_binding_id, release_hash FROM run WHERE id = $1")
            .bind(uuid::Uuid::parse_str(&run_id).expect("run id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the run's binding pin");
    assert_eq!(
        pinned.0,
        Some(uuid::Uuid::parse_str(&binding_id).expect("binding id"))
    );
    assert_eq!(pinned.1.as_deref(), Some(release_hash.as_str()));
    drive_steps(&pg, &seeded, &run_id, &[1, 2]).await;

    // Every step is recorded with the fact state either side of it, in position order.
    let rows: Vec<(i32, String, Option<Value>, Option<Value>)> = sqlx::query_as(
        "SELECT position, status, pddl_state_before, pddl_state_after FROM run_step \
          WHERE run_id = $1 ORDER BY position",
    )
    .bind(uuid::Uuid::parse_str(&run_id).expect("run id"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("the run-step rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].1, "succeeded");
    assert_eq!(rows[0].2, Some(json!([])));
    assert_eq!(rows[0].3, Some(json!(["stock_verified"])));
    assert_eq!(rows[1].1, "succeeded");
    assert_eq!(rows[1].2, Some(json!(["stock_verified"])));
    assert_eq!(rows[1].3, Some(json!(["stock_verified", "stored"])));

    let run_status: String = sqlx::query_scalar("SELECT status FROM run WHERE id = $1")
        .bind(uuid::Uuid::parse_str(&run_id).expect("run id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the run row");
    assert_eq!(run_status, "succeeded");

    // A retired binding can never start another run (SPEC_V2 §4.4): the store resolves the pin
    // before the INSERT and refuses `409 job_binding_stale`.
    let (status, retired) = running
        .invoke(
            "job_bindings.retire",
            TOKEN,
            json!({"id": binding_id, "version": binding_version}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{retired}");
    let (status, body) = start_run(
        &running,
        &card_id,
        "pddl-run",
        Some((&binding_id, &release_hash)),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["type"].as_str().unwrap_or_default(),
        "job_binding_stale",
        "{body}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_false_precondition_stops_the_run() {
    let (pg, seeded, running) = fixture().await;
    // The first step establishes `dock_cleared`, the second needs `stock_verified`: the run must
    // stop at position 2 and never record position 3 (there is none) nor apply the effect.
    let (_process_id, card_id) =
        published_pddl_process(&running, "pddl-stop", &["dock_cleared"], "stock_verified").await;
    let (status, body) = start_run(&running, &card_id, "pddl-stop", None).await;
    assert_eq!(status, 201, "{body}");
    let run_id = field(&body, "id").to_owned();
    drive_steps(&pg, &seeded, &run_id, &[1]).await;
    // Position 2 fails deterministically; `execute_step` returns the failure to its caller (the
    // job), so the test asserts the recorded row rather than the returned error.
    let _ = conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        uuid::Uuid::parse_str(&run_id).expect("run id"),
        2,
        1,
    )
    .await;

    #[allow(clippy::type_complexity)]
    let rows: Vec<(i32, String, Option<String>, Option<Value>, Option<Value>)> = sqlx::query_as(
        "SELECT position, status, error, pddl_state_before, pddl_state_after FROM run_step \
          WHERE run_id = $1 ORDER BY position",
    )
    .bind(uuid::Uuid::parse_str(&run_id).expect("run id"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("the run-step rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].1, "succeeded");
    assert_eq!(rows[0].4, Some(json!(["dock_cleared"])));
    assert_eq!(rows[1].1, "failed");
    assert!(
        rows[1]
            .2
            .as_deref()
            .unwrap_or_default()
            .contains("pddl_precondition_false"),
        "{rows:?}"
    );
    // The failed step changed no state: its effect (`stored`) never holds and the trace is NULL.
    assert_eq!(rows[1].3, None);
    assert_eq!(rows[1].4, None);

    let run_status: String = sqlx::query_scalar("SELECT status FROM run WHERE id = $1")
        .bind(uuid::Uuid::parse_str(&run_id).expect("run id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the run row");
    assert_eq!(run_status, "failed");
}

// ── P5 — the source gate ────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unreviewed_source_cannot_bind() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (base, draft_content) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    draft_content.lock().await.clone_from(&receiving_draft());
    let (status, body) = running
        .invoke(
            "procedures.ingest_sop",
            TOKEN,
            sop_input("receiving-unsourced", "receiving-sop-unsourced"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "queued", "{body}");
    let asset_id = field(&body, "source_asset_id").to_owned();
    let ingest = run_conversion(&pg, seeded.tenant, run_id_of(&body))
        .await
        .expect("the queued conversion");
    let process_id = ingest
        .process_id
        .expect("the prose conversion derives a process")
        .to_string();

    // Publish is refused naming the unreviewed source — before any approval is considered.
    let (status, body) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["type"].as_str().unwrap_or_default(),
        "source.unapproved",
        "{body}"
    );
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&asset_id),
        "{body}"
    );

    // A binding cannot name the draft version at all — and a derived process is a draft for as
    // long as its source is unreviewed, so an unreviewed source's procedure can never be bound.
    // (The binding's own `source.unapproved` branch in the handler is defence in depth: a
    // published derived process always has an approved source, so no public path reaches it.)
    let (status, body) = running
        .invoke(
            "job_bindings.create",
            TOKEN,
            json!({
                "job_id": "0199c3c6-0000-7000-8000-000000000002",
                "release_id": "0199c3c6-0000-7000-8000-000000000003",
                "executor_kind": "procedure",
                "process_id": process_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["type"].as_str().unwrap_or_default(),
        "process.not_published",
        "{body}"
    );
    assert_eq!(process_row(&pg, &process_id).await.0, "draft");
}

/// SPEC_V2 §11.6 item 3: a procedure step that needs an operation with no tool opens a
/// tool-request card; a published toolkit version rebinds the step, and the procedure is
/// retryable. The SOP still grants nothing — the derived agent's ceiling stays empty.
/// @verify=RESB.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_operation_opens_a_tool_request_and_binds_once_published() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let tenant = seeded.tenant;

    // A project with one board lane: where a system-opened record is born.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("a scoped write");
    let project_id: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'sop-tool-requests', 'SOP tool requests') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("the project");
    let board_id: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Requests', 0) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the board");
    let _list_id: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 0, 'active') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(board_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the lane");
    // The dev seed carries only the three types a project start needs; the tenant catalogue's
    // `tool_request` type (seed/catalogue.json) is installed by the provisioning import.
    sqlx::query(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'tool_request', 'Tool request')",
    )
    .bind(tenant.as_uuid())
    .execute(&mut *tx)
    .await
    .expect("the tool_request card type");
    tx.commit().await.expect("commit the lane");

    let (base, draft_content) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    draft_content.lock().await.clone_from(&draft(
        vec![step(
            "procedures.list",
            "verify_stock",
            &[],
            &["stock_verified"],
            &[],
        )],
        &["shell.exec"],
    ));
    let mut input = sop_input("receiving-tool", "receiving-sop-tool");
    input["project_id"] = json!(project_id.to_string());
    let (status, body) = running
        .invoke("procedures.ingest_sop", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "queued", "{body}");
    // The action neither converts nor grants; the queued conversion opens the request.
    assert_eq!(
        output(&body)["requested_tools"],
        Value::Null,
        "the tool request is never echoed as a grant"
    );
    let ingest = run_conversion(&pg, seeded.tenant, run_id_of(&body))
        .await
        .expect("the queued conversion");
    let process_id = ingest
        .process_id
        .expect("the prose conversion derives a process")
        .to_string();
    let agent_id = ingest.agent_id.expect("the derived agent").to_string();

    // The request is a card: it names the operation, the process and the steps that wait.
    let (card_id, card_type, card_meta): (uuid::Uuid, String, Value) = sqlx::query_as(
        "SELECT c.id, t.code, c.meta
           FROM card c JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.tenant_id = $1 AND c.board_id = $2 AND c.archived_at IS NULL
            AND t.code = 'tool_request'",
    )
    .bind(tenant.as_uuid())
    .bind(board_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the tool-request card");
    assert_eq!(card_type, "tool_request", "{card_type}");
    assert_eq!(card_meta["tool"], "shell.exec", "{card_meta}");
    assert_eq!(card_meta["process_id"], process_id, "{card_meta}");
    assert_eq!(card_meta["process_key"], "receiving-tool", "{card_meta}");
    assert!(
        !card_meta["steps"]
            .as_array()
            .expect("the card names its steps")
            .is_empty(),
        "{card_meta}"
    );
    assert_eq!(card_meta["state"], "open", "{card_meta}");
    // A human intake's card keeps its author: the job preserves the caller's actor kind
    // (`cards.create` drops `created_by` only for a service context).
    let created_by: Option<uuid::Uuid> =
        sqlx::query_scalar("SELECT created_by FROM card WHERE id = $1")
            .bind(card_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the card's author");
    assert_eq!(
        created_by,
        Some(seeded.user_id),
        "a human intake's tool-request card keeps its author"
    );

    // The agent holds nothing — a request is not a grant.
    let allowed: Vec<String> =
        sqlx::query_scalar("SELECT allowed_actions FROM capability_agent WHERE id = $1")
            .bind(uuid::Uuid::parse_str(&agent_id).expect("agent id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the agent row");
    assert!(allowed.is_empty(), "{allowed:?}");

    // Validation passes and names the open request: the procedure is not dead-ended.
    let (status, body) = running
        .invoke(
            "procedures.validate",
            TOKEN,
            json!({"process_id": process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let checks = output(&body)["checks"]
        .as_array()
        .expect("the checks")
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        checks.contains("1 tool request(s) open") && checks.contains(&card_id.to_string()),
        "{checks}"
    );

    // A development job publishes the toolkit version that provides the operation.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("a scoped write");
    let toolkit_id: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status)
         VALUES ($1, 'shell', 1, 'Shell tools', 'shell', 'none', 'platform', 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("the published toolkit");
    sqlx::query(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                           handler_action, status)
         VALUES ($1, $2, 'exec', '{}'::jsonb, 'read', 30, 'tools.dispatch', 'published')",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .execute(&mut *tx)
    .await
    .expect("the published tool");
    tx.commit().await.expect("commit the publication");

    // Retry: the step now resolves to the immutable pin, and no request is open.
    let (status, body) = running
        .invoke(
            "procedures.validate",
            TOKEN,
            json!({"process_id": process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let checks = output(&body)["checks"]
        .as_array()
        .expect("the checks")
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        checks.contains("shell.exec -> shell.exec v1"),
        "the step does not name its published pin: {checks}"
    );
    assert!(
        !checks.contains("tool request(s) open"),
        "the request is still open after the publication: {checks}"
    );

    // The ceiling is unchanged: the publication is not a grant to the derived agent.
    let allowed_after: Vec<String> =
        sqlx::query_scalar("SELECT allowed_actions FROM capability_agent WHERE id = $1")
            .bind(uuid::Uuid::parse_str(&agent_id).expect("agent id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the agent row");
    assert!(allowed_after.is_empty(), "the ceiling is unchanged");
}

// ── v1-p56-1 / v1-p56-2: the policy-resolved review gate and the batch intake (§5.6) ─────
//
// The review gate is exercised through `conveyor_actions::invoke` — the one entry every
// transport uses — because a machine decider over HTTP is closed earlier, by the channel
// allowlist (a fail-closed guard, not this finding). `Authority::Internal` with a non-human
// `actor_kind` is how the engine's own job and agent executors reach an internal action.

use conveyor_actions::{Authority, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;

/// A direct invocation as an admin caller (`gate_policy.rs`'s builder).
fn request(actor: uuid::Uuid, action: &str, input: Value, actor_kind: &str) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: actor_kind.to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: if actor_kind == "user" {
            Authority::Role
        } else {
            Authority::Internal
        },
        request_id: Some(format!("rid-sop-review-{action}")),
        trace_id: Some(format!("trace-sop-review-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn review_direct(
    pg: &support::Pg,
    seeded: &support::Seeded,
    actor: uuid::Uuid,
    actor_kind: &str,
    input: Value,
) -> Result<InvokeOutcome, conveyor_actions::ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(actor, "procedures.review_source", input, actor_kind),
    )
    .await
}

/// The seeded second admin (`dev:reviewer`), a real `app_user` distinct from the supplier.
async fn reviewer_id(pg: &support::Pg) -> uuid::Uuid {
    sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = 'dev:reviewer'")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the seeded reviewer")
}

/// The tenant's decision about who may decide the source-review gate (§5.4 / migration 0093).
async fn declare_review_gate(pg: &support::Pg, seeded: &support::Seeded, approver_kind: &str) {
    sqlx::query(
        "INSERT INTO approval_policy
             (tenant_id, action, approval, self_approval, approver_kind, conditions,
              required_decisions, updated_by)
         VALUES ($1, 'procedures.review_source', 'required', 'forbidden', $2, '{}'::jsonb, 1, $3)
         ON CONFLICT (tenant_id, action) DO UPDATE
            SET approver_kind = excluded.approver_kind, updated_by = excluded.updated_by",
    )
    .bind(seeded.tenant_id)
    .bind(approver_kind)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("declare the source-review gate");
}

/// A published decision document under a governance project: the owner's standing delegation.
async fn published_delegation(pg: &support::Pg, seeded: &support::Seeded) -> uuid::Uuid {
    let project: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, 'P0', 'Programme definition') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the governance project");
    sqlx::query_scalar(
        "INSERT INTO document
             (tenant_id, project_id, title, kind, status, category, publishable,
              published_at, published_by)
         VALUES ($1, $2, 'Standing delegation', 'document', 'active', 'decision', true,
                 now(), $3)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the published delegation")
}

/// Ingest one SOP through the real HTTP surface as the seeded admin.
async fn ingest_over_http(
    running: &support::Running,
    process_key: &str,
    source_key: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "procedures.ingest_sop",
            TOKEN,
            sop_input(process_key, source_key),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "queued", "{body}");
    field(&body, "source_asset_id").to_owned()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_machine_cannot_review_a_source_without_a_policy() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (base, draft) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    draft.lock().await.clone_from(&receiving_draft());
    let asset_id = ingest_over_http(&running, "machine-review", "machine-review-sop").await;
    let agent = reviewer_id(&pg).await;

    let refused = review_direct(
        &pg,
        &seeded,
        agent,
        "agent",
        json!({"asset_id": asset_id, "decision": "approve", "note": "a machine"}),
    )
    .await
    .expect_err("a machine cannot review by default");
    assert_eq!(refused.code, "source.review_gate_refused", "{refused:?}");
    assert_eq!(refused.status, 403);
    let (_, state, _) = asset_row(&pg, &asset_id).await;
    assert_eq!(state, "draft", "a refused review writes nothing");

    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_policy_naming_the_agent_admits_it() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    declare_review_gate(&pg, &seeded, "agent").await;
    let (base, draft) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    draft.lock().await.clone_from(&receiving_draft());
    let asset_id = ingest_over_http(&running, "policy-review", "policy-review-sop").await;
    let agent = reviewer_id(&pg).await;

    let ok = review_direct(
        &pg,
        &seeded,
        agent,
        "agent",
        json!({"asset_id": asset_id, "decision": "approve", "note": "the tenant's policy names an agent"}),
    )
    .await
    .expect("the tenant's policy admits an agent");
    assert_eq!(ok.status, 200, "{}", ok.body);
    let (_, state, meta) = asset_row(&pg, &asset_id).await;
    assert_eq!(state, "approved");
    assert_eq!(meta["review"]["kind"], "agent");

    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_delegated_rule_review_is_admitted() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    declare_review_gate(&pg, &seeded, "rule").await;
    let delegation = published_delegation(&pg, &seeded).await;
    let (base, draft) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    draft.lock().await.clone_from(&receiving_draft());
    let asset_id = ingest_over_http(&running, "delegated-review", "delegated-review-sop").await;
    let reviewer = reviewer_id(&pg).await;

    // A delegation that names nothing is refused: the reference is validated, not trusted.
    let bogus = review_direct(
        &pg,
        &seeded,
        reviewer,
        "user",
        json!({
            "asset_id": asset_id,
            "decision": "approve",
            "note": "a delegation that does not exist",
            "delegation_ref": uuid::Uuid::now_v7().to_string(),
        }),
    )
    .await
    .expect_err("an unknown delegation is refused");
    assert_eq!(bogus.code, "delegation_ref_invalid", "{bogus:?}");

    let ok = review_direct(
        &pg,
        &seeded,
        reviewer,
        "user",
        json!({
            "asset_id": asset_id,
            "decision": "approve",
            "note": "the rule path approves under the delegation",
            "delegation_ref": delegation.to_string(),
        }),
    )
    .await
    .expect("a published delegation admits the rule act");
    assert_eq!(ok.status, 200, "{}", ok.body);
    let (_, state, meta) = asset_row(&pg, &asset_id).await;
    assert_eq!(state, "approved");
    assert_eq!(meta["review"]["kind"], "rule");
    assert_eq!(meta["review"]["delegation_ref"], delegation.to_string());

    running.shutdown().await;
}

/// A draft with no derived capability, agent or job: two of them in one tenant share no unique
/// key beyond the process key and the source key the test names, so a batch can run them.
fn plain_draft() -> String {
    json!({
        "domain": "(define (domain receiving) (:requirements :strips :typing))",
        "init": [],
        "steps": [step("procedures.list", "verify_stock", &[], &["stock_verified"], &[])],
        "capability": Value::Null,
        "agent": Value::Null,
        "job": Value::Null,
        "requested_tools": [],
    })
    .to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_two_source_batch_drafts_and_publishes_nothing() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (base, draft) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    draft.lock().await.clone_from(&plain_draft());

    let (status, body) = running
        .invoke(
            "procedures.ingest_batch",
            TOKEN,
            json!({"items": [
                sop_input("batch-one", "batch-one-sop"),
                sop_input("batch-two", "batch-two-sop"),
            ]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let out = output(&body);
    assert_eq!(out["drafted"], 2, "{body}");
    assert_eq!(out["refused"], 0, "{body}");
    assert_eq!(out["published"], 0, "{body}");
    let items = out["items"].as_array().expect("items");
    assert_eq!(items.len(), 2);
    for item in items {
        assert_eq!(item["outcome"], "queued", "{body}");
        assert_eq!(item["draft"]["state"], "queued", "{body}");
        // Each item's conversion is its own authoring run; running it lands the draft the batch
        // never publishes.
        let run_id = item["draft"]["run_id"]
            .as_str()
            .expect("the authoring run id");
        let ingest = run_conversion(
            &pg,
            seeded.tenant,
            uuid::Uuid::parse_str(run_id).expect("run id"),
        )
        .await
        .expect("the queued conversion");
        let process_id = ingest
            .process_id
            .expect("the prose conversion derives a process")
            .to_string();
        let (state, _, _, _) = process_row(&pg, &process_id).await;
        assert_eq!(state, "draft", "a batch never publishes: {process_id}");
    }

    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_batch_item_leaves_no_partial_rows() {
    let _env = ENV_LOCK.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (base, draft) = stub_inference().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    draft.lock().await.clone_from(&plain_draft());
    // The first intake records a source whose key the batch's second item repeats; its queued
    // conversion is run so the earlier work is a real draft the refused item cannot disturb.
    let (status, body) = running
        .invoke(
            "procedures.ingest_sop",
            TOKEN,
            sop_input("batch-dup", "batch-dup-sop"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let first = run_conversion(&pg, seeded.tenant, run_id_of(&body))
        .await
        .expect("the first conversion");
    assert_eq!(
        process_row(
            &pg,
            &first
                .process_id
                .expect("the prose conversion derives a process")
                .to_string()
        )
        .await
        .0,
        "draft"
    );

    let (status, body) = running
        .invoke(
            "procedures.ingest_batch",
            TOKEN,
            json!({"items": [
                sop_input("batch-ok", "batch-ok-sop"),
                sop_input("batch-dup", "batch-dup-sop"),
            ]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let out = output(&body);
    assert_eq!(out["drafted"], 1, "{body}");
    assert_eq!(out["refused"], 1, "{body}");
    let items = out["items"].as_array().expect("items");
    assert_eq!(items[0]["outcome"], "queued", "{body}");
    assert_eq!(items[1]["outcome"], "refused", "{body}");
    // Intake now refuses only its own writes: the second item's source key is already recorded,
    // so its asset insert conflicts and its savepoint rolls the attempt back.
    assert!(
        items[1]["refusal"]
            .as_str()
            .unwrap_or_default()
            .contains("source.conflict"),
        "{body}"
    );
    // The refused item leaves no second row behind: the one asset with its key is the first
    // intake's.
    let assets: i64 = sqlx::query_scalar("SELECT count(*) FROM governed_asset WHERE key = $1")
        .bind("batch-dup-sop")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the asset count");
    assert_eq!(assets, 1, "a refused item leaves no partial rows");
    // The item before it stands once its authoring run converts.
    let run_id = items[0]["draft"]["run_id"]
        .as_str()
        .expect("the authoring run id");
    let queued_item = run_conversion(
        &pg,
        seeded.tenant,
        uuid::Uuid::parse_str(run_id).expect("run id"),
    )
    .await
    .expect("the batch item's conversion");
    let (state, _, _, _) = process_row(
        &pg,
        &queued_item
            .process_id
            .expect("the prose conversion derives a process")
            .to_string(),
    )
    .await;
    assert_eq!(state, "draft");

    running.shutdown().await;
}
