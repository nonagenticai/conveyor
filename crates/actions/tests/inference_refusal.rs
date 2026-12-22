//! conveyor#1660 — a refused inference call leaves a classified `inference_call` row.
//!
//! `cargo test -p conveyor-actions --test inference_refusal -- --nocapture`.
//!
//! One binary because `CONVEYOR_EXTERNAL_INFERENCE_URL` is process-global: every test that binds
//! it holds [`STUBS`].
//!
//! @verify=REFCAP.1 — a 401 entitlement refusal fails the run, writes exactly one ledger row
//! (`outcome = refused`, `status_code = 401`, `cause = entitlement`, `caller_kind = agent_run`,
//! the run id set), stores no byte of the provider's body in any column, and names the cause in
//! the run's `error_message`.
//!
//! @verify=REFCAP.2 — a 502 outage stays retryable (the run is still `running`) and writes one
//! row (`outcome = error`, `status_code = 502`, `cause = outage`); a transport failure to an
//! unreachable endpoint writes one row with a NULL status and `cause = outage`; neither creates
//! a triage (`coach_interruption`) or verdict (`decision`) row.

use crate::support;

use std::sync::{Arc, Mutex};

use conveyor_domain::TenantId;
use conveyor_domain::executor::ExecutorKind;
use conveyor_store::begin_scoped;
use conveyor_store::organisation::{
    NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx, job_create_tx,
    job_release_publish_tx,
};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const SECOND_TOKEN: &str = "dev:bob";
const APP_KEY: &str = "conveyor";
/// The provider's body carries this. It must never reach a stored column.
const SENTINEL: &str = "upstream-secret-body-sentinel";

/// Serialises every test that binds the process-global stub URL.
static STUBS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::Seeded, support::Running) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, seeded, running)
}

async fn board_and_lane(running: &support::Running, token: &str) -> (String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            token,
            json!({"title": format!("Refusal {}", Uuid::now_v7().simple()), "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let (status, view) = running
        .invoke(
            "projects.get",
            token,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            token,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    (board_id, text(&lane["list"], "id"))
}

async fn create_card(running: &support::Running, token: &str, board: &str, lane: &str) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            token,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Card {}", Uuid::now_v7().simple()),
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    text(output(&created), "id")
}

async fn seed_agent(
    pg: &support::Pg,
    seeded: &support::Seeded,
    prompt_ref: Option<&str>,
    model_ref: &str,
) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (capability_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'cap.runtime', 'Runtime', 'active') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("capability");
    let (agent_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, allowed_actions,
              max_iterations, timeout_secs)
         VALUES ($1, $2, 'runtime', 'tool_agent', 'active', $3, $4, '{}', 3, 60)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(capability_id)
    .bind(model_ref)
    .bind(prompt_ref)
    .fetch_one(&mut *tx)
    .await
    .expect("agent");
    tx.commit().await.expect("commit");
    (capability_id, agent_id)
}

async fn seed_job(
    pg: &support::Pg,
    seeded: &support::Seeded,
    key: &str,
    definition: Value,
) -> (Uuid, Uuid) {
    // An internal-agent run must declare its spend ceiling before it may start (invoke.rs,
    // `budget_missing`); the release's anatomy is where it is declared.
    let mut definition = definition;
    if definition.get("limits").is_none() {
        definition["limits"] = json!({"cost_budget_usd": 100});
    }
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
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
    let department = conveyor_store::actions::department_create(
        &mut tx,
        seeded.tenant,
        &conveyor_store::actions::NewDepartment {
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
            title: "Refusal job".to_owned(),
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

async fn bind(
    pg: &support::Pg,
    seeded: &support::Seeded,
    job: Uuid,
    release: Uuid,
    agent: Uuid,
    capability: Uuid,
) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let binding = job_binding_create_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::organisation::NewBinding {
            job_id: job,
            release_id: release,
            executor_kind: ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(agent),
            capability_id: Some(capability),
            // An internal-agent run requires a declared spend ceiling (§7.5, D45).
            meta: json!({"limits": {"cost_budget_usd": 1.0}}),
            status: conveyor_domain::organisation::BindingStatus::Active,
        },
        &conveyor_domain::executor::Registry::builtin(),
    )
    .await
    .expect("binding");
    tx.commit().await.expect("commit");
    binding.id
}

async fn start_run(running: &support::Running, token: &str, card: &str, binding: Uuid) -> Uuid {
    let (status, created) = running
        .invoke(
            "runs.create",
            token,
            json!({ "card_id": card, "job_binding_id": binding }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    Uuid::parse_str(&text(output(&created), "id")).expect("a run id")
}

/// Execute a run that must record its failure itself and return success.
async fn execute(pg: &support::Pg, seeded: &support::Seeded, run: Uuid) {
    conveyor_actions::executor::execute_run(&pg.runtime, seeded.tenant, APP_KEY, run)
        .await
        .expect("run.execute");
}

/// Execute a run that must stay retryable: the executor reports a retryable failure and the run
/// keeps its `running` status for the queue to pick up again.
async fn execute_retryable(pg: &support::Pg, seeded: &support::Seeded, run: Uuid) {
    let failure = conveyor_actions::executor::execute_run(&pg.runtime, seeded.tenant, APP_KEY, run)
        .await
        .expect_err("an outage leaves the run retryable");
    assert!(
        failure.retryable,
        "the queue retries the run: {}",
        failure.detail
    );
}

async fn scalar<T>(pg: &support::Pg, tenant: TenantId, sql: &str, run: Uuid) -> T
where
    T: for<'r> sqlx::Decode<'r, sqlx::Postgres> + sqlx::Type<sqlx::Postgres> + Send + Unpin,
{
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let value = sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .bind(tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("scalar");
    tx.commit().await.expect("commit");
    value
}

/// A router stub answering every completion with `status` and a body carrying [`SENTINEL`],
/// counting the calls it saw.
async fn stub_refusing(status: u16) -> (String, Arc<Mutex<usize>>) {
    let hits: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    let state = hits.clone();
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move || {
            let state = state.clone();
            async move {
                *state.lock().expect("hits") += 1;
                (
                    axum::http::StatusCode::from_u16(status).expect("a valid status"),
                    axum::Json(json!({
                        "error": {
                            "message": SENTINEL,
                            "type": "invalid_request_error"
                        }
                    })),
                )
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind router stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits)
}

/// Every ledger row the run wrote, as the whole stored document.
async fn inference_rows(pg: &support::Pg, tenant: TenantId, run: Uuid) -> Vec<Value> {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let rows: Vec<Value> = sqlx::query_scalar(
        "SELECT to_jsonb(ic) FROM inference_call ic
          WHERE tenant_id = $1 AND run_id = $2
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(run)
    .fetch_all(&mut *tx)
    .await
    .expect("inference rows");
    tx.commit().await.expect("commit");
    rows
}

/// The run's status and error message.
async fn run_state(pg: &support::Pg, tenant: TenantId, run: Uuid) -> (String, Option<String>) {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let row: (String, Option<String>) =
        sqlx::query_as("SELECT status, error_message FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(run)
            .fetch_one(&mut *tx)
            .await
            .expect("run");
    tx.commit().await.expect("commit");
    row
}

/// No text in the document may equal or contain the provider's body.
fn assert_no_sentinel(value: &Value, path: &str) {
    match value {
        Value::String(text) => assert!(
            !text.contains(SENTINEL),
            "{path} stored the provider's body: {text}"
        ),
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                assert_no_sentinel(item, &format!("{path}[{index}]"));
            }
        }
        Value::Object(members) => {
            for (member, item) in members {
                assert_no_sentinel(item, &format!("{path}.{member}"));
            }
        }
        _ => {}
    }
}

/// The interruption-free harness: a refused model call is not a triage row and never a gate
/// verdict, so nothing marks the run failed besides the executor's own record.
async fn assert_no_triage_or_verdict(pg: &support::Pg, tenant: TenantId, run: Uuid) {
    let interruptions: i64 = scalar(
        pg,
        tenant,
        "SELECT count(*) FROM coach_interruption WHERE tenant_id = $1 AND failed_run_id = $2",
        run,
    )
    .await;
    assert_eq!(interruptions, 0, "no triage row is opened by the harness");
    let verdicts: i64 = scalar(
        pg,
        tenant,
        "SELECT count(*) FROM decision WHERE tenant_id = $1 AND card_id = \
         (SELECT card_id FROM run WHERE tenant_id = $1 AND id = $2)",
        run,
    )
    .await;
    assert_eq!(verdicts, 0, "the refusal never reaches a gate verdict");
}

/// @verify=REFCAP.1 — a 401 refusal fails the run, writes one classified row, keeps the
/// provider's body out of every stored column, and names the cause in the run's message.
#[tokio::test]
async fn a_401_entitlement_refusal_leaves_one_classified_row_and_no_body() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, hits) = stub_refusing(401).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "refusal_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release", "title": "Refusal job", "charter": "write a draft"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running, TOKEN).await;
    let card = create_card(&running, TOKEN, &board, &lane).await;
    let run = start_run(&running, TOKEN, &card, binding).await;

    execute(&pg, &seeded, run).await;

    assert_eq!(*hits.lock().expect("hits"), 1, "the stub saw one call");
    let (status, error_message) = run_state(&pg, seeded.tenant, run).await;
    assert_eq!(status, "failed", "a 4xx refusal is terminal for the run");
    assert!(
        error_message
            .as_deref()
            .is_some_and(|message| message.contains("entitlement")),
        "the run names the cause: {error_message:?}"
    );

    let rows = inference_rows(&pg, seeded.tenant, run).await;
    assert_eq!(rows.len(), 1, "exactly one refusal row: {rows:?}");
    let row = &rows[0];
    assert_eq!(row["outcome"].as_str(), Some("refused"));
    assert_eq!(row["status_code"].as_i64(), Some(401));
    assert_eq!(row["cause"].as_str(), Some("entitlement"));
    assert_eq!(row["caller_kind"].as_str(), Some("agent_run"));
    assert_eq!(
        row["run_id"].as_str(),
        Some(run.to_string().as_str()),
        "the run join key is set: {row:?}"
    );
    assert_no_sentinel(row, "inference_call");
    assert_no_triage_or_verdict(&pg, seeded.tenant, run).await;
}

/// @verify=REFCAP.2 — a 502 outage stays retryable and records `error`/502/`outage`; a
/// transport failure records `error`/NULL/`outage`; neither creates a triage or verdict row.
#[tokio::test]
async fn a_502_and_an_unreachable_endpoint_record_outage_rows_without_failing_the_run() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;

    // 1) The provider answers 502: an outage, so the run stays retryable.
    let (router, hits) = stub_refusing(502).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "outage_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running, TOKEN).await;
    let card = create_card(&running, TOKEN, &board, &lane).await;
    let run = start_run(&running, TOKEN, &card, binding).await;

    execute_retryable(&pg, &seeded, run).await;

    assert_eq!(*hits.lock().expect("hits"), 1, "the stub saw one call");
    let (status, _) = run_state(&pg, seeded.tenant, run).await;
    assert_eq!(
        status, "running",
        "a 5xx is retried and the run is not failed by the harness"
    );
    let rows = inference_rows(&pg, seeded.tenant, run).await;
    assert_eq!(rows.len(), 1, "exactly one refusal row: {rows:?}");
    let row = &rows[0];
    assert_eq!(row["outcome"].as_str(), Some("error"));
    assert_eq!(row["status_code"].as_i64(), Some(502));
    assert_eq!(row["cause"].as_str(), Some("outage"));
    assert_no_sentinel(row, "inference_call");
    assert_no_triage_or_verdict(&pg, seeded.tenant, run).await;

    // 2) A second tenant whose endpoint never answers: no status, still an outage.
    let second = support::seed(&pg, "dev-b", "bob", "Bob").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    support::register_service_endpoint(
        &pg,
        second.tenant,
        "llm_medium",
        "http://127.0.0.1:1",
        None,
    )
    .await;
    let (capability, agent) = seed_agent(&pg, &second, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &second,
        "unreachable_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release"}),
    )
    .await;
    let binding = bind(&pg, &second, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running, SECOND_TOKEN).await;
    let card = create_card(&running, SECOND_TOKEN, &board, &lane).await;
    let run = start_run(&running, SECOND_TOKEN, &card, binding).await;

    execute_retryable(&pg, &second, run).await;

    let (status, _) = run_state(&pg, second.tenant, run).await;
    assert_eq!(
        status, "running",
        "a transport failure is retried and the run is not failed by the harness"
    );
    let rows = inference_rows(&pg, second.tenant, run).await;
    assert_eq!(rows.len(), 1, "exactly one refusal row: {rows:?}");
    let row = &rows[0];
    assert_eq!(row["outcome"].as_str(), Some("error"));
    assert!(row["status_code"].is_null(), "no status was seen: {row:?}");
    assert_eq!(row["cause"].as_str(), Some("outage"));
    assert_no_sentinel(row, "inference_call");
    assert_no_triage_or_verdict(&pg, second.tenant, run).await;
}

/// @verify=REFRETRY.1 — a 429 asks for a wait, so the ledger says outage AND the run retries.
///
/// Before #1697 a 429 left the 4xx arm as a 422: the ledger row said `outage` while the executor
/// failed the run as a verdict. The transient statuses (408/425/429) now leave the arm as a
/// retryable 503, so the row and the run agree.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_429_throttle_stays_retryable_and_records_an_outage() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, hits) = stub_refusing(429).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "throttle_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running, TOKEN).await;
    let card = create_card(&running, TOKEN, &board, &lane).await;
    let run = start_run(&running, TOKEN, &card, binding).await;

    execute_retryable(&pg, &seeded, run).await;

    let (status, _) = run_state(&pg, seeded.tenant, run).await;
    assert_eq!(
        status, "running",
        "a throttle is an outage the executor retries, never a failed verdict"
    );
    let rows = inference_rows(&pg, seeded.tenant, run).await;
    assert_eq!(rows.len(), 1, "exactly one refusal row: {rows:?}");
    let row = &rows[0];
    assert_eq!(row["outcome"].as_str(), Some("error"));
    assert_eq!(row["status_code"].as_i64(), Some(429));
    assert_eq!(row["cause"].as_str(), Some("outage"));
    assert_no_sentinel(row, "inference_call");
    assert_no_triage_or_verdict(&pg, seeded.tenant, run).await;
    assert_eq!(
        *hits.lock().expect("the stub hits"),
        1,
        "one call, then the retry is owed"
    );
}

/// @verify=REFTIME.1 — the client-side deadline is the same outage: `timeout`, no status, cause.
///
/// A direct `inference.chat` call under an 800 ms override against a stub that never answers: the
/// action's own deadline fires (not the outer caller's), so the refusal row is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_client_side_timeout_records_a_timeout_outage_row() {
    let _guard = STUBS.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(|| async {
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
            axum::Json(json!({"choices": [], "usage": {"total_tokens": 1}}))
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the silent stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;

    let request = conveyor_actions::InvokeRequest {
        credential_alias: None,
        action: "inference.chat".to_owned(),
        input: json!({"messages": [{"role": "user", "content": "the timeout leg"}]}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: conveyor_auth::Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-timeout".to_owned()),
        trace_id: Some("trace-timeout".to_owned()),
        depth: 0,
        app_key: APP_KEY.to_owned(),
        usage: Some(conveyor_actions::UsageContext {
            caller_kind: conveyor_domain::inference::CallerKind::Other,
            run_id: None,
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            benchmark_case_id: None,
            call_role: None,
            prompt_ref: None,
            prompt_version: None,
            prompt_sha256: None,
            correlation_id: Some("corr-timeout".to_owned()),
        }),
    };
    let error = conveyor_actions::invoke_with_timeout(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request,
        Some(800),
        conveyor_actions::build::BuildIdentity::from_lookup(|_| None),
        conveyor_actions::sources::IntegrationSources::from_lookup(|_| None),
    )
    .await
    .expect_err("the deadline expires");
    assert_eq!(error.code, "action-timeout", "{error:?}");

    let row: Value = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the ledger read");
        sqlx::query_scalar(
            "SELECT to_jsonb(ic) FROM inference_call ic
              WHERE tenant_id = $1 AND caller_kind = 'other'
              ORDER BY created_at DESC LIMIT 1",
        )
        .bind(seeded.tenant.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .expect("the timeout row")
    };
    assert_eq!(row["outcome"].as_str(), Some("timeout"));
    assert!(row["status_code"].is_null(), "no status was seen: {row:?}");
    assert_eq!(row["cause"].as_str(), Some("outage"));
    assert_no_sentinel(&row, "inference_call");
}
