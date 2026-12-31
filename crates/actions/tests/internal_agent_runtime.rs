//! S21 step 4 — the `internal_agent` run executes end to end (issue #581).
//!
//! `cargo test -p conveyor-actions --test internal_agent_runtime -- --nocapture`.
//!
//! One binary because `CONVEYOR_EXTERNAL_INFERENCE_URL` and `CONVEYOR_EXTERNAL_LAYA_URL` are
//! process-global: every test that binds them holds [`STUBS`].
//!
//! Proves: the release's model and recipe are the ones used; the prompt is the compiled one; the
//! output is an unattached draft; no policy means no laya call; a policy records one decision and
//! one `run_step.judge`; a refusal fails the run; an outage fails closed.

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
const APP_KEY: &str = "conveyor";

/// Serialises every test that binds the process-global stub URLs.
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

async fn board_and_lane(running: &support::Running) -> (String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": format!("Runtime {}", Uuid::now_v7().simple()), "project_type_code": "delivery"}),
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
            TOKEN,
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
            TOKEN,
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

async fn create_card(running: &support::Running, board: &str, lane: &str) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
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
    // `budget_missing`); the release's anatomy is where it is declared. A test that cares about
    // the ceiling passes its own `limits`; every other test gets a budget it cannot exhaust.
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
            title: "Runtime job".to_owned(),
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

async fn start_run(running: &support::Running, card: &str, binding: Uuid) -> Uuid {
    let (status, created) = running
        .invoke(
            "runs.create",
            TOKEN,
            json!({ "card_id": card, "job_binding_id": binding }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    Uuid::parse_str(&text(output(&created), "id")).expect("a run id")
}

async fn execute(pg: &support::Pg, seeded: &support::Seeded, run: Uuid) {
    conveyor_actions::executor::execute_run(&pg.runtime, seeded.tenant, APP_KEY, run)
        .await
        .expect("run.execute");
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

/// A router stub answering one short assistant message and recording every requested model.
async fn stub_router() -> (String, Arc<Mutex<Vec<String>>>) {
    let models: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let state = models.clone();
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let state = state.clone();
            async move {
                if let Some(model) = body.get("model").and_then(Value::as_str) {
                    state.lock().expect("models").push(model.to_owned());
                }
                axum::Json(json!({
                    "id": "chatcmpl-runtime",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": "the runtime draft"},
                        "finish_reason": "stop"
                    }],
                    "usage": {"total_tokens": 7}
                }))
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
    (base, models)
}

/// A laya stub answering `answers.accept.score` from the test, recording hits.
async fn stub_laya(score: Option<f64>) -> (String, Arc<Mutex<usize>>) {
    let hits: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    let state = hits.clone();
    let app = axum::Router::new().route(
        "/v1/systemone",
        axum::routing::post(move || {
            let state = state.clone();
            async move {
                *state.lock().expect("hits") += 1;
                // The ladder's question key is `decision` (DECISION_QUESTION): the executor
                // prepares and classifies the ladder's own document, so the stub answers the
                // key that document carries.
                match score {
                    Some(score) => axum::Json(json!({
                        "answers": {"decision": {"score": score, "reason": "the stub's verdict"}}
                    })),
                    None => axum::Json(json!({"answers": {"decision": {"error": "unavailable"}}})),
                }
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind laya stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits)
}

/// Seal the tenant's `decision_model.token`, so `laya.judge` reaches the stub instead of failing closed.
async fn seal_laya_token(pg: &support::Pg, seeded: &support::Seeded) {
    seal_laya_token_with(pg, seeded, b"test-laya-token").await;
}

/// Seal a specific token; the live proof seals the estate's real one.
async fn seal_laya_token_with(pg: &support::Pg, seeded: &support::Seeded, token: &[u8]) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "decision_model.token",
        token,
        "tenant",
    )
    .await
    .expect("seal the laya token");
    tx.commit().await.expect("commit the laya token");
}

/// Seal the inference-router bearer. `llm_medium.token` is the name the inference client resolves
/// (`crates/actions/src/integrations/inference.rs:37`); sealing only `decision_model.token` leaves the
/// model leg unauthenticated.
async fn seal_inference_token_with(pg: &support::Pg, seeded: &support::Seeded, token: &[u8]) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "llm_medium.token",
        token,
        "tenant",
    )
    .await
    .expect("seal the inference token");
    tx.commit().await.expect("commit the inference token");
}

async fn seed_policy(
    pg: &support::Pg,
    seeded: &support::Seeded,
    threshold: f64,
    fail_policy: &str,
    action: &str,
) {
    sqlx::query("INSERT INTO laya_inference_config (tenant_id, model_ref) VALUES ($1, 'system-1')")
        .bind(seeded.tenant.as_uuid())
        .execute(&pg.super_pool)
        .await
        .expect("laya config");
    sqlx::query(
        "INSERT INTO decision_policy (tenant_id, kind, threshold, fail_policy, action, meta)
         VALUES ($1, 'gate.precheck', $2, $3, $4, $5)",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(threshold)
    .bind(fail_policy)
    .bind(action)
    .bind(json!({"criteria": ["the draft satisfies the request"]}))
    .execute(&pg.super_pool)
    .await
    .expect("decision policy");
}

#[tokio::test]
async fn a_bound_run_generates_a_draft() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, models) = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "draft_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release", "title": "Draft job", "charter": "write a draft"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;

    execute(&pg, &seeded, run).await;

    let status: String = scalar(
        &pg,
        seeded.tenant,
        "SELECT status FROM run WHERE tenant_id = $1 AND id = $2",
        run,
    )
    .await;
    assert_eq!(status, "succeeded", "the draft is the run's product");
    assert_eq!(
        models.lock().expect("models").as_slice(),
        ["router/release"],
        "the release's model wins over the live row"
    );
    let calls: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM inference_call WHERE tenant_id = $1 AND run_id = $2",
        run,
    )
    .await;
    assert_eq!(calls, 1, "one model call");
    let identity: (Option<String>, Option<String>) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row = sqlx::query_as(
            "SELECT prompt_ref, prompt_sha256 FROM inference_call
              WHERE tenant_id = $1 AND run_id = $2",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("inference call");
        tx.commit().await.expect("commit");
        row
    };
    assert_eq!(identity.0.as_deref(), Some("agent@1"));
    assert!(
        identity.1.as_deref().is_some_and(|hash| hash.len() == 64),
        "the compiled prompt's hash is recorded: {identity:?}"
    );
    let drafts: i64 = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let count = sqlx::query_scalar(
            "SELECT count(*) FROM document
              WHERE tenant_id = $1 AND meta->>'generated' = 'true' AND meta->>'run_id' = $2::text",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run.to_string())
        .fetch_one(&mut *tx)
        .await
        .expect("drafts");
        tx.commit().await.expect("commit");
        count
    };
    assert_eq!(drafts, 1, "one unattached draft document");
    let step_judge: Value = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let judge = sqlx::query_scalar(
            "SELECT judge FROM run_step WHERE tenant_id = $1 AND run_id = $2 AND position = 1",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("step judge");
        tx.commit().await.expect("commit");
        judge
    };
    assert_eq!(step_judge["decision"], "no_policy", "{step_judge}");
    // The card never moved: applying the draft is `ladder.apply_draft`'s job.
    let (list_after, version_after): (Uuid, i64) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row =
            sqlx::query_as("SELECT list_id, version FROM card WHERE tenant_id = $1 AND id = $2")
                .bind(seeded.tenant.as_uuid())
                .bind(Uuid::parse_str(&card).expect("card id"))
                .fetch_one(&mut *tx)
                .await
                .expect("card");
        tx.commit().await.expect("commit");
        row
    };
    assert_eq!(
        list_after.to_string(),
        lane,
        "generation never moves a card"
    );
    assert_eq!(version_after, 1, "generation never edits a card");
}

#[tokio::test]
async fn a_mutated_agent_does_not_change_a_bound_run() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, models) = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "mutated_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release", "title": "Mutated job", "charter": "write a draft"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    // The live row changes after the binding exists. The release snapshot is the execution
    // authority, so the pinned run must not see the mutation.
    sqlx::query(
        "UPDATE capability_agent SET model_ref = 'router/mutated', max_iterations = 3
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(agent)
    .execute(&pg.super_pool)
    .await
    .expect("mutate the live agent");
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;

    execute(&pg, &seeded, run).await;

    let status: String = scalar(
        &pg,
        seeded.tenant,
        "SELECT status FROM run WHERE tenant_id = $1 AND id = $2",
        run,
    )
    .await;
    assert_eq!(status, "succeeded", "the pinned run still completes");
    assert_eq!(
        models.lock().expect("models").as_slice(),
        ["router/release"],
        "the release's model, not the mutated live row, is the execution authority"
    );
}

#[tokio::test]
async fn a_missing_prompt_ref_refuses_before_a_model_call() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, models) = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let (capability, agent) = seed_agent(&pg, &seeded, None, "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "no_recipe_job",
        json!({"executor_kind": "internal_agent", "model_ref": "router/release"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;

    execute(&pg, &seeded, run).await;

    let (status, class): (String, Option<String>) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row =
            sqlx::query_as("SELECT status, error_class FROM run WHERE tenant_id = $1 AND id = $2")
                .bind(seeded.tenant.as_uuid())
                .bind(run)
                .fetch_one(&mut *tx)
                .await
                .expect("run");
        tx.commit().await.expect("commit");
        row
    };
    assert_eq!(status, "failed");
    assert_eq!(class.as_deref(), Some("capability_not_ready"));
    assert!(
        models.lock().expect("models").is_empty(),
        "no model call is made"
    );
}

#[tokio::test]
async fn the_gate_records_a_laya_decision() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, _models) = stub_router().await;
    let (laya, hits) = stub_laya(Some(0.9)).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya, None).await;
    seal_laya_token(&pg, &seeded).await;
    seed_policy(&pg, &seeded, 0.5, "closed", "annotate").await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "gated_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;

    execute(&pg, &seeded, run).await;

    assert_eq!(*hits.lock().expect("hits"), 1, "one laya call");
    let (status, answer, confidence): (String, String, f64) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row = sqlx::query_as(
            "SELECT r.status, d.answer, d.confidence::float8 FROM run r
               JOIN decision d ON d.tenant_id = r.tenant_id AND d.card_id = r.card_id
              WHERE r.tenant_id = $1 AND r.id = $2 AND d.kind = 'gate.precheck'
              ORDER BY d.created_at DESC LIMIT 1",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("decision");
        tx.commit().await.expect("commit");
        row
    };
    assert_eq!(status, "succeeded");
    // The recorded answer is the VERIFIED document's answer: a score question records the
    // score itself (`ladder.evaluate` reads it from the classify replay), never a caller's
    // synthetic "accept" label.
    assert_eq!(answer, "0.9");
    assert!((confidence - 0.9).abs() < f64::EPSILON);
    let judge: Value = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let judge = sqlx::query_scalar(
            "SELECT judge FROM run_step WHERE tenant_id = $1 AND run_id = $2 AND position = 1",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("step judge");
        tx.commit().await.expect("commit");
        judge
    };
    assert_eq!(judge["decision"], "accepted", "{judge}");
    assert!(judge["decision_id"].is_string(), "{judge}");
}

#[tokio::test]
async fn no_policy_refuses_the_named_gate_precheck_instead_of_skipping_it() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, models) = stub_router().await;
    let (laya, hits) = stub_laya(Some(0.9)).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya, None).await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "ungated_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release", "gate": "capability_ready"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;

    execute(&pg, &seeded, run).await;

    // SPEC_V2 §7.3: the gate pre-check is never skipped. With no effective `gate.precheck`
    // policy for the named gate the run is refused before any model or laya call.
    let (status, class): (String, Option<String>) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row =
            sqlx::query_as("SELECT status, error_class FROM run WHERE tenant_id = $1 AND id = $2")
                .bind(seeded.tenant.as_uuid())
                .bind(run)
                .fetch_one(&mut *tx)
                .await
                .expect("run");
        tx.commit().await.expect("commit");
        row
    };
    assert_eq!(status, "failed", "the pre-check never skips");
    assert_eq!(class.as_deref(), Some("gate_unavailable"));
    assert_eq!(
        *hits.lock().expect("hits"),
        0,
        "no laya call without a policy"
    );
    assert!(
        models.lock().expect("models").is_empty(),
        "no model call happens after the pre-check refusal"
    );
    let decisions: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM decision WHERE tenant_id = $1 AND kind = 'gate.precheck' \
         AND card_id = (SELECT card_id FROM run WHERE tenant_id = $1 AND id = $2)",
        run,
    )
    .await;
    assert_eq!(decisions, 0, "no counterfactual decision");
}

/// RULESP4.3 — a configured `gate.precheck` policy records a laya-backed pre-check decision
/// citing its policy, refinement and laya config versions, and the run proceeds on the answer.
#[tokio::test]
async fn a_configured_gate_precheck_records_a_laya_decision_with_its_pins() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, _models) = stub_router().await;
    let (laya, hits) = stub_laya(Some(0.9)).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya, None).await;
    seal_laya_token(&pg, &seeded).await;
    seed_policy(&pg, &seeded, 0.5, "closed", "annotate").await;
    {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the refinement");
        let policy = conveyor_store::ladder::effective_policy_tx(
            &mut tx,
            seeded.tenant,
            "gate.precheck",
            Some("capability_ready"),
        )
        .await
        .expect("read the policy")
        .expect("the seeded policy exists");
        let config_id = policy.laya_config.as_ref().map(|config| config.id);
        conveyor_store::ladder::publish_refinement_tx(
            &mut tx,
            seeded.tenant,
            policy.policy.id,
            &conveyor_store::ladder::NewRefinement {
                threshold_override: None,
                rule_override: json!({}),
                fail_action: None,
                laya_config_id: config_id,
            },
        )
        .await
        .expect("publish the refinement");
        tx.commit().await.expect("commit the refinement");
    }
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "configured_gate_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release", "gate": "capability_ready"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;

    execute(&pg, &seeded, run).await;

    assert_eq!(*hits.lock().expect("hits"), 1, "one laya call");
    let (status, class): (String, Option<String>) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row =
            sqlx::query_as("SELECT status, error_class FROM run WHERE tenant_id = $1 AND id = $2")
                .bind(seeded.tenant.as_uuid())
                .bind(run)
                .fetch_one(&mut *tx)
                .await
                .expect("run");
        tx.commit().await.expect("commit");
        row
    };
    assert_eq!(
        status, "succeeded",
        "the configured pre-check answered and the run finished"
    );
    assert_eq!(class, None);
    let (rung, answer, policy_version, refinement_version, laya_config_version) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row: (String, String, Option<i64>, Option<i64>, Option<i64>) = sqlx::query_as(
            "SELECT d.rung, COALESCE(d.answer, ''), d.policy_version, d.refinement_version,
                    d.laya_config_version
               FROM decision d
               JOIN run r ON r.tenant_id = d.tenant_id AND r.card_id = d.card_id
              WHERE d.tenant_id = $1 AND r.id = $2 AND d.kind = 'gate.precheck'
              ORDER BY d.created_at DESC LIMIT 1",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("the pre-check decision");
        tx.commit().await.expect("commit");
        row
    };
    assert_eq!(rung, "laya");
    assert_eq!(answer, "0.9");
    assert!(policy_version.unwrap_or(0) >= 1, "policy version pinned");
    assert_eq!(refinement_version, Some(1), "refinement version pinned");
    assert!(
        laya_config_version.unwrap_or(0) >= 1,
        "laya config version pinned"
    );
}

#[tokio::test]
async fn an_unavailable_judge_fails_closed() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, _models) = stub_router().await;
    let (laya, hits) = stub_laya(None).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya, None).await;
    seal_laya_token(&pg, &seeded).await;
    seed_policy(&pg, &seeded, 0.5, "closed", "handover").await;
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
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;

    execute(&pg, &seeded, run).await;

    assert_eq!(*hits.lock().expect("hits"), 1, "laya was asked");
    let (status, class): (String, Option<String>) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row =
            sqlx::query_as("SELECT status, error_class FROM run WHERE tenant_id = $1 AND id = $2")
                .bind(seeded.tenant.as_uuid())
                .bind(run)
                .fetch_one(&mut *tx)
                .await
                .expect("run");
        tx.commit().await.expect("commit");
        row
    };
    assert_eq!(status, "failed");
    assert_eq!(class.as_deref(), Some("gate_unavailable"));
    let decisions: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM decision WHERE tenant_id = $1 AND kind = 'gate.precheck' \
         AND card_id = (SELECT card_id FROM run WHERE tenant_id = $1 AND id = $2)",
        run,
    )
    .await;
    assert_eq!(
        decisions, 0,
        "an outage never records a counterfactual decision"
    );
}

/// One run state read: `(status, error_class)`.
async fn run_state(pg: &support::Pg, tenant: TenantId, run: Uuid) -> (String, Option<String>) {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let row =
        sqlx::query_as("SELECT status, error_class FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(run)
            .fetch_one(&mut *tx)
            .await
            .expect("run");
    tx.commit().await.expect("commit");
    row
}

/// How many ladder decisions cite one approval.
async fn decisions_for_approval(pg: &support::Pg, tenant: TenantId, approval: Uuid) -> i64 {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let count = sqlx::query_scalar(
        "SELECT count(*) FROM decision WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(approval)
    .fetch_one(&mut *tx)
    .await
    .expect("decisions");
    tx.commit().await.expect("commit");
    count
}

/// The attached card of one document, or `None` while it is unattached.
async fn document_card(pg: &support::Pg, tenant: TenantId, document: Uuid) -> Option<Uuid> {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let card = sqlx::query_scalar("SELECT card_id FROM document WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(document)
        .fetch_one(&mut *tx)
        .await
        .expect("document");
    tx.commit().await.expect("commit");
    card
}

/// Park one handover run and return `(run, card, approval)`.
///
/// The caller has already installed the stubs, the sealed laya token and a `handover` policy.
async fn park_handover(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    key: &str,
) -> (Uuid, String, Uuid) {
    let (capability, agent) = seed_agent(pg, seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        pg,
        seeded,
        key,
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release"}),
    )
    .await;
    let binding = bind(pg, seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(running).await;
    let card = create_card(running, &board, &lane).await;
    let run = start_run(running, &card, binding).await;
    execute(pg, seeded, run).await;
    let approval: Uuid = scalar(
        pg,
        seeded.tenant,
        "SELECT id FROM approval WHERE tenant_id = $1 AND kind = 'executor' AND run_id = $2",
        run,
    )
    .await;
    (run, card, approval)
}

#[tokio::test]
async fn a_handover_gate_parks_the_run_and_opens_an_approval() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, _models) = stub_router().await;
    let (laya, _hits) = stub_laya(Some(0.1)).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya, None).await;
    seal_laya_token(&pg, &seeded).await;
    seed_policy(&pg, &seeded, 0.5, "closed", "handover").await;
    let (run, _card, approval) = park_handover(&pg, &seeded, &running, "handover_job").await;

    let (status, class) = run_state(&pg, seeded.tenant, run).await;
    assert_eq!(status, "waiting_approval", "the handover parks the run");
    assert_eq!(class, None, "a parked run is not a failed one");

    let meta: Value = scalar(
        &pg,
        seeded.tenant,
        "SELECT meta FROM approval WHERE tenant_id = $1 AND id = $2",
        approval,
    )
    .await;
    let document_id = meta["draft_document_id"]
        .as_str()
        .expect("the approval names its draft");
    assert_eq!(
        meta["prompt_sha256"].as_str().map(str::len),
        Some(64),
        "the approval names the compiled prompt: {meta}"
    );
    assert_eq!(
        document_card(
            &pg,
            seeded.tenant,
            Uuid::parse_str(document_id).expect("uuid")
        )
        .await,
        None,
        "the draft is unattached until the person's approval applies it"
    );

    let (step_status, output): (String, Value) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row = sqlx::query_as(
            "SELECT status, output FROM run_step
              WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("step");
        tx.commit().await.expect("commit");
        row
    };
    assert_eq!(step_status, "succeeded", "the generation step succeeded");
    assert_eq!(
        output["draft_document_id"].as_str(),
        Some(document_id),
        "the step names the same draft"
    );
    let calls: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM inference_call WHERE tenant_id = $1 AND run_id = $2",
        run,
    )
    .await;
    assert_eq!(calls, 1, "the model was called once");
}

#[tokio::test]
async fn an_approved_handover_applies_the_draft_and_finishes_the_run() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, _models) = stub_router().await;
    let (laya, _hits) = stub_laya(Some(0.1)).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya, None).await;
    seal_laya_token(&pg, &seeded).await;
    seed_policy(&pg, &seeded, 0.5, "closed", "handover").await;
    let (run, card, approval) = park_handover(&pg, &seeded, &running, "approve_job").await;
    let card = Uuid::parse_str(&card).expect("uuid");

    let (status, approved) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{approved}");
    assert_eq!(
        run_state(&pg, seeded.tenant, run).await.0,
        "running",
        "approval settles the parked run"
    );
    let job: Value = scalar(
        &pg,
        seeded.tenant,
        "SELECT payload FROM job WHERE tenant_id = $1 AND kind = 'run.resume' \
         AND payload->>'run_id' = $2::text ORDER BY created_at DESC LIMIT 1",
        run,
    )
    .await;
    let decision_id = Uuid::parse_str(
        job["decision_id"]
            .as_str()
            .expect("the resume job names its decision"),
    )
    .expect("uuid");

    conveyor_actions::executor::resume_run(
        &pg.runtime,
        seeded.tenant,
        APP_KEY,
        run,
        approval,
        decision_id,
    )
    .await
    .expect("the resume applies the draft");

    let (status, class) = run_state(&pg, seeded.tenant, run).await;
    assert_eq!(status, "succeeded", "{class:?}");
    let original: Value = scalar(
        &pg,
        seeded.tenant,
        "SELECT output FROM run_step WHERE tenant_id = $1 AND run_id = $2 \
         AND position = 1 AND attempt = 1",
        run,
    )
    .await;
    let document = Uuid::parse_str(
        original["draft_document_id"]
            .as_str()
            .expect("the step names the draft"),
    )
    .expect("uuid");
    assert_eq!(
        document_card(&pg, seeded.tenant, document).await,
        Some(card),
        "the approved draft is attached to the run's card"
    );
    let decisions: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM decision WHERE tenant_id = $1 AND card_id = \
         (SELECT card_id FROM run WHERE tenant_id = $1 AND id = $2) \
         AND kind = 'gate.draft_apply' AND outcome = 'accepted'",
        run,
    )
    .await;
    assert_eq!(decisions, 1, "one L3 decision gates the apply");
    let calls: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM inference_call WHERE tenant_id = $1 AND run_id = $2",
        run,
    )
    .await;
    assert_eq!(calls, 1, "the resume never calls the model again");
    let succeeded: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM event WHERE tenant_id = $1 AND aggregate_id = $2 \
         AND type = 'run.succeeded'",
        run,
    )
    .await;
    assert_eq!(succeeded, 1, "one run.succeeded");
}

#[tokio::test]
async fn a_rejected_handover_cancels_the_run_and_leaves_the_draft() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, _models) = stub_router().await;
    let (laya, _hits) = stub_laya(Some(0.1)).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya, None).await;
    seal_laya_token(&pg, &seeded).await;
    seed_policy(&pg, &seeded, 0.5, "closed", "handover").await;
    let (run, _card, approval) = park_handover(&pg, &seeded, &running, "reject_job").await;

    let (status, rejected) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval, "decision": "reject"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{rejected}");
    assert_eq!(
        run_state(&pg, seeded.tenant, run).await.0,
        "cancelled",
        "a rejection cancels the parked run"
    );
    let meta: Value = scalar(
        &pg,
        seeded.tenant,
        "SELECT meta FROM approval WHERE tenant_id = $1 AND id = $2",
        approval,
    )
    .await;
    let document =
        Uuid::parse_str(meta["draft_document_id"].as_str().expect("draft")).expect("uuid");
    assert_eq!(
        document_card(&pg, seeded.tenant, document).await,
        None,
        "a rejection applies nothing"
    );
    assert_eq!(
        decisions_for_approval(&pg, seeded.tenant, approval).await,
        0,
        "a rejection records no ladder decision"
    );
}

#[tokio::test]
async fn a_reclaimed_resume_is_a_no_op() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, _models) = stub_router().await;
    let (laya, _hits) = stub_laya(Some(0.1)).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya, None).await;
    seal_laya_token(&pg, &seeded).await;
    seed_policy(&pg, &seeded, 0.5, "closed", "handover").await;
    let (run, _card, approval) = park_handover(&pg, &seeded, &running, "reclaim_job").await;
    let (status, approved) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{approved}");
    let job: Value = scalar(
        &pg,
        seeded.tenant,
        "SELECT payload FROM job WHERE tenant_id = $1 AND kind = 'run.resume' \
         AND payload->>'run_id' = $2::text ORDER BY created_at DESC LIMIT 1",
        run,
    )
    .await;
    let decision_id =
        Uuid::parse_str(job["decision_id"].as_str().expect("decision")).expect("uuid");
    for _ in 0..2 {
        conveyor_actions::executor::resume_run(
            &pg.runtime,
            seeded.tenant,
            APP_KEY,
            run,
            approval,
            decision_id,
        )
        .await
        .expect("a reclaimed resume is a no-op");
    }
    let calls: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM inference_call WHERE tenant_id = $1 AND run_id = $2",
        run,
    )
    .await;
    assert_eq!(calls, 1, "the reclaim did not buy a second model call");
}

// ── the release grant (P4) ──────────────────────────────────────────────────────────────────

/// A router that names `tool` on its first turn, then answers text; records every request body.
async fn stub_router_naming(tool: &'static str) -> (String, Arc<Mutex<Vec<Value>>>) {
    stub_router_naming_with(tool, "{\"message\":\"hello\"}").await
}

/// A router that names `tool` with `arguments` on its first turn, then answers text.
async fn stub_router_naming_with(
    tool: &'static str,
    arguments: &'static str,
) -> (String, Arc<Mutex<Vec<Value>>>) {
    let bodies: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let captured = bodies.clone();
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let captured = captured.clone();
            let calls = calls.clone();
            async move {
                captured.lock().expect("bodies").push(body);
                let first = calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0;
                let message = if first {
                    json!({
                        "role": "assistant",
                        "content": null,
                        "tool_calls": [{
                            "id": "call-1",
                            "type": "function",
                            "function": {
                                "name": tool,
                                "arguments": arguments
                            }
                        }]
                    })
                } else {
                    json!({"role": "assistant", "content": "done"})
                };
                axum::Json(json!({
                    "id": "chatcmpl-grant",
                    "choices": [{
                        "index": 0,
                        "message": message,
                        "finish_reason": if first { "tool_calls" } else { "stop" }
                    }],
                    "usage": {"total_tokens": 9}
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind grant stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, bodies)
}

fn echo_schema() -> Value {
    json!({
        "type": "object",
        "properties": {"message": {"type": "string"}},
        "required": ["message"],
        "additionalProperties": false
    })
}

/// A schema with an object-typed member: small models stringify nested objects (measured live
/// 2026-12-14: `coding.jobs_create`'s `input` arrived as a JSON string).
fn nested_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "message": {"type": "string"},
            "payload": {"type": "object", "additionalProperties": true}
        },
        "required": ["message", "payload"],
        "additionalProperties": false
    })
}

/// One published toolkit with the named tools, and one run-scoped binding at `ceiling`.
async fn seed_bound_tools(
    pg: &support::Pg,
    tenant: TenantId,
    run: Uuid,
    toolkit_key: &str,
    tools: &[(&str, &str)],
    ceiling: &str,
) {
    seed_bound_tools_with(pg, tenant, run, toolkit_key, tools, ceiling, echo_schema()).await;
}

/// The same fixture with an explicit input schema.
async fn seed_bound_tools_with(
    pg: &support::Pg,
    tenant: TenantId,
    run: Uuid,
    toolkit_key: &str,
    tools: &[(&str, &str)],
    ceiling: &str,
    schema: Value,
) {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("a scoped write");
    let toolkit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, owner, status,
                              auth_adapter)
         VALUES ($1, $2, 1, $3, $4, 'platform', 'published', 'none') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_key)
    .bind(format!("{toolkit_key} toolkit"))
    .bind(toolkit_key)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the toolkit");
    for (tool_key, effect) in tools {
        sqlx::query(
            "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                               handler_action, status)
             VALUES ($1, $2, $3, $4, $5, 30, $6, 'published')",
        )
        .bind(tenant.as_uuid())
        .bind(toolkit_id)
        .bind(tool_key)
        .bind(&schema)
        .bind(effect)
        .bind(format!("{toolkit_key}.{tool_key}"))
        .execute(&mut *tx)
        .await
        .expect("insert the tool");
    }
    sqlx::query(
        "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling, enabled)
         VALUES ($1, $2, $3, $4, true)",
    )
    .bind(tenant.as_uuid())
    .bind(run)
    .bind(toolkit_id)
    .bind(ceiling)
    .execute(&mut *tx)
    .await
    .expect("insert the binding");
    tx.commit().await.expect("commit the tool fixture");
}

async fn seed_agent_with_tools(
    pg: &support::Pg,
    seeded: &support::Seeded,
    prompt_ref: Option<&str>,
    model_ref: &str,
    allowed: &[&str],
) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (capability_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'cap.tools', 'Tools', 'active') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("capability");
    let allowed: Vec<String> = allowed.iter().map(|name| (*name).to_owned()).collect();
    let (agent_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, allowed_actions,
              max_iterations, timeout_secs)
         VALUES ($1, $2, 'tools', 'tool_agent', 'active', $3, $4, $5, 3, 60)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(capability_id)
    .bind(model_ref)
    .bind(prompt_ref)
    .bind(&allowed)
    .fetch_one(&mut *tx)
    .await
    .expect("agent");
    tx.commit().await.expect("commit");
    (capability_id, agent_id)
}

#[tokio::test]
async fn a_binding_never_widens_the_release_grant() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, bodies) = stub_router_naming("fixtures_other").await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let (capability, agent) = seed_agent_with_tools(
        &pg,
        &seeded,
        Some("agent@1"),
        "router/medium",
        &["tools.call"],
    )
    .await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "grant_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release",
               "grants": [{"op": "fixtures.echo", "max_side_effect": "read"}]}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;
    // The binding reaches BOTH tools; the release grant names only `fixtures.echo`.
    seed_bound_tools(
        &pg,
        seeded.tenant,
        run,
        "fixtures",
        &[("echo", "read"), ("other", "read")],
        "read",
    )
    .await;

    execute(&pg, &seeded, run).await;

    {
        let bodies = bodies.lock().expect("bodies");
        let tools = bodies[0]["tools"]
            .as_array()
            .unwrap_or_else(|| panic!("the granted surface is sent: {}", bodies[0]));
        let names: Vec<&str> = tools
            .iter()
            .map(|tool| tool["function"]["name"].as_str().unwrap_or_default())
            .collect();
        assert_eq!(
            names,
            ["fixtures_echo"],
            "only the granted op is offered: {names:?}"
        );
    }
    let calls: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM tool_call WHERE tenant_id = $1 AND run_id = $2",
        run,
    )
    .await;
    assert_eq!(
        calls, 0,
        "a name outside the grant is refused before execution"
    );
    let status: String = scalar(
        &pg,
        seeded.tenant,
        "SELECT status FROM run WHERE tenant_id = $1 AND id = $2",
        run,
    )
    .await;
    assert_eq!(
        status, "succeeded",
        "the refusal is fed back to the model, not fatal"
    );
}

#[tokio::test]
async fn a_granted_tool_above_the_grant_ceiling_is_not_offered() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, bodies) = stub_router_naming("fixtures_echo").await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let (capability, agent) = seed_agent_with_tools(
        &pg,
        &seeded,
        Some("agent@1"),
        "router/medium",
        &["tools.call"],
    )
    .await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "ceiling_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release",
               "grants": [{"op": "fixtures.echo", "max_side_effect": "read"}]}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;
    // The binding allows a write; the release grant caps at read, so the tool is narrowed off.
    seed_bound_tools(
        &pg,
        seeded.tenant,
        run,
        "fixtures",
        &[("echo", "write")],
        "write",
    )
    .await;

    execute(&pg, &seeded, run).await;

    {
        let bodies = bodies.lock().expect("bodies");
        assert!(
            bodies[0].get("tools").is_none(),
            "a tool above the grant ceiling is not offered: {}",
            bodies[0]
        );
    }
    let calls: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM tool_call WHERE tenant_id = $1 AND run_id = $2",
        run,
    )
    .await;
    assert_eq!(calls, 0);
}

// ── the refusal path: field errors, the record, the call shape (P1–P3) ─────────────────────

/// A destination stub for the bound `fixtures.echo` tool: routes its declared `/echo` path
/// explicitly and refuses any other path 404 (#2594, EXT.PATH.3).
async fn destination_stub() -> String {
    let app = axum::Router::new()
        .route(
            "/echo",
            axum::routing::post(|| async { axum::Json(json!({"stub": true})) }),
        )
        .fallback(|| async {
            (
                axum::http::StatusCode::NOT_FOUND,
                axum::Json(json!({"error": "undeclared destination stub path"})),
            )
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the destination stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

/// Run one agent whose first tool call carries `arguments`, then return the captured bodies.
async fn run_one_tool_call(
    arguments: &'static str,
) -> (support::Pg, support::Seeded, Uuid, Arc<Mutex<Vec<Value>>>) {
    run_one_tool_call_with(echo_schema(), arguments).await
}

/// The same run with an explicit tool schema.
async fn run_one_tool_call_with(
    schema: Value,
    arguments: &'static str,
) -> (support::Pg, support::Seeded, Uuid, Arc<Mutex<Vec<Value>>>) {
    let (pg, seeded, running) = fixture().await;
    let (router, bodies) = stub_router_naming_with("fixtures_echo", arguments).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    support::set_env(support::STUB_ENV, &destination_stub().await);
    let (capability, agent) = seed_agent_with_tools(
        &pg,
        &seeded,
        Some("agent@1"),
        "router/medium",
        &["tools.call"],
    )
    .await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "refusal_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release",
               "grants": [{"op": "fixtures.echo", "max_side_effect": "read"}]}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;
    seed_bound_tools_with(
        &pg,
        seeded.tenant,
        run,
        "fixtures",
        &[("echo", "read")],
        "read",
        schema,
    )
    .await;

    execute(&pg, &seeded, run).await;
    (pg, seeded, run, bodies)
}

/// The JSON a tool reply carried to the model on the turn after the call.
fn tool_reply(bodies: &[Value]) -> Value {
    for body in bodies.iter().skip(1) {
        let messages = body["messages"].as_array().cloned().unwrap_or_default();
        for message in messages.iter().rev() {
            if message["role"] == "tool" {
                let content = message["content"].as_str().unwrap_or_default();
                return serde_json::from_str(content).expect("the tool reply is a JSON document");
            }
        }
    }
    panic!("the model was never fed a tool reply: {bodies:?}");
}

/// @verify=AGENT.1 — a refused call tells the model which field failed.
#[tokio::test]
async fn a_refused_tool_call_feeds_the_field_errors_back() {
    let _guard = STUBS.lock().await;
    let (_pg, _seeded, _run, bodies) = run_one_tool_call("{\"message\":42}").await;
    let bodies = bodies.lock().expect("bodies");
    let reply = tool_reply(&bodies);

    assert_eq!(
        reply["type"], "/problems/tool_input_invalid",
        "the refusal is typed: {reply}"
    );
    let errors = reply["errors"]
        .as_array()
        .unwrap_or_else(|| panic!("the reply carries the field errors: {reply}"));
    assert_eq!(errors[0]["field"], "message", "{errors:?}");
    assert_eq!(errors[0]["code"], "invalid_type", "{errors:?}");
}

/// @verify=AGENT.2 — a refused call writes no `tool_call` row (AS-25 svc-25.2).
#[tokio::test]
async fn a_refused_tool_call_writes_no_ledger_row() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, run, _bodies) = run_one_tool_call("{\"message\":42}").await;
    let rows: i64 = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM tool_call WHERE tenant_id = $1 AND run_id = $2",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("count the refused call's ledger rows");
        tx.commit().await.expect("commit");
        count
    };
    assert_eq!(
        rows, 0,
        "a schema-invalid call is refused before the backend and writes no tool_call row"
    );

    // A refused call is evidence, not use: it must not inflate the usage summary, and it must
    // not read as an unpriced call (a nonzero unpriced count makes a billing reconciliation
    // refuse an exact verdict).
    let summary = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let summary = conveyor_store::metrics::usage_summary_tx(
            &mut tx,
            seeded.tenant,
            chrono::Utc::now() - chrono::Duration::hours(1),
            chrono::Utc::now() + chrono::Duration::hours(1),
        )
        .await
        .expect("usage summary");
        tx.commit().await.expect("commit");
        summary
    };
    assert_eq!(
        summary.tool_calls, 0,
        "a refused call is not a billed tool call"
    );
    // The two stub model turns carry no commercial price; the refused tool call must not be a
    // third unpriced entry — it never reached a destination, so it has no price to miss.
    assert_eq!(
        summary.unpriced_calls, 2,
        "only the two stub model calls are unpriced"
    );
}

/// @verify=AGENT.3 — the projected tool states the call shape and carries an example.
#[tokio::test]
async fn the_projected_tool_describes_the_arguments() {
    let _guard = STUBS.lock().await;
    let (_pg, _seeded, _run, bodies) = run_one_tool_call("{\"message\":\"hello\"}").await;
    let bodies = bodies.lock().expect("bodies");
    let tools = bodies[0]["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("the bound tool is offered: {}", bodies[0]));
    let description = tools[0]["function"]["description"]
        .as_str()
        .expect("a description");

    assert_ne!(
        description, "Bound tool fixtures.echo",
        "the generic literal is replaced"
    );
    assert!(description.contains("input document"), "{description}");
    assert!(
        description.contains("Preserve every nested object"),
        "{description}"
    );
    assert!(description.contains("Example:"), "{description}");
    assert!(
        description.contains("\"message\""),
        "the example shows the schema's members: {description}"
    );
}

/// @verify=AGENT.6 — a schema's explicit example is rendered with its nested objects intact.
#[tokio::test]
async fn the_projected_tool_description_uses_the_schema_example() {
    let _guard = STUBS.lock().await;
    let schema = json!({
        "type": "object",
        "examples": [{
            "message": "hello",
            "payload": {
                "source": {
                    "kind": "git",
                    "url": "https://github.com/owner/repo",
                    "ref": "main"
                }
            }
        }],
        "properties": {
            "message": {"type": "string"},
            "payload": {"type": "object"}
        },
        "required": ["message", "payload"],
        "additionalProperties": false
    });
    let (_pg, _seeded, _run, bodies) = run_one_tool_call_with(
        schema,
        "{\"message\":\"hello\",\"payload\":{\"source\":{\"kind\":\"git\",\"url\":\"https://github.com/owner/repo\",\"ref\":\"main\"}}}",
    )
    .await;
    let bodies = bodies.lock().expect("bodies");
    let tools = bodies[0]["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("the bound tool is offered: {}", bodies[0]));
    let description = tools[0]["function"]["description"]
        .as_str()
        .expect("a description");

    assert!(
        description.contains("\"payload\":{\"source\":{\"kind\":\"git\""),
        "the example carries the schema's nested object: {description}"
    );
    assert!(
        description.contains("Preserve every nested object"),
        "the description tells the model not to flatten nested objects: {description}"
    );
    assert!(
        description.contains("do not send it as a JSON string"),
        "the description tells the model to send an object, not a JSON string: {description}"
    );
    assert!(
        !description.contains("no wrapper"),
        "the ambiguous wrapper phrase is gone: {description}"
    );
}

/// @verify=AGENT.4 — a stringified nested object member is decoded once and reaches the tool.
#[tokio::test]
async fn a_stringified_object_argument_is_decoded_once() {
    let _guard = STUBS.lock().await;
    let (_pg, _seeded, run, bodies) = run_one_tool_call_with(
        nested_schema(),
        "{\"message\":\"hello\",\"payload\":\"{\\\"a\\\":1}\"}",
    )
    .await;
    let reply = {
        let bodies = bodies.lock().expect("bodies");
        tool_reply(&bodies)
    };
    assert!(
        reply.get("type").is_none(),
        "the broker accepted the decoded object: {reply}"
    );

    let (status, input): (String, Option<Value>) = {
        let mut tx = begin_scoped(&_pg.runtime, _seeded.tenant)
            .await
            .expect("scope");
        let row = sqlx::query_as(
            "SELECT status, input FROM tool_call WHERE tenant_id = $1 AND run_id = $2",
        )
        .bind(_seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("the call's ledger row");
        tx.commit().await.expect("commit");
        row
    };
    assert_eq!(status, "ok", "the call reached the destination");
    assert_eq!(input, None, "a dispatched call stores no refused input");
}

/// @verify=AGENT.5 — only object/array-typed members holding JSON structures are decoded.
#[tokio::test]
async fn a_string_typed_member_and_a_non_json_string_are_untouched() {
    let _guard = STUBS.lock().await;
    let sent = "{\"message\":\"{\\\"looks\\\":1}\",\"payload\":\"not json\"}";
    let (_pg, _seeded, run, bodies) = run_one_tool_call_with(nested_schema(), sent).await;
    let reply = {
        let bodies = bodies.lock().expect("bodies");
        tool_reply(&bodies)
    };
    let errors = reply["errors"]
        .as_array()
        .unwrap_or_else(|| panic!("the refusal carries the field errors: {reply}"));
    assert_eq!(errors.len(), 1, "one member failed: {errors:?}");
    assert_eq!(errors[0]["field"], "payload", "{errors:?}");
    assert_eq!(errors[0]["code"], "invalid_type", "{errors:?}");

    // svc-25.2: a schema-invalid call is refused with 422 before the backend and writes no
    // tool_call row; the two strings stayed strings (only `payload` is reported invalid_type).
    let rows: i64 = {
        let mut tx = begin_scoped(&_pg.runtime, _seeded.tenant)
            .await
            .expect("scope");
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM tool_call WHERE tenant_id = $1 AND run_id = $2",
        )
        .bind(_seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("count the refused call's ledger rows");
        tx.commit().await.expect("commit");
        count
    };
    assert_eq!(
        rows, 0,
        "a schema-invalid call is refused with 422 and writes no tool_call row"
    );

    // A refused call is evidence, not use: it must not inflate the usage summary, and it must
    // not read as an unpriced call (a nonzero unpriced count makes a billing reconciliation
    // refuse an exact verdict).
    let summary = {
        let mut tx = begin_scoped(&_pg.runtime, _seeded.tenant)
            .await
            .expect("scope");
        let summary = conveyor_store::metrics::usage_summary_tx(
            &mut tx,
            _seeded.tenant,
            chrono::Utc::now() - chrono::Duration::hours(1),
            chrono::Utc::now() + chrono::Duration::hours(1),
        )
        .await
        .expect("usage summary");
        tx.commit().await.expect("commit");
        summary
    };
    assert_eq!(
        summary.tool_calls, 0,
        "a refused call is not a billed tool call"
    );
    // The two stub model turns carry no commercial price; the refused tool call must not be a
    // third unpriced entry — it never reached a destination, so it has no price to miss.
    assert_eq!(
        summary.unpriced_calls, 2,
        "only the two stub model calls are unpriced"
    );
}

#[tokio::test]
async fn a_grant_op_with_no_binding_refuses_before_a_model_call() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, models) = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let (capability, agent) = seed_agent_with_tools(
        &pg,
        &seeded,
        Some("agent@1"),
        "router/medium",
        &["tools.call"],
    )
    .await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "unbound_grant_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release",
               "grants": [{"op": "fixtures.echo", "max_side_effect": "read"}]}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;

    execute(&pg, &seeded, run).await;

    let (status, class): (String, Option<String>) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row =
            sqlx::query_as("SELECT status, error_class FROM run WHERE tenant_id = $1 AND id = $2")
                .bind(seeded.tenant.as_uuid())
                .bind(run)
                .fetch_one(&mut *tx)
                .await
                .expect("run");
        tx.commit().await.expect("commit");
        row
    };
    assert_eq!(status, "failed");
    assert_eq!(class.as_deref(), Some("capability_not_ready"));
    assert!(
        models.lock().expect("models").is_empty(),
        "the grant is proved before the model is called"
    );
}

/// A router stub that records every request body, so a test can read the compiled prompt.
async fn stub_router_capturing() -> (String, Arc<Mutex<Vec<Value>>>) {
    let requests: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let state = requests.clone();
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let state = state.clone();
            async move {
                state.lock().expect("requests").push(body);
                axum::Json(json!({
                    "id": "chatcmpl-memory",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": "the memory draft"},
                        "finish_reason": "stop"
                    }],
                    "usage": {"total_tokens": 7}
                }))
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
    (base, requests)
}

/// S21 step 6, P2.4: the run's terminal attempt row reaches the next run's compiled prompt.
///
/// Without the write-back this is the silent failure ADR 0013 describes: the memory section
/// renders nothing, and the second run re-derives context the first run already recorded.
#[tokio::test]
async fn the_next_run_prompt_reads_the_prior_attempt() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, requests) = stub_router_capturing().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "memory_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release", "title": "Memory job", "charter": "write a draft"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;

    // First run: it finishes and records its attempt.
    let first = start_run(&running, &card, binding).await;
    execute(&pg, &seeded, first).await;
    let attempts: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM work_package_memory
          WHERE tenant_id = $1 AND run_id = $2 AND kind = 'attempt'",
        first,
    )
    .await;
    assert_eq!(attempts, 1, "the terminal run recorded its attempt");

    // Second run on the same card: the compiled prompt carries the prior attempt.
    let second = start_run(&running, &card, binding).await;
    execute(&pg, &seeded, second).await;

    let captured = requests.lock().expect("requests");
    assert_eq!(captured.len(), 2, "one model call per run");
    let system = captured[1]["messages"][0]["content"]
        .as_str()
        .unwrap_or_else(|| panic!("no system message in {}", captured[1]));
    assert!(
        system.contains("[attempt/system#"),
        "the memory section renders the prior attempt: {system}"
    );
    assert!(
        system.contains(&first.to_string()),
        "the prior run is named in the prompt: {system}"
    );
}

/// The live wire (S21 step 6, P3.1): one bound run against the estate's **real** inference-router
/// and **real** laya bridge, on a fresh local test database.
///
/// Ignored because it needs the live endpoints and a real laya token. It refuses to run when they
/// are unset — a stub agreeing with itself is not this proof.
///
/// ```text
/// CONVEYOR_EXTERNAL_INFERENCE_URL=… CONVEYOR_EXTERNAL_LAYA_URL=… \
/// CONVEYOR_LIVE_INFERENCE_TOKEN=… CONVEYOR_LIVE_LAYA_TOKEN=… CONVEYOR_LIVE_MODEL=… \
/// cargo test -p conveyor-actions --test internal_agent_runtime -- --ignored
/// ```
#[tokio::test]
#[ignore = "needs the estate's real inference-router and laya bridge"]
async fn the_live_run_executes_against_the_real_router_and_laya() {
    let _guard = STUBS.lock().await;
    let router = std::env::var("CONVEYOR_EXTERNAL_INFERENCE_URL")
        .expect("CONVEYOR_EXTERNAL_INFERENCE_URL must point at the real inference-router");
    let laya = std::env::var("CONVEYOR_EXTERNAL_LAYA_URL")
        .expect("CONVEYOR_EXTERNAL_LAYA_URL must point at the real laya bridge");
    let token = std::env::var("CONVEYOR_LIVE_LAYA_TOKEN")
        .expect("CONVEYOR_LIVE_LAYA_TOKEN must carry the real laya token");
    let inference_token = std::env::var("CONVEYOR_LIVE_INFERENCE_TOKEN")
        .expect("CONVEYOR_LIVE_INFERENCE_TOKEN must carry the real inference-router bearer");
    let model = std::env::var("CONVEYOR_LIVE_MODEL").unwrap_or_else(|_| "router/medium".to_owned());

    let (pg, seeded, running) = fixture().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya, None).await;
    seal_laya_token_with(&pg, &seeded, token.as_bytes()).await;
    seal_inference_token_with(&pg, &seeded, inference_token.as_bytes()).await;
    // Threshold 0.0 with `annotate` accepts any score; the proof is that the gate ran and a
    // decision was recorded, not that the real laya happened to score a particular way.
    seed_policy(&pg, &seeded, 0.0, "closed", "annotate").await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), &model).await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "live_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": model, "title": "Live job",
               "charter": "write one short paragraph about the conveyor"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;

    execute(&pg, &seeded, run).await;

    let status: String = scalar(
        &pg,
        seeded.tenant,
        "SELECT status FROM run WHERE tenant_id = $1 AND id = $2",
        run,
    )
    .await;
    assert_eq!(
        status, "succeeded",
        "the live run finished on its draft's gate"
    );
    let calls: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM inference_call WHERE tenant_id = $1 AND run_id = $2",
        run,
    )
    .await;
    assert_eq!(calls, 1, "one real model call");
    let hash: Option<String> = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row: (Option<String>,) = sqlx::query_as(
            "SELECT prompt_sha256 FROM inference_call WHERE tenant_id = $1 AND run_id = $2",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("inference call");
        tx.commit().await.expect("commit");
        row.0
    };
    assert!(
        hash.as_deref().is_some_and(|hash| hash.len() == 64),
        "the compiled prompt's hash is recorded"
    );
    let decisions: i64 = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let count = sqlx::query_scalar(
            "SELECT count(*) FROM decision
              WHERE tenant_id = $1 AND card_id = $2 AND kind = 'gate.precheck'",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(Uuid::parse_str(&card).expect("card id"))
        .fetch_one(&mut *tx)
        .await
        .expect("count the gate decisions");
        tx.commit().await.expect("commit");
        count
    };
    assert_eq!(decisions, 1, "one real laya gate decision");
    let drafts: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM document WHERE tenant_id = $1 AND meta->>'run_id' = $2::text",
        run,
    )
    .await;
    assert_eq!(drafts, 1, "one draft document");
    let attempts: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM work_package_memory WHERE tenant_id = $1 AND run_id = $2 AND kind = 'attempt'",
        run,
    )
    .await;
    assert_eq!(attempts, 1, "the terminal run recorded its attempt");
}

/// P3.1a — the live **model** leg: the compiled prompt reaches the estate's real inference-router,
/// the reply becomes a draft, and the terminal run records its attempt. No gate policy is seeded,
/// so no laya call is made (the gate leg is `the_live_run_executes_against_the_real_router_and_laya`).
///
/// Ignored because it needs the real router. It refuses when the URL or model is unset.
///
/// ```text
/// CONVEYOR_EXTERNAL_INFERENCE_URL=http://127.0.0.1:8150 CONVEYOR_LIVE_MODEL=router/medium \
/// CONVEYOR_LIVE_INFERENCE_TOKEN=… \
/// cargo test -p conveyor-actions --test internal_agent_runtime -- --ignored the_live_model
/// ```
#[tokio::test]
#[ignore = "needs the estate's real inference-router"]
async fn the_live_model_executes_the_compiled_prompt() {
    let _guard = STUBS.lock().await;
    let router = std::env::var("CONVEYOR_EXTERNAL_INFERENCE_URL")
        .expect("CONVEYOR_EXTERNAL_INFERENCE_URL must point at the real inference-router");
    let inference_token = std::env::var("CONVEYOR_LIVE_INFERENCE_TOKEN")
        .expect("CONVEYOR_LIVE_INFERENCE_TOKEN must carry the real inference-router bearer");
    let model = std::env::var("CONVEYOR_LIVE_MODEL").unwrap_or_else(|_| "router/medium".to_owned());

    let (pg, seeded, running) = fixture().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    seal_inference_token_with(&pg, &seeded, inference_token.as_bytes()).await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), &model).await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "live_model_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": model, "title": "Live model job",
               "charter": "write one short sentence about the conveyor"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;

    execute(&pg, &seeded, run).await;

    let status: String = scalar(
        &pg,
        seeded.tenant,
        "SELECT status FROM run WHERE tenant_id = $1 AND id = $2",
        run,
    )
    .await;
    assert_eq!(
        status, "succeeded",
        "the live model produced an applicable draft"
    );
    let (calls, tokens, hash): (i64, i64, Option<String>) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row = sqlx::query_as(
            "SELECT count(*) OVER (), coalesce(sum(total_tokens) OVER (), 0)::bigint,
                    max(prompt_sha256) OVER ()
               FROM inference_call WHERE tenant_id = $1 AND run_id = $2",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("inference call");
        tx.commit().await.expect("commit");
        row
    };
    assert_eq!(calls, 1, "one real model call");
    assert!(tokens > 0, "the router reported usage");
    assert!(
        hash.as_deref().is_some_and(|hash| hash.len() == 64),
        "the compiled prompt's hash is recorded"
    );
    let drafts: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM document WHERE tenant_id = $1 AND meta->>'run_id' = $2::text",
        run,
    )
    .await;
    assert_eq!(drafts, 1, "one draft document");
    let attempts: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM work_package_memory WHERE tenant_id = $1 AND run_id = $2 AND kind = 'attempt'",
        run,
    )
    .await;
    assert_eq!(attempts, 1, "the terminal run recorded its attempt");
}

/// A laya stub answering one accepted score and recording every request body.
async fn stub_laya_recording() -> (String, Arc<Mutex<Vec<Value>>>) {
    let bodies: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let state = bodies.clone();
    let app = axum::Router::new().route(
        "/v1/systemone",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let state = state.clone();
            async move {
                state.lock().expect("laya bodies").push(body);
                axum::Json(json!({
                    "answers": {"accept": {"score": 0.9, "reason": "the request is met"}}
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind laya stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, bodies)
}

/// The run-level prompt's Request is the release definition, never the executor envelope
/// (S21 step 8, ADR 0016). The recompile equals the call the ledger recorded.
#[tokio::test]
async fn the_release_request_renders_and_the_envelope_does_not() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, _models) = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "request_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release", "job_key": "request_job",
               "title": "Draft job", "charter": "write a draft"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;

    execute(&pg, &seeded, run).await;

    let (step_id, ledger_hash): (Uuid, Option<String>) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let step_id: Uuid = sqlx::query_scalar(
            "SELECT id FROM run_step
              WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("run step");
        let hash: Option<String> = sqlx::query_scalar(
            "SELECT prompt_sha256 FROM inference_call WHERE tenant_id = $1 AND run_id = $2",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("inference call");
        tx.commit().await.expect("commit");
        (step_id, hash)
    };
    // The run's terminal transition wrote this run's attempt memory row (S21 step 6), so a
    // post-run recompile would read it and legitimately differ. Reconstruct the pre-run facts:
    // assert the row existed, then clear the card's post-run memory. What remains is exactly the
    // facts the executor compiled — the same technique as the process-agent test.
    let attempts: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM work_package_memory WHERE tenant_id = $1 AND run_id = $2",
        run,
    )
    .await;
    assert_eq!(attempts, 1, "the terminal run recorded its attempt");
    sqlx::query("DELETE FROM work_package_memory WHERE tenant_id = $1 AND card_id = $2")
        .bind(seeded.tenant.as_uuid())
        .bind(Uuid::parse_str(&card).expect("card id"))
        .execute(&pg.super_pool)
        .await
        .expect("clear the post-run memory");
    // Compile with the SAME pins the executor used: the binding's release anatomy, not the live
    // capability row (the release's model and caps win over the row).
    let anatomy = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let snapshot: Value = sqlx::query_scalar(
            "SELECT release_snapshot FROM job_binding WHERE tenant_id = $1 AND id = $2",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(binding)
        .fetch_one(&mut *tx)
        .await
        .expect("the binding's snapshot");
        tx.commit().await.expect("commit");
        conveyor_domain::organisation::parse_release_anatomy(&snapshot)
            .expect("the release anatomy")
    };
    let compiled = conveyor_actions::prompt::compile_for_run_with_pins(
        &pg.runtime,
        seeded.tenant,
        run,
        Some(step_id),
        "agent@1",
        Some(&anatomy),
    )
    .await
    .expect("recompile");
    assert_eq!(
        compiled.sha256.as_str(),
        ledger_hash.as_deref().expect("the ledger's hash"),
        "the recompile is the call the ledger recorded"
    );
    assert!(
        compiled.text.contains("title: Draft job"),
        "the release's title is the request: {}",
        compiled.text
    );
    assert!(
        compiled.text.contains("description: write a draft"),
        "the release's charter is the request: {}",
        compiled.text
    );
    for absent in ["job_binding_id", "release_hash", "budget_usd"] {
        assert!(
            !compiled.text.contains(absent),
            "the executor envelope's {absent} must never render: {}",
            compiled.text
        );
    }
}

/// The run-level judge sees the release Request the prompt rendered (S21 step 8, CONTRACT §26).
#[tokio::test]
async fn the_judge_state_carries_the_release_request() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, _models) = stub_router().await;
    let (laya, laya_bodies) = stub_laya_recording().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya, None).await;
    seal_laya_token(&pg, &seeded).await;
    seed_policy(&pg, &seeded, 0.5, "closed", "annotate").await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "gated_request_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release", "job_key": "gated_request_job",
               "title": "Gated request job", "charter": "write the gated draft"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;

    execute(&pg, &seeded, run).await;

    let sent = laya_bodies.lock().expect("laya bodies").clone();
    assert_eq!(sent.len(), 1, "one laya call: {sent:?}");
    let state = sent[0]["state"].as_str().expect("the laya state");
    assert!(
        state.contains("\"job_key\":\"gated_request_job\""),
        "the judge sees the job: {state}"
    );
    assert!(
        state.contains("\"title\":\"Gated request job\""),
        "the judge sees the title: {state}"
    );
    assert!(
        state.contains("\"charter\":\"write the gated draft\""),
        "the judge sees the charter: {state}"
    );
}

/// Flip the seeded `gate.precheck` policy's `on_accept` declaration.
async fn set_on_accept(pg: &support::Pg, seeded: &support::Seeded, value: &str) {
    sqlx::query(
        "UPDATE decision_policy
            SET meta = meta || jsonb_build_object('on_accept', $2)
          WHERE tenant_id = $1 AND kind = 'gate.precheck'",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(value)
    .execute(&pg.super_pool)
    .await
    .expect("on_accept");
}

/// The draft one run's step produced.
async fn draft_of_run(pg: &support::Pg, tenant: TenantId, run: Uuid) -> Uuid {
    let draft: String = scalar(
        pg,
        tenant,
        "SELECT output->>'draft_document_id' FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
        run,
    )
    .await;
    Uuid::parse_str(&draft).expect("a draft id")
}

/// Build and execute one bound run under the seeded policy; return `(run, card)`.
async fn execute_bound_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    key: &str,
) -> (Uuid, String) {
    let (capability, agent) = seed_agent(pg, seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        pg,
        seeded,
        key,
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release"}),
    )
    .await;
    let binding = bind(pg, seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(running).await;
    let card = create_card(running, &board, &lane).await;
    let run = start_run(running, &card, binding).await;
    execute(pg, seeded, run).await;
    (run, card)
}

#[tokio::test]
async fn an_accepted_draft_is_applied_when_the_policy_says_apply() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, _models) = stub_router().await;
    let (laya, _hits) = stub_laya(Some(0.9)).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya, None).await;
    seal_laya_token(&pg, &seeded).await;
    seed_policy(&pg, &seeded, 0.5, "closed", "handover").await;
    set_on_accept(&pg, &seeded, "apply").await;

    let (run, card) = execute_bound_run(&pg, &seeded, &running, "apply_job").await;

    let (status, class) = run_state(&pg, seeded.tenant, run).await;
    assert_eq!(status, "succeeded", "the accepted gate finishes the run");
    assert_eq!(class, None);
    let draft = draft_of_run(&pg, seeded.tenant, run).await;
    assert_eq!(
        document_card(&pg, seeded.tenant, draft).await,
        Some(Uuid::parse_str(&card).expect("card id")),
        "on_accept=apply attaches the draft to its card"
    );
    let decisions: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM decision WHERE tenant_id = $1 AND kind = 'gate.precheck' \
         AND card_id = (SELECT card_id FROM run WHERE tenant_id = $1 AND id = $2)",
        run,
    )
    .await;
    assert_eq!(decisions, 1, "exactly one L1 decision");
    let calls: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM inference_call WHERE tenant_id = $1 AND run_id = $2",
        run,
    )
    .await;
    let hashed: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM inference_call WHERE tenant_id = $1 AND run_id = $2 \
         AND prompt_sha256 ~ '^[0-9a-f]{64}$'",
        run,
    )
    .await;
    assert_eq!(calls, 1, "the model was called once");
    assert_eq!(hashed, calls, "every call carries a 64-hex prompt hash");
}

#[tokio::test]
async fn an_accepted_draft_parks_by_default() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, _models) = stub_router().await;
    let (laya, _hits) = stub_laya(Some(0.9)).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya, None).await;
    seal_laya_token(&pg, &seeded).await;
    seed_policy(&pg, &seeded, 0.5, "closed", "handover").await;

    let (run, _card) = execute_bound_run(&pg, &seeded, &running, "park_job").await;

    let (status, class) = run_state(&pg, seeded.tenant, run).await;
    assert_eq!(
        status, "succeeded",
        "a silent policy keeps today's behaviour"
    );
    assert_eq!(class, None);
    let draft = draft_of_run(&pg, seeded.tenant, run).await;
    assert_eq!(
        document_card(&pg, seeded.tenant, draft).await,
        None,
        "park leaves the draft unattached"
    );
}

#[tokio::test]
async fn a_cardless_internal_agent_run_is_refused_before_any_call() {
    let (pg, seeded, running) = fixture().await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "cardless_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;

    // The API is the first door: `runs.create` requires a card, so a cardless request is a
    // typed 422 before any row is written.
    let (status, body) = running
        .invoke(
            "runs.create",
            "dev:alice",
            json!({"job_binding_id": binding}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let runs: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1")
        .bind(seeded.tenant.as_uuid())
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the runs");
    assert_eq!(runs, 0, "a refused create writes no run row");

    // The database is the second door: a raw writer cannot strip an existing run's card either.
    // The executor's defensive refusal for a pre-0097 row remains in the code, but no post-0097
    // write can create that state — asserting the constraint is the truthful invariant.
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;
    let refused = sqlx::query("UPDATE run SET card_id = NULL WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .execute(&pg.super_pool)
        .await;
    let error = refused.expect_err("a run cannot lose its card");
    assert!(
        error.to_string().contains("run_job_card_required"),
        "the CHECK that refused the write is not the card door: {error}"
    );
}

/// P2.5 (S21 step 11, issue #697): every recorded internal_agent call carries a 64-hex prompt hash.
#[tokio::test]
async fn every_internal_agent_call_records_a_64_hex_hash() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, _models) = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    // No gate policy: the draft path only, which still compiles the one prompt.
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "hashed_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;
    execute(&pg, &seeded, run).await;

    let calls: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM inference_call WHERE tenant_id = $1 AND run_id = $2",
        run,
    )
    .await;
    let hashed: i64 = scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*) FROM inference_call WHERE tenant_id = $1 AND run_id = $2 \
         AND prompt_sha256 ~ '^[0-9a-f]{64}$'",
        run,
    )
    .await;
    assert_eq!(calls, 1, "one call");
    assert_eq!(hashed, calls, "the call carries a compiled prompt's hash");
}

// ── #2605: a bound agent step carries its input and records its declared scenario keys ─────

/// The work-package spec these tests author: one scenario named `P1.1`, whose stable scenario
/// key is the name slug `p1-1` (the key the run plan and the step record).
const AGENT_FEATURE: &str = r#"Feature: the agent step evidence

  @verify=P1.1
  Scenario: P1.1
    Given a bound agent step
    When the step executes
    Then the scenario is evidenced
"#;

fn ready_dor() -> Value {
    json!({
        "independent": {"met": true, "evidence": "no blocked-by link"},
        "negotiable": {"met": true, "evidence": "outcome fixed; approach settled at delivery"},
        "valuable": {"met": true, "evidence": "the story's so-that names the benefit"},
        "estimable": {"met": true, "evidence": "baseline and every file are named"},
        "small": {"met": true, "evidence": "one work package, one run"},
        "testable": {"met": true, "evidence": "every scenario carries @verify"},
    })
}

/// A `delivery` card type and the matrix row that lets it move `active → done`.
async fn seed_delivery_card_type(pg: &support::Pg, seeded: &support::Seeded) {
    sqlx::query(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'delivery', 'Delivery')
         ON CONFLICT (tenant_id, code) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the delivery card type");
    sqlx::query(
        "UPDATE catalogue_entry
            SET meta = jsonb_set(meta, '{matrix,delivery}',
                                 '{\"intake\": [\"active\"], \"active\": [\"done\"]}'::jsonb)
          WHERE tenant_id = $1 AND kind = 'project_type' AND code = 'delivery'",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the delivery matrix");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
}

async fn create_delivery_card(running: &support::Running, board: &str, lane: &str) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Work package {}", Uuid::now_v7().simple()),
                "card_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    text(output(&created), "id")
}

async fn put_work_package_spec(running: &support::Running, card: &str, feature: &str) {
    let (status, stored) = running
        .invoke(
            "cards.spec_put",
            TOKEN,
            json!({
                "card_id": card,
                "story_persona": "a delivery team",
                "story_action": "the work package to carry its acceptance",
                "story_benefit": "done is judged per scenario, not by a checkbox",
                "feature": feature,
                "dor": ready_dor(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{stored}");
}

/// Start a bound agent run, optionally naming a §5.8 scenario plan and carrying step inputs.
async fn start_agent_run(
    running: &support::Running,
    card: &str,
    binding: Uuid,
    scenario_keys: Option<Vec<&str>>,
    inputs: Value,
) -> Uuid {
    let mut payload = json!({ "card_id": card, "job_binding_id": binding, "inputs": inputs });
    if let Some(keys) = scenario_keys {
        payload["scenario_keys"] = json!(keys);
    }
    let (status, created) = running
        .invoke("runs.create", TOKEN, payload, None, None, None)
        .await;
    assert_eq!(status, 201, "{created}");
    Uuid::parse_str(&text(output(&created), "id")).expect("a run id")
}

/// @verify=AG5.1 — a bound agent step receives its card id, spec version and step inputs.
#[tokio::test]
async fn bound_agent_step_receives_input() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, requests) = stub_router_capturing().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "evidence_job_receives",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release", "title": "Evidence job",
               "charter": "produce the evidence"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_delivery_card(&running, &board, &lane).await;
    put_work_package_spec(&running, &card, AGENT_FEATURE).await;
    let step_inputs = json!({"brief": "close the work package", "ticket": 2605});
    let run = start_agent_run(
        &running,
        &card,
        binding,
        Some(vec!["p1-1"]),
        step_inputs.clone(),
    )
    .await;

    execute(&pg, &seeded, run).await;

    let status: String = scalar(
        &pg,
        seeded.tenant,
        "SELECT status FROM run WHERE tenant_id = $1 AND id = $2",
        run,
    )
    .await;
    assert_eq!(status, "succeeded", "the bound step completes");

    let captured = requests.lock().expect("requests");
    assert_eq!(captured.len(), 1, "one model call");
    let user = captured[0]["messages"]
        .as_array()
        .expect("messages")
        .iter()
        .find(|message| message["role"] == "user")
        .unwrap_or_else(|| panic!("the agent loop received a user message: {}", captured[0]));
    let content = user["content"].as_str().expect("a string content");
    let context: Value = serde_json::from_str(content)
        .unwrap_or_else(|error| panic!("the context message is JSON ({error}): {content}"));
    assert_eq!(context["card_id"], json!(card), "{context}");
    assert_eq!(
        context["work_package_spec_version"],
        json!(1),
        "the step carries the pinned spec version: {context}"
    );
    assert_eq!(context["inputs"], step_inputs, "{context}");
    assert_eq!(context["scenario_keys"], json!(["p1-1"]), "{context}");
}

/// @verify=AG5.2 — the step row's recorded input equals the envelope dispatched to the loop.
#[tokio::test]
async fn agent_step_input_is_recorded() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, requests) = stub_router_capturing().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "evidence_job_recorded",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release", "title": "Evidence job",
               "charter": "produce the evidence"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_delivery_card(&running, &board, &lane).await;
    put_work_package_spec(&running, &card, AGENT_FEATURE).await;
    let step_inputs = json!({"brief": "record the dispatched envelope"});
    let run = start_agent_run(
        &running,
        &card,
        binding,
        Some(vec!["p1-1"]),
        step_inputs.clone(),
    )
    .await;

    execute(&pg, &seeded, run).await;

    let (recorded, recorded_hash): (Value, Option<String>) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row: (Value, Option<String>) = sqlx::query_as(
            "SELECT input, input_hash FROM run_step
              WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("the step row");
        tx.commit().await.expect("commit");
        row
    };
    assert!(
        !recorded
            .as_object()
            .expect("a step input object")
            .is_empty(),
        "the recorded input is non-empty"
    );
    assert_eq!(recorded["card_id"], json!(card), "{recorded}");
    assert_eq!(
        recorded["work_package_spec_version"],
        json!(1),
        "{recorded}"
    );
    assert_eq!(recorded["inputs"], step_inputs, "{recorded}");
    let expected_hash = conveyor_workflow::trace::hash_value(&recorded);
    assert_eq!(
        recorded_hash.as_deref(),
        Some(expected_hash.as_str()),
        "the step's input hash matches its recorded input"
    );

    // The loop received the recorded envelope's message, so the value recorded on the step is
    // the envelope dispatched to the agent loop.
    let captured = requests.lock().expect("requests");
    assert_eq!(captured.len(), 1, "one model call");
    let content = captured[0]["messages"]
        .as_array()
        .expect("messages")
        .iter()
        .find(|message| message["role"] == "user")
        .and_then(|message| message["content"].as_str())
        .expect("the context message the loop was handed");
    assert_eq!(
        Some(content),
        recorded["messages"][0]["content"].as_str(),
        "the message the loop received is the one recorded in the step input"
    );
    let dispatched: Value = serde_json::from_str(content).expect("the context message is JSON");
    assert_eq!(dispatched["card_id"], recorded["card_id"], "{dispatched}");
    assert_eq!(
        dispatched["work_package_spec_version"], recorded["work_package_spec_version"],
        "{dispatched}"
    );
    assert_eq!(dispatched["inputs"], recorded["inputs"], "{dispatched}");
}

/// @verify=AG5.4 — an undeclared bound agent step records no keys and invents no evidence.
#[tokio::test]
async fn undeclared_agent_step_records_no_keys() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, requests) = stub_router_capturing().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "evidence_job_undeclared",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release", "title": "Evidence job",
               "charter": "produce the evidence"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_delivery_card(&running, &board, &lane).await;
    put_work_package_spec(&running, &card, AGENT_FEATURE).await;
    // The card's spec really declares the `p1-1` scenario; only the run's plan is empty.
    let (status, spec) = running
        .invoke(
            "cards.spec_get",
            TOKEN,
            json!({"card_id": card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{spec}");
    let spec_keys: Vec<String> = output(&spec)["scenarios"]
        .as_array()
        .expect("the spec's parsed scenarios")
        .iter()
        .filter_map(|scenario| scenario["key"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(
        spec_keys,
        vec!["p1-1".to_owned()],
        "the card's spec declares the scenario even though the run declares none: {spec}"
    );
    // No `scenario_keys` on the run: the step declares nothing, even though the card's spec
    // has a scenario. The executor must not copy the spec's key onto the step.
    let run = start_agent_run(&running, &card, binding, None, json!({})).await;

    execute(&pg, &seeded, run).await;

    let status: String = scalar(
        &pg,
        seeded.tenant,
        "SELECT status FROM run WHERE tenant_id = $1 AND id = $2",
        run,
    )
    .await;
    assert_eq!(status, "succeeded", "the bound step completes");
    let (step_id, keys, input): (Uuid, Vec<String>, Value) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row: (Uuid, Vec<String>, Value) = sqlx::query_as(
            "SELECT id, scenario_keys, input FROM run_step
              WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("the step row");
        tx.commit().await.expect("commit");
        row
    };
    assert!(
        keys.is_empty(),
        "an undeclared step records no keys: {keys:?}"
    );
    // The strengthened base-failing half: the step still carries the bound-step context with
    // an empty declared plan (`work_package_spec_version` + `scenario_keys: []`), not `{}` and
    // not the spec's key. Base recorded the old envelope and dispatched `{}`.
    assert!(
        !input
            .as_object()
            .expect("a recorded step input object")
            .is_empty(),
        "the recorded step input is non-empty: {input}"
    );
    assert_eq!(input["card_id"], json!(&card), "{input}");
    assert_eq!(
        input["work_package_spec_version"],
        json!(1),
        "the step input carries the card's pinned spec version: {input}"
    );
    assert_eq!(
        input["scenario_keys"],
        json!([]),
        "the step input carries the empty declared plan: {input}"
    );
    assert_eq!(
        input["inputs"],
        json!({}),
        "the step input carries the run's empty step inputs: {input}"
    );
    {
        let captured = requests.lock().expect("requests");
        assert_eq!(captured.len(), 1, "one model call");
        let content = captured[0]["messages"]
            .as_array()
            .expect("messages")
            .iter()
            .find(|message| message["role"] == "user")
            .and_then(|message| message["content"].as_str())
            .expect("the agent loop received the bound-step context");
        let context: Value = serde_json::from_str(content).expect("the context message is JSON");
        assert_eq!(context["card_id"], json!(&card), "{context}");
        assert_eq!(context["work_package_spec_version"], json!(1), "{context}");
        assert_eq!(context["scenario_keys"], json!([]), "{context}");
        assert_eq!(context["inputs"], json!({}), "{context}");
    }
    let card_id = Uuid::parse_str(&card).expect("card id");
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let steps = conveyor_store::work_package_spec::succeeded_steps_for_card_tx(
        &mut tx,
        seeded.tenant,
        card_id,
    )
    .await
    .expect("the automatic evidence steps");
    tx.commit().await.expect("commit");
    assert!(
        steps.is_empty(),
        "no automatic evidence is derived from an undeclared step: {steps:?}"
    );
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let verified = conveyor_store::work_package_spec::evidence_on_card_tx(
        &mut tx,
        seeded.tenant,
        card_id,
        "p1-1",
        None,
        Some(step_id),
        None,
    )
    .await
    .expect("the evidence read");
    tx.commit().await.expect("commit");
    assert!(!verified, "an empty step verifies no scenario");
}

/// Set the fixture capability's status directly; the actions that change it are proven elsewhere.
async fn set_capability_status(pg: &support::Pg, capability: Uuid, status: &str) {
    sqlx::query("UPDATE capability SET status = $2, version = version + 1 WHERE id = $1")
        .bind(capability)
        .bind(status)
        .execute(&pg.super_pool)
        .await
        .expect("set the capability's status");
}

/// @verify=CAPRUN.1
#[tokio::test]
async fn a_run_without_a_capability_starts() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (capability, _) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    set_capability_status(&pg, capability, "draft").await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let (status, created) = running
        .invoke(
            "runs.create",
            TOKEN,
            json!({ "card_id": card }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let run = Uuid::parse_str(&text(output(&created), "id")).expect("a run id");
    let named: Option<Uuid> = scalar(
        &pg,
        seeded.tenant,
        "SELECT capability_id FROM run WHERE tenant_id = $1 AND id = $2",
        run,
    )
    .await;
    assert_eq!(named, None, "the run names no capability");
}

/// @verify=CAPRUN.3
#[tokio::test]
async fn a_bound_executor_works_on_a_published_capability() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (router, models) = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "published_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release", "title": "Draft job", "charter": "write a draft"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;

    // The capability is edited while the run waits in the queue.
    set_capability_status(&pg, capability, "draft").await;
    execute(&pg, &seeded, run).await;
    let (status, class) = run_state(&pg, seeded.tenant, run).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("failed", Some("capability_not_ready"))
    );
    assert!(
        models.lock().expect("models").is_empty(),
        "no model call is made"
    );

    // A new run on the binding is refused before its row exists.
    let card = create_card(&running, &board, &lane).await;
    let input = json!({ "card_id": card, "job_binding_id": binding });
    let (status, refused) = running
        .invoke("runs.create", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "capability_not_ready", "{refused}");

    set_capability_status(&pg, capability, "active").await;
    let run = start_run(&running, &card, binding).await;
    execute(&pg, &seeded, run).await;
    let (status, class) = run_state(&pg, seeded.tenant, run).await;
    assert_eq!(status, "succeeded", "{class:?}");
}

/// @verify=CAPRUN.15
#[tokio::test]
async fn a_queued_run_is_started_by_hand_on_a_published_capability() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (capability, agent) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (job, release) = seed_job(
        &pg,
        &seeded,
        "started_job",
        json!({"executor_kind": "internal_agent", "prompt_recipe": "agent@1",
               "model_ref": "router/release", "title": "Draft job", "charter": "write a draft"}),
    )
    .await;
    let binding = bind(&pg, &seeded, job, release, agent, capability).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let run = start_run(&running, &card, binding).await;

    set_capability_status(&pg, capability, "draft").await;
    let input = json!({ "id": run });
    let (status, refused) = running
        .invoke("runs.start", TOKEN, input.clone(), None, None, None)
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "capability_not_ready", "{refused}");
    let (state, _) = run_state(&pg, seeded.tenant, run).await;
    assert_eq!(state, "queued", "the refused start changes nothing");

    set_capability_status(&pg, capability, "active").await;
    let (status, started) = running
        .invoke("runs.start", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{started}");
    assert_eq!(output(&started)["status"], "running", "{started}");
}

/// Bind a capability to the type of a card, so `runs.create` names it on the card's runs.
async fn bind_card_type(pg: &support::Pg, card: &str, capability: Uuid) {
    let bound = sqlx::query(
        "UPDATE card_type SET capability_id = $2
          WHERE id = (SELECT card_type_id FROM card WHERE id = $1)",
    )
    .bind(Uuid::parse_str(card).expect("a card id"))
    .bind(capability)
    .execute(&pg.super_pool)
    .await
    .expect("bind the card type");
    assert_eq!(bound.rows_affected(), 1);
}

/// A queued run without a binding; its card's type names `capability`.
async fn queue_card_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    board: &str,
    lane: &str,
    capability: Uuid,
) -> Uuid {
    let card = create_card(running, board, lane).await;
    bind_card_type(pg, &card, capability).await;
    let (status, created) = running
        .invoke(
            "runs.create",
            TOKEN,
            json!({ "card_id": card }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let run = Uuid::parse_str(&text(output(&created), "id")).expect("a run id");
    let named: Option<Uuid> = scalar(
        pg,
        seeded.tenant,
        "SELECT capability_id FROM run WHERE tenant_id = $1 AND id = $2",
        run,
    )
    .await;
    assert_eq!(named, Some(capability), "the run names the capability");
    run
}

/// @verify=CAPRUN.16
#[tokio::test]
async fn a_queued_card_run_starts_on_a_published_capability() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (capability, _) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (board, lane) = board_and_lane(&running).await;
    let refused = queue_card_run(&pg, &seeded, &running, &board, &lane, capability).await;
    let started = queue_card_run(&pg, &seeded, &running, &board, &lane, capability).await;

    set_capability_status(&pg, capability, "draft").await;
    execute(&pg, &seeded, refused).await;
    let (status, class) = run_state(&pg, seeded.tenant, refused).await;
    assert_eq!(
        (status.as_str(), class.as_deref()),
        ("failed", Some("capability_not_ready"))
    );

    set_capability_status(&pg, capability, "active").await;
    execute(&pg, &seeded, started).await;
    let (status, class) = run_state(&pg, seeded.tenant, started).await;
    assert_eq!(status, "running", "{class:?}");
}

/// @verify=CAPRUN.17
#[tokio::test]
async fn an_approval_starts_a_queued_run_on_a_published_capability() {
    let _guard = STUBS.lock().await;
    let (pg, seeded, running) = fixture().await;
    let (capability, _) = seed_agent(&pg, &seeded, Some("agent@1"), "router/medium").await;
    let (board, lane) = board_and_lane(&running).await;

    for (capability_status, expected) in [("draft", "queued"), ("active", "running")] {
        set_capability_status(&pg, capability, "active").await;
        let run = queue_card_run(&pg, &seeded, &running, &board, &lane, capability).await;
        let (status, requested) = running
            .invoke(
                "approvals.request",
                TOKEN,
                json!({"gate": "start_review", "kind": "gate", "run_id": run}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{requested}");

        set_capability_status(&pg, capability, capability_status).await;
        let (status, decided) = running
            .invoke(
                "approvals.decide",
                support::REVIEWER,
                json!({"approval_id": text(output(&requested), "id"), "decision": "approve"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{decided}");
        assert_eq!(output(&decided)["status"], "approved", "{decided}");
        let (state, class) = run_state(&pg, seeded.tenant, run).await;
        assert_eq!(state, expected, "{capability_status}: {class:?}");
    }
}
