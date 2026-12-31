//! The paid-only add-on (#4651 ADDON.5–ADDON.10): a paid-tier call reserves against the
//! licence's own active paid-only add-on scope with the cap and remaining introspection
//! reported; an exhausted or absent add-on refuses paid calls with the existing budget refusal
//! and dials no paid provider; local models keep working and are neither charged to nor rate
//! limited by the paid add-on; each licence's paid add-on is isolated from another's.

use crate::byo_providers::{ISSUER, SA_AZP, SA_URL, SlotJwks, USER_URL, kek_base64};

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::{Method, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::admin_auth::AdminVerifier;
use conveyor_inference_router::billing::{BudgetGate, GateDecision, GateReason, PaidScope};
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::provider::BoxFuture;
use conveyor_inference_router::routing::{
    CLASSIFICATION_HEADER, EXTRA_LARGE_ENTITLEMENT, LARGE_ENTITLEMENT, RouterService,
};
use conveyor_inference_router::state::{AppDeps, AppState};
use serde_json::{Value, json};
use tower::ServiceExt;

const TOKEN_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const TOKEN_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const TENANT: &str = "00000000-0000-4000-8000-0000000000a1";
const LICENSE_A: &str = "00000000-0000-4000-8000-0000000000c1";
const LICENSE_B: &str = "00000000-0000-4000-8000-0000000000c2";

/// The upstream model each stub provider received.
type Seen = Arc<Mutex<Vec<String>>>;

struct Stub {
    address: SocketAddr,
    seen: Seen,
}

impl Stub {
    fn models(&self) -> Vec<String> {
        self.seen.lock().expect("seen").clone()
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

async fn start_provider() -> Stub {
    async fn handler(State(seen): State<Seen>, Json(body): Json<Value>) -> Response {
        let model = body["model"].as_str().unwrap_or_default().to_owned();
        seen.lock().expect("seen").push(model.clone());
        Json(json!({
            "id": "c",
            "model": model,
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": "ok"},
                "finish_reason": "stop"
            }],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
        }))
        .into_response()
    }
    let seen: Seen = Arc::default();
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(Arc::clone(&seen));
    Stub {
        address: serve(app).await,
        seen,
    }
}

/// A licence introspection stub answering per token; an unknown token is inactive.
async fn start_licences(routes: Vec<(String, Value)>) -> SocketAddr {
    let table: HashMap<String, Value> = routes.into_iter().collect();
    async fn handler(
        State(table): State<Arc<HashMap<String, Value>>>,
        Json(body): Json<Value>,
    ) -> Response {
        let token = body
            .get("token")
            .and_then(Value::as_str)
            .unwrap_or_default();
        match table.get(token) {
            Some(payload) => Json(payload.clone()).into_response(),
            None => Json(json!({"active": false})).into_response(),
        }
    }
    let app = Router::new()
        .route("/license/introspect", post(handler))
        .with_state(Arc::new(table));
    serve(app).await
}

fn paid_addon(cap_tokens: i64, remaining_tokens: i64, active: bool) -> Value {
    json!({
        "scope": "paid",
        "cap_tokens": cap_tokens,
        "remaining_tokens": remaining_tokens,
        "active": active
    })
}

fn licence_payload(tenant: &str, license_id: &str, entitlements: &[&str], addons: Value) -> Value {
    json!({
        "active": true,
        "tenant_id": tenant,
        "license_id": license_id,
        "app": {"key": "inference-router"},
        "expires_at": "2030-01-01T00:00:00Z",
        "plan": {"code": "claude-code", "entitlements": entitlements},
        "addons": addons,
    })
}

/// One reservation the router asked the budget gate for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ReserveCall {
    tenant: String,
    estimated_tokens: i64,
    paid: bool,
    scope: Option<String>,
    cap_tokens: Option<i64>,
    remaining_tokens: Option<i64>,
}

/// Records every reservation and answers like billing: an add-on with zero remaining answers
/// `over_budget`, any other active add-on allows, and the shared budget always allows.
#[derive(Clone, Default)]
struct RecordingGate {
    calls: Arc<Mutex<Vec<ReserveCall>>>,
    /// When true, every paid reservation is answered `over_budget`.
    deny_paid: bool,
}

impl RecordingGate {
    fn new() -> Self {
        Self::default()
    }

    fn denying_paid() -> Self {
        Self {
            calls: Arc::default(),
            deny_paid: true,
        }
    }

    fn calls(&self) -> Vec<ReserveCall> {
        self.calls.lock().expect("calls").clone()
    }

    fn paid_calls(&self) -> Vec<ReserveCall> {
        self.calls().into_iter().filter(|call| call.paid).collect()
    }

    fn shared_calls(&self) -> Vec<ReserveCall> {
        self.calls().into_iter().filter(|call| !call.paid).collect()
    }
}

impl BudgetGate for RecordingGate {
    fn reserve<'a>(
        &'a self,
        tenant_id: &'a str,
        estimated_tokens: i64,
    ) -> BoxFuture<'a, GateDecision> {
        self.calls.lock().expect("calls").push(ReserveCall {
            tenant: tenant_id.to_owned(),
            estimated_tokens,
            paid: false,
            scope: None,
            cap_tokens: None,
            remaining_tokens: None,
        });
        Box::pin(async {
            GateDecision {
                reason: GateReason::Ok,
                reservation_id: Some("00000000-0000-4000-8000-0000000000d1".to_owned()),
                remaining_tokens: Some(999_000_000),
                cap_tokens: Some(1_000_000_000),
            }
        })
    }

    fn reserve_paid<'a>(
        &'a self,
        tenant_id: &'a str,
        estimated_tokens: i64,
        scope: PaidScope<'a>,
    ) -> BoxFuture<'a, GateDecision> {
        self.calls.lock().expect("calls").push(ReserveCall {
            tenant: tenant_id.to_owned(),
            estimated_tokens,
            paid: true,
            scope: Some(scope.scope.to_owned()),
            cap_tokens: scope.cap_tokens,
            remaining_tokens: scope.remaining_tokens,
        });
        let deny = self.deny_paid || scope.remaining_tokens == Some(0);
        let decision = if deny {
            GateDecision {
                reason: GateReason::OverBudget,
                reservation_id: None,
                remaining_tokens: Some(0),
                cap_tokens: scope.cap_tokens,
            }
        } else {
            GateDecision {
                reason: GateReason::Ok,
                reservation_id: Some("00000000-0000-4000-8000-0000000000d1".to_owned()),
                remaining_tokens: scope
                    .remaining_tokens
                    .map(|remaining| (remaining - estimated_tokens).max(0)),
                cap_tokens: scope.cap_tokens,
            }
        };
        Box::pin(async move { decision })
    }
}

/// The four tiers on four providers, as in `tier_routing.rs`.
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
    async fn start() -> Self {
        Self {
            small: start_provider().await,
            medium: start_provider().await,
            large: start_provider().await,
            extra_large: start_provider().await,
        }
    }

    fn state(&self, licences: SocketAddr, gate: Arc<RecordingGate>) -> AppState {
        let kek = kek_base64();
        let introspect = format!("http://{licences}/license/introspect");
        let config = Config::from_lookup(move |key| match key {
            "INFERENCE_ROUTER_INTROSPECT_MODE" => Some("enforce".to_owned()),
            "INFERENCE_ROUTER_LICENSE_INTROSPECT_URL" => Some(introspect.clone()),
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
            budget: gate,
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

fn caller(token: &str) -> Vec<(&'static str, String)> {
    vec![("authorization", format!("Bearer {token}"))]
}

async fn ask(state: &AppState, token: &str, model: &str) -> Answer {
    let body = json!({
        "model": model,
        "messages": [{"role": "user", "content": "hi"}],
        "max_tokens": 8,
        "stream": false
    });
    send(
        state,
        Method::POST,
        "/api/chat/completions",
        &caller(token),
        Some(body),
    )
    .await
}

/// @verify=ADDON.5
#[tokio::test]
async fn a_paid_tier_request_reserves_against_the_paid_addon_scope() {
    let fleet = Fleet::start().await;
    let licences = start_licences(vec![(
        TOKEN_A.to_owned(),
        licence_payload(
            TENANT,
            LICENSE_A,
            &[LARGE_ENTITLEMENT],
            json!([paid_addon(1_000_000_000, 900_000_000, true)]),
        ),
    )])
    .await;
    let gate = Arc::new(RecordingGate::new());
    let state = fleet.state(licences, Arc::clone(&gate));

    for (model, provider) in [
        ("large", "vendor-flash"),
        ("claude-opus-5-6", "vendor-flash"),
    ] {
        let before = gate.calls().len();
        let answer = ask(&state, TOKEN_A, model).await;
        assert_eq!(answer.status, StatusCode::OK, "{model}: {}", answer.text);
        assert_eq!(answer.body["served_provider"], provider, "{model}");
        let calls = gate.calls();
        assert_eq!(calls.len(), before + 1, "{model}: one reservation");
        let call = calls.last().expect("the reservation");
        assert!(
            call.paid,
            "{model}: the reservation is against the paid scope"
        );
        assert_eq!(call.tenant, TENANT, "{model}");
        assert!(call.estimated_tokens >= 1, "{model}");
        assert_eq!(call.scope.as_deref(), Some("paid"), "{model}");
        assert_eq!(call.cap_tokens, Some(1_000_000_000), "{model}");
        assert_eq!(call.remaining_tokens, Some(900_000_000), "{model}");
    }
    assert_eq!(
        fleet.large.models().len(),
        2,
        "the paid provider is dialled once per allowed reservation"
    );

    // The paid provider is dialled only when the reservation is allowed.
    let denying = Arc::new(RecordingGate::denying_paid());
    let refused_state = fleet.state(licences, Arc::clone(&denying));
    let answer = ask(&refused_state, TOKEN_A, "large").await;
    assert_eq!(
        answer.status,
        StatusCode::TOO_MANY_REQUESTS,
        "{}",
        answer.text
    );
    assert_eq!(
        fleet.large.models().len(),
        2,
        "no paid provider is dialled when the reservation is refused"
    );
    assert_eq!(
        denying.paid_calls().len(),
        1,
        "the reservation was attempted"
    );
}

/// @verify=ADDON.6
#[tokio::test]
async fn an_exhausted_paid_addon_refuses_paid_calls_with_the_existing_budget_refusal() {
    let fleet = Fleet::start().await;
    let licences = start_licences(vec![(
        TOKEN_A.to_owned(),
        licence_payload(
            TENANT,
            LICENSE_A,
            &[LARGE_ENTITLEMENT, EXTRA_LARGE_ENTITLEMENT],
            json!([paid_addon(1_000_000_000, 0, true)]),
        ),
    )])
    .await;
    let gate = Arc::new(RecordingGate::new());
    let state = fleet.state(licences, Arc::clone(&gate));

    for model in [
        "large",
        "extra-large",
        "claude-opus-5-6",
        "claude-fable-5-2",
    ] {
        let answer = ask(&state, TOKEN_A, model).await;
        assert_eq!(
            answer.status,
            StatusCode::TOO_MANY_REQUESTS,
            "{model}: {}",
            answer.text
        );
        assert_eq!(
            answer.classification.as_deref(),
            Some("budget_exceeded"),
            "{model}"
        );
        assert_eq!(
            answer.body["detail"]["error"]["type"],
            json!("budget_exceeded"),
            "{model}"
        );
        assert_eq!(
            answer.body["detail"]["error"]["reason"],
            json!("over_budget"),
            "{model}"
        );
        assert_eq!(
            answer.body["detail"]["error"]["remaining_tokens"],
            json!(0),
            "{model}"
        );
        assert_eq!(
            answer.body["detail"]["error"]["cap_tokens"],
            json!(1_000_000_000_i64),
            "{model}"
        );
        assert_eq!(
            answer.body["detail"]["error"]["message"],
            json!(
                "token budget exhausted for this tenant; the request was refused before any provider was called"
            ),
            "{model}"
        );
    }
    assert!(
        fleet.large.models().is_empty(),
        "no paid provider was dialled"
    );
    assert!(
        fleet.extra_large.models().is_empty(),
        "no paid provider was dialled"
    );
    let paid = gate.paid_calls();
    assert_eq!(paid.len(), 4);
    for call in &paid {
        assert_eq!(call.scope.as_deref(), Some("paid"));
        assert_eq!(call.cap_tokens, Some(1_000_000_000));
        assert_eq!(call.remaining_tokens, Some(0));
    }
    assert!(
        gate.shared_calls().is_empty(),
        "paid calls never reserve the shared budget"
    );
}

/// @verify=ADDON.7
#[tokio::test]
async fn local_models_keep_working_and_do_not_spend_the_paid_addon() {
    let fleet = Fleet::start().await;
    // The licence's paid add-on is exhausted; the shared local budget still answers allow.
    let licences = start_licences(vec![(
        TOKEN_A.to_owned(),
        licence_payload(
            TENANT,
            LICENSE_A,
            &[LARGE_ENTITLEMENT, EXTRA_LARGE_ENTITLEMENT],
            json!([paid_addon(1_000_000_000, 0, true)]),
        ),
    )])
    .await;
    let gate = Arc::new(RecordingGate::new());
    let state = fleet.state(licences, Arc::clone(&gate));

    for (model, provider) in [("small", "small-host"), ("medium", "pgx-local")] {
        let answer = ask(&state, TOKEN_A, model).await;
        assert_eq!(answer.status, StatusCode::OK, "{model}: {}", answer.text);
        assert_eq!(answer.body["served_provider"], provider, "{model}");
    }
    assert!(
        gate.paid_calls().is_empty(),
        "local requests make no reservation against the paid-only add-on scope"
    );
    assert_eq!(
        gate.shared_calls().len(),
        2,
        "local requests keep the shared budget"
    );
    assert!(fleet.large.models().is_empty());
    assert!(fleet.extra_large.models().is_empty());
}

/// @verify=ADDON.8
#[tokio::test]
async fn local_use_is_not_rate_limited_by_the_paid_addon() {
    let fleet = Fleet::start().await;
    let mut payload = licence_payload(
        TENANT,
        LICENSE_A,
        &[LARGE_ENTITLEMENT, EXTRA_LARGE_ENTITLEMENT],
        json!([paid_addon(1_000_000_000, 900_000_000, true)]),
    );
    // The plan and the paid add-on both declare paid-side request limits.
    payload["plan"]["rate_limit_rpm"] = json!(600);
    payload["addons"][0]["rate_limit_rpm"] = json!(60);
    payload["addons"][0]["requests_per_minute"] = json!(60);
    let licences = start_licences(vec![(TOKEN_A.to_owned(), payload)]).await;
    let gate = Arc::new(RecordingGate::new());
    let state = fleet.state(licences, Arc::clone(&gate));

    // More local requests than the old 600 requests-per-minute plan limit.
    for i in 0..601 {
        let (model, provider) = if i % 2 == 0 {
            ("small", "small-host")
        } else {
            ("medium", "pgx-local")
        };
        let answer = ask(&state, TOKEN_A, model).await;
        assert_eq!(
            answer.status,
            StatusCode::OK,
            "request {i} ({model}): {}",
            answer.text
        );
        assert_eq!(
            answer.body["served_provider"], provider,
            "request {i} ({model})"
        );
    }
    assert!(
        gate.paid_calls().is_empty(),
        "the paid add-on's limits and budget are never applied to local requests"
    );
    assert_eq!(gate.shared_calls().len(), 601);
    assert!(fleet.large.models().is_empty());
    assert!(fleet.extra_large.models().is_empty());
}

/// @verify=ADDON.9
#[tokio::test]
async fn a_paid_call_without_an_active_paid_addon_is_refused() {
    let fleet = Fleet::start().await;
    // One licence introspection returns an empty addons array; the other an inactive add-on.
    let licences = start_licences(vec![
        (
            TOKEN_A.to_owned(),
            licence_payload(TENANT, LICENSE_A, &[LARGE_ENTITLEMENT], json!([])),
        ),
        (
            TOKEN_B.to_owned(),
            licence_payload(
                TENANT,
                LICENSE_B,
                &[LARGE_ENTITLEMENT],
                json!([paid_addon(1_000_000_000, 500_000_000, false)]),
            ),
        ),
    ])
    .await;
    let gate = Arc::new(RecordingGate::new());
    let state = fleet.state(licences, Arc::clone(&gate));

    for token in [TOKEN_A, TOKEN_B] {
        let answer = ask(&state, token, "large").await;
        assert_eq!(
            answer.status,
            StatusCode::TOO_MANY_REQUESTS,
            "{}",
            answer.text
        );
        assert_eq!(answer.classification.as_deref(), Some("budget_exceeded"));
        assert_eq!(
            answer.body["detail"]["error"]["type"],
            json!("budget_exceeded")
        );
        let reason = answer.body["detail"]["error"]["reason"]
            .as_str()
            .unwrap_or_default();
        assert!(
            reason == "no_active_budget" || reason == "over_budget",
            "unexpected refusal reason {reason}: {}",
            answer.text
        );

        // A local request from the same licence is served.
        let local = ask(&state, token, "medium").await;
        assert_eq!(local.status, StatusCode::OK, "{}", local.text);
        assert_eq!(local.body["served_provider"], "pgx-local");
    }
    assert!(
        fleet.large.models().is_empty(),
        "no paid provider was dialled"
    );
    assert!(
        gate.paid_calls().is_empty(),
        "no paid reservation is made without an active paid add-on"
    );
}

/// @verify=ADDON.10
#[tokio::test]
async fn one_licence_exhausting_its_paid_addon_does_not_affect_another() {
    let fleet = Fleet::start().await;
    // Two licences on the same tenant, each with its own paid add-on.
    let licences = start_licences(vec![
        (
            TOKEN_A.to_owned(),
            licence_payload(
                TENANT,
                LICENSE_A,
                &[LARGE_ENTITLEMENT],
                json!([paid_addon(1_000_000_000, 0, true)]),
            ),
        ),
        (
            TOKEN_B.to_owned(),
            licence_payload(
                TENANT,
                LICENSE_B,
                &[LARGE_ENTITLEMENT],
                json!([paid_addon(1_000_000_000, 500_000_000, true)]),
            ),
        ),
    ])
    .await;
    let gate = Arc::new(RecordingGate::new());
    let state = fleet.state(licences, Arc::clone(&gate));

    // Licence A's paid add-on is exhausted: over budget, no paid provider dialled.
    let refused = ask(&state, TOKEN_A, "large").await;
    assert_eq!(
        refused.status,
        StatusCode::TOO_MANY_REQUESTS,
        "{}",
        refused.text
    );
    assert_eq!(
        refused.body["detail"]["error"]["reason"],
        json!("over_budget")
    );
    assert!(fleet.large.models().is_empty());

    // Licence B on the same tenant is served from its own paid add-on.
    let served = ask(&state, TOKEN_B, "large").await;
    assert_eq!(served.status, StatusCode::OK, "{}", served.text);
    assert_eq!(served.body["served_provider"], "vendor-flash");
    assert_eq!(fleet.large.models().len(), 1);

    // Local models for both licences keep working.
    for (token, model, provider) in [
        (TOKEN_A, "small", "small-host"),
        (TOKEN_A, "medium", "pgx-local"),
        (TOKEN_B, "small", "small-host"),
        (TOKEN_B, "medium", "pgx-local"),
    ] {
        let answer = ask(&state, token, model).await;
        assert_eq!(answer.status, StatusCode::OK, "{model}: {}", answer.text);
        assert_eq!(answer.body["served_provider"], provider, "{model}");
    }

    let paid = gate.paid_calls();
    assert_eq!(paid.len(), 2);
    assert_eq!(paid[0].tenant, TENANT);
    assert_eq!(paid[0].scope.as_deref(), Some("paid"));
    assert_eq!(paid[0].cap_tokens, Some(1_000_000_000));
    assert_eq!(paid[0].remaining_tokens, Some(0));
    assert_eq!(paid[1].tenant, TENANT);
    assert_eq!(paid[1].scope.as_deref(), Some("paid"));
    assert_eq!(paid[1].cap_tokens, Some(1_000_000_000));
    assert_eq!(paid[1].remaining_tokens, Some(500_000_000));
}
