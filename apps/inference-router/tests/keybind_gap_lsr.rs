//! Dedicated tests for the three closed-unit #3047 Laya-shadow keys (gap unit #3420).
//!
//! #3047's shadow table was superseded by migration 0023 (owner decision 2026-12-19, #3099): the
//! unique identity is now `(tenant_id, request_sha256, rubric_version, prompt_version,
//! laya_model)` rather than a global fingerprint, the tool columns are `tool_count` NOT NULL and
//! `tool_names`, and tool-bearing traffic is classified with its tool context instead of
//! abstaining. These tests exercise the surviving contracts with literal `@verify` tags; the
//! existing successor tests (`shadow.rs`/`migrations.rs`) keep their own tags untouched.

use crate::common;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::billing::AllowAllGate;
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::laya::{LayaClient, PROMPT_VERSION, RUBRIC_VERSION};
use conveyor_inference_router::ledger::{self, ShadowRow};
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

const CALLER_TENANT: &str = "7d9c2b6e-0f3a-4a57-9c1e-2b6a1f0e4d55";

async fn migrated() -> common::TestDb {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    db
}

// ── stubs ─────────────────────────────────────────────────────────────────────────────────────

#[derive(Clone)]
struct LayaHandle {
    hits: Arc<AtomicUsize>,
}

impl LayaHandle {
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

async fn laya_stub() -> (std::net::SocketAddr, LayaHandle) {
    async fn handler(State(handle): State<LayaHandle>, Json(_body): Json<Value>) -> Response {
        handle.hits.fetch_add(1, Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(10)).await;
        Json(json!({
            "model": "laya-english-0.4.2",
            "answers": {
                "small_safe": {
                    "type": "choice",
                    "choice": "not_small",
                    "probabilities": {"small": 0.1, "not_small": 0.9},
                    "confidence": 0.8
                },
                "task_fit": {
                    "type": "choice",
                    "choice": "needs_external_or_tools",
                    "probabilities": {"no_external_or_tools": 0.1, "needs_external_or_tools": 0.9},
                    "confidence": 0.8
                }
            },
            "usage": {
                "input_tokens": 12,
                "output_tokens": 0,
                "state_tokens": 400,
                "state_tokens_used": 17
            }
        }))
        .into_response()
    }
    let handle = LayaHandle {
        hits: Arc::new(AtomicUsize::new(0)),
    };
    let app = Router::new()
        .route("/v1/systemone", post(handler))
        .with_state(handle.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the laya stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    (address, handle)
}

async fn stub_provider() -> std::net::SocketAddr {
    async fn handler(Json(_body): Json<Value>) -> Response {
        Json(json!({
            "id": "chatcmpl-test",
            "model": "stub-model",
            "served_model": "stub-model",
            "choices": [{"index": 0, "message": {"role": "assistant", "content": "stub completion"}, "finish_reason": "stop"}],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
        }))
        .into_response()
    }
    let app = Router::new().route("/v1/chat/completions", post(handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the provider stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    address
}

// ── state + requests ─────────────────────────────────────────────────────────────────────────

async fn shadow_state(
    pool: sqlx::PgPool,
    provider: std::net::SocketAddr,
    env: &[(&str, &str)],
) -> AppState {
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-openai\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{provider}/v1\n    model: stub-model\n    model_aliases:\n      stub-model: stub-model\ndefault_chain: [stub-openai]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let map: HashMap<String, String> = env
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    let config = Config::from_lookup(|key| map.get(key).cloned()).expect("config");
    let laya = Arc::new(LayaClient::from_config(&config));
    AppState::with_deps(
        config,
        router,
        AppDeps {
            ledger: Some(pool),
            budget: Arc::new(AllowAllGate),
            laya,
            ..AppDeps::default()
        },
    )
}

fn tool_bearing_request() -> axum::body::Body {
    axum::body::Body::from(
        json!({
            "model": "stub-model",
            "messages": [{"role": "user", "content": "look it up"}],
            "max_tokens": 8,
            "tools": [
                {"type": "function", "function": {
                    "name": "lookup",
                    "description": "Look up one stored record",
                    "parameters": {"type": "object", "properties": {"id": {"type": "string"}}}
                }},
                {"type": "function", "function": {
                    "name": "fetch",
                    "description": "Fetch a URL",
                    "parameters": {"type": "object", "properties": {"url": {"type": "string"}}}
                }}
            ]
        })
        .to_string(),
    )
}

async fn send_request(state: AppState, body: axum::body::Body) -> axum::response::Response {
    conveyor_inference_router::router::router(state)
        .oneshot(
            axum::http::Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("x-tenant-id", CALLER_TENANT)
                .body(body)
                .expect("request"),
        )
        .await
        .expect("router answers")
}

async fn wait_for_shadow_rows(pool: &sqlx::PgPool, want: i64) -> Vec<Value> {
    for _ in 0..400 {
        let rows: Vec<Value> =
            sqlx::query_scalar("SELECT to_jsonb(s) FROM inference_laya_shadow s ORDER BY id")
                .fetch_all(pool)
                .await
                .expect("read the shadow rows");
        if rows.len() as i64 >= want {
            return rows;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the shadow row was not written");
}

const INSERT_SHADOW: &str = "INSERT INTO inference_laya_shadow (
    tenant_id, request_sha256, traffic_class, rubric_version, prompt_version, laya_model,
    laya_answer, laya_latency_ms
) VALUES ($1, $2, 'tool_free_short', $3, $4, 'jev-latest', '{}'::jsonb, 1)";

// @verify=LSR-1.1
#[tokio::test]
async fn the_same_request_updates_one_shadow_row_to_the_latest_answer() {
    let db = migrated().await;
    let tenant = Uuid::parse_str(CALLER_TENANT).expect("tenant uuid");
    let sha = "b".repeat(64);
    let first = ShadowRow {
        request_sha256: sha.clone(),
        tenant_id: tenant,
        traffic_class: "tool_free_short".to_owned(),
        rubric_version: RUBRIC_VERSION.to_owned(),
        prompt_version: PROMPT_VERSION.to_owned(),
        laya_model: "laya-english-0.4.2".to_owned(),
        laya_answer: Some(json!({"small_safe": {"choice": "small"}})),
        laya_probabilities: Some(json!({"small_safe": {"small": 0.9}})),
        laya_latency_ms: 11,
        called_laya: true,
        ..ShadowRow::default()
    };
    ledger::insert_shadow(&db.pool, &first)
        .await
        .expect("first observation");
    let second = ShadowRow {
        laya_answer: Some(json!({"small_safe": {"choice": "not_small"}})),
        laya_probabilities: Some(json!({"small_safe": {"not_small": 0.8}})),
        laya_latency_ms: 22,
        ..first.clone()
    };
    ledger::insert_shadow(&db.pool, &second)
        .await
        .expect("second observation");

    let rows: Vec<Value> = sqlx::query_scalar("SELECT to_jsonb(s) FROM inference_laya_shadow s")
        .fetch_all(&db.pool)
        .await
        .expect("read the shadow rows");
    assert_eq!(rows.len(), 1, "one latest-wins row for the identity");
    assert_eq!(rows[0]["laya_answer"]["small_safe"]["choice"], "not_small");
    assert_eq!(
        rows[0]["laya_probabilities"]["small_safe"]["not_small"],
        0.8
    );
    assert_eq!(rows[0]["laya_latency_ms"], json!(22));
    assert_eq!(rows[0]["laya_model"], "laya-english-0.4.2");
}

// @verify=LSR-1.2
#[tokio::test]
async fn the_shadow_table_is_unique_per_fingerprint_and_carries_tool_columns() {
    let db = migrated().await;
    let columns: Vec<(String, String)> = sqlx::query_as(
        "SELECT column_name::text, data_type::text
           FROM information_schema.columns
          WHERE table_schema = 'public'
            AND table_name = 'inference_laya_shadow'
            AND column_name IN ('tool_count', 'tool_names')
          ORDER BY column_name",
    )
    .fetch_all(&db.pool)
    .await
    .expect("read the tool columns");
    assert_eq!(
        columns,
        vec![
            ("tool_count".to_owned(), "integer".to_owned()),
            ("tool_names".to_owned(), "jsonb".to_owned())
        ]
    );

    let tenant = Uuid::parse_str(CALLER_TENANT).expect("tenant uuid");
    let sha = "c".repeat(64);
    sqlx::query(INSERT_SHADOW)
        .bind(tenant)
        .bind(&sha)
        .bind(RUBRIC_VERSION)
        .bind(PROMPT_VERSION)
        .execute(&db.pool)
        .await
        .expect("first row");
    let duplicate = sqlx::query(INSERT_SHADOW)
        .bind(tenant)
        .bind(&sha)
        .bind(RUBRIC_VERSION)
        .bind(PROMPT_VERSION)
        .execute(&db.pool)
        .await;
    let error = duplicate.expect_err("a second direct insert of the same identity is refused");
    assert!(
        matches!(error, sqlx::Error::Database(ref database) if database.is_unique_violation()),
        "expected a unique violation, got: {error}"
    );

    // The tool columns carry their type constraints.
    let bad_count = sqlx::query(
        "INSERT INTO inference_laya_shadow (
            tenant_id, request_sha256, traffic_class, rubric_version, prompt_version, laya_model,
            laya_answer, laya_latency_ms, tool_count, tool_names
         ) VALUES ($1, $2, 'tool_bearing', $3, $4, 'jev-latest', '{}'::jsonb, 1, -1, '[]'::jsonb)",
    )
    .bind(tenant)
    .bind("d".repeat(64))
    .bind(RUBRIC_VERSION)
    .bind(PROMPT_VERSION)
    .execute(&db.pool)
    .await;
    assert!(bad_count.is_err(), "a negative tool_count must be refused");

    let bad_names = sqlx::query(
        "INSERT INTO inference_laya_shadow (
            tenant_id, request_sha256, traffic_class, rubric_version, prompt_version, laya_model,
            laya_answer, laya_latency_ms, tool_count, tool_names
         ) VALUES ($1, $2, 'tool_bearing', $3, $4, 'jev-latest', '{}'::jsonb, 1, 1, '{}'::jsonb)",
    )
    .bind(tenant)
    .bind("e".repeat(64))
    .bind(RUBRIC_VERSION)
    .bind(PROMPT_VERSION)
    .execute(&db.pool)
    .await;
    assert!(bad_names.is_err(), "a non-array tool_names must be refused");
}

// @verify=LSR-3.1
#[tokio::test]
async fn a_tool_bearing_request_records_its_structured_tool_row() {
    let provider = stub_provider().await;
    let (laya, handle) = laya_stub().await;
    let db = migrated().await;
    let state = shadow_state(
        db.pool.clone(),
        provider,
        &[
            ("INFERENCE_ROUTER_ROUTE_HINT", "shadow"),
            ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
            ("INFERENCE_ROUTER_LAYA_URL", &format!("http://{laya}")),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
        ],
    )
    .await;
    let response = send_request(state, tool_bearing_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);

    let rows = wait_for_shadow_rows(&db.pool, 1).await;
    let shadow = &rows[0];
    // #3099 (owner decision 2026-12-19) supersedes the #3047 abstain: tool-bearing traffic is
    // now classified with its tool context, and the structured tool columns stay the signal.
    assert_eq!(shadow["traffic_class"], "tool_bearing");
    assert_eq!(shadow["tool_count"], json!(2));
    assert_eq!(shadow["tool_names"], json!(["lookup", "fetch"]));
    assert_eq!(shadow["route_hint"], "tier-medium");
    assert_eq!(shadow["route_hint_reason"], "tools");
    assert_eq!(shadow["tenant_id"], CALLER_TENANT);
    assert_eq!(shadow["called_laya"], Value::Bool(true));
    assert_eq!(shadow["laya_error"], Value::Null);
    assert_eq!(handle.hits(), 1, "tool-bearing traffic is classified");
}
