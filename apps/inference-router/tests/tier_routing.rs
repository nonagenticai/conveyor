//! The four model tiers: the vendor names that map onto them, the entitlement each paid tier
//! needs, `small` answered by `medium` when the small host cannot, and the operator's stored
//! provider, model and token for the paid tiers.

use crate::byo_providers::{ISSUER, SA_AZP, SA_URL, SlotJwks, USER_URL, admin_headers, kek_base64};
use crate::common;

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::admin_auth::AdminVerifier;
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::catalog::Protocol;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::platform_model::{self, PlatformModel};
use conveyor_inference_router::provider;
use conveyor_inference_router::routing::{
    CLASSIFICATION_HEADER, EXTRA_LARGE_ENTITLEMENT, LARGE_ENTITLEMENT, PROVIDER_RESERVED_FOR_TIER,
    RouterService,
};
use conveyor_inference_router::state::{AppDeps, AppState};
use conveyor_inference_router::tenant_provider::Sealer;
use conveyor_inference_router::tiers::{self, PaidTier};
use serde_json::{Value, json};
use tower::ServiceExt;

const TOKEN: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const TENANT: &str = "00000000-0000-4000-8000-0000000000a1";
const VENDOR_KEY: &str = "vendor-token-for-tests-0001";

/// One call a stub provider received: the upstream model and the bearer.
type Seen = Arc<Mutex<Vec<(String, String)>>>;

struct Stub {
    address: SocketAddr,
    seen: Seen,
}

impl Stub {
    fn models(&self) -> Vec<String> {
        let seen = self.seen.lock().expect("seen");
        seen.iter().map(|(model, _)| model.clone()).collect()
    }
}

async fn serve(app: Router) -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind a stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    address
}

async fn start_provider(status: u16) -> Stub {
    async fn handler(
        State((status, seen)): State<(u16, Seen)>,
        headers: HeaderMap,
        Json(body): Json<Value>,
    ) -> Response {
        let model = body["model"].as_str().unwrap_or_default().to_owned();
        let bearer = headers
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        seen.lock().expect("seen").push((model.clone(), bearer));
        if status != 200 {
            return (
                StatusCode::from_u16(status).expect("status"),
                Json(json!({"error": {"message": "stub failure"}})),
            )
                .into_response();
        }
        let usage = json!({"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10});
        if body["stream"].as_bool().unwrap_or(false) {
            let frames = [
                json!({"id": "s", "model": model, "choices": [
                    {"index": 0, "delta": {"role": "assistant", "content": "ok"}}]}),
                json!({"id": "s", "model": model, "choices": [
                    {"index": 0, "delta": {}, "finish_reason": "stop"}]}),
                json!({"id": "s", "model": model, "choices": [], "usage": usage}),
            ];
            let mut text: String = frames
                .iter()
                .map(|frame| format!("data: {frame}\n\n"))
                .collect();
            text.push_str("data: [DONE]\n\n");
            return ([("content-type", "text/event-stream")], text).into_response();
        }
        Json(json!({
            "id": "c",
            "model": model,
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": "ok"},
                "finish_reason": "stop"
            }],
            "usage": usage
        }))
        .into_response()
    }
    let seen: Seen = Arc::default();
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state((status, Arc::clone(&seen)));
    Stub {
        address: serve(app).await,
        seen,
    }
}

async fn start_licences(entitlements: &[&str]) -> SocketAddr {
    let payload = json!({
        "active": true,
        "tenant_id": TENANT,
        "license_id": "00000000-0000-4000-8000-0000000000c1",
        "app": {"key": "inference-router"},
        "expires_at": "2030-01-01T00:00:00Z",
        "plan": {"code": "test", "entitlements": entitlements},
        // Every paid-tier licence carries the active paid-only add-on (#4651 ADDON.5).
        "addons": [{
            "scope": "paid",
            "cap_tokens": 1_000_000_000_i64,
            "remaining_tokens": 900_000_000_i64,
            "active": true
        }],
    });
    serve(Router::new().route(
        "/license/introspect",
        post(move || async move { Json(payload) }),
    ))
    .await
}

/// The four tiers on four providers. The small host declares a small window and no images.
fn catalog(small: &Stub, medium: &Stub, large: &Stub, extra_large: &Stub) -> Catalog {
    Catalog::from_yaml(&format!(
        r#"
providers:
  - name: small-host
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{}/v1
    model: small-model
    max_concurrent: 1
    model_aliases:
      small: small-model
    capabilities:
      context_window: 8192
  - name: pgx-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{}/v1
    model: local-llm
    model_aliases:
      local-llm: local-llm
      medium: local-llm
  - name: vendor-flash
    enabled: true
    protocol: openai
    endpoint: http://{}/v1
    model: vendor-flash-model
    cost_input_per_1m: 0.3
    cost_output_per_1m: 1.2
    model_aliases:
      large: vendor-flash-model
  - name: vendor-pro
    enabled: true
    protocol: openai
    endpoint: http://{}/v1
    model: vendor-pro-model
    cost_input_per_1m: 1.32
    cost_output_per_1m: 3.96
    model_aliases:
      extra-large: vendor-pro-model
no_failover_aliases: [large, extra-large]
default_chain: [pgx-local]
"#,
        small.address, medium.address, large.address, extra_large.address
    ))
    .expect("tier catalog")
}

struct Fleet {
    small: Stub,
    medium: Stub,
    large: Stub,
    extra_large: Stub,
}

impl Fleet {
    async fn start(small_status: u16) -> Self {
        Self {
            small: start_provider(small_status).await,
            medium: start_provider(200).await,
            large: start_provider(200).await,
            extra_large: start_provider(200).await,
        }
    }

    fn state(&self, licences: Option<SocketAddr>, ledger: Option<sqlx::PgPool>) -> AppState {
        let kek = kek_base64();
        let introspect = licences.map(|address| format!("http://{address}/license/introspect"));
        let config = Config::from_lookup(move |key| match key {
            "INFERENCE_ROUTER_INTROSPECT_MODE" => Some("off".to_owned()),
            "INFERENCE_ROUTER_LICENSE_INTROSPECT_URL" => introspect.clone(),
            "INFERENCE_ROUTER_SECRET_KEK" => Some(kek.clone()),
            "INFERENCE_ROUTER_KEYCLOAK_JWKS_URL" => Some(SA_URL.to_owned()),
            "INFERENCE_ROUTER_PORTAL_JWKS_URL" => Some(USER_URL.to_owned()),
            "INFERENCE_ROUTER_ADMIN_AZP_ALLOWLIST" => Some(SA_AZP.to_owned()),
            "INFERENCE_ROUTER_ADMIN_JWT_ISSUERS" => Some(ISSUER.to_owned()),
            _ => None,
        })
        .expect("config");
        let router = RouterService::new(
            catalog(&self.small, &self.medium, &self.large, &self.extra_large),
            Duration::from_millis(50),
        )
        .expect("router");
        let admin = Arc::new(AdminVerifier::from_config(&config, Arc::new(SlotJwks)));
        let deps = AppDeps {
            ledger,
            ..AppDeps::default()
        };
        AppState::with_admin(config, router, deps, admin)
    }
}

struct Answer {
    status: StatusCode,
    body: Value,
    text: String,
    classification: Option<String>,
}

async fn send(
    state: &AppState,
    method: Method,
    path: &str,
    headers: &[(&'static str, String)],
    body: Option<Value>,
) -> Answer {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json");
    for (name, value) in headers {
        builder = builder.header(*name, value);
    }
    let body = body.map_or_else(Body::empty, |body| Body::from(body.to_string()));
    let response = conveyor_inference_router::router::router(state.clone())
        .oneshot(builder.body(body).expect("request"))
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
    let text = String::from_utf8_lossy(&bytes).into_owned();
    Answer {
        status,
        body: serde_json::from_str(&text).unwrap_or(Value::Null),
        text,
        classification,
    }
}

fn caller() -> Vec<(&'static str, String)> {
    vec![("authorization", format!("Bearer {TOKEN}"))]
}

async fn ask(state: &AppState, model: &str) -> Answer {
    ask_with(state, model, "hi", false).await
}

async fn ask_with(state: &AppState, model: &str, prompt: &str, stream: bool) -> Answer {
    let body = json!({
        "model": model,
        "messages": [{"role": "user", "content": prompt}],
        "max_tokens": 8,
        "stream": stream
    });
    send(
        state,
        Method::POST,
        "/api/chat/completions",
        &caller(),
        Some(body),
    )
    .await
}

/// @verify=TIER.1
#[tokio::test]
async fn vendor_names_resolve_to_a_tier() {
    let fleet = Fleet::start(200).await;
    let licences = start_licences(&[LARGE_ENTITLEMENT, EXTRA_LARGE_ENTITLEMENT]).await;
    let state = fleet.state(Some(licences), None);
    for (model, provider) in [
        ("claude-haiku-5-5", "small-host"),
        ("gpt-5.4-mini", "small-host"),
        ("claude-sonnet-5-6", "pgx-local"),
        ("gpt-6-terra", "pgx-local"),
        ("claude-opus-5-6", "vendor-flash"),
        ("gpt-6-sol", "vendor-flash"),
        ("claude-fable-5-2", "vendor-pro"),
        ("gpt-6-astra", "vendor-pro"),
        ("extra-large", "vendor-pro"),
    ] {
        let answer = ask(&state, model).await;
        assert_eq!(answer.status, StatusCode::OK, "{model}: {}", answer.text);
        assert_eq!(answer.body["served_provider"], provider, "{model}");
    }
    let answer = ask(&state, "gpt-image-2").await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND, "{}", answer.text);

    // The Messages dialect answers with the name the client sent.
    let answer = send(
        &state,
        Method::POST,
        "/v1/messages",
        &caller(),
        Some(json!({
            "model": "claude-sonnet-5-6",
            "max_tokens": 8,
            "messages": [{"role": "user", "content": "hi"}]
        })),
    )
    .await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.text);
    assert_eq!(answer.body["model"], "claude-sonnet-5-6");
}

#[test]
fn a_name_the_catalog_declares_keeps_its_own_meaning() {
    let catalog = Catalog::from_yaml(
        "providers:\n  - name: vendor\n    enabled: true\n    protocol: openai\n    endpoint: http://127.0.0.1:9/v1\n    model: claude-opus-5-6\n    model_aliases:\n      sonnet: claude-sonnet-5-6\ndefault_chain: [vendor]\n",
    )
    .expect("catalog");
    assert_eq!(tiers::canonical("claude-opus-5-6", &catalog), None);
    assert_eq!(tiers::canonical("sonnet", &catalog), None);
    assert_eq!(
        tiers::canonical("claude-haiku-5-5", &catalog),
        Some("small")
    );
    assert_eq!(tiers::canonical("medium", &catalog), None);
}

/// @verify=TIER.2
#[tokio::test]
async fn each_paid_tier_needs_its_own_entitlement() {
    let fleet = Fleet::start(200).await;

    // An unlimited budget is not an entitlement: the default budget gate allows everything, and a
    // licence without the entitlement is still refused under every name of a paid tier.
    let unlimited = fleet.state(Some(start_licences(&[]).await), None);
    for (model, refusal) in [
        ("large", "large_requires_entitlement"),
        ("claude-opus-5-6", "large_requires_entitlement"),
        ("extra-large", "extra_large_requires_entitlement"),
        ("claude-fable-5-2", "extra_large_requires_entitlement"),
    ] {
        let answer = ask(&unlimited, model).await;
        assert_eq!(answer.status, StatusCode::FORBIDDEN, "{model}");
        assert_eq!(answer.classification.as_deref(), Some(refusal), "{model}");
    }
    assert_eq!(ask(&unlimited, "medium").await.status, StatusCode::OK);
    assert!(fleet.large.models().is_empty());
    assert!(fleet.extra_large.models().is_empty());

    let large_only = fleet.state(Some(start_licences(&[LARGE_ENTITLEMENT]).await), None);
    assert_eq!(ask(&large_only, "large").await.status, StatusCode::OK);
    for model in ["extra-large", "claude-fable-5-2"] {
        let answer = ask(&large_only, model).await;
        assert_eq!(answer.status, StatusCode::FORBIDDEN, "{model}");
        assert_eq!(
            answer.classification.as_deref(),
            Some("extra_large_requires_entitlement"),
            "{model}"
        );
    }
    let extra_only = fleet.state(Some(start_licences(&[EXTRA_LARGE_ENTITLEMENT]).await), None);
    assert_eq!(ask(&extra_only, "extra-large").await.status, StatusCode::OK);
    assert_eq!(
        ask(&extra_only, "claude-opus-5-6").await.status,
        StatusCode::FORBIDDEN
    );

    // Pinning a paid provider does not open it to a free tier.
    let mut headers = caller();
    headers.push(("x-provider", "vendor-pro".to_owned()));
    let answer = send(
        &extra_only,
        Method::POST,
        "/api/chat/completions",
        &headers,
        Some(json!({"model": "medium", "messages": [{"role": "user", "content": "hi"}]})),
    )
    .await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN, "{}", answer.text);
    assert_eq!(
        answer.classification.as_deref(),
        Some(PROVIDER_RESERVED_FOR_TIER)
    );
    assert_eq!(fleet.large.models().len(), 1);
    assert_eq!(fleet.extra_large.models().len(), 1);
}

/// @verify=TIER.3
#[tokio::test]
async fn an_oversized_small_request_is_served_by_medium() {
    let fleet = Fleet::start(200).await;
    let state = fleet.state(None, None);
    let long = "word ".repeat(8_000);

    let answer = ask_with(&state, "small", &long, false).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.text);
    assert_eq!(answer.body["served_provider"], "pgx-local");
    let answer = ask_with(&state, "small", &long, true).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(
        answer.text.contains("\"content\":\"ok\""),
        "{}",
        answer.text
    );
    assert!(
        fleet.small.models().is_empty(),
        "the prompt cannot fit there"
    );
    assert_eq!(fleet.medium.models().len(), 2);

    let answer = ask(&state, "small").await;
    assert_eq!(answer.body["served_provider"], "small-host");
}

/// @verify=TIER.4
#[tokio::test]
async fn a_failing_small_host_falls_up_to_medium() {
    let fleet = Fleet::start(500).await;
    let state = fleet.state(None, None);
    let answer = ask(&state, "small").await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.text);
    assert_eq!(answer.body["served_provider"], "pgx-local");
    let answer = ask_with(&state, "small", "hi", true).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(
        answer.text.contains("\"content\":\"ok\""),
        "{}",
        answer.text
    );
    assert_eq!(fleet.small.models().len(), 2);
    assert_eq!(fleet.medium.models().len(), 2);
    assert!(fleet.large.models().is_empty(), "never a paid provider");

    // A caller that pinned the small host asked for that host.
    let mut headers = caller();
    headers.push(("x-provider", "small-host".to_owned()));
    let answer = send(
        &state,
        Method::POST,
        "/api/chat/completions",
        &headers,
        Some(json!({"model": "small", "messages": [{"role": "user", "content": "hi"}]})),
    )
    .await;
    assert!(answer.status.is_server_error(), "{}", answer.text);
    assert_eq!(fleet.medium.models().len(), 2);
}

fn selection(key: Option<&str>) -> Value {
    let mut body = json!({
        "provider": "acme",
        "protocol": "openai",
        "base_url": "https://api.acme.example/v1",
        "model": "acme-one",
        "cost_input_per_1m": 1.0,
        "cost_cached_input_per_1m": 0.1,
        "cost_output_per_1m": 2.0
    });
    if let Some(key) = key {
        body["api_key"] = json!(key);
    }
    body
}

async fn migrated() -> common::TestDb {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("the service's own migrations");
    db
}

const LARGE_PATH: &str = "/api/admin/platform-models/large";

/// @verify=TIER.5
#[tokio::test]
async fn a_saved_selection_serves_the_next_request() {
    provider::allow_loopback_targets_for_tests();
    let db = migrated().await;
    let fleet = Fleet::start(200).await;
    let licences = start_licences(&[LARGE_ENTITLEMENT]).await;
    let state = fleet.state(Some(licences), Some(db.pool.clone()));
    let admin = admin_headers(&["super_admin"], None);

    let saved = send(
        &state,
        Method::PUT,
        LARGE_PATH,
        &admin,
        Some(selection(Some(VENDOR_KEY))),
    )
    .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text);
    let catalog = state.router().catalog();
    assert_eq!(catalog.alias_owner("large"), Some("acme-large"));
    assert!(catalog.provider("vendor-flash").is_none());
    assert_eq!(catalog.alias_owner("extra-large"), Some("vendor-pro"));

    // Another replica picks the stored row up and calls the new vendor with the stored token. The
    // row is pointed at a stub here, because the API refuses a loopback address.
    let vendor = start_provider(200).await;
    sqlx::query("UPDATE platform_model SET base_url = $1 WHERE tier = 'large'")
        .bind(format!("http://{}/v1", vendor.address))
        .execute(&db.pool)
        .await
        .expect("point the row at the stub");
    let replica = fleet.state(Some(licences), Some(db.pool.clone()));
    let sealer = Sealer::from_base64(&kek_base64()).expect("sealer");
    platform_model::refresh(replica.router(), &db.pool, Some(&sealer))
        .await
        .expect("refresh");
    let answer = ask(&replica, "claude-opus-5-6").await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.text);
    assert_eq!(answer.body["served_provider"], "acme-large");
    assert_eq!(
        *vendor.seen.lock().expect("seen"),
        vec![("acme-one".to_owned(), format!("Bearer {VENDOR_KEY}"))]
    );
    assert!(fleet.large.models().is_empty());

    // Removing the selection gives the tier back to the catalog.
    let removed = send(&replica, Method::DELETE, LARGE_PATH, &admin, None).await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.text);
    assert_eq!(
        ask(&replica, "large").await.body["served_provider"],
        "vendor-flash"
    );
}

fn operator_choice(tier: PaidTier, model: &str, vendor: &Stub) -> PlatformModel {
    PlatformModel {
        tier,
        provider: "acme".to_owned(),
        protocol: Protocol::Openai,
        base_url: format!("http://{}/v1", vendor.address),
        model: model.to_owned(),
        api_key: Some(VENDOR_KEY.to_owned()),
        cost_input_per_1m: 1.0,
        cost_cached_input_per_1m: None,
        cost_output_per_1m: 2.0,
        usable: true,
    }
}

/// The upstream model an operator picks is not a caller's name: every vendor name keeps the tier
/// it means, also when the picked model is itself called `claude-…`.
#[tokio::test]
async fn a_selected_vendor_model_does_not_take_its_name() {
    provider::allow_loopback_targets_for_tests();
    let fleet = Fleet::start(200).await;
    let vendor = start_provider(200).await;
    let entitled = fleet.state(Some(start_licences(&[LARGE_ENTITLEMENT]).await), None);
    let plain = fleet.state(Some(start_licences(&[]).await), None);
    for chosen in ["claude-opus-5-6", "claude-sonnet-5-6"] {
        // Both paid tiers on one upstream model: no name may fall through to the free chain.
        let models = vec![
            operator_choice(PaidTier::Large, chosen, &vendor),
            operator_choice(PaidTier::ExtraLarge, chosen, &vendor),
        ];
        for state in [&entitled, &plain] {
            state.router().apply_platform_models(models.clone());
        }
        let answer = ask(&entitled, "claude-opus-5-6").await;
        assert_eq!(answer.status, StatusCode::OK, "{chosen}: {}", answer.text);
        assert_eq!(answer.body["served_provider"], "acme-large", "{chosen}");
        let answer = ask(&plain, "claude-opus-5-6").await;
        assert_eq!(answer.status, StatusCode::FORBIDDEN, "{chosen}");
        let answer = ask(&plain, "claude-sonnet-5-6").await;
        assert_eq!(answer.status, StatusCode::OK, "{chosen}: {}", answer.text);
        assert_eq!(answer.body["served_provider"], "pgx-local", "{chosen}");
    }
    assert_eq!(
        vendor.models(),
        ["claude-opus-5-6", "claude-sonnet-5-6"],
        "only the entitled large requests reached the vendor"
    );
}

/// A fresh pod that cannot open the stored token closes the tier. It must not send the traffic to
/// the vendor the operator replaced.
#[tokio::test]
async fn an_unopenable_token_closes_the_tier_after_a_restart() {
    let db = migrated().await;
    let fleet = Fleet::start(200).await;
    let licences = start_licences(&[LARGE_ENTITLEMENT]).await;
    let state = fleet.state(Some(licences), Some(db.pool.clone()));
    let saved = send(
        &state,
        Method::PUT,
        LARGE_PATH,
        &admin_headers(&["super_admin"], None),
        Some(selection(Some(VENDOR_KEY))),
    )
    .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text);

    let restarted = fleet.state(Some(licences), Some(db.pool.clone()));
    platform_model::refresh(restarted.router(), &db.pool, None)
        .await
        .expect("refresh");
    let answer = ask(&restarted, "large").await;
    assert_eq!(
        answer.status,
        StatusCode::SERVICE_UNAVAILABLE,
        "{}",
        answer.text
    );
    assert!(fleet.large.models().is_empty());
    assert_eq!(ask(&restarted, "medium").await.status, StatusCode::OK);
}

/// Half an answer is never presented as a whole one, in either dialect.
#[tokio::test]
async fn a_stream_that_fails_midway_ends_in_an_error() {
    async fn half_an_answer() -> Response {
        let first = json!({"id": "s", "model": "m", "choices": [
            {"index": 0, "delta": {"role": "assistant", "content": "half"}}]});
        let error = json!({"error": {"message": "the host went away"}});
        (
            [("content-type", "text/event-stream")],
            format!("data: {first}\n\ndata: {error}\n\n"),
        )
            .into_response()
    }
    let mut fleet = Fleet::start(200).await;
    let app = Router::new().route("/v1/chat/completions", post(half_an_answer));
    fleet.medium.address = serve(app).await;
    let state = fleet.state(None, None);

    let answer = ask_with(&state, "medium", "hi", true).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(answer.text.contains("half"), "{}", answer.text);
    assert!(answer.text.contains("\"error\":{"), "{}", answer.text);
    assert!(!answer.text.contains("[DONE]"), "{}", answer.text);
    assert!(!answer.text.contains("went away"), "{}", answer.text);

    let body = json!({
        "model": "medium",
        "max_tokens": 8,
        "stream": true,
        "messages": [{"role": "user", "content": "hi"}]
    });
    let answer = send(&state, Method::POST, "/v1/messages", &caller(), Some(body)).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(answer.text.contains("half"), "{}", answer.text);
    assert!(answer.text.contains("event: error"), "{}", answer.text);
    assert!(!answer.text.contains("message_stop"), "{}", answer.text);
}

/// @verify=TIER.6
#[tokio::test]
async fn the_token_is_sealed_and_never_returned() {
    let db = migrated().await;
    let fleet = Fleet::start(200).await;
    let state = fleet.state(None, Some(db.pool.clone()));
    let admin = admin_headers(&["super_admin"], None);

    // Nothing holds a token for this host yet, so a selection without one cannot work.
    let refused = send(
        &state,
        Method::PUT,
        LARGE_PATH,
        &admin,
        Some(selection(None)),
    )
    .await;
    assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);

    let saved = send(
        &state,
        Method::PUT,
        LARGE_PATH,
        &admin,
        Some(selection(Some(VENDOR_KEY))),
    )
    .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text);
    assert_eq!(saved.body["has_key"], true);
    let listed = send(
        &state,
        Method::GET,
        "/api/admin/platform-models",
        &admin,
        None,
    )
    .await;
    assert_eq!(listed.body["models"][0]["source"], "operator");
    assert_eq!(listed.body["models"][1]["source"], "catalog");
    let stored: String = sqlx::query_scalar(
        "SELECT concat(encode(api_key_ciphertext, 'escape'), \
         (SELECT string_agg(detail::text, '') FROM platform_model_audit)) FROM platform_model",
    )
    .fetch_one(&db.pool)
    .await
    .expect("stored row");
    for text in [&saved.text, &listed.text, &stored] {
        assert!(!text.contains(VENDOR_KEY), "the token leaked");
    }

    // A changed model keeps the token; a changed host must bring its own.
    let mut next = selection(None);
    next["model"] = json!("acme-two");
    let kept = send(&state, Method::PUT, LARGE_PATH, &admin, Some(next.clone())).await;
    assert_eq!(kept.status, StatusCode::OK, "{}", kept.text);
    assert_eq!(kept.body["fingerprint"], saved.body["fingerprint"]);
    assert_eq!(kept.body["version"], 2);
    next["base_url"] = json!("https://api.other.example/v1");
    let moved = send(&state, Method::PUT, LARGE_PATH, &admin, Some(next)).await;
    assert_eq!(moved.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        state.router().catalog().alias_owner("large"),
        Some("acme-large")
    );
}

/// @verify=TIER.7
#[tokio::test]
async fn a_tenant_admin_cannot_write_a_selection() {
    let db = migrated().await;
    let fleet = Fleet::start(200).await;
    let state = fleet.state(None, Some(db.pool.clone()));
    let admin = admin_headers(&["tenant_admin"], Some(TENANT));
    for (method, path, body) in [
        (Method::PUT, LARGE_PATH, Some(selection(Some(VENDOR_KEY)))),
        (Method::DELETE, LARGE_PATH, None),
        (Method::GET, "/api/admin/platform-models", None),
        (
            Method::POST,
            "/api/admin/platform-models/large/test",
            Some(json!({})),
        ),
    ] {
        let answer = send(&state, method.clone(), path, &admin, body).await;
        assert_eq!(answer.status, StatusCode::FORBIDDEN, "{method} {path}");
    }
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM platform_model")
        .fetch_one(&db.pool)
        .await
        .expect("count");
    assert_eq!(rows, 0);
    assert_eq!(
        state.router().catalog().alias_owner("large"),
        Some("vendor-flash")
    );
}

/// @verify=TIER.9
#[tokio::test]
async fn a_completed_stream_records_ttft_and_output_tokens() {
    let db = migrated().await;
    let fleet = Fleet::start(200).await;
    let state = fleet.state(None, Some(db.pool.clone()));
    let answer = ask_with(&state, "medium", "hi", true).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.text);
    assert!(
        state
            .stream_tasks()
            .wait_idle(Duration::from_secs(10))
            .await
    );
    let (completion_tokens, ttft_ms): (Option<i32>, Option<i32>) =
        sqlx::query_as("SELECT completion_tokens, ttft_ms FROM inference_call")
            .fetch_one(&db.pool)
            .await
            .expect("one row");
    assert_eq!(completion_tokens, Some(3));
    assert!(ttft_ms.is_some_and(|ms| ms >= 0), "{ttft_ms:?}");
}
