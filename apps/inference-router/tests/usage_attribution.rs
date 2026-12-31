//! Usage attribution for the four caller-facing model identifiers.
//!
//! These tests pin the owner requirement: `local-llm`, `medium`, `small` and `large` are
//! recorded distinctly on the ledger (`requested_model`) and on every cost event (`model`),
//! while `served_model` and `provider` carry the actual serving model/provider. They also pin
//! tenant, caller-app (`X-App-Id`) and licence attribution, streaming parity, failover attempt
//! accounting, and the producer's cost-event field list.

use crate::common;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::billing::AllowAllGate;
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::metering::{CostEvent, CostSink};
use conveyor_inference_router::policy::PolicyStore;
use conveyor_inference_router::provider::BoxFuture;
use conveyor_inference_router::routing::{LARGE_ENTITLEMENT, RouterService};
use conveyor_inference_router::state::{AppDeps, AppState};
use serde_json::{Value, json};
use tower::ServiceExt;

const TOKEN: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const TENANT: &str = "00000000-0000-4000-8000-0000000000a1";
const LICENSE: &str = "00000000-0000-4000-8000-0000000000c1";
const APP_ID: &str = "workers";
const INTERNAL_SECRET: &str = "stub-internal-secret";

#[derive(Default)]
struct Recorder(Mutex<Vec<CostEvent>>);

impl CostSink for Recorder {
    fn emit<'a>(&'a self, event: &'a CostEvent) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            self.0.lock().expect("recorder").push(event.clone());
            true
        })
    }
}

#[derive(Clone)]
struct ProviderState {
    id_prefix: String,
    status: u16,
}

async fn provider_handler(State(state): State<ProviderState>, Json(body): Json<Value>) -> Response {
    if state.status != 200 {
        return (
            StatusCode::from_u16(state.status).expect("status"),
            Json(json!({"error": {"message": "stub failure"}})),
        )
            .into_response();
    }
    let model = body
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_owned();
    if body.get("stream").and_then(Value::as_bool).unwrap_or(false) {
        let id = format!("chatcmpl-{}", state.id_prefix);
        let frame = |choices: Value, usage: Value| {
            let chunk = json!({
                "id": id.clone(),
                "object": "chat.completion.chunk",
                "created": 0,
                "model": model.clone(),
                "choices": choices,
                "usage": usage,
            });
            format!(
                "data: {}\n\n",
                serde_json::to_string(&chunk).expect("chunk")
            )
        };
        let mut text = String::new();
        text.push_str(&frame(
            json!([{"index": 0, "delta": {"role": "assistant", "content": ""}, "finish_reason": null}]),
            Value::Null,
        ));
        text.push_str(&frame(
            json!([{"index": 0, "delta": {"content": "stub "}, "finish_reason": null}]),
            Value::Null,
        ));
        text.push_str(&frame(
            json!([{"index": 0, "delta": {"content": "completion"}, "finish_reason": null}]),
            Value::Null,
        ));
        text.push_str(&frame(
            json!([{"index": 0, "delta": {}, "finish_reason": "stop"}]),
            Value::Null,
        ));
        text.push_str(&frame(
            json!([]),
            json!({"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}),
        ));
        text.push_str("data: [DONE]\n\n");
        return (
            [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
            text,
        )
            .into_response();
    }
    Json(json!({
        "id": format!("chatcmpl-{}", state.id_prefix),
        "model": model,
        "choices": [{
            "index": 0,
            "message": {"role": "assistant", "content": "stub completion"},
            "finish_reason": "stop"
        }],
        "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
    }))
    .into_response()
}

async fn start_provider(id_prefix: &str, status: u16) -> SocketAddr {
    let app = Router::new()
        .route("/v1/chat/completions", post(provider_handler))
        .with_state(ProviderState {
            id_prefix: id_prefix.to_owned(),
            status,
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind provider stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    address
}

fn licence_payload() -> Value {
    json!({
        "active": true,
        "tenant_id": TENANT,
        "license_id": LICENSE,
        "app": {"key": "inference-router"},
        "expires_at": "2030-01-01T00:00:00Z",
        "plan": {"code": "large-model", "entitlements": [LARGE_ENTITLEMENT]},
        // The paid-tier licence carries the active paid-only add-on (#4651).
        "addons": [{
            "scope": "paid",
            "cap_tokens": 1_000_000_000_i64,
            "remaining_tokens": 900_000_000_i64,
            "active": true
        }],
    })
}

async fn start_licences() -> SocketAddr {
    async fn handler() -> Json<Value> {
        Json(licence_payload())
    }
    let app = Router::new().route("/license/introspect", post(handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind licence stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("licence stub serves")
    });
    address
}

fn config(
    mode: &str,
    licences: Option<SocketAddr>,
    policy_mode: Option<&str>,
    internal_secret: Option<&str>,
) -> Config {
    let mode = mode.to_owned();
    let url = licences.map(|address| format!("http://{address}/license/introspect"));
    let policy_mode = policy_mode.map(str::to_owned);
    let internal_secret = internal_secret.map(str::to_owned);
    Config::from_lookup(move |key| match key {
        "INFERENCE_ROUTER_INTROSPECT_MODE" => Some(mode.clone()),
        "INFERENCE_ROUTER_LICENSE_INTROSPECT_URL" => url.clone(),
        "INFERENCE_ROUTER_LICENSE_INTROSPECT_FAIL_OPEN" => Some("false".to_owned()),
        "INFERENCE_ROUTER_POLICY_MODE" => policy_mode.clone(),
        "INFERENCE_ROUTER_INTERNAL_SECRET" => internal_secret.clone(),
        _ => None,
    })
    .expect("config")
}

fn app_state(
    config: Config,
    catalog: Catalog,
    pool: Option<sqlx::PgPool>,
    recorder: Arc<Recorder>,
    policy: Option<Arc<PolicyStore>>,
) -> AppState {
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let mut deps = AppDeps {
        ledger: pool,
        budget: Arc::new(AllowAllGate),
        cost: recorder,
        ..AppDeps::default()
    };
    if let Some(policy) = policy {
        deps.policy = policy;
    }
    AppState::with_deps(config, router, deps)
}

fn tier_catalog(mini3: SocketAddr, pgx: SocketAddr, deepseek: SocketAddr) -> Catalog {
    Catalog::from_yaml(&format!(
        r#"
providers:
  - name: mini3-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{mini3}/v1
    model: openbmb/MiniCPM5-15B-A2.5B-MLX
    model_aliases:
      small: openbmb/MiniCPM5-15B-A2.5B-MLX
  - name: pgx-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{pgx}/v1
    model: local-llm
    model_aliases:
      local-llm: local-llm
      medium: local-llm
  - name: deepseek
    enabled: true
    protocol: openai
    endpoint: http://{deepseek}/v1
    model: deepseek-v4-flash
    model_aliases:
      large: deepseek-v4-flash
default_chain: [pgx-local]
"#
    ))
    .expect("tier catalog")
}

fn pgx_catalog(pgx: SocketAddr) -> Catalog {
    Catalog::from_yaml(&format!(
        r#"
providers:
  - name: pgx-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{pgx}/v1
    model: local-llm
    model_aliases:
      local-llm: local-llm
      medium: local-llm
default_chain: [pgx-local]
"#
    ))
    .expect("pgx catalog")
}

fn request_body(model: Option<&str>, stream: bool) -> Body {
    let mut body = json!({
        "messages": [{"role": "user", "content": "hi"}],
        "max_tokens": 8,
        "stream": stream,
    });
    if let Some(model) = model {
        body["model"] = json!(model);
    }
    Body::from(body.to_string())
}

async fn send_completion(
    state: AppState,
    body: Body,
    headers: &[(&str, &str)],
) -> (StatusCode, Value) {
    let mut builder =
        Request::post("/api/chat/completions").header("content-type", "application/json");
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let response = conveyor_inference_router::router::router(state)
        .oneshot(builder.body(body).expect("request"))
        .await
        .expect("router answers");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .expect("body");
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

async fn ledger_rows(pool: &sqlx::PgPool) -> Vec<Value> {
    sqlx::query_scalar("SELECT row_to_json(t) FROM (SELECT * FROM inference_call ORDER BY id) t")
        .fetch_all(pool)
        .await
        .expect("the ledger rows")
}

fn bearer() -> String {
    format!("Bearer {TOKEN}")
}

async fn wait_for_rows(pool: &sqlx::PgPool, want: i64) {
    for _ in 0..200 {
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call")
            .fetch_one(pool)
            .await
            .expect("count");
        if count >= want {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the streamed row was not written");
}

async fn wait_for_events(recorder: &Recorder, want: usize) {
    for _ in 0..200 {
        if recorder.0.lock().expect("recorder").len() >= want {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the streamed cost event was not emitted");
}

async fn seed_policy(pool: &sqlx::PgPool, doc: &Value) {
    let tenant = uuid::Uuid::parse_str(TENANT).expect("tenant uuid");
    sqlx::query(
        "INSERT INTO tenant_inference_policy_version
            (tenant_id, version, doc, doc_sha256, actor_kind, actor_ref_hash)
         VALUES ($1, 1, $2, 'test', 'test', 'test')",
    )
    .bind(tenant)
    .bind(doc)
    .execute(pool)
    .await
    .expect("the version row");
    sqlx::query("INSERT INTO tenant_inference_policy (tenant_id, active_version) VALUES ($1, 1)")
        .bind(tenant)
        .execute(pool)
        .await
        .expect("the active row");
}

/// @verify=UA.1
#[tokio::test]
async fn four_identifiers_are_distinct_in_ledger_and_cost_events() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let mini3 = start_provider("mini3", 200).await;
    let pgx = start_provider("pgx", 200).await;
    let deepseek = start_provider("deepseek", 200).await;
    let licences = start_licences().await;
    let recorder = Arc::new(Recorder::default());
    let state = app_state(
        config("enforce", Some(licences), None, None),
        tier_catalog(mini3, pgx, deepseek),
        Some(db.pool.clone()),
        Arc::clone(&recorder),
        None,
    );
    let auth = bearer();
    let cases = [
        ("local-llm", "pgx-local", "local-llm"),
        ("medium", "pgx-local", "local-llm"),
        ("small", "mini3-local", "openbmb/MiniCPM5-15B-A2.5B-MLX"),
        ("large", "deepseek", "deepseek-v4-flash"),
    ];
    for (model, _provider, _served_model) in cases {
        let (status, response) = send_completion(
            state.clone(),
            request_body(Some(model), false),
            &[("authorization", &auth), ("x-app-id", APP_ID)],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{model}: {response}");
    }

    let rows = ledger_rows(&db.pool).await;
    assert_eq!(rows.len(), cases.len());
    let mut identifiers: Vec<&str> = rows
        .iter()
        .map(|row| row["requested_model"].as_str().expect("requested_model"))
        .collect();
    identifiers.sort_unstable();
    assert_eq!(identifiers, ["large", "local-llm", "medium", "small"]);
    for (row, (model, provider, served_model)) in rows.iter().zip(cases) {
        assert_eq!(row["requested_model"], model);
        assert_eq!(row["served_provider"], provider);
        assert_eq!(row["served_model"], served_model);
        assert_eq!(row["app_id"], APP_ID);
        assert_eq!(row["tenant_id"], TENANT);
        assert_eq!(row["licence_id"], LICENSE);
    }

    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), cases.len());
    for (event, (model, provider, served_model)) in events.iter().zip(cases) {
        assert_eq!(event.model, model, "{model}");
        assert_eq!(event.provider, provider, "{model}");
        assert_eq!(event.served_model.as_deref(), Some(served_model), "{model}");
        assert_eq!(event.app_id.as_deref(), Some(APP_ID), "{model}");
        assert_eq!(event.tenant_id.as_deref(), Some(TENANT), "{model}");
        assert_eq!(event.license_id.as_deref(), Some(LICENSE), "{model}");
        assert_eq!(event.service_key, "inference-router", "{model}");
    }
}

/// @verify=UA.2
#[tokio::test]
async fn default_and_omitted_models_record_as_local_llm() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let pgx = start_provider("pgx", 200).await;
    let recorder = Arc::new(Recorder::default());
    let state = app_state(
        config("off", None, None, None),
        pgx_catalog(pgx),
        Some(db.pool.clone()),
        Arc::clone(&recorder),
        None,
    );
    for model in [None, Some("default")] {
        let (status, response) = send_completion(
            state.clone(),
            request_body(model, false),
            &[("x-tenant-id", TENANT), ("x-app-id", APP_ID)],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{model:?}: {response}");
    }

    let rows = ledger_rows(&db.pool).await;
    assert_eq!(rows.len(), 2);
    for row in &rows {
        assert_eq!(row["requested_model"], "local-llm");
        assert_eq!(row["served_provider"], "pgx-local");
        assert_eq!(row["served_model"], "local-llm");
        assert_eq!(row["app_id"], APP_ID);
    }
    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 2);
    for event in events.iter() {
        assert_eq!(event.model, "local-llm");
        assert_eq!(event.served_model.as_deref(), Some("local-llm"));
    }
}

/// @verify=UA.3
#[tokio::test]
async fn a_caller_app_tenant_and_licence_land_on_the_ledger_and_cost_event() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let pgx = start_provider("pgx", 200).await;
    let licences = start_licences().await;
    let recorder = Arc::new(Recorder::default());
    let state = app_state(
        config("enforce", Some(licences), None, None),
        pgx_catalog(pgx),
        Some(db.pool.clone()),
        Arc::clone(&recorder),
        None,
    );
    let auth = bearer();
    let (status, response) = send_completion(
        state,
        request_body(Some("local-llm"), false),
        &[("authorization", &auth), ("x-app-id", APP_ID)],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");

    let rows = ledger_rows(&db.pool).await;
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row["tenant_id"], TENANT);
    assert_eq!(row["licence_id"], LICENSE);
    assert_eq!(row["app_id"], APP_ID);

    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 1);
    let event = &events[0];
    assert_eq!(event.tenant_id.as_deref(), Some(TENANT));
    assert_eq!(event.license_id.as_deref(), Some(LICENSE));
    assert_eq!(event.app_id.as_deref(), Some(APP_ID));
    assert_eq!(event.service_key, "inference-router");
}

/// @verify=UA.4
#[tokio::test]
async fn a_streamed_request_records_the_same_identifier_and_app_attribution() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let pgx = start_provider("pgx", 200).await;
    let licences = start_licences().await;
    let recorder = Arc::new(Recorder::default());
    let state = app_state(
        config("enforce", Some(licences), None, None),
        pgx_catalog(pgx),
        Some(db.pool.clone()),
        Arc::clone(&recorder),
        None,
    );
    let auth = bearer();
    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("authorization", &auth)
                .header("x-app-id", APP_ID)
                .body(request_body(Some("medium"), true))
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let text = String::from_utf8(bytes.to_vec()).expect("utf8");
    assert!(text.ends_with("data: [DONE]\n\n"), "{text}");

    wait_for_rows(&db.pool, 1).await;
    wait_for_events(&recorder, 1).await;
    let rows = ledger_rows(&db.pool).await;
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row["streamed"], true);
    assert_eq!(row["requested_model"], "medium");
    assert_eq!(row["served_provider"], "pgx-local");
    assert_eq!(row["served_model"], "local-llm");
    assert_eq!(row["app_id"], APP_ID);
    assert_eq!(row["tenant_id"], TENANT);
    assert_eq!(row["licence_id"], LICENSE);

    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].model, "medium");
    assert_eq!(events[0].served_model.as_deref(), Some("local-llm"));
    assert_eq!(events[0].app_id.as_deref(), Some(APP_ID));
    assert_eq!(events[0].provider, "pgx-local");
}

/// @verify=UA.5
#[tokio::test]
async fn the_internal_calls_read_exposes_app_id() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let pgx = start_provider("pgx", 200).await;
    let recorder = Arc::new(Recorder::default());
    let state = app_state(
        config("off", None, None, Some(INTERNAL_SECRET)),
        pgx_catalog(pgx),
        Some(db.pool.clone()),
        Arc::clone(&recorder),
        None,
    );
    let correlation = "00000000-0000-4000-8000-0000000000e1";
    let (status, response) = send_completion(
        state.clone(),
        request_body(Some("local-llm"), false),
        &[
            ("x-tenant-id", TENANT),
            ("x-app-id", APP_ID),
            ("x-correlation-id", correlation),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::get(format!(
                "/api/internal/inference-calls?correlation_id={correlation}"
            ))
            .header("x-internal-secret", INTERNAL_SECRET)
            .body(Body::empty())
            .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .expect("body");
    let body: Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(body["rows"][0]["app_id"], APP_ID);
}

/// @verify=UA.6
#[tokio::test]
async fn failover_attempts_keep_requested_identifier_and_per_attempt_served_model() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let policy_doc = json!({
        "schema": 1,
        "setup": "local",
        "tiers": {
            "medium": [
                {
                    "target": {"kind": "platform", "provider": "stub-fail"},
                    "model": "stub-model",
                    "failover_on_error": true,
                    "failover_on_validation": false
                },
                {
                    "target": {"kind": "platform", "provider": "stub-openai"},
                    "model": "stub-model",
                    "failover_on_error": true,
                    "failover_on_validation": false
                }
            ]
        }
    });
    seed_policy(&db.pool, &policy_doc).await;
    let failing = start_provider("fail", 500).await;
    let serving = start_provider("serve", 200).await;
    let catalog = Catalog::from_yaml(&format!(
        r#"
providers:
  - name: stub-fail
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{failing}/v1
    model: stub-model
  - name: stub-openai
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{serving}/v1
    model: stub-model
default_chain: [stub-openai]
"#
    ))
    .expect("catalog");
    let recorder = Arc::new(Recorder::default());
    let policy = Arc::new(PolicyStore::new(
        Some(db.pool.clone()),
        Duration::from_secs(15),
    ));
    let state = app_state(
        config("off", None, Some("on"), None),
        catalog,
        Some(db.pool.clone()),
        Arc::clone(&recorder),
        Some(policy),
    );
    let (status, response) = send_completion(
        state,
        request_body(Some("medium"), false),
        &[("x-tenant-id", TENANT), ("x-app-id", APP_ID)],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");

    let rows = ledger_rows(&db.pool).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["requested_model"], "medium");
    assert_eq!(rows[0]["served_provider"], "stub-openai");
    assert_eq!(rows[0]["served_model"], "stub-model");
    assert_eq!(rows[0]["policy_version"], 1);

    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 2, "one cost event per attempt");
    assert_eq!(events[0].model, "medium");
    assert_eq!(events[0].provider, "stub-fail");
    assert_eq!(events[0].served_model, None);
    assert_eq!(events[0].provider_request_id, None);
    assert_eq!(events[0].input_tokens, 0);
    assert_eq!(events[0].output_tokens, 0);
    assert!(!events[0].fallback_used);

    assert_eq!(events[1].model, "medium");
    assert_eq!(events[1].provider, "stub-openai");
    assert_eq!(events[1].served_model.as_deref(), Some("stub-model"));
    assert_eq!(
        events[1].provider_request_id.as_deref(),
        Some("chatcmpl-serve")
    );
    assert_eq!(events[1].input_tokens, 7);
    assert_eq!(events[1].output_tokens, 3);
    assert!(events[1].fallback_used);
    for event in events.iter() {
        assert_eq!(event.app_id.as_deref(), Some(APP_ID));
    }
}

/// @verify=UA.7
#[test]
fn cost_event_field_pairs_carry_attribution() {
    let event = CostEvent {
        tenant_id: Some(TENANT.to_owned()),
        license_id: Some(LICENSE.to_owned()),
        app_id: Some(APP_ID.to_owned()),
        service_key: "inference-router".to_owned(),
        cost_source: "inference-router".to_owned(),
        provider: "pgx-local".to_owned(),
        model: "medium".to_owned(),
        served_model: Some("local-llm".to_owned()),
        input_tokens: 7,
        output_tokens: 3,
        cost_usd: "0.00000000".to_owned(),
        latency_ms: 5,
        ..CostEvent::default()
    };
    let pairs: HashMap<&str, String> = event.field_pairs().into_iter().collect();
    assert_eq!(pairs["model"], "medium");
    assert_eq!(pairs["provider"], "pgx-local");
    assert_eq!(pairs["served_model"], "local-llm");
    assert_eq!(pairs["tenant_id"], TENANT);
    assert_eq!(pairs["license_id"], LICENSE);
    assert_eq!(pairs["app_id"], APP_ID);
    assert_eq!(pairs["service_key"], "inference-router");
}
