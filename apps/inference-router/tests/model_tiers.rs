//! Model-tier routing guarantees: the local default, the `small`/`medium`/`large`
//! identifiers, and the entitlement gate on `large` / `deepseek`.
//!
//! These tests construct a catalog with deepseek ENABLED (not disabled), aliases
//! `small`/`medium`/`large` on the three providers, `local-llm` only on pgx-local, and a
//! `default_chain` that may include deepseek. They count upstream hits directly, so the
//! "never hits deepseek" assertions are about actual provider attempts, not status codes alone.

use crate::common;

use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::contract::schemas::ChatCompletionRequest;
use conveyor_inference_router::policy::{Hop, ResolvedHop, Target};
use conveyor_inference_router::routing::{
    CLASSIFICATION_HEADER, DEEPSEEK_REQUIRES_LARGE_MODEL, DispatchAccess, LARGE_ENTITLEMENT,
    LARGE_REQUIRES_ENTITLEMENT, RouterService,
};
use conveyor_inference_router::state::{AppDeps, AppState};
use serde_json::{Value, json};
use tower::ServiceExt;

const TOKEN: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const TENANT: &str = "00000000-0000-4000-8000-0000000000a1";
const LICENSE: &str = "00000000-0000-4000-8000-0000000000c1";

#[derive(Clone)]
struct ProviderState {
    name: String,
    hits: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<String>>>,
    status: u16,
}

struct Stub {
    address: SocketAddr,
    hits: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<String>>>,
}

async fn start_provider(name: &str, status: u16) -> Stub {
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let state = ProviderState {
        name: name.to_owned(),
        hits: Arc::clone(&hits),
        seen: Arc::clone(&seen),
        status,
    };
    async fn handler(State(state): State<ProviderState>, Json(body): Json<Value>) -> Response {
        state.hits.fetch_add(1, Ordering::SeqCst);
        if let Some(model) = body.get("model").and_then(Value::as_str) {
            state.seen.lock().expect("seen").push(model.to_owned());
        }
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
            .unwrap_or("unknown");
        Json(json!({
            "id": format!("chatcmpl-{name}", name = state.name),
            "model": model,
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": format!("answer from {name}", name = state.name)},
                "finish_reason": "stop"
            }],
            "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
        }))
        .into_response()
    }
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind provider stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    Stub {
        address,
        hits,
        seen,
    }
}

type LicenceHits = Arc<AtomicUsize>;

async fn start_licences(payload: Value, status: u16) -> (SocketAddr, LicenceHits) {
    let hits = Arc::new(AtomicUsize::new(0));
    #[derive(Clone)]
    struct LicenceStub {
        payload: Value,
        status: u16,
        hits: LicenceHits,
    }
    async fn handler(State(state): State<LicenceStub>) -> Response {
        state.hits.fetch_add(1, Ordering::SeqCst);
        (
            StatusCode::from_u16(state.status).expect("status"),
            Json(state.payload),
        )
            .into_response()
    }
    let app = Router::new()
        .route("/license/introspect", post(handler))
        .with_state(LicenceStub {
            payload,
            status,
            hits: Arc::clone(&hits),
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind licence stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    (address, hits)
}

fn licence_payload(entitlements: Option<Vec<&str>>) -> Value {
    let mut payload = json!({
        "active": true,
        "tenant_id": TENANT,
        "license_id": LICENSE,
        "app": {"key": "inference-router"},
        "expires_at": "2030-01-01T00:00:00Z",
    });
    match entitlements {
        Some(list) => {
            let paid = list.contains(&LARGE_ENTITLEMENT);
            payload["plan"] = json!({"code": "large-model", "entitlements": list});
            // A licence entitled to a paid tier carries the active paid-only add-on (#4651).
            payload["addons"] = if paid {
                json!([{
                    "scope": "paid",
                    "cap_tokens": 1_000_000_000_i64,
                    "remaining_tokens": 900_000_000_i64,
                    "active": true
                }])
            } else {
                json!([])
            };
        }
        None => {
            payload["plan"] = json!({"code": "large-model"});
            payload["addons"] = json!([]);
        }
    }
    payload
}

fn tier_catalog(
    mini3: SocketAddr,
    pgx: SocketAddr,
    deepseek: SocketAddr,
    chain: &str,
    pgx_slots: Option<usize>,
) -> Catalog {
    let slots = pgx_slots
        .map(|slots| format!("    max_concurrent: {slots}\n"))
        .unwrap_or_default();
    Catalog::from_yaml(&format!(
        r#"
providers:
  - name: mini3-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{mini3}/v1
    model: mini3-model
    model_aliases:
      small: mini3-model
  - name: pgx-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{pgx}/v1
    model: local-llm
{slots}    model_aliases:
      local-llm: local-llm
      medium: local-llm
  - name: deepseek
    enabled: true
    protocol: openai
    endpoint: http://{deepseek}/v1
    model: deepseek-v4-flash
    model_aliases:
      large: deepseek-v4-flash
default_chain: [{chain}]
"#
    ))
    .expect("tier catalog")
}

fn router(catalog: Catalog) -> RouterService {
    RouterService::new(catalog, Duration::from_millis(50)).expect("router")
}

fn request(model: &str) -> ChatCompletionRequest {
    serde_json::from_value(json!({
        "model": model,
        "messages": [{"role": "user", "content": "hi"}],
        "max_tokens": 8
    }))
    .expect("request")
}

fn config(mode: &str, licences: Option<SocketAddr>, fail_open: bool) -> Config {
    let mode = mode.to_owned();
    let url = licences.map(|address| format!("http://{address}/license/introspect"));
    let fail_open = if fail_open { "true" } else { "false" }.to_owned();
    Config::from_lookup(move |key| match key {
        "INFERENCE_ROUTER_INTROSPECT_MODE" => Some(mode.clone()),
        "INFERENCE_ROUTER_LICENSE_INTROSPECT_URL" => url.clone(),
        "INFERENCE_ROUTER_LICENSE_INTROSPECT_FAIL_OPEN" => Some(fail_open.clone()),
        "COMMERCIAL_PLATFORM_TENANT_IDS" => Some(TENANT.to_owned()),
        _ => None,
    })
    .expect("config")
}

fn state_with(config: Config, catalog: Catalog, ledger: Option<sqlx::PgPool>) -> AppState {
    AppState::with_deps(
        config,
        router(catalog),
        AppDeps {
            ledger,
            ..AppDeps::default()
        },
    )
}

async fn post_completion(
    state: AppState,
    body: Value,
    request_headers: &[(&str, &str)],
) -> (StatusCode, Value, Option<String>) {
    let mut builder =
        Request::post("/api/chat/completions").header("content-type", "application/json");
    for (name, value) in request_headers {
        builder = builder.header(*name, *value);
    }
    let response = conveyor_inference_router::router::router(state)
        .oneshot(builder.body(Body::from(body.to_string())).expect("request"))
        .await
        .expect("router answers");
    let status = response.status();
    let classification = response
        .headers()
        .get(CLASSIFICATION_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .expect("body");
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json, classification)
}

fn bearer() -> String {
    format!("Bearer {TOKEN}")
}

/// @verify=MT.1
#[tokio::test]
async fn mt1_omitted_and_default_model_route_to_local_llm() {
    let mini3 = start_provider("mini3-local", 200).await;
    let pgx = start_provider("pgx-local", 200).await;
    let deepseek = start_provider("deepseek", 200).await;
    let catalog = tier_catalog(
        mini3.address,
        pgx.address,
        deepseek.address,
        "pgx-local, deepseek",
        None,
    );
    let state = state_with(config("off", None, true), catalog, None);

    // Omitted model: the schema default must end at local-llm on pgx-local.
    let body = json!({"messages": [{"role": "user", "content": "hi"}], "max_tokens": 8});
    let (status, response, _) = post_completion(state.clone(), body, &[]).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "pgx-local");
    assert_eq!(
        *pgx.seen.lock().expect("seen"),
        vec!["local-llm".to_owned()]
    );

    // The older explicit sentinel.
    let (status, response, _) = post_completion(
        state,
        json!({"model": "default", "messages": [{"role": "user", "content": "hi"}], "max_tokens": 8}),
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "pgx-local");

    assert_eq!(deepseek.hits.load(Ordering::SeqCst), 0);
    assert_eq!(mini3.hits.load(Ordering::SeqCst), 0);
    assert_eq!(pgx.hits.load(Ordering::SeqCst), 2);
}

/// @verify=MT.2
#[tokio::test]
async fn mt2_local_llm_never_falls_over_to_deepseek() {
    // pgx-local fails with 500. deepseek is enabled and in the default chain.
    let mini3 = start_provider("mini3-local", 200).await;
    let pgx = start_provider("pgx-local", 500).await;
    let deepseek = start_provider("deepseek", 200).await;
    let catalog = tier_catalog(
        mini3.address,
        pgx.address,
        deepseek.address,
        "pgx-local, deepseek",
        None,
    );
    let outcome = router(catalog)
        .complete(&request("local-llm"), None, None)
        .await;
    let refusal = outcome.response.expect_err("pgx-local failure");
    assert_eq!(refusal.status, StatusCode::BAD_GATEWAY);
    assert_eq!(outcome.attempts.len(), 1);
    assert_eq!(outcome.attempts[0].provider, "pgx-local");
    assert_eq!(deepseek.hits.load(Ordering::SeqCst), 0);

    // pgx-local saturated: max_concurrent 0 makes the slot wait expire immediately.
    let mini3 = start_provider("mini3-local", 200).await;
    let pgx = start_provider("pgx-local", 200).await;
    let deepseek = start_provider("deepseek", 200).await;
    let catalog = tier_catalog(
        mini3.address,
        pgx.address,
        deepseek.address,
        "pgx-local, deepseek",
        Some(0),
    );
    let outcome = router(catalog)
        .complete(&request("local-llm"), None, None)
        .await;
    let refusal = outcome.response.expect_err("pgx-local saturated");
    assert_eq!(refusal.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(refusal.headers[0].1, "queue_rejected");
    assert_eq!(deepseek.hits.load(Ordering::SeqCst), 0);
}

/// @verify=MT.3
#[tokio::test]
async fn mt3_small_medium_large_route_to_their_providers() {
    let mini3 = start_provider("mini3-local", 200).await;
    let pgx = start_provider("pgx-local", 200).await;
    let deepseek = start_provider("deepseek", 200).await;
    let catalog = tier_catalog(
        mini3.address,
        pgx.address,
        deepseek.address,
        "pgx-local",
        None,
    );
    let router = router(catalog);
    let entitled = DispatchAccess {
        large_entitled: true,
        ..DispatchAccess::default()
    };

    let small = router.complete(&request("small"), None, None).await;
    assert_eq!(
        small.response.expect("small").served_provider.as_deref(),
        Some("mini3-local")
    );
    assert_eq!(
        *mini3.seen.lock().expect("seen"),
        vec!["mini3-model".to_owned()]
    );

    let medium = router.complete(&request("medium"), None, None).await;
    assert_eq!(
        medium.response.expect("medium").served_provider.as_deref(),
        Some("pgx-local")
    );
    assert_eq!(
        *pgx.seen.lock().expect("seen"),
        vec!["local-llm".to_owned()]
    );

    let large = router
        .complete_with_access(&request("large"), None, None, entitled)
        .await;
    assert_eq!(
        large.response.expect("large").served_provider.as_deref(),
        Some("deepseek")
    );
    assert_eq!(
        *deepseek.seen.lock().expect("seen"),
        vec!["deepseek-v4-flash".to_owned()]
    );
}

/// @verify=MT.4
#[tokio::test]
async fn mt4_model_listing_exposes_small_medium_large() {
    let mini3 = start_provider("mini3-local", 200).await;
    let pgx = start_provider("pgx-local", 200).await;
    let deepseek = start_provider("deepseek", 200).await;
    let catalog = tier_catalog(
        mini3.address,
        pgx.address,
        deepseek.address,
        "pgx-local",
        None,
    );
    let (licences, _) = start_licences(licence_payload(Some(vec![LARGE_ENTITLEMENT])), 200).await;
    let state = state_with(
        config("enforce", Some(licences), true),
        catalog.clone(),
        None,
    );

    let request = Request::get("/api/models")
        .header("authorization", bearer())
        .header("accept", "application/json")
        .body(Body::empty())
        .expect("request");
    let response = conveyor_inference_router::router::router(state)
        .oneshot(request)
        .await
        .expect("router answers");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .expect("body");
    let body: Value = serde_json::from_slice(&bytes).expect("json");
    let entries = body["data"].as_array().expect("data");
    for (id, provider) in [
        ("small", "mini3-local"),
        ("medium", "pgx-local"),
        ("large", "deepseek"),
    ] {
        let entry = entries
            .iter()
            .find(|entry| entry["id"] == id)
            .unwrap_or_else(|| panic!("missing model id {id}: {body}"));
        assert_eq!(entry["provider_chain"], json!([provider]), "{entry}");
    }

    // A customer sees the two free providers' identifiers; the commercial deepseek stays hidden.
    let customer = state_with(config("off", None, true), catalog, None);
    let request = Request::get("/api/models")
        .header("accept", "application/json")
        .body(Body::empty())
        .expect("request");
    let response = conveyor_inference_router::router::router(customer)
        .oneshot(request)
        .await
        .expect("router answers");
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .expect("body");
    let body: Value = serde_json::from_slice(&bytes).expect("json");
    let ids: Vec<&str> = body["data"]
        .as_array()
        .expect("data")
        .iter()
        .map(|entry| entry["id"].as_str().expect("id"))
        .collect();
    assert!(ids.contains(&"small"), "{ids:?}");
    assert!(ids.contains(&"medium"), "{ids:?}");
    assert!(!ids.contains(&"large"), "{ids:?}");
}

/// @verify=MT.5
#[tokio::test]
async fn mt5_large_with_entitlement_reaches_deepseek() {
    let mini3 = start_provider("mini3-local", 200).await;
    let pgx = start_provider("pgx-local", 200).await;
    let deepseek = start_provider("deepseek", 200).await;
    let catalog = tier_catalog(
        mini3.address,
        pgx.address,
        deepseek.address,
        "pgx-local",
        None,
    );
    let (licences, introspections) =
        start_licences(licence_payload(Some(vec![LARGE_ENTITLEMENT])), 200).await;
    // Mode OFF: the large gate must still force introspection and verify the entitlement.
    let state = state_with(config("off", Some(licences), true), catalog, None);

    let (status, response, _) = post_completion(
        state,
        json!({"model": "large", "messages": [{"role": "user", "content": "hi"}], "max_tokens": 8}),
        &[("authorization", &bearer())],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "deepseek");
    assert_eq!(deepseek.hits.load(Ordering::SeqCst), 1);
    assert_eq!(
        deepseek.seen.lock().expect("seen").as_slice(),
        ["deepseek-v4-flash"]
    );
    assert_eq!(introspections.load(Ordering::SeqCst), 1);
}

/// @verify=MT.6
#[tokio::test]
async fn mt6_large_without_entitlement_is_refused_before_dispatch() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let mini3 = start_provider("mini3-local", 200).await;
    let pgx = start_provider("pgx-local", 200).await;
    let deepseek = start_provider("deepseek", 200).await;
    let catalog = tier_catalog(
        mini3.address,
        pgx.address,
        deepseek.address,
        "pgx-local",
        None,
    );
    let (no_entitlement, _) = start_licences(licence_payload(None), 200).await;
    let (inactive, _) = start_licences(json!({"active": false}), 200).await;
    let body =
        json!({"model": "large", "messages": [{"role": "user", "content": "hi"}], "max_tokens": 8});

    // Missing token in off/observe: refused 401, never a deepseek dispatch.
    for mode in ["off", "observe"] {
        let state = state_with(
            config(mode, Some(no_entitlement), true),
            catalog.clone(),
            Some(db.pool.clone()),
        );
        let (status, response, classification) = post_completion(state, body.clone(), &[]).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{mode}: {response}");
        assert_eq!(classification.as_deref(), Some("unlicensed"), "{mode}");
    }

    // Valid licence without the entitlement in every global mode: 403 large_requires_entitlement.
    for mode in ["off", "observe", "enforce"] {
        let state = state_with(
            config(mode, Some(no_entitlement), true),
            catalog.clone(),
            Some(db.pool.clone()),
        );
        let (status, response, classification) =
            post_completion(state, body.clone(), &[("authorization", &bearer())]).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{mode}: {response}");
        assert_eq!(
            classification.as_deref(),
            Some(LARGE_REQUIRES_ENTITLEMENT),
            "{mode}"
        );
    }

    // An inactive licence is refused too.
    let state = state_with(
        config("off", Some(inactive), true),
        catalog.clone(),
        Some(db.pool.clone()),
    );
    let (status, _, classification) =
        post_completion(state, body.clone(), &[("authorization", &bearer())]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(classification.as_deref(), Some("licence_not_active"));

    // Introspection outage fails closed even with fail_open=true.
    let state = state_with(
        config("off", Some("127.0.0.1:1".parse().expect("addr")), true),
        catalog,
        Some(db.pool.clone()),
    );
    let (status, _, classification) =
        post_completion(state, body, &[("authorization", &bearer())]).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(classification.as_deref(), Some("licence_unavailable"));

    assert_eq!(deepseek.hits.load(Ordering::SeqCst), 0);
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call")
        .fetch_one(&db.pool)
        .await
        .expect("count rows");
    assert_eq!(rows, 0, "a pre-dispatch refusal writes no ledger row");
}

/// @verify=MT.7
#[tokio::test]
async fn mt7_x_provider_deepseek_with_non_large_model_is_refused() {
    let mini3 = start_provider("mini3-local", 200).await;
    let pgx = start_provider("pgx-local", 200).await;
    let deepseek = start_provider("deepseek", 200).await;
    let catalog = tier_catalog(
        mini3.address,
        pgx.address,
        deepseek.address,
        "pgx-local",
        None,
    );
    let (licences, _) = start_licences(licence_payload(Some(vec![LARGE_ENTITLEMENT])), 200).await;
    let state = state_with(config("off", Some(licences), true), catalog, None);

    for model in ["small", "medium", "local-llm"] {
        let (status, response, classification) = post_completion(
            state.clone(),
            json!({"model": model, "messages": [{"role": "user", "content": "hi"}], "max_tokens": 8}),
            &[("x-provider", "deepseek"), ("authorization", &bearer())],
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{model}: {response}");
        assert_eq!(
            classification.as_deref(),
            Some(DEEPSEEK_REQUIRES_LARGE_MODEL),
            "{model}"
        );
    }
    assert_eq!(deepseek.hits.load(Ordering::SeqCst), 0);

    // Even with the entitlement, a non-large model cannot reach deepseek through the router.
    let outcome = router(tier_catalog(
        mini3.address,
        pgx.address,
        deepseek.address,
        "pgx-local",
        None,
    ))
    .complete_with_access(
        &request("medium"),
        Some("deepseek"),
        None,
        DispatchAccess {
            large_entitled: true,
            ..DispatchAccess::default()
        },
    )
    .await;
    let refusal = outcome.response.expect_err("refused");
    assert_eq!(refusal.status, StatusCode::FORBIDDEN);
    assert_eq!(refusal.headers[0].1, DEEPSEEK_REQUIRES_LARGE_MODEL);
    assert!(outcome.attempts.is_empty());
    assert_eq!(deepseek.hits.load(Ordering::SeqCst), 0);
}

/// @verify=MT.8
#[tokio::test]
async fn mt8_legacy_deepseek_aliases_are_refused_and_local_llm_pins_pgx() {
    let pgx = start_provider("pgx-local", 200).await;
    let deepseek = start_provider("deepseek", 200).await;
    let legacy = Catalog::from_yaml(&format!(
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
  - name: deepseek
    enabled: true
    protocol: openai
    endpoint: http://{deepseek}/v1
    model: deepseek-v4-flash
    model_aliases:
      deepseek-v4-flash: deepseek-v4-flash
      tier-flash: deepseek-v4-flash
default_chain: [pgx-local, deepseek]
"#,
        pgx = pgx.address,
        deepseek = deepseek.address
    ))
    .expect("legacy catalog");
    let legacy_router = router(legacy);
    let entitled = DispatchAccess {
        large_entitled: true,
        ..DispatchAccess::default()
    };
    for model in ["deepseek-v4-flash", "tier-flash"] {
        let outcome = legacy_router
            .complete_with_access(&request(model), None, None, entitled)
            .await;
        let refusal = outcome.response.expect_err("legacy alias refused");
        assert_eq!(refusal.status, StatusCode::FORBIDDEN, "{model}");
        assert_eq!(
            refusal.headers[0].1, DEEPSEEK_REQUIRES_LARGE_MODEL,
            "{model}"
        );
        assert!(outcome.attempts.is_empty(), "{model}");
    }
    assert_eq!(deepseek.hits.load(Ordering::SeqCst), 0);

    // Even when the catalog makes deepseek the declared owner of `local-llm`, the router pins
    // pgx-local for local-llm and never reaches deepseek.
    let deepseek_claims_local = Catalog::from_yaml(&format!(
        r#"
providers:
  - name: pgx-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{pgx}/v1
    model: local-llm
  - name: deepseek
    enabled: true
    protocol: openai
    endpoint: http://{deepseek}/v1
    model: deepseek-v4-flash
    model_aliases:
      local-llm: deepseek-v4-flash
default_chain: [pgx-local, deepseek]
"#,
        pgx = pgx.address,
        deepseek = deepseek.address
    ))
    .expect("legacy local-llm catalog");
    let outcome = router(deepseek_claims_local)
        .complete(&request("local-llm"), None, None)
        .await;
    assert_eq!(
        outcome.response.expect("served").served_provider.as_deref(),
        Some("pgx-local")
    );
    assert_eq!(
        *pgx.seen.lock().expect("seen"),
        vec!["local-llm".to_owned()]
    );
    assert_eq!(deepseek.hits.load(Ordering::SeqCst), 0);
}

/// @verify=MT.9
#[tokio::test]
async fn mt9_policy_hop_to_deepseek_is_gated() {
    let pgx = start_provider("pgx-local", 200).await;
    let deepseek = start_provider("deepseek", 200).await;
    let catalog = Catalog::from_yaml(&format!(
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
  - name: deepseek
    enabled: true
    protocol: openai
    endpoint: http://{deepseek}/v1
    model: deepseek-v4-flash
    model_aliases:
      large: deepseek-v4-flash
default_chain: [pgx-local]
"#,
        pgx = pgx.address,
        deepseek = deepseek.address
    ))
    .expect("catalog");
    let router = router(catalog);
    let hop = |provider: &str, model: &str| ResolvedHop {
        index: 0,
        hop: Hop {
            target: Target {
                kind: "owner".to_owned(),
                provider: provider.to_owned(),
                credential_id: None,
            },
            model: model.to_owned(),
            failover_on_error: true,
            failover_on_validation: false,
        },
    };
    let entitled = DispatchAccess {
        large_entitled: true,
        ..DispatchAccess::default()
    };

    // A policy hop to deepseek with a non-large request is refused BEFORE dispatch, even
    // when the caller holds the entitlement.
    let hops = vec![hop("deepseek", "deepseek-v4-flash")];
    let outcome = router
        .complete_with_access(&request("medium"), None, Some(&hops), entitled)
        .await;
    let refusal = outcome.response.expect_err("policy refused");
    assert_eq!(refusal.status, StatusCode::FORBIDDEN);
    assert_eq!(refusal.headers[0].1, DEEPSEEK_REQUIRES_LARGE_MODEL);
    assert!(outcome.attempts.is_empty());

    // large without entitlement is refused too.
    let outcome = router
        .complete_with_access(
            &request("large"),
            None,
            Some(&hops),
            DispatchAccess::default(),
        )
        .await;
    let refusal = outcome.response.expect_err("policy refused");
    assert_eq!(refusal.status, StatusCode::FORBIDDEN);
    assert_eq!(refusal.headers[0].1, LARGE_REQUIRES_ENTITLEMENT);
    assert!(outcome.attempts.is_empty());

    // And an entitled large request reaches the deepseek hop.
    let outcome = router
        .complete_with_access(&request("large"), None, Some(&hops), entitled)
        .await;
    assert_eq!(
        outcome.response.expect("served").served_provider.as_deref(),
        Some("deepseek")
    );
    assert_eq!(deepseek.hits.load(Ordering::SeqCst), 1);
    assert_eq!(pgx.hits.load(Ordering::SeqCst), 0);
}

/// @verify=MT.10
#[tokio::test]
async fn mt10_introspection_plan_entitlements_are_required_for_large() {
    let mini3 = start_provider("mini3-local", 200).await;
    let pgx = start_provider("pgx-local", 200).await;
    let deepseek = start_provider("deepseek", 200).await;
    let catalog = tier_catalog(
        mini3.address,
        pgx.address,
        deepseek.address,
        "pgx-local",
        None,
    );
    let body =
        json!({"model": "large", "messages": [{"role": "user", "content": "hi"}], "max_tokens": 8});

    // A verified licence whose plan has no `entitlements` field has no entitlement.
    let (without_plan, _) = start_licences(licence_payload(None), 200).await;
    let state = state_with(
        config("off", Some(without_plan), true),
        catalog.clone(),
        None,
    );
    let (status, _, classification) =
        post_completion(state, body.clone(), &[("authorization", &bearer())]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(classification.as_deref(), Some(LARGE_REQUIRES_ENTITLEMENT));

    // The entitlement is matched exactly: a look-alike value grants nothing.
    let (wrong, _) =
        start_licences(licence_payload(Some(vec!["inference-router:small"])), 200).await;
    let state = state_with(config("off", Some(wrong), true), catalog.clone(), None);
    let (status, _, classification) =
        post_completion(state, body.clone(), &[("authorization", &bearer())]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(classification.as_deref(), Some(LARGE_REQUIRES_ENTITLEMENT));

    // The exact plan entitlement admits the request.
    let (entitled, _) = start_licences(licence_payload(Some(vec![LARGE_ENTITLEMENT])), 200).await;
    let state = state_with(config("off", Some(entitled), true), catalog, None);
    let (status, response, _) = post_completion(state, body, &[("authorization", &bearer())]).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(deepseek.hits.load(Ordering::SeqCst), 1);
}
