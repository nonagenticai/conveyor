//! The paid-only add-on (#4651 ADDON.5–ADDON.10): a paid-tier call reserves against the
//! licence's own active paid-only budget in billing; an exhausted or absent add-on refuses paid
//! calls with the existing budget refusal and dials no paid provider; local models keep working
//! and are neither charged to nor rate limited by the paid add-on; each licence's paid add-on is
//! isolated from another's.

use crate::byo_providers::{ISSUER, SA_AZP, SA_URL, SlotJwks, USER_URL, kek_base64};
use crate::common;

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
use conveyor_inference_router::billing::{
    BudgetGate, GateDecision, GateReason, HttpBudgetGate, PaidScope,
};
use conveyor_inference_router::catalog::{Catalog, Protocol};
use conveyor_inference_router::config::{Config, GateMode};
use conveyor_inference_router::metering::{CostEvent, CostSink, NoopCostSink};
use conveyor_inference_router::paid_calls::{CALLS_PER_LICENCE, PaidCalls};
use conveyor_inference_router::platform_model::PlatformModel;
use conveyor_inference_router::policy::PolicyStore;
use conveyor_inference_router::provider::{self, BoxFuture};
use conveyor_inference_router::routing::{
    CLASSIFICATION_HEADER, EXTRA_LARGE_ENTITLEMENT, LARGE_ENTITLEMENT,
    PROVIDER_REQUIRES_PAID_ENTITLEMENT, PROVIDER_RESERVED_FOR_TIER, ReloadOutcome, RouterService,
};
use conveyor_inference_router::state::{AppDeps, AppState};
use conveyor_inference_router::tiers::PaidTier;
use serde_json::{Value, json};
use tower::ServiceExt;

const TOKEN_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const TOKEN_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const TENANT: &str = "00000000-0000-4000-8000-0000000000a1";
const LICENSE_A: &str = "00000000-0000-4000-8000-0000000000c1";
const LICENSE_B: &str = "00000000-0000-4000-8000-0000000000c2";
/// Longer than any test takes.
const LONG: Duration = Duration::from_secs(300);

/// The upstream model each stub provider received.
type Seen = Arc<Mutex<Vec<String>>>;

struct Stub {
    address: SocketAddr,
    seen: Seen,
}

impl Stub {
    /// A provider nothing listens for: every dial fails.
    fn dead() -> Self {
        Self {
            address: "127.0.0.1:1".parse().expect("address"),
            seen: Seen::default(),
        }
    }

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
        if body["stream"].as_bool().unwrap_or(false) {
            let usage = json!({"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10});
            let text: String = [
                json!({"id": "s", "model": model, "choices": [
                    {"index": 0, "delta": {"role": "assistant", "content": "ok"}}]}),
                json!({"id": "s", "model": model, "choices": [
                    {"index": 0, "delta": {}, "finish_reason": "stop"}]}),
                json!({"id": "s", "model": model, "choices": [], "usage": usage}),
            ]
            .iter()
            .map(|frame| format!("data: {frame}\n\n"))
            .chain(["data: [DONE]\n\n".to_owned()])
            .collect();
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
    license_id: Option<String>,
}

/// Records every reservation and answers like billing: an exhausted licence is `over_budget`, any
/// other paid-only budget allows, and the shared budget always allows.
#[derive(Clone, Default)]
struct RecordingGate {
    calls: Arc<Mutex<Vec<ReserveCall>>>,
    /// The licences whose paid-only budget is used up.
    exhausted: Vec<&'static str>,
}

impl RecordingGate {
    fn new() -> Self {
        Self::default()
    }

    fn exhausted(licence: &'static str) -> Self {
        Self {
            calls: Arc::default(),
            exhausted: vec![licence],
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
            license_id: None,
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
            license_id: Some(scope.license_id.to_owned()),
        });
        let decision = if self.exhausted.contains(&scope.license_id) {
            GateDecision {
                reason: GateReason::OverBudget,
                reservation_id: None,
                remaining_tokens: Some(0),
                cap_tokens: Some(1_000_000_000),
            }
        } else {
            GateDecision {
                reason: GateReason::Ok,
                reservation_id: Some("00000000-0000-4000-8000-0000000000d1".to_owned()),
                remaining_tokens: Some(900_000_000 - estimated_tokens),
                cap_tokens: Some(1_000_000_000),
            }
        };
        Box::pin(async move { decision })
    }
}

/// A gate that lets every paid call through, after a while.
struct SlowGate {
    after: Duration,
    asked: std::sync::atomic::AtomicUsize,
}

impl SlowGate {
    fn after(after: Duration) -> Self {
        Self {
            after,
            asked: Default::default(),
        }
    }

    fn asked(&self) -> bool {
        self.asked.load(std::sync::atomic::Ordering::SeqCst) > 0
    }
}

impl BudgetGate for SlowGate {
    fn reserve<'a>(&'a self, _: &'a str, _: i64) -> BoxFuture<'a, GateDecision> {
        unreachable!("a paid call")
    }

    fn reserve_paid<'a>(
        &'a self,
        _: &'a str,
        _: i64,
        _: PaidScope<'a>,
    ) -> BoxFuture<'a, GateDecision> {
        Box::pin(async {
            self.asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            tokio::time::sleep(self.after).await;
            GateDecision {
                reason: GateReason::Ok,
                reservation_id: Some("00000000-0000-4000-8000-0000000000d1".to_owned()),
                remaining_tokens: Some(1000),
                cap_tokens: Some(5000),
            }
        })
    }
}

/// The four tiers on four providers, as in `tier_routing.rs`. Every provider also answers to the
/// alias `house` and sits in the default chain, so a local request has a paid provider to spill to.
fn catalog(fleet: &Fleet) -> Catalog {
    Catalog::from_yaml(&catalog_yaml(fleet)).expect("tier catalog")
}

fn catalog_yaml(fleet: &Fleet) -> String {
    let paid = fleet.paid_enabled;
    let large_options = fleet.large_options;
    // An alias is only shared while two enabled providers declare it.
    let shared = if paid { "house" } else { "" };
    let (commercial, chained) = match &fleet.commercial {
        Some(stub) => (
            format!(
                r#"  - name: vendor-solo
    enabled: true
    protocol: openai
    endpoint: http://{}/v1
    model: solo-model
    cost_input_per_1m: 3.0
    cost_output_per_1m: 15.0
    model_aliases:
      solo-name: solo-model
      house: solo-model
"#,
                stub.address
            ),
            ", vendor-solo",
        ),
        None => (String::new(), ""),
    };
    format!(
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
      house: local-llm
  - name: vendor-flash
    enabled: {paid}
    protocol: openai
    endpoint: http://{}/v1
    model: vendor-flash-model
    cost_input_per_1m: 0.3
    cost_output_per_1m: 1.2
    model_aliases:
      large: vendor-flash-model
      house: vendor-flash-model
{large_options}  - name: vendor-pro
    enabled: {paid}
    protocol: openai
    endpoint: http://{}/v1
    model: vendor-pro-model
    cost_input_per_1m: 1.32
    cost_output_per_1m: 3.96
    model_aliases:
      extra-large: vendor-pro-model
      house: vendor-pro-model
{commercial}no_failover_aliases: [large, extra-large]
shared_aliases: [{shared}]
default_chain: [pgx-local, vendor-flash, vendor-pro{chained}]
"#,
        fleet.small.address, fleet.medium.address, fleet.large.address, fleet.extra_large.address
    )
}

/// The setting that makes paid tiers need the add-on.
const REQUIRED: (&str, &str) = ("INFERENCE_ROUTER_PAID_ADDON_REQUIRED", "true");

struct Fleet {
    small: Stub,
    medium: Stub,
    large: Stub,
    extra_large: Stub,
    /// False when neither paid tier has an enabled owner.
    paid_enabled: bool,
    /// A priced provider that no paid tier names.
    commercial: Option<Stub>,
    /// More catalog lines for the `large` provider.
    large_options: &'static str,
    slot_wait: Duration,
    /// What a later policy hop must have left of the time to be tried.
    min_hop: Duration,
    /// A database, for the call ledger and the tenant policies.
    pool: Option<sqlx::PgPool>,
}

impl Fleet {
    async fn start() -> Self {
        Self {
            small: start_provider().await,
            medium: start_provider().await,
            large: start_provider().await,
            extra_large: start_provider().await,
            paid_enabled: true,
            commercial: None,
            large_options: "",
            slot_wait: Duration::from_millis(50),
            min_hop: Duration::from_secs(60),
            pool: None,
        }
    }

    /// A router whose paid tiers need the add-on.
    fn state(&self, licences: SocketAddr, gate: Arc<RecordingGate>) -> AppState {
        self.state_with(licences, gate, Arc::new(NoopCostSink), &[REQUIRED])
    }

    /// A router with these settings on top of the fixture's own; none of them is a default one.
    fn state_with(
        &self,
        licences: SocketAddr,
        budget: Arc<dyn BudgetGate>,
        cost: Arc<dyn CostSink>,
        settings: &[(&'static str, &'static str)],
    ) -> AppState {
        let kek = kek_base64();
        let introspect = format!("http://{licences}/license/introspect");
        let settings: HashMap<&str, &str> = settings.iter().copied().collect();
        let config = Config::from_lookup(move |key| match key {
            "INFERENCE_ROUTER_INTROSPECT_MODE" => Some("enforce".to_owned()),
            "INFERENCE_ROUTER_LICENSE_INTROSPECT_URL" => Some(introspect.clone()),
            "INFERENCE_ROUTER_SECRET_KEK" => Some(kek.clone()),
            "INFERENCE_ROUTER_KEYCLOAK_JWKS_URL" => Some(SA_URL.to_owned()),
            "INFERENCE_ROUTER_PORTAL_JWKS_URL" => Some(USER_URL.to_owned()),
            "INFERENCE_ROUTER_ADMIN_AZP_ALLOWLIST" => Some(SA_AZP.to_owned()),
            "INFERENCE_ROUTER_ADMIN_JWT_ISSUERS" => Some(ISSUER.to_owned()),
            _ => settings.get(key).map(|value| (*value).to_owned()),
        })
        .expect("config");
        let router = RouterService::with_chain_budget(
            catalog(self),
            self.slot_wait,
            Some(Duration::from_secs(300)),
            self.min_hop,
        )
        .expect("router");
        let admin = Arc::new(AdminVerifier::from_config(&config, Arc::new(SlotJwks)));
        let deps = AppDeps {
            budget,
            cost,
            ledger: self.pool.clone(),
            policy: Arc::new(PolicyStore::new(self.pool.clone(), Duration::from_secs(15))),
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
    ask_with(state, &caller(token), model, false).await
}

async fn ask_with(
    state: &AppState,
    headers: &[(&'static str, String)],
    model: &str,
    stream: bool,
) -> Answer {
    let body = json!({
        "model": model,
        "messages": [{"role": "user", "content": "hi"}],
        "max_tokens": 8,
        "stream": stream
    });
    send(
        state,
        Method::POST,
        "/api/chat/completions",
        headers,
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
        assert_eq!(call.scope.as_deref(), Some("paid_only"), "{model}");
        assert_eq!(call.license_id.as_deref(), Some(LICENSE_A), "{model}");
    }
    assert_eq!(
        fleet.large.models().len(),
        2,
        "the paid provider is dialled once per allowed reservation"
    );

    // The paid provider is dialled only when the reservation is allowed.
    let denying = Arc::new(RecordingGate::exhausted(LICENSE_A));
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
    let gate = Arc::new(RecordingGate::exhausted(LICENSE_A));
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
        assert_eq!(call.scope.as_deref(), Some("paid_only"));
        assert_eq!(call.license_id.as_deref(), Some(LICENSE_A));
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
    let gate = Arc::new(RecordingGate::exhausted(LICENSE_A));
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
    let gate = Arc::new(RecordingGate::exhausted(LICENSE_A));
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
    assert_eq!(paid[0].scope.as_deref(), Some("paid_only"));
    assert_eq!(paid[0].license_id.as_deref(), Some(LICENSE_A));
    assert_eq!(paid[1].tenant, TENANT);
    assert_eq!(paid[1].scope.as_deref(), Some("paid_only"));
    assert_eq!(paid[1].license_id.as_deref(), Some(LICENSE_B));
}

// ── the billing wire, and the setting ─────────────────────────────────────────────────────────

/// Billing's `POST /api/budget/reserve`: the tenant header and body of every call it received.
type Reserves = Arc<Mutex<Vec<(String, Value)>>>;

#[derive(Clone)]
struct Billing {
    /// Tokens left in each licence's paid-only budget; a licence that is not here has none.
    paid_only: Arc<HashMap<String, i64>>,
    /// False for a billing released before budget scopes: it ignores the field.
    knows_scopes: bool,
    reserves: Reserves,
}

impl Billing {
    async fn start(paid_only: &[(&str, i64)], knows_scopes: bool) -> (Arc<HttpBudgetGate>, Self) {
        async fn reserve(
            State(billing): State<Billing>,
            headers: axum::http::HeaderMap,
            Json(body): Json<Value>,
        ) -> Response {
            let tenant = headers["x-tenant-id"].to_str().expect("tenant").to_owned();
            let scope = body["scope"].as_str().unwrap_or("shared").to_owned();
            let licence = body["license_id"].as_str().unwrap_or_default().to_owned();
            billing.reserves.lock().expect("calls").push((tenant, body));
            let mut details = json!({
                "allowed": true,
                "remaining_tokens": 1000,
                "cap_tokens": 5000,
                "reservation_id": "00000000-0000-4000-8000-0000000000d1"
            });
            if billing.knows_scopes {
                details["scope"] = json!(scope);
                if scope == "paid_only" {
                    let refusal = match billing.paid_only.get(&licence) {
                        None => Some(("no_active_budget", 0)),
                        Some(0) => Some(("over_budget", 5000)),
                        Some(_) => None,
                    };
                    if let Some((reason, cap)) = refusal {
                        details = json!({
                            "allowed": false,
                            "scope": scope,
                            "reason": reason,
                            "remaining_tokens": 0,
                            "cap_tokens": cap
                        });
                        return (
                            StatusCode::TOO_MANY_REQUESTS,
                            Json(json!({"error": {"details": details}})),
                        )
                            .into_response();
                    }
                }
            }
            Json(json!({"data": details})).into_response()
        }
        let billing = Self {
            paid_only: Arc::new(
                paid_only
                    .iter()
                    .map(|(licence, left)| ((*licence).to_owned(), *left))
                    .collect(),
            ),
            knows_scopes,
            reserves: Reserves::default(),
        };
        let app = Router::new()
            .route("/api/budget/reserve", post(reserve))
            .with_state(billing.clone());
        let gate = HttpBudgetGate::new(
            format!("http://{}", serve(app).await),
            Duration::from_secs(5),
            60,
            GateMode::Enforce,
        )
        .expect("gate");
        (Arc::new(gate), billing)
    }

    fn take(&self) -> Vec<(String, Value)> {
        std::mem::take(&mut *self.reserves.lock().expect("calls"))
    }
}

/// The cost events, as the fields that go on the wire.
#[derive(Default)]
struct CostWire(Mutex<Vec<HashMap<&'static str, String>>>);

impl CostWire {
    fn take(&self) -> Vec<HashMap<&'static str, String>> {
        std::mem::take(&mut *self.0.lock().expect("events"))
    }
}

impl CostSink for CostWire {
    fn emit<'a>(&'a self, event: &'a CostEvent) -> BoxFuture<'a, bool> {
        self.0
            .lock()
            .expect("events")
            .push(event.field_pairs().into_iter().collect());
        Box::pin(async { true })
    }
}

/// Two licences of one tenant, both entitled to the paid tiers and both holding an add-on.
async fn two_licences() -> SocketAddr {
    let payload = |licence| {
        licence_payload(
            TENANT,
            licence,
            &[LARGE_ENTITLEMENT, EXTRA_LARGE_ENTITLEMENT],
            json!([paid_addon(5000, 1000, true)]),
        )
    };
    start_licences(vec![
        (TOKEN_A.to_owned(), payload(LICENSE_A)),
        (TOKEN_B.to_owned(), payload(LICENSE_B)),
    ])
    .await
}

/// A reserve body that names no scope and no licence spends the shared budget.
fn assert_shared(body: &Value, case: &str) {
    assert_eq!(
        body,
        &json!({"estimated_tokens": 1, "ttl_seconds": 60}),
        "{case}"
    );
}

/// @verify=ADDON.5
/// @verify=ADDON.10
#[tokio::test]
async fn every_billing_call_of_a_paid_tier_names_the_paid_only_budget_and_its_licence() {
    let mut fleet = Fleet::start().await;
    let licences = two_licences().await;
    let (gate, billing) = Billing::start(&[(LICENSE_A, 1000), (LICENSE_B, 1000)], true).await;
    let cost = Arc::new(CostWire::default());
    let state = fleet.state_with(licences, gate.clone(), cost.clone(), &[REQUIRED]);
    // The same router with paid providers that cannot be reached: a failed attempt settles too.
    fleet.large = Stub::dead();
    fleet.extra_large = Stub::dead();
    let failing = fleet.state_with(licences, gate, cost.clone(), &[REQUIRED]);

    for (token, licence) in [(TOKEN_A, LICENSE_A), (TOKEN_B, LICENSE_B)] {
        for model in ["large", "extra-large", "claude-opus-5-6"] {
            for stream in [false, true] {
                for (state, served) in [(&state, true), (&failing, false)] {
                    let case = format!("{licence} {model} stream={stream} served={served}");
                    let answer = ask_with(state, &caller(token), model, stream).await;
                    assert_eq!(
                        answer.status.is_success(),
                        served,
                        "{case}: {}",
                        answer.text
                    );
                    assert!(state.stream_tasks().wait_idle(Duration::from_secs(5)).await);

                    let reserves = billing.take();
                    assert_eq!(reserves.len(), 1, "{case}");
                    let (tenant, body) = &reserves[0];
                    assert_eq!(tenant, TENANT, "{case}");
                    assert_eq!(
                        body,
                        &json!({
                            "estimated_tokens": 1,
                            "ttl_seconds": 600,
                            "scope": "paid_only",
                            "license_id": licence
                        }),
                        "{case}"
                    );

                    let events = cost.take();
                    assert!(!events.is_empty(), "{case}");
                    for event in &events {
                        assert_eq!(event["budget_scope"], "paid_only", "{case}");
                        assert_eq!(event["license_id"], licence, "{case}");
                        assert_eq!(event["tenant_id"], TENANT, "{case}");
                        assert_eq!(
                            event["reservation_id"], "00000000-0000-4000-8000-0000000000d1",
                            "{case}"
                        );
                    }
                }
            }
        }
        for stream in [false, true] {
            let case = format!("{licence} medium stream={stream}");
            let answer = ask_with(&state, &caller(token), "medium", stream).await;
            assert_eq!(answer.status, StatusCode::OK, "{case}: {}", answer.text);
            assert!(state.stream_tasks().wait_idle(Duration::from_secs(5)).await);
            let reserves = billing.take();
            assert_eq!(reserves.len(), 1, "{case}");
            assert_shared(&reserves[0].1, &case);
            let events = cost.take();
            assert_eq!(events.len(), 1, "{case}");
            assert!(!events[0].contains_key("budget_scope"), "{case}");
        }
    }
}

/// @verify=ADDON.6
/// @verify=ADDON.9
#[tokio::test]
async fn a_paid_call_never_falls_back_to_the_shared_budget() {
    let fleet = Fleet::start().await;
    let licences = two_licences().await;
    // Billing decides, whatever the cached licence said: A is used up and B has no budget row.
    let (scoped, exhausted) = Billing::start(&[(LICENSE_A, 0)], true).await;
    // A billing without scopes would hold the shared budget and answer "allowed".
    let (unscoped, old) = Billing::start(&[], false).await;
    for (gate, billing, token, reason) in [
        (&scoped, &exhausted, TOKEN_A, "over_budget"),
        (&scoped, &exhausted, TOKEN_B, "no_active_budget"),
        (&unscoped, &old, TOKEN_A, "no_active_budget"),
    ] {
        let cost = Arc::new(CostWire::default());
        let state = fleet.state_with(licences, gate.clone(), cost.clone(), &[REQUIRED]);
        for stream in [false, true] {
            let answer = ask_with(&state, &caller(token), "large", stream).await;
            let case = format!("{reason} stream={stream}: {}", answer.text);
            assert_eq!(answer.status, StatusCode::TOO_MANY_REQUESTS, "{case}");
            assert_eq!(
                answer.classification.as_deref(),
                Some("budget_exceeded"),
                "{case}"
            );
            assert_eq!(answer.body["detail"]["error"]["reason"], reason, "{case}");
            let reserves = billing.take();
            assert_eq!(reserves.len(), 1, "one reserve and no second try: {case}");
            assert_eq!(reserves[0].1["scope"], "paid_only", "{case}");
            assert!(cost.take().is_empty(), "{case}");
        }
        let local = ask(&state, token, "medium").await;
        assert_eq!(local.status, StatusCode::OK, "{reason}: {}", local.text);
        billing.take();
    }
    assert!(fleet.large.models().is_empty(), "no paid provider dialled");
}

/// @verify=ADDON.9
#[tokio::test]
async fn a_required_addon_is_required_in_every_gate_mode() {
    let fleet = Fleet::start().await;
    let licences = start_licences(vec![(
        TOKEN_A.to_owned(),
        licence_payload(TENANT, LICENSE_A, &[LARGE_ENTITLEMENT], json!([])),
    )])
    .await;
    for mode in ["off", "shadow", "enforce"] {
        let gate = Arc::new(RecordingGate::new());
        let settings = [REQUIRED, ("INFERENCE_ROUTER_BUDGET_GATE_MODE", mode)];
        let state = fleet.state_with(licences, gate.clone(), Arc::new(NoopCostSink), &settings);
        let answer = ask(&state, TOKEN_A, "large").await;
        assert_eq!(answer.status, StatusCode::TOO_MANY_REQUESTS, "{mode}");
        assert_eq!(
            answer.body["detail"]["error"]["reason"], "no_active_budget",
            "{mode}"
        );
        assert!(gate.calls().is_empty(), "{mode}");
    }
    assert!(fleet.large.models().is_empty());
}

/// With the setting off a paid call is what it was before the add-on existed: the entitlement
/// opens the tier and the shared budget pays, whatever the licence says about add-ons.
#[tokio::test]
async fn with_the_setting_off_a_paid_call_spends_the_shared_budget() {
    let fleet = Fleet::start().await;
    for addons in [
        Value::Null,
        json!([]),
        json!([paid_addon(5000, 0, true)]),
        // An add-on this router cannot read does not fail the licence.
        json!([{"scope": null, "cap_tokens": "many", "active": true}]),
    ] {
        let licences = start_licences(vec![(
            TOKEN_A.to_owned(),
            licence_payload(TENANT, LICENSE_A, &[LARGE_ENTITLEMENT], addons.clone()),
        )])
        .await;
        for settings in [
            vec![],
            vec![("INFERENCE_ROUTER_PAID_ADDON_REQUIRED", "false")],
        ] {
            let (gate, billing) = Billing::start(&[], true).await;
            let cost = Arc::new(CostWire::default());
            let state = fleet.state_with(licences, gate, cost.clone(), &settings);
            for stream in [false, true] {
                let case = format!("{addons} {settings:?} stream={stream}");
                let answer = ask_with(&state, &caller(TOKEN_A), "large", stream).await;
                assert_eq!(answer.status, StatusCode::OK, "{case}: {}", answer.text);
                assert!(state.stream_tasks().wait_idle(Duration::from_secs(5)).await);
                let reserves = billing.take();
                assert_eq!(reserves.len(), 1, "{case}");
                assert_shared(&reserves[0].1, &case);
                let events = cost.take();
                assert_eq!(events.len(), 1, "{case}");
                assert!(!events[0].contains_key("budget_scope"), "{case}");
                assert_eq!(events[0]["license_id"], LICENSE_A, "{case}");
            }
            // The other paid tier still needs its own entitlement.
            let refused = ask(&state, TOKEN_A, "extra-large").await;
            assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.text);
            assert!(billing.take().is_empty());
        }
    }
    assert!(fleet.extra_large.models().is_empty());
}

/// The setting grants nothing: an add-on without the plan entitlement opens no paid tier.
#[tokio::test]
async fn an_addon_without_the_entitlement_is_refused_in_both_states() {
    let fleet = Fleet::start().await;
    let licences = start_licences(vec![(
        TOKEN_A.to_owned(),
        licence_payload(
            TENANT,
            LICENSE_A,
            &[],
            json!([paid_addon(5000, 1000, true)]),
        ),
    )])
    .await;
    for settings in [vec![], vec![REQUIRED]] {
        let gate = Arc::new(RecordingGate::new());
        let state = fleet.state_with(licences, gate.clone(), Arc::new(NoopCostSink), &settings);
        for (model, refusal) in [
            ("large", "large_requires_entitlement"),
            ("extra-large", "extra_large_requires_entitlement"),
        ] {
            let answer = ask(&state, TOKEN_A, model).await;
            assert_eq!(answer.status, StatusCode::FORBIDDEN, "{model}");
            assert_eq!(answer.classification.as_deref(), Some(refusal), "{model}");
        }
        assert!(gate.calls().is_empty(), "refused before any reservation");
    }
    assert!(fleet.large.models().is_empty());
    assert!(fleet.extra_large.models().is_empty());
}

/// With the default configuration a licence without a paid entitlement or an add-on reaches no paid
/// provider: not by a tier name, an alias, a provider's own model name, a pin or overflow.
#[tokio::test]
async fn a_licence_without_a_paid_entitlement_reaches_no_paid_provider() {
    let mut fleet = Fleet::start().await;
    let licences = start_licences(vec![(
        TOKEN_A.to_owned(),
        licence_payload(TENANT, LICENSE_A, &[], json!([])),
    )])
    .await;
    let start = |fleet: &Fleet| {
        fleet.state_with(
            licences,
            Arc::new(RecordingGate::new()),
            Arc::new(NoopCostSink),
            &[],
        )
    };
    let state = start(&fleet);
    assert!(!state.config().paid_addon_required);

    let large = "large_requires_entitlement";
    let extra_large = "extra_large_requires_entitlement";
    for stream in [false, true] {
        for (model, pin, refusal) in [
            ("large", None, large),
            ("extra-large", None, extra_large),
            // Aliases.
            ("tier-high", None, large),
            ("claude-opus-5-6", None, large),
            ("gpt-6-sol", None, large),
            ("xl", None, extra_large),
            ("claude-fable-5-2", None, extra_large),
            ("gpt-6-astra", None, extra_large),
            // The providers' own model names, and a local model pinned to a paid provider.
            ("vendor-flash-model", None, PROVIDER_RESERVED_FOR_TIER),
            ("vendor-pro-model", None, PROVIDER_RESERVED_FOR_TIER),
            ("medium", Some("vendor-flash"), PROVIDER_RESERVED_FOR_TIER),
            ("medium", Some("vendor-pro"), PROVIDER_RESERVED_FOR_TIER),
        ] {
            let mut headers = caller(TOKEN_A);
            headers.extend(pin.map(|provider: &str| ("x-provider", provider.to_owned())));
            let answer = ask_with(&state, &headers, model, stream).await;
            let case = format!("{model} pin={pin:?} stream={stream}: {}", answer.text);
            assert_eq!(answer.status, StatusCode::FORBIDDEN, "{case}");
            assert_eq!(answer.classification.as_deref(), Some(refusal), "{case}");
        }
    }

    // Overflow: `house` is served by the local provider while it lives, and by nobody after.
    let served = ask(&state, TOKEN_A, "house").await;
    assert_eq!(
        served.body["served_provider"], "pgx-local",
        "{}",
        served.text
    );
    let (paid_large, paid_extra_large) = (fleet.large.seen.clone(), fleet.extra_large.seen.clone());
    fleet.small = Stub::dead();
    fleet.medium = Stub::dead();
    let state = start(&fleet);
    for stream in [false, true] {
        for model in ["small", "medium", "house"] {
            let answer = ask_with(&state, &caller(TOKEN_A), model, stream).await;
            assert!(
                answer.status.is_server_error(),
                "{model} stream={stream}: {} {}",
                answer.status,
                answer.text
            );
        }
    }
    assert!(paid_large.lock().expect("seen").is_empty());
    assert!(paid_extra_large.lock().expect("seen").is_empty());
}

/// How a scripted billing answers every reserve.
#[derive(Clone, Copy)]
enum Reply {
    Answer(u16, &'static str),
    /// Later than the gate waits, for a shared reserve too.
    Late,
}

/// A billing that always gives `reply` to a paid-only reserve and allows a shared one, and counts
/// the shared ones.
async fn scripted_billing(reply: Reply) -> (String, Arc<Mutex<usize>>) {
    async fn reserve(
        State((reply, shared)): State<(Reply, Arc<Mutex<usize>>)>,
        Json(body): Json<Value>,
    ) -> Response {
        if body.get("scope").is_none() {
            *shared.lock().expect("shared") += 1;
            if matches!(reply, Reply::Late) {
                tokio::time::sleep(Duration::from_secs(30)).await;
            }
            return Json(json!({"data": {"allowed": true}})).into_response();
        }
        match reply {
            Reply::Answer(status, body) => {
                (StatusCode::from_u16(status).expect("status"), body).into_response()
            }
            Reply::Late => {
                tokio::time::sleep(Duration::from_secs(30)).await;
                StatusCode::OK.into_response()
            }
        }
    }
    let shared = Arc::<Mutex<usize>>::default();
    let app = Router::new()
        .route("/api/budget/reserve", post(reserve))
        .with_state((reply, Arc::clone(&shared)));
    (format!("http://{}", serve(app).await), shared)
}

fn http_gate(base: String, breaker_threshold: u32, mode: GateMode) -> Arc<HttpBudgetGate> {
    Arc::new(
        HttpBudgetGate::new(base, Duration::from_millis(500), 60, mode)
            .expect("gate")
            .with_breaker(breaker_threshold, Duration::from_secs(60)),
    )
}

async fn assert_paid_refused(state: &AppState, reason: &str, case: &str) {
    for stream in [false, true] {
        let answer = ask_with(state, &caller(TOKEN_A), "large", stream).await;
        let case = format!("{case} stream={stream}: {}", answer.text);
        assert_eq!(answer.status, StatusCode::TOO_MANY_REQUESTS, "{case}");
        assert_eq!(
            answer.classification.as_deref(),
            Some("budget_exceeded"),
            "{case}"
        );
        assert_eq!(answer.body["detail"]["error"]["reason"], reason, "{case}");
    }
}

/// @verify=ADDON.5
/// @verify=ADDON.9
#[tokio::test]
async fn only_an_allowed_reservation_lets_a_paid_call_through() {
    let fleet = Fleet::start().await;
    let licences = two_licences().await;
    let confirmed = r#"{"data": {"allowed": false, "scope": "paid_only"}}"#;
    for (reply, reason) in [
        (Reply::Answer(400, "{}"), "bad_status"),
        (Reply::Answer(404, "{}"), "bad_status"),
        (Reply::Answer(422, r#"{"detail": []}"#), "bad_status"),
        (Reply::Answer(422, "not json"), "bad_body"),
        (Reply::Answer(500, "{}"), "bad_status"),
        (Reply::Answer(503, "not json"), "bad_body"),
        (Reply::Answer(200, "not json"), "bad_body"),
        (Reply::Answer(200, confirmed), "unexpected"),
        (
            Reply::Answer(200, r#"{"data": {"scope": "paid_only"}}"#),
            "unexpected",
        ),
        (Reply::Answer(429, "{}"), "unexpected"),
        (
            Reply::Answer(
                429,
                r#"{"detail": {"reason": "redis_unavailable", "scope": "paid_only"}}"#,
            ),
            "redis_unavailable",
        ),
        (
            Reply::Answer(
                429,
                r#"{"detail": {"reason": "tenant_archived", "scope": "paid_only"}}"#,
            ),
            "tenant_archived",
        ),
        (
            Reply::Answer(
                429,
                r#"{"detail": {"reason": "over_budget", "scope": "paid_only"}}"#,
            ),
            "over_budget",
        ),
        (
            Reply::Answer(
                429,
                r#"{"detail": {"reason": "no_active_budget", "scope": "paid_only"}}"#,
            ),
            "no_active_budget",
        ),
        (Reply::Late, "timeout"),
    ] {
        let (base, _) = scripted_billing(reply).await;
        let state = fleet.state_with(
            licences,
            http_gate(base, 0, GateMode::Enforce),
            Arc::new(NoopCostSink),
            &[REQUIRED],
        );
        let case = match reply {
            Reply::Answer(status, body) => format!("{status} {body}"),
            Reply::Late => "late".to_owned(),
        };
        assert_paid_refused(&state, reason, &case).await;
    }

    // Nobody listens. A shared call keeps failing open, until and after the breaker opens.
    let state = fleet.state_with(
        licences,
        http_gate("http://127.0.0.1:1".to_owned(), 3, GateMode::Enforce),
        Arc::new(NoopCostSink),
        &[REQUIRED],
    );
    assert_paid_refused(&state, "transport", "unreachable").await;
    for _ in 0..2 {
        let local = ask(&state, TOKEN_A, "medium").await;
        assert_eq!(local.status, StatusCode::OK, "{}", local.text);
    }
    assert_paid_refused(&state, "circuit_open", "open breaker").await;
    assert!(fleet.large.models().is_empty(), "no paid provider dialled");
}

/// A gate that never asks billing has reserved nothing, so it lets no paid call through.
#[tokio::test]
async fn a_gate_that_is_off_lets_no_paid_call_through() {
    let fleet = Fleet::start().await;
    let state = fleet.state_with(
        two_licences().await,
        Arc::new(conveyor_inference_router::billing::AllowAllGate),
        Arc::new(NoopCostSink),
        &[REQUIRED, ("INFERENCE_ROUTER_BUDGET_GATE_MODE", "off")],
    );
    assert_paid_refused(&state, "disabled", "gate off").await;
    assert!(fleet.large.models().is_empty(), "no paid provider dialled");
}

/// Rejected paid reserves say nothing about billing's health: shared calls keep reserving.
#[tokio::test]
async fn a_rejected_paid_reserve_does_not_open_the_breaker() {
    for reply in [
        Reply::Answer(422, r#"{"detail": []}"#),
        Reply::Answer(404, "not json"),
        Reply::Answer(429, r#"{"detail": {"reason": "redis_unavailable"}}"#),
    ] {
        let (base, shared) = scripted_billing(reply).await;
        let gate = http_gate(base, 2, GateMode::Enforce);
        let scope = PaidScope {
            scope: "paid_only",
            license_id: LICENSE_A,
        };
        for _ in 0..5 {
            let paid = gate.reserve_paid(TENANT, 1, scope).await;
            assert_ne!(paid.reason, GateReason::Ok);
            assert_ne!(paid.reason, GateReason::CircuitOpen);
        }
        assert_eq!(gate.reserve(TENANT, 1).await.reason, GateReason::Ok);
        assert_eq!(*shared.lock().expect("shared"), 1);
    }
}

/// In `shadow` a shared call is never refused; a paid one still needs its allowed reservation.
#[tokio::test]
async fn a_shadow_gate_refuses_paid_calls_and_lets_shared_calls_through() {
    let fleet = Fleet::start().await;
    let licences = two_licences().await;
    for (reply, reason) in [
        (
            Some(Reply::Answer(
                429,
                r#"{"detail": {"reason": "over_budget", "scope": "paid_only"}}"#,
            )),
            "over_budget",
        ),
        (
            Some(Reply::Answer(
                429,
                r#"{"detail": {"reason": "no_active_budget", "scope": "paid_only"}}"#,
            )),
            "no_active_budget",
        ),
        (Some(Reply::Answer(503, "{}")), "bad_status"),
        (Some(Reply::Late), "timeout"),
        // Nobody listens.
        (None, "transport"),
    ] {
        let base = match reply {
            Some(reply) => scripted_billing(reply).await.0,
            None => "http://127.0.0.1:1".to_owned(),
        };
        let state = fleet.state_with(
            licences,
            http_gate(base, 0, GateMode::Shadow),
            Arc::new(NoopCostSink),
            &[REQUIRED, ("INFERENCE_ROUTER_BUDGET_GATE_MODE", "shadow")],
        );
        assert_eq!(state.config().budget_gate_mode, GateMode::Shadow);
        assert_paid_refused(&state, reason, reason).await;
        for stream in [false, true] {
            let local = ask_with(&state, &caller(TOKEN_A), "medium", stream).await;
            assert_eq!(local.status, StatusCode::OK, "{reason}: {}", local.text);
        }
    }
    assert!(fleet.large.models().is_empty(), "no paid provider dialled");
}

/// The add-on is the licence's own: naming another tenant, vouched or not, buys nothing.
#[tokio::test]
async fn a_paid_call_for_another_tenant_has_no_active_budget() {
    const SUBJECT: &str = "8382f0b3-c082-4f97-8d47-120ce5a18e05";
    const OTHER_TENANT: &str = "00000000-0000-4000-8000-0000000000b2";
    let fleet = Fleet::start().await;
    let mut payload = licence_payload(
        TENANT,
        LICENSE_A,
        &[LARGE_ENTITLEMENT],
        json!([paid_addon(5000, 1000, true)]),
    );
    payload["subject_id"] = json!(SUBJECT);
    let licences = start_licences(vec![(TOKEN_A.to_owned(), payload)]).await;
    let naming = |tenant: &str| {
        let mut headers = caller(TOKEN_A);
        headers.push(("x-effective-tenant-id", tenant.to_owned()));
        headers
    };

    for (delegates, local_tenant) in [(SUBJECT, OTHER_TENANT), ("", TENANT)] {
        for mode in ["enforce", "shadow"] {
            let gate = Arc::new(RecordingGate::new());
            let settings = [
                REQUIRED,
                ("AUTH_DELEGATING_SUBJECTS", delegates),
                ("INFERENCE_ROUTER_BUDGET_GATE_MODE", mode),
            ];
            let state = fleet.state_with(licences, gate.clone(), Arc::new(NoopCostSink), &settings);
            for stream in [false, true] {
                for named in [OTHER_TENANT, "not-a-tenant"] {
                    let answer = ask_with(&state, &naming(named), "large", stream).await;
                    let case = format!(
                        "{delegates} {mode} {named} stream={stream}: {}",
                        answer.text
                    );
                    assert_eq!(answer.status, StatusCode::TOO_MANY_REQUESTS, "{case}");
                    assert_eq!(
                        answer.body["detail"]["error"]["reason"], "no_active_budget",
                        "{case}"
                    );
                    let message = answer.body["detail"]["error"]["message"]
                        .as_str()
                        .expect("message");
                    assert!(message.starts_with("X-Effective-Tenant-Id"), "{case}");
                    assert!(!message.contains("exhausted"), "{case}");
                    assert!(!message.contains(named), "the value is not echoed: {case}");
                }
            }
            assert!(gate.calls().is_empty(), "nothing is reserved anywhere");
            assert!(fleet.large.models().is_empty(), "no paid provider dialled");

            // A local call keeps the delegation rules it had.
            let local = ask_with(&state, &naming(OTHER_TENANT), "medium", false).await;
            assert_eq!(local.status, StatusCode::OK, "{}", local.text);
            assert_eq!(gate.shared_calls()[0].tenant, local_tenant);
        }
    }

    // Naming your own tenant is not a delegation.
    let gate = Arc::new(RecordingGate::new());
    let state = fleet.state(licences, gate.clone());
    let own = ask_with(&state, &naming(&TENANT.to_uppercase()), "large", false).await;
    assert_eq!(own.status, StatusCode::OK, "{}", own.text);
    assert_eq!(gate.paid_calls().len(), 1);
    assert!(gate.shared_calls().is_empty());
}

/// With both paid providers disabled in the catalog a paid tier has no owner: nobody is served by
/// a paid provider or by a silent substitute, and local models are unaffected.
#[tokio::test]
async fn paid_tiers_without_an_enabled_owner_serve_nobody() {
    let mut fleet = Fleet::start().await;
    fleet.paid_enabled = false;
    let licences = start_licences(vec![
        (
            TOKEN_A.to_owned(),
            licence_payload(TENANT, LICENSE_A, &[], json!([])),
        ),
        (
            TOKEN_B.to_owned(),
            licence_payload(
                TENANT,
                LICENSE_B,
                &[LARGE_ENTITLEMENT, EXTRA_LARGE_ENTITLEMENT],
                json!([paid_addon(5000, 1000, true)]),
            ),
        ),
    ])
    .await;
    let (forbidden, gone) = (StatusCode::FORBIDDEN, StatusCode::SERVICE_UNAVAILABLE);
    let (missing, unknown) = (StatusCode::NOT_FOUND, StatusCode::BAD_REQUEST);
    for settings in [vec![], vec![REQUIRED]] {
        let gate = Arc::new(RecordingGate::new());
        let state = fleet.state_with(licences, gate.clone(), Arc::new(NoopCostSink), &settings);
        assert_eq!(state.config().paid_addon_required, !settings.is_empty());
        for stream in [false, true] {
            for (token, model, pin, status) in [
                (TOKEN_A, "large", None, forbidden),
                (TOKEN_A, "extra-large", None, forbidden),
                (TOKEN_A, "claude-opus-5-6", None, forbidden),
                (TOKEN_A, "claude-fable-5-2", None, forbidden),
                (TOKEN_A, "vendor-flash-model", None, missing),
                (TOKEN_A, "vendor-pro-model", None, missing),
                (TOKEN_A, "medium", Some("vendor-flash"), unknown),
                (TOKEN_A, "medium", Some("vendor-pro"), unknown),
                // Even a licence that has everything.
                (TOKEN_B, "large", None, gone),
                (TOKEN_B, "extra-large", None, gone),
                (TOKEN_B, "claude-opus-5-6", None, gone),
                (TOKEN_B, "large", Some("vendor-flash"), unknown),
            ] {
                let mut headers = caller(token);
                headers.extend(pin.map(|provider: &str| ("x-provider", provider.to_owned())));
                let answer = ask_with(&state, &headers, model, stream).await;
                assert_eq!(
                    answer.status, status,
                    "{settings:?} {model} pin={pin:?} stream={stream}: {}",
                    answer.text
                );
            }
            for model in ["small", "medium", "house"] {
                let local = ask_with(&state, &caller(TOKEN_A), model, stream).await;
                assert_eq!(local.status, StatusCode::OK, "{model}: {}", local.text);
            }
        }
        // The setting decides which budget a paid name may ask, whoever owns the tier.
        assert_eq!(gate.paid_calls().is_empty(), settings.is_empty());
    }
    assert!(fleet.large.models().is_empty());
    assert!(fleet.extra_large.models().is_empty());
}

/// A priced provider without a tier name is paid all the same: by its own model name, its alias or
/// a pin it needs a paid entitlement, and with the setting on the add-on's reservation too.
#[tokio::test]
async fn a_commercial_provider_without_a_tier_is_paid_all_the_same() {
    let mut fleet = Fleet::start().await;
    fleet.commercial = Some(start_provider().await);
    let dialled = fleet.commercial.as_ref().expect("stub").seen.clone();
    let count = || dialled.lock().expect("seen").len();
    let licences = start_licences(vec![
        (
            TOKEN_A.to_owned(),
            licence_payload(
                TENANT,
                LICENSE_A,
                &[],
                json!([paid_addon(5000, 1000, true)]),
            ),
        ),
        (
            TOKEN_B.to_owned(),
            licence_payload(
                TENANT,
                LICENSE_B,
                &[EXTRA_LARGE_ENTITLEMENT],
                json!([paid_addon(5000, 1000, true)]),
            ),
        ),
    ])
    .await;
    let names = [
        ("solo-model", None),
        ("solo-name", None),
        ("medium", Some("vendor-solo")),
    ];
    let headers = |token: &str, pin: Option<&str>| {
        let mut headers = caller(token);
        headers.extend(pin.map(|provider| ("x-provider", provider.to_owned())));
        headers
    };

    for settings in [vec![], vec![REQUIRED]] {
        let required = !settings.is_empty();
        let gate = Arc::new(RecordingGate::new());
        let cost = Arc::new(CostWire::default());
        let state = fleet.state_with(licences, gate.clone(), cost.clone(), &settings);
        let refusing = fleet.state_with(
            licences,
            Arc::new(RecordingGate::exhausted(LICENSE_B)),
            Arc::new(NoopCostSink),
            &settings,
        );
        for stream in [false, true] {
            for (model, pin) in names {
                let case = format!("required={required} {model} pin={pin:?} stream={stream}");
                let before = (gate.calls().len(), count());
                let refused = ask_with(&state, &headers(TOKEN_A, pin), model, stream).await;
                assert_eq!(refused.status, StatusCode::FORBIDDEN, "{case}");
                assert_eq!(
                    refused.classification.as_deref(),
                    Some(PROVIDER_REQUIRES_PAID_ENTITLEMENT),
                    "{case}"
                );
                assert_eq!((gate.calls().len(), count()), before, "{case}");

                let served = ask_with(&state, &headers(TOKEN_B, pin), model, stream).await;
                assert_eq!(served.status, StatusCode::OK, "{case}: {}", served.text);
                assert_eq!(count(), before.1 + 1, "{case}");
                assert_eq!(gate.calls().last().expect("call").paid, required, "{case}");
                assert!(state.stream_tasks().wait_idle(Duration::from_secs(5)).await);
                let events = cost.take();
                assert_eq!(events.len(), 1, "{case}");
                assert_eq!(
                    events[0].get("budget_scope").map(String::as_str),
                    required.then_some("paid_only"),
                    "{case}"
                );

                if required {
                    let denied = ask_with(&refusing, &headers(TOKEN_B, pin), model, stream).await;
                    assert_eq!(denied.status, StatusCode::TOO_MANY_REQUESTS, "{case}");
                    assert_eq!(count(), before.1 + 1, "{case}");
                }
            }
        }
    }

    // A chain never overflows into it, not even for an entitled licence.
    let before = count();
    fleet.medium = Stub::dead();
    let state = fleet.state(licences, Arc::new(RecordingGate::new()));
    for token in [TOKEN_A, TOKEN_B] {
        for stream in [false, true] {
            let answer = ask_with(&state, &caller(token), "house", stream).await;
            assert!(answer.status.is_server_error(), "{}", answer.text);
        }
    }
    assert_eq!(count(), before);
}

/// A provider that opens after `delay`, sends 41 generated characters and then never ends.
async fn start_unending_provider(delay: Duration) -> Stub {
    use futures_util::{StreamExt, stream};

    let seen: Seen = Arc::default();
    let handler = move |State(seen): State<Seen>, Json(body): Json<Value>| async move {
        let model = body["model"].as_str().unwrap_or_default().to_owned();
        seen.lock().expect("seen").push(model.clone());
        tokio::time::sleep(delay).await;
        let frame = json!({"id": "s", "model": model, "choices": [{"index": 0, "delta": {
            "role": "assistant",
            "content": "c".repeat(20),
            "reasoning_content": "r".repeat(21),
        }}]});
        let frames = stream::iter([Ok::<_, std::io::Error>(format!("data: {frame}\n\n"))])
            .chain(stream::pending());
        Response::builder()
            .header("content-type", "text/event-stream")
            .body(Body::from_stream(frames))
            .expect("response")
    };
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(Arc::clone(&seen));
    Stub {
        address: serve(app).await,
        seen,
    }
}

/// When the caller leaves.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Leaves {
    /// The provider was dialled and the response head was not sent yet.
    BeforeTheHead,
    /// The head went out and only a keepalive followed.
    BeforeTheOpen,
    MidAnswer,
}

/// A caller that walks away from a paid stream still spent the add-on: the event carries the
/// prompt as reserved plus what was generated, marked as an estimate. A call on the shared budget
/// books what it booked before.
#[tokio::test]
async fn an_aborted_paid_stream_is_settled_at_an_estimate() {
    use futures_util::StreamExt;

    let licences = two_licences().await;
    for leaves in [
        Leaves::BeforeTheHead,
        Leaves::BeforeTheOpen,
        Leaves::MidAnswer,
    ] {
        for required in [true, false] {
            let case = format!("{leaves:?} required={required}");
            let mut fleet = Fleet::start().await;
            let delay = match leaves {
                Leaves::MidAnswer => Duration::ZERO,
                _ => Duration::from_secs(60),
            };
            fleet.large = start_unending_provider(delay).await;
            let mut settings = vec![
                ("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "0.05"),
                ("INFERENCE_ROUTER_STREAM_KEEPALIVE_MS", "20"),
            ];
            if leaves == Leaves::BeforeTheOpen {
                settings.push(("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS", "50"));
            }
            if required {
                settings.push(REQUIRED);
            }
            let gate = Arc::new(RecordingGate::new());
            let cost = Arc::new(CostWire::default());
            let state = fleet.state_with(licences, gate.clone(), cost.clone(), &settings);
            let body = json!({
                "model": "large",
                "messages": [{"role": "user", "content": "p".repeat(40)}],
                "stream": true
            });
            let call = conveyor_inference_router::router::router(state.clone()).oneshot(
                Request::post("/api/chat/completions")
                    .header("content-type", "application/json")
                    .header("authorization", format!("Bearer {TOKEN_A}"))
                    .body(Body::from(body.to_string()))
                    .expect("request"),
            );
            if leaves == Leaves::BeforeTheHead {
                let dialled = async {
                    while fleet.large.models().is_empty() {
                        tokio::time::sleep(Duration::from_millis(5)).await;
                    }
                };
                tokio::select! {
                    _ = call => panic!("the provider has not answered: {case}"),
                    () = dialled => {}
                }
            } else {
                let response = call.await.expect("router answers");
                assert_eq!(response.status(), StatusCode::OK, "{case}");
                let mut frames = response.into_body().into_data_stream();
                let first = frames.next().await.expect("a frame").expect("bytes");
                assert_eq!(
                    first.starts_with(b": keepalive"),
                    leaves == Leaves::BeforeTheOpen,
                    "{case}: {first:?}"
                );
            }
            assert!(
                state.stream_tasks().wait_idle(Duration::from_secs(5)).await,
                "{case}"
            );

            let events = cost.take();
            if !required {
                // The shared budget: no event before the open, no tokens after it.
                assert_eq!(
                    events.len(),
                    usize::from(leaves == Leaves::MidAnswer),
                    "{case}"
                );
                for event in &events {
                    assert_eq!(event["input_tokens"], "0", "{case}");
                    assert_eq!(event["output_tokens"], "0", "{case}");
                    assert!(!event["usage_extra"].contains("estimated"), "{case}");
                }
                continue;
            }
            assert_eq!(events.len(), 1, "{case}");
            let event = &events[0];
            let (output, cost_usd) = match leaves {
                Leaves::MidAnswer => ("11", "0.00001620"),
                _ => ("0", "0.00000300"),
            };
            assert_eq!(gate.paid_calls()[0].estimated_tokens, 10, "{case}");
            assert_eq!(event["input_tokens"], "10", "{case}");
            assert_eq!(event["output_tokens"], output, "{case}");
            assert_eq!(event["cost_usd"], cost_usd, "{case}");
            assert_eq!(event["provider"], "vendor-flash", "{case}");
            assert_eq!(event["license_id"], LICENSE_A, "{case}");
            assert_eq!(event["budget_scope"], "paid_only", "{case}");
            assert_eq!(
                event["reservation_id"], "00000000-0000-4000-8000-0000000000d1",
                "{case}"
            );
            let extra: Value = serde_json::from_str(&event["usage_extra"]).expect("json");
            assert_eq!(extra["estimated"], 1, "{case}");
        }
    }

    // A stream the provider finished keeps the provider's own figures.
    let fleet = Fleet::start().await;
    let cost = Arc::new(CostWire::default());
    let gate = Arc::new(RecordingGate::new());
    let state = fleet.state_with(licences, gate, cost.clone(), &[REQUIRED]);
    let served = ask_with(&state, &caller(TOKEN_A), "large", true).await;
    assert_eq!(served.status, StatusCode::OK, "{}", served.text);
    assert!(state.stream_tasks().wait_idle(Duration::from_secs(5)).await);
    let events = cost.take();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["input_tokens"], "7");
    assert_eq!(events[0]["output_tokens"], "3");
    assert!(!events[0]["usage_extra"].contains("estimated"));
}

/// A provider that answers after `delay` with 41 generated characters, streamed or not, and
/// reports its usage only when `reports` says so.
async fn start_late_provider(delay: Duration, reports: bool) -> Stub {
    let seen: Seen = Arc::default();
    let handler = move |State(seen): State<Seen>, Json(body): Json<Value>| async move {
        let model = body["model"].as_str().unwrap_or_default().to_owned();
        seen.lock().expect("seen").push(model.clone());
        tokio::time::sleep(delay).await;
        let message = json!({
            "role": "assistant",
            "content": "c".repeat(20),
            "reasoning_content": "r".repeat(21),
        });
        let usage = json!({"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10});
        if body["stream"].as_bool().unwrap_or(false) {
            let mut frames = vec![json!({"id": "s", "model": model, "choices": [
                {"index": 0, "delta": message, "finish_reason": "stop"}]})];
            if reports {
                frames.push(json!({"id": "s", "model": model, "choices": [], "usage": usage}));
            }
            let text: String = frames
                .iter()
                .map(|frame| format!("data: {frame}\n\n"))
                .chain(["data: [DONE]\n\n".to_owned()])
                .collect();
            return ([("content-type", "text/event-stream")], text).into_response();
        }
        let mut answer = json!({
            "id": "c",
            "model": model,
            "choices": [{"index": 0, "message": message, "finish_reason": "stop"}],
        });
        if reports {
            answer["usage"] = usage;
        }
        Json(answer).into_response()
    };
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(Arc::clone(&seen));
    Stub {
        address: serve(app).await,
        seen,
    }
}

/// A `large` call with a prompt of ten tokens.
async fn call_large(state: &AppState, stream: bool) -> Response {
    call_large_as(state, &caller(TOKEN_A), stream).await
}

fn large_body(stream: bool) -> Value {
    ten_token_body("large", stream)
}

fn ten_token_body(model: &str, stream: bool) -> Value {
    json!({
        "model": model,
        "messages": [{"role": "user", "content": "p".repeat(40)}],
        "stream": stream
    })
}

async fn call_large_as(
    state: &AppState,
    headers: &[(&'static str, String)],
    stream: bool,
) -> Response {
    call_model(state, headers, "large", stream).await
}

async fn call_model(
    state: &AppState,
    headers: &[(&'static str, String)],
    model: &str,
    stream: bool,
) -> Response {
    let mut request =
        Request::post("/api/chat/completions").header("content-type", "application/json");
    for (name, value) in headers {
        request = request.header(*name, value);
    }
    conveyor_inference_router::router::router(state.clone())
        .oneshot(
            request
                .body(Body::from(ten_token_body(model, stream).to_string()))
                .expect("request"),
        )
        .await
        .expect("router answers")
}

/// Make the call and hang up as soon as `until` holds.
async fn hang_up_when(state: &AppState, stream: bool, until: impl Fn() -> bool) {
    hang_up_as(state, &caller(TOKEN_A), stream, until).await;
}

async fn hang_up_as(
    state: &AppState,
    headers: &[(&'static str, String)],
    stream: bool,
    until: impl Fn() -> bool,
) {
    tokio::select! {
        _ = call_large_as(state, headers, stream) => panic!("answered before the caller hung up"),
        () = reached(until) => {}
    }
}

async fn reached(until: impl Fn() -> bool) {
    let waited = tokio::time::timeout(Duration::from_secs(10), async {
        while !until() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    });
    waited.await.expect("the state the test waits for");
}

/// The one event of a paid call, as (input tokens, output tokens, marked as an estimate).
fn only_paid_event(cost: &CostWire, case: &str) -> (String, String, bool) {
    only_paid_event_of("vendor-flash", cost, case)
}

fn only_paid_event_of(provider: &str, cost: &CostWire, case: &str) -> (String, String, bool) {
    let events = cost.take();
    assert_eq!(events.len(), 1, "{case}: {events:?}");
    let event = &events[0];
    assert_eq!(event["provider"], provider, "{case}");
    assert_eq!(event["budget_scope"], "paid_only", "{case}");
    assert_eq!(
        event["reservation_id"], "00000000-0000-4000-8000-0000000000d1",
        "{case}"
    );
    (
        event["input_tokens"].clone(),
        event["output_tokens"].clone(),
        event["usage_extra"].contains("\"estimated\":1"),
    )
}

fn figures(input: &str, output: &str, estimated: bool) -> (String, String, bool) {
    (input.to_owned(), output.to_owned(), estimated)
}

/// A provider that answers in full and never says what it used is settled at the estimate, for a
/// stream and for a whole answer. On the shared budget both still book zero.
#[tokio::test]
async fn a_completed_paid_call_without_usage_is_settled_at_an_estimate() {
    let licences = two_licences().await;
    let mut fleet = Fleet::start().await;
    fleet.large = start_late_provider(Duration::ZERO, false).await;
    for settings in [vec![REQUIRED], vec![]] {
        for stream in [true, false] {
            let case = format!("settings={settings:?} stream={stream}");
            let cost = Arc::new(CostWire::default());
            let gate = Arc::new(RecordingGate::new());
            let state = fleet.state_with(licences, gate, cost.clone(), &settings);
            let response = call_large(&state, stream).await;
            assert_eq!(response.status(), StatusCode::OK, "{case}");
            let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
                .await
                .expect("body");
            if stream {
                assert!(bytes.ends_with(b"data: [DONE]\n\n"), "{case}");
            }
            assert!(
                state.stream_tasks().wait_idle(Duration::from_secs(5)).await,
                "{case}"
            );
            if settings.is_empty() {
                let events = cost.take();
                assert_eq!(events.len(), 1, "{case}");
                assert_eq!(events[0]["input_tokens"], "0", "{case}");
                assert_eq!(events[0]["output_tokens"], "0", "{case}");
                assert!(!events[0]["usage_extra"].contains("estimated"), "{case}");
            } else {
                assert_eq!(
                    only_paid_event(&cost, &case),
                    figures("10", "11", true),
                    "{case}"
                );
            }
        }
    }
}

/// A caller that hangs up on a paid answer leaves the provider working on it: one event carries
/// the provider's own usage, or the estimate when none comes. A shared call ends with its caller,
/// as before.
#[tokio::test]
async fn an_abandoned_paid_completion_is_booked_exactly_once() {
    let licences = two_licences().await;
    let soon = Duration::from_millis(300);
    for (name, delay, reports, options, expected) in [
        ("reports usage", soon, true, "", figures("7", "3", false)),
        ("reports none", soon, false, "", figures("10", "11", true)),
        (
            "never answers",
            Duration::from_secs(60),
            true,
            "    timeout: 0.5\n",
            figures("10", "0", true),
        ),
    ] {
        for settings in [vec![REQUIRED], vec![]] {
            let case = format!("{name} settings={settings:?}");
            let mut fleet = Fleet::start().await;
            fleet.large = start_late_provider(delay, reports).await;
            fleet.large_options = options;
            let cost = Arc::new(CostWire::default());
            let gate = Arc::new(RecordingGate::new());
            let state = fleet.state_with(licences, gate.clone(), cost.clone(), &settings);
            hang_up_when(&state, false, || !fleet.large.models().is_empty()).await;
            assert!(
                state.stream_tasks().wait_idle(Duration::from_secs(5)).await,
                "{case}"
            );
            assert_eq!(gate.calls().len(), 1, "{case}");
            assert_eq!(fleet.large.models().len(), 1, "{case}");
            if settings.is_empty() {
                assert!(cost.take().is_empty(), "{case}");
            } else {
                assert_eq!(only_paid_event(&cost, &case), expected, "{case}");
            }
        }
    }
}

/// A caller that hangs up while its paid call waits for a free slot is charged nothing: the
/// provider never got the request and never gets it afterwards.
#[tokio::test]
async fn a_paid_call_that_only_waited_for_a_slot_is_not_charged() {
    use futures_util::StreamExt;

    let licences = two_licences().await;
    for stream in [true, false] {
        let case = format!("stream={stream}");
        let mut fleet = Fleet::start().await;
        fleet.large = start_unending_provider(Duration::ZERO).await;
        fleet.large_options = "    max_concurrent: 1\n";
        fleet.slot_wait = Duration::from_secs(60);
        let cost = Arc::new(CostWire::default());
        let gate = Arc::new(RecordingGate::new());
        let state = fleet.state_with(licences, gate.clone(), cost.clone(), &[REQUIRED]);

        let mut busy = call_large(&state, true)
            .await
            .into_body()
            .into_data_stream();
        busy.next().await.expect("a frame").expect("bytes");
        let waiting = || {
            state.router().status_json()["providers"]
                .as_array()
                .expect("providers")
                .iter()
                .any(|provider| provider["name"] == "vendor-flash" && provider["waiters"] == 1)
        };
        hang_up_when(&state, stream, waiting).await;
        assert!(
            state.stream_tasks().wait_idle(Duration::from_secs(5)).await,
            "{case}"
        );
        assert_eq!(gate.paid_calls().len(), 2, "{case}");
        assert_eq!(
            only_paid_event(&cost, &case),
            figures("0", "0", false),
            "{case}"
        );

        // The slot frees up and nobody takes it for the caller that left.
        drop(busy);
        assert!(
            state.stream_tasks().wait_idle(Duration::from_secs(5)).await,
            "{case}"
        );
        assert_eq!(fleet.large.models().len(), 1, "{case}");
    }
}

/// How a provider fails a call it was sent.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fails {
    /// It never answers and the router's own timeout ends the call.
    TimesOut,
    /// It starts an answer and the connection breaks before the first chunk.
    Breaks,
    /// It answers 200 with something that is not an answer.
    AnswersNonsense,
    /// It answers with this error status.
    Status(u16),
    /// It answers with this error status and this body.
    Says(u16, &'static str),
    /// It answers a stream with these events and closes it.
    Streams(&'static str),
    /// Nothing listens: the call never went out.
    Unreachable,
}

async fn start_failing_provider(fails: Fails) -> Stub {
    use futures_util::stream;

    if fails == Fails::Unreachable {
        return Stub::dead();
    }
    let seen: Seen = Arc::default();
    let handler = move |State(seen): State<Seen>, Json(body): Json<Value>| async move {
        seen.lock()
            .expect("seen")
            .push(body["model"].as_str().unwrap_or_default().to_owned());
        let refusal = |status: u16| {
            let status = StatusCode::from_u16(status).expect("status");
            (status, Json(json!({"error": {"message": "no"}}))).into_response()
        };
        match fails {
            Fails::TimesOut => std::future::pending::<Response>().await,
            Fails::Breaks => Response::builder()
                .header("content-type", "text/event-stream")
                .body(Body::from_stream(stream::iter([Err::<String, _>(
                    std::io::Error::other("cut"),
                )])))
                .expect("response"),
            Fails::AnswersNonsense if body["stream"] == true => {
                ([("content-type", "text/event-stream")], "data: [DONE]\n\n").into_response()
            }
            Fails::AnswersNonsense => "not json".into_response(),
            Fails::Status(status) => refusal(status),
            Fails::Says(status, body) => (
                StatusCode::from_u16(status).expect("status"),
                [("content-type", "application/json")],
                body,
            )
                .into_response(),
            Fails::Streams(events) => {
                ([("content-type", "text/event-stream")], events).into_response()
            }
            Fails::Unreachable => unreachable!("not started"),
        }
    };
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .route("/v1/messages", post(handler))
        .with_state(Arc::clone(&seen));
    Stub {
        address: serve(app).await,
        seen,
    }
}

/// A paid call that fails before its first chunk is booked at the prompt estimate when the provider
/// had it and may charge for it, and at zero when the provider refused it or never got it. On the
/// shared budget every failure still books zero.
#[tokio::test]
async fn a_paid_failure_the_provider_may_charge_for_is_booked_at_an_estimate() {
    check_failures(&[
        (Fails::TimesOut, true),
        (Fails::Breaks, true),
        (Fails::AnswersNonsense, true),
        (Fails::Status(500), true),
        (Fails::Status(400), false),
        (Fails::Status(401), false),
        (Fails::Status(422), false),
        (Fails::Status(429), false),
        (Fails::Unreachable, false),
    ])
    .await;
}

macro_rules! charged_status {
    ($($name:ident: $status:literal,)*) => {$(
        #[tokio::test]
        async fn $name() {
            check_failures(&[(Fails::Status($status), true)]).await;
        }
    )*};
}

// One test for each status a gateway may send after the model worked.
charged_status! {
    a_paid_408_is_booked_at_an_estimate: 408,
    a_paid_502_is_booked_at_an_estimate: 502,
    a_paid_503_is_booked_at_an_estimate: 503,
    a_paid_504_is_booked_at_an_estimate: 504,
    a_paid_524_is_booked_at_an_estimate: 524,
}

/// Anthropic sends this type with status 529, and says that it can come with a 503
/// (<https://platform.claude.com/docs/en/api/errors>).
const ANTHROPIC_OVERLOADED: &str =
    r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#;
/// OpenAI sends this type and code with status 503
/// (<https://developers.openai.com/api/docs/guides/error-codes>).
const OPENAI_OVERLOADED: &str = r#"{"error":{"message":"busy","type":"service_unavailable_error","code":"server_is_overloaded"}}"#;
/// The words alone are no signal: a gateway can say them after the model worked.
const SAYS_SO_IN_WORDS: &str =
    r#"{"error":{"message":"overloaded_error: server_is_overloaded","type":"server_error"}}"#;

/// A provider that says in its protocol that it is overloaded is not paid, so nothing is booked.
/// The same status without that signal stays at the estimate.
#[tokio::test]
async fn a_paid_call_to_an_overloaded_provider_is_booked_at_zero() {
    check_failures(&[
        (Fails::Status(529), false),
        (Fails::Says(503, OPENAI_OVERLOADED), false),
        (Fails::Says(503, ANTHROPIC_OVERLOADED), false),
        (Fails::Says(503, SAYS_SO_IN_WORDS), true),
        (Fails::Says(502, "<html>overloaded</html>"), true),
    ])
    .await;
}

/// The ledger row of a paid call names the overload. In a stream that holds until the first
/// output; from then on what is known is booked. The row of a shared call stays as it was.
#[tokio::test]
async fn the_ledger_row_of_a_paid_call_shows_that_its_provider_was_overloaded() {
    const AT_ONCE: &str = concat!(
        r#"data: {"error":{"message":"busy","code":"server_is_overloaded"}}"#,
        "\n\n"
    );
    const AFTER_THE_ROLE: &str = concat!(
        r#"data: {"id":"s","choices":[{"index":0,"delta":{"role":"assistant","content":""}}]}"#,
        "\n\n",
        r#"data: {"error":{"message":"busy","code":"server_is_overloaded"}}"#,
        "\n\n"
    );
    const AFTER_OUTPUT: &str = concat!(
        r#"data: {"id":"s","choices":[{"index":0,"delta":{"role":"assistant","content":"12345678"}}]}"#,
        "\n\n",
        r#"data: {"error":{"message":"busy","code":"server_is_overloaded"}}"#,
        "\n\n"
    );
    const NO_SIGNAL: &str = concat!(
        r#"data: {"id":"s","choices":[{"index":0,"delta":{"role":"assistant","content":""}}]}"#,
        "\n\n",
        r#"data: {"error":{"message":"overloaded","code":503}}"#,
        "\n\n"
    );

    let db = migrated().await;
    let licences = two_licences().await;
    let none = figures("0", "0", false);
    let prompt = figures("10", "0", true);
    let begun = figures("10", "2", true);
    for (fails, stream, booked, status) in [
        (Fails::Status(529), false, &none, "529"),
        (Fails::Status(529), true, &none, "529"),
        (Fails::Status(503), false, &prompt, "503"),
        (Fails::Streams(AT_ONCE), true, &none, "529"),
        (Fails::Streams(AFTER_THE_ROLE), true, &none, "529"),
        (Fails::Streams(AFTER_OUTPUT), true, &begun, "error"),
        (Fails::Streams(NO_SIGNAL), true, &prompt, "error"),
    ] {
        for settings in [vec![REQUIRED], vec![]] {
            let case = format!("{fails:?} stream={stream} settings={settings:?}");
            sqlx::query("DELETE FROM inference_call")
                .execute(&db.pool)
                .await
                .expect("an empty ledger");
            let mut fleet = Fleet::start().await;
            fleet.large = start_failing_provider(fails).await;
            fleet.pool = Some(db.pool.clone());
            let cost = Arc::new(CostWire::default());
            let gate = Arc::new(RecordingGate::new());
            let state = fleet.state_with(licences, gate, cost.clone(), &settings);
            let response = call_large(&state, stream).await;
            let _ = axum::body::to_bytes(response.into_body(), 1 << 20).await;
            assert!(
                state.stream_tasks().wait_idle(Duration::from_secs(5)).await,
                "{case}"
            );
            let rows: Vec<Value> = sqlx::query_scalar("SELECT to_jsonb(t) FROM inference_call t")
                .fetch_all(&db.pool)
                .await
                .expect("rows");
            assert_eq!(rows.len(), 1, "{case}");
            if settings.is_empty() {
                assert_ne!(rows[0]["status"], "529", "{case}");
                let events = cost.take();
                assert_eq!(events.len(), 1, "{case}");
                assert_eq!(events[0]["input_tokens"], "0", "{case}");
                assert_eq!(events[0]["output_tokens"], "0", "{case}");
            } else {
                assert_eq!(&only_paid_event(&cost, &case), booked, "{case}");
                assert_eq!(rows[0]["status"], status, "{case}");
            }
        }
    }
}

/// Make a paid and a shared call, streamed and not, to a provider that fails each of these ways.
async fn check_failures(failures: &[(Fails, bool)]) {
    let licences = two_licences().await;
    for &(fails, charged) in failures {
        for settings in [vec![REQUIRED], vec![]] {
            for stream in [true, false] {
                let case = format!("{fails:?} settings={settings:?} stream={stream}");
                let mut fleet = Fleet::start().await;
                fleet.large = start_failing_provider(fails).await;
                fleet.large_options = "    timeout: 0.3\n";
                let cost = Arc::new(CostWire::default());
                let gate = Arc::new(RecordingGate::new());
                let state = fleet.state_with(licences, gate, cost.clone(), &settings);
                let response = call_large(&state, stream).await;
                assert!(!response.status().is_success(), "{case}");
                assert!(
                    state.stream_tasks().wait_idle(Duration::from_secs(5)).await,
                    "{case}"
                );
                if settings.is_empty() {
                    let events = cost.take();
                    assert_eq!(events.len(), 1, "{case}");
                    assert_eq!(events[0]["input_tokens"], "0", "{case}");
                    assert_eq!(events[0]["output_tokens"], "0", "{case}");
                    assert!(!events[0]["usage_extra"].contains("estimated"), "{case}");
                } else if charged {
                    assert_eq!(
                        only_paid_event(&cost, &case),
                        figures("10", "0", true),
                        "{case}"
                    );
                } else {
                    assert_eq!(
                        only_paid_event(&cost, &case),
                        figures("0", "0", false),
                        "{case}"
                    );
                }
            }
        }
    }
}

/// A provider that answers after `delay` with a blank message it reports usage for.
async fn start_blank_provider(delay: Duration) -> Stub {
    let seen: Seen = Arc::default();
    let handler = move |State(seen): State<Seen>, Json(body): Json<Value>| async move {
        let model = body["model"].as_str().unwrap_or_default().to_owned();
        seen.lock().expect("seen").push(model.clone());
        tokio::time::sleep(delay).await;
        Json(json!({
            "id": "c",
            "model": model,
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": ""},
                "finish_reason": "stop"
            }],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
        }))
    };
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(Arc::clone(&seen));
    Stub {
        address: serve(app).await,
        seen,
    }
}

/// A blank paid answer is asked for once more, but not for a caller that left: the provider is
/// dialled once and its own figures are booked, also when the caller pinned it.
#[tokio::test]
async fn a_caller_that_left_gets_no_second_paid_call() {
    let licences = two_licences().await;
    for pin in [None, Some("vendor-flash")] {
        let mut headers = caller(TOKEN_A);
        headers.extend(pin.map(|provider| ("x-provider", provider.to_owned())));
        for stays in [false, true] {
            let case = format!("pin={pin:?} stays={stays}");
            let mut fleet = Fleet::start().await;
            fleet.large = start_blank_provider(Duration::from_millis(200)).await;
            let cost = Arc::new(CostWire::default());
            let gate = Arc::new(RecordingGate::new());
            let state = fleet.state_with(licences, gate, cost.clone(), &[REQUIRED]);
            if stays {
                let response = call_large_as(&state, &headers, false).await;
                assert!(!response.status().is_success(), "{case}");
            } else {
                hang_up_as(&state, &headers, false, || !fleet.large.models().is_empty()).await;
            }
            assert!(
                state.stream_tasks().wait_idle(Duration::from_secs(5)).await,
                "{case}"
            );
            let calls = if stays { 2 } else { 1 };
            assert_eq!(fleet.large.models().len(), calls, "{case}");
            let events = cost.take();
            assert_eq!(events.len(), calls, "{case}: {events:?}");
            for event in &events {
                assert_eq!(event["input_tokens"], "7", "{case}");
                assert_eq!(event["output_tokens"], "3", "{case}");
                assert!(!event["usage_extra"].contains("estimated"), "{case}");
            }
        }
    }
}

/// The value of one counter series in the scrape.
async fn counted(series: &str) -> f64 {
    let response = conveyor_inference_router::metrics::metrics().await;
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 24)
        .await
        .expect("metrics");
    String::from_utf8_lossy(&bytes)
        .lines()
        .filter_map(|line| line.strip_prefix(series))
        .filter_map(|value| value.trim().parse::<f64>().ok())
        .sum()
}

/// A licence has only so many paid calls open on a replica, whether their callers wait or left.
/// Of more that arrive at the same moment exactly the free places are let in; the rest is refused
/// before billing or a provider hears of it, in either protocol, and is told when to come back.
/// Another licence and the local models notice nothing, and every call that was let in is booked
/// at its provider's own figures.
#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn a_licence_gets_no_more_paid_calls_at_once_than_its_limit() {
    const OTHER_TENANT: &str = "00000000-0000-4000-8000-0000000000a2";
    const TOO_MANY: usize = 24;
    let payload = |tenant, licence| {
        licence_payload(
            tenant,
            licence,
            &[LARGE_ENTITLEMENT],
            json!([paid_addon(5000, 1000, true)]),
        )
    };
    // Building it installs the recorder.
    let _ = conveyor_inference_router::metrics::router();
    let licences = start_licences(vec![
        (TOKEN_A.to_owned(), payload(TENANT, LICENSE_A)),
        (TOKEN_B.to_owned(), payload(OTHER_TENANT, LICENSE_B)),
    ])
    .await;
    let mut fleet = Fleet::start().await;
    fleet.large = start_late_provider(Duration::from_secs(6), true).await;
    let cost = Arc::new(CostWire::default());
    let gate = Arc::new(RecordingGate::new());
    let state = fleet.state_with(licences, gate.clone(), cost.clone(), &[REQUIRED]);
    let by_limit = "inference_router_requests_unrouted_total{reason=\"paid_limit\"}";
    let counted_before = counted(by_limit).await;

    let together = Arc::new(tokio::sync::Barrier::new(CALLS_PER_LICENCE + TOO_MANY));
    let (answer, mut answers) = tokio::sync::mpsc::unbounded_channel();
    let calls: Vec<_> = (0..CALLS_PER_LICENCE + TOO_MANY)
        .map(|_| {
            let (state, together, answer) = (state.clone(), together.clone(), answer.clone());
            tokio::spawn(async move {
                together.wait().await;
                let response = call_large(&state, false).await;
                let _ = answer.send((response.status(), response.headers().clone()));
            })
        })
        .collect();
    for _ in 0..TOO_MANY {
        let (status, headers) = answers.recv().await.expect("an answer");
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(headers[CLASSIFICATION_HEADER], "too_many_paid_calls");
        assert_eq!(headers["retry-after"], "60");
    }
    reached(|| fleet.large.models().len() == CALLS_PER_LICENCE).await;
    assert_eq!(gate.paid_calls().len(), CALLS_PER_LICENCE);
    assert_eq!(state.paid_calls().open_calls(LICENSE_A), CALLS_PER_LICENCE);

    // Every caller leaves. The calls go on, so the places stay taken.
    for call in calls {
        call.abort();
        let _ = call.await;
    }
    assert!(answers.try_recv().is_err());
    for stream in [false, true] {
        let refused = call_large(&state, stream).await;
        assert_eq!(refused.status(), StatusCode::TOO_MANY_REQUESTS);
        let refused = conveyor_inference_router::router::router(state.clone())
            .oneshot(
                Request::post("/v1/messages")
                    .header("content-type", "application/json")
                    .header("x-api-key", TOKEN_A)
                    .body(Body::from(
                        json!({
                            "model": "large",
                            "max_tokens": 8,
                            "messages": [{"role": "user", "content": "hi"}],
                            "stream": stream
                        })
                        .to_string(),
                    ))
                    .expect("request"),
            )
            .await
            .expect("router answers");
        assert_eq!(refused.status(), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(
            refused.headers()[CLASSIFICATION_HEADER],
            "too_many_paid_calls"
        );
        assert_eq!(refused.headers()["retry-after"], "60");
        let bytes = axum::body::to_bytes(refused.into_body(), 1 << 20)
            .await
            .expect("body");
        let body: Value = serde_json::from_slice(&bytes).expect("json");
        assert_eq!(body["type"], "error");
        assert_eq!(body["error"]["type"], "rate_limit_error");
        let message = body["error"]["message"].as_str().expect("message");
        assert!(
            message.contains(&format!("{CALLS_PER_LICENCE} paid calls open")),
            "{message}"
        );
    }
    assert_eq!(gate.paid_calls().len(), CALLS_PER_LICENCE);
    let refused = counted(by_limit).await - counted_before;
    assert!((refused - (TOO_MANY + 4) as f64).abs() < 0.5, "{refused}");

    let local = ask(&state, TOKEN_A, "medium").await;
    assert_eq!(local.status, StatusCode::OK, "{}", local.text);
    assert_eq!(gate.shared_calls().len(), 1);
    let events = cost.take();
    assert_eq!(events.len(), 1);
    assert!(!events[0].contains_key("budget_scope"));

    hang_up_as(&state, &caller(TOKEN_B), false, || {
        fleet.large.models().len() == CALLS_PER_LICENCE + 1
    })
    .await;
    let tasks = state.stream_tasks();
    assert!(tasks.wait_idle(Duration::from_secs(20)).await);
    let events = cost.take();
    for event in &events {
        assert_eq!(event["input_tokens"], "7");
        assert_eq!(event["output_tokens"], "3");
        assert!(!event["usage_extra"].contains("estimated"));
        assert_eq!(event["budget_scope"], "paid_only");
    }
    for (tenant, licence, calls) in [
        (TENANT, LICENSE_A, CALLS_PER_LICENCE),
        (OTHER_TENANT, LICENSE_B, 1),
    ] {
        let own = events
            .iter()
            .filter(|event| event["license_id"] == licence && event["tenant_id"] == tenant);
        assert_eq!(own.count(), calls, "{licence}");
    }

    // The calls ended, so the licence may make paid calls again.
    let served = call_large(&state, false).await;
    assert_eq!(served.status(), StatusCode::OK);
}

/// A paid call gives its place back however it ends: refused by billing, failed, answered, or left
/// by its caller before, during or after the reserve.
#[tokio::test]
async fn a_paid_call_gives_its_place_back_however_it_ends() {
    use futures_util::StreamExt;

    let licences = two_licences().await;
    let settings = [REQUIRED];
    for stream in [false, true] {
        for ends in ["refused", "failed", "answered", "left", "left mid-answer"] {
            if ends == "left mid-answer" && !stream {
                continue;
            }
            let case = format!("{ends} stream={stream}");
            let mut fleet = Fleet::start().await;
            fleet.large = match ends {
                "failed" => start_failing_provider(Fails::Status(500)).await,
                "left" => start_late_provider(Duration::from_millis(300), true).await,
                "left mid-answer" => start_unending_provider(Duration::ZERO).await,
                _ => start_late_provider(Duration::from_millis(50), true).await,
            };
            let gate = Arc::new(match ends {
                "refused" => RecordingGate::exhausted(LICENSE_A),
                _ => RecordingGate::new(),
            });
            let state = fleet.state_with(licences, gate, Arc::new(CostWire::default()), &settings);
            let open = || state.paid_calls().open_calls(LICENSE_A);
            match ends {
                "left" => {
                    hang_up_when(&state, stream, || {
                        let dialled = !fleet.large.models().is_empty();
                        assert!(!dialled || open() == 1, "{case}");
                        dialled
                    })
                    .await;
                }
                "left mid-answer" => {
                    let response = call_large(&state, stream).await;
                    let mut frames = response.into_body().into_data_stream();
                    frames.next().await.expect("a frame").expect("bytes");
                    assert_eq!(open(), 1, "{case}");
                }
                _ => {
                    let response = call_large(&state, stream).await;
                    let answered = response.status() == StatusCode::OK;
                    assert_eq!(answered, ends == "answered", "{case}");
                    let _ = axum::body::to_bytes(response.into_body(), 1 << 20).await;
                }
            }
            assert!(
                state.stream_tasks().wait_idle(Duration::from_secs(5)).await,
                "{case}"
            );
            reached(|| open() == 0).await;
        }
    }
}

/// A reserve that no attempt ever uses is given back by one event of 0 tokens that names it: when
/// the route is refused after the reserve, and when the caller leaves or the router stops while
/// billing is still asked. Billing held nothing for a call it refused, so that one sends none.
#[tokio::test]
async fn a_paid_reserve_without_an_attempt_is_given_back_once() {
    let licences = two_licences().await;
    for stream in [false, true] {
        for ends in [
            "unknown provider",
            "caller leaves",
            "router stops",
            "over budget",
        ] {
            let case = format!("{ends} stream={stream}");
            let fleet = Fleet::start().await;
            let cost = Arc::new(CostWire::default());
            let slow = Arc::new(SlowGate::after(Duration::from_millis(300)));
            let gate: Arc<dyn BudgetGate> = match ends {
                "over budget" => Arc::new(RecordingGate::exhausted(LICENSE_A)),
                _ => slow.clone(),
            };
            let state = fleet.state_with(licences, gate, cost.clone(), &[REQUIRED]);
            let mut headers = caller(TOKEN_A);
            if ends == "unknown provider" {
                headers.push(("x-provider", "ghost".to_owned()));
            }
            if ends == "caller leaves" {
                hang_up_when(&state, stream, || slow.asked()).await;
            } else {
                let call = ask_ten_tokens(&state, &headers, stream);
                let stop = async {
                    if ends == "router stops" {
                        reached(|| slow.asked()).await;
                        state.paid_calls().close();
                    }
                };
                let (answer, ()) = futures_util::future::join(call, stop).await;
                let status = match ends {
                    "unknown provider" => StatusCode::BAD_REQUEST,
                    "router stops" => StatusCode::SERVICE_UNAVAILABLE,
                    _ => StatusCode::TOO_MANY_REQUESTS,
                };
                assert_eq!(answer.status, status, "{case}: {}", answer.text);
            }
            reached(|| state.paid_calls().open_calls(LICENSE_A) == 0).await;
            assert!(
                state.stream_tasks().wait_idle(Duration::from_secs(5)).await,
                "{case}"
            );
            assert!(fleet.large.models().is_empty(), "{case}");
            let events = cost.take();
            if ends == "over budget" {
                assert!(events.is_empty(), "{case}: {events:?}");
                continue;
            }
            assert_eq!(events.len(), 1, "{case}: {events:?}");
            let event = &events[0];
            assert_eq!(
                event["reservation_id"], "00000000-0000-4000-8000-0000000000d1",
                "{case}"
            );
            assert_eq!(event["budget_scope"], "paid_only", "{case}");
            assert_eq!(event["license_id"], LICENSE_A, "{case}");
            assert_eq!(event["tenant_id"], TENANT, "{case}");
            assert_eq!(event["input_tokens"], "0", "{case}");
            assert_eq!(event["output_tokens"], "0", "{case}");
            assert_eq!(event["cost_usd"], "0.00000000", "{case}");
            // A call that the router stopped has a ledger row, so it stays a request.
            let extra: Value = serde_json::from_str(&event["usage_extra"]).expect("json");
            let marker = if ends == "router stops" {
                Value::Null
            } else {
                json!(1)
            };
            assert_eq!(extra["hold_release"], marker, "{case}");
        }
    }
}

/// No provider attempt outlives its paid call, whatever the provider's own timeout is. The caller
/// that still waits is told so, and what was generated until then is booked.
#[tokio::test]
async fn a_paid_call_that_takes_too_long_ends_with_a_clear_error() {
    let licences = two_licences().await;
    for (stream, delay, grace, output) in [
        (false, Duration::from_secs(60), "0", "0"),
        (true, Duration::from_secs(60), "0", "0"),
        (true, Duration::from_secs(60), "100", "0"),
        (true, Duration::ZERO, "0", "11"),
    ] {
        let case = format!("stream={stream} delay={delay:?} grace={grace}");
        let mut fleet = Fleet::start().await;
        fleet.large = start_unending_provider(delay).await;
        let settings = [
            REQUIRED,
            ("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "0.05"),
            ("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS", grace),
        ];
        let cost = Arc::new(CostWire::default());
        let gate = Arc::new(RecordingGate::new());
        let state = fleet
            .state_with(licences, gate, cost.clone(), &settings)
            .with_paid_calls(PaidCalls::with_limits(Duration::from_secs(1), LONG));
        let answer = tokio::time::timeout(
            Duration::from_secs(10),
            ask_ten_tokens(&state, &caller(TOKEN_A), stream),
        )
        .await
        .unwrap_or_else(|_| panic!("the call outlived its limit: {case}"));
        assert!(
            answer
                .text
                .contains("took longer than the router allows one to take"),
            "{case}: {}",
            answer.text
        );
        if answer.status == StatusCode::OK {
            assert!(
                output != "0" || grace != "0",
                "{case}: the head was not due"
            );
            assert!(!answer.text.contains("[DONE]") || output == "0", "{case}");
        } else {
            assert_eq!(answer.status, StatusCode::GATEWAY_TIMEOUT, "{case}");
            assert_eq!(
                answer.classification.as_deref(),
                Some("paid_call_out_of_time"),
                "{case}"
            );
        }
        assert!(
            state.stream_tasks().wait_idle(Duration::from_secs(5)).await,
            "{case}"
        );
        assert_eq!(
            only_paid_event(&cost, &case),
            figures("10", output, true),
            "{case}"
        );
    }
}

async fn ask_ten_tokens(
    state: &AppState,
    headers: &[(&'static str, String)],
    stream: bool,
) -> Answer {
    send(
        state,
        Method::POST,
        "/api/chat/completions",
        headers,
        Some(large_body(stream)),
    )
    .await
}

/// Billing counts a hold from its reserve, and so does the life of an abandoned call: a slow
/// reserve shortens it.
#[tokio::test]
async fn an_abandoned_call_lives_from_its_reserve() {
    let licences = two_licences().await;
    let mut fleet = Fleet::start().await;
    fleet.large = start_late_provider(Duration::from_secs(60), true).await;
    let cost = Arc::new(CostWire::default());
    let state = fleet
        .state_with(
            licences,
            Arc::new(SlowGate::after(Duration::from_millis(1500))),
            cost.clone(),
            &[REQUIRED],
        )
        .with_paid_calls(PaidCalls::with_limits(Duration::from_millis(2500), LONG));
    let asked = std::time::Instant::now();
    hang_up_when(&state, false, || !fleet.large.models().is_empty()).await;
    assert!(
        state
            .stream_tasks()
            .wait_idle(Duration::from_secs(10))
            .await
    );
    let lived = asked.elapsed();
    assert!(
        (Duration::from_millis(2500)..Duration::from_millis(3700)).contains(&lived),
        "{lived:?}"
    );
    assert_eq!(
        only_paid_event(&cost, "cut by its lifetime"),
        figures("10", "0", true)
    );
}

/// A caller that stops reading holds its stream open without ever asking for more. The stop books
/// it all the same, once, and not only after the caller is gone.
#[tokio::test]
async fn a_paid_stream_nobody_reads_is_booked_when_the_router_stops() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::io::AsyncWriteExt;

    use futures_util::{StreamExt, stream};

    let sent = Arc::new(AtomicUsize::new(0));
    let handler = move |State(sent): State<Arc<AtomicUsize>>, Json(body): Json<Value>| async move {
        let frame = json!({"id": "s", "model": body["model"], "choices": [{
            "index": 0, "delta": {"content": "c".repeat(32_768)}}]});
        let frames = stream::repeat(format!("data: {frame}\n\n")).map(move |frame| {
            sent.fetch_add(1, Ordering::SeqCst);
            Ok::<_, std::io::Error>(frame)
        });
        Response::builder()
            .header("content-type", "text/event-stream")
            .body(Body::from_stream(frames))
            .expect("response")
    };
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(Arc::clone(&sent));
    let licences = two_licences().await;
    let mut fleet = Fleet::start().await;
    fleet.large = Stub {
        address: serve(app).await,
        seen: Seen::default(),
    };
    let cost = Arc::new(CostWire::default());
    let gate = Arc::new(RecordingGate::new());
    let state = fleet.state_with(licences, gate, cost.clone(), &[REQUIRED]);
    let (url, stop, served) = start_router(&state, Duration::from_millis(100)).await;

    let address = url
        .trim_start_matches("http://")
        .split('/')
        .next()
        .expect("address")
        .to_owned();
    let mut socket = tokio::net::TcpStream::connect(&address)
        .await
        .expect("connect");
    let body = large_body(true).to_string();
    let request = format!(
        "POST /api/chat/completions HTTP/1.1\r\nhost: {address}\r\n\
         authorization: Bearer {TOKEN_A}\r\ncontent-type: application/json\r\n\
         content-length: {}\r\n\r\n{body}",
        body.len()
    );
    socket
        .write_all(request.as_bytes())
        .await
        .expect("send the call");
    // Every buffer on the way is full once the provider cannot send any more.
    let mut before = 0;
    loop {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let now = sent.load(Ordering::SeqCst);
        if now > 0 && now == before {
            break;
        }
        before = now;
    }
    assert!(cost.0.lock().expect("events").is_empty());

    stop.send(()).expect("the router runs");
    reached(|| !cost.0.lock().expect("events").is_empty()).await;
    drop(socket);
    served.await.expect("join").expect("served");
    assert!(state.stream_tasks().wait_idle(Duration::from_secs(5)).await);
    let (input, output, estimated) = only_paid_event(&cost, "nobody reads");
    assert_eq!((input.as_str(), estimated), ("10", true));
    assert!(output.parse::<i64>().expect("tokens") >= 8192, "{output}");
}

async fn migrated() -> common::TestDb {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    db
}

/// How often the metrics count an attempt at `provider` that ended as `aborted`.
async fn aborted_attempts(provider: &str) -> f64 {
    let response = conveyor_inference_router::metrics::metrics().await;
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 24)
        .await
        .expect("metrics");
    String::from_utf8_lossy(&bytes)
        .lines()
        .filter(|line| line.starts_with("inference_router_provider_attempts_total{"))
        .filter(|line| line.contains(&format!("provider=\"{provider}\"")))
        .filter(|line| line.contains("outcome=\"aborted\""))
        .filter_map(|line| line.rsplit(' ').next()?.parse::<f64>().ok())
        .sum()
}

/// A paid call that ends before its answer leaves what every other call leaves: one ledger row and
/// one counted attempt. The row says why the call ended.
#[tokio::test]
async fn a_stopped_paid_call_has_a_ledger_row_and_a_counted_attempt() {
    // Building it installs the recorder.
    let _ = conveyor_inference_router::metrics::router();
    let licences = two_licences().await;
    let headers = caller(TOKEN_A);
    for stream in [false, true] {
        for router_stops in [false, true] {
            let case = format!("stream={stream} router_stops={router_stops}");
            let db = migrated().await;
            let mut fleet = Fleet::start().await;
            fleet.commercial = Some(start_late_provider(Duration::from_secs(60), true).await);
            fleet.pool = Some(db.pool.clone());
            let cost = Arc::new(CostWire::default());
            let gate = Arc::new(RecordingGate::new());
            let state = fleet
                .state_with(licences, gate, cost.clone(), &[REQUIRED])
                .with_paid_calls(PaidCalls::with_limits(LONG, Duration::from_secs(1)));
            let before = aborted_attempts("vendor-solo").await;
            let dialled = reached(|| !fleet.commercial.as_ref().expect("stub").models().is_empty());
            let call = call_model(&state, &headers, "solo-name", stream);
            if router_stops {
                let stop = async {
                    dialled.await;
                    state.paid_calls().close();
                };
                let (response, ()) = futures_util::future::join(call, stop).await;
                assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE, "{case}");
            } else {
                tokio::select! {
                    _ = call => panic!("answered: {case}"),
                    () = dialled => {}
                }
            }
            assert!(
                state.stream_tasks().wait_idle(Duration::from_secs(5)).await,
                "{case}"
            );
            assert_eq!(cost.take().len(), 1, "{case}");
            let rows: Vec<Value> = sqlx::query_scalar("SELECT to_jsonb(t) FROM inference_call t")
                .fetch_all(&db.pool)
                .await
                .expect("rows");
            assert_eq!(rows.len(), 1, "{case}");
            // Nobody reads a stream whose caller left, so it ends then. A whole answer is waited
            // for until the call's time is up.
            let status = match (router_stops, stream) {
                (true, _) => "503",
                (false, true) => "499",
                (false, false) => "504",
            };
            assert_eq!(rows[0]["status"], status, "{case}");
            assert_eq!(rows[0]["tenant_id"], TENANT, "{case}");
            assert_eq!(rows[0]["licence_id"], LICENSE_A, "{case}");
            assert_eq!(rows[0]["requested_model"], "solo-name", "{case}");
            assert_eq!(rows[0]["streamed"], stream, "{case}");
            let after = aborted_attempts("vendor-solo").await;
            assert!((after - before - 1.0).abs() < f64::EPSILON, "{case}");
        }
    }
}

/// A tenant policy with two hops on one provider: each attempt is booked under its own hop, no hop
/// follows once the caller left, and nothing of it reaches another budget. The hops share the time
/// of the call: one that is still working when it is up ends, and the caller is told.
#[tokio::test]
async fn a_policy_failover_books_each_paid_hop_as_its_own() {
    /// Refuses the first model with a 500 and never answers for the second.
    async fn handler(State(seen): State<Seen>, Json(body): Json<Value>) -> Response {
        let model = body["model"].as_str().unwrap_or_default().to_owned();
        seen.lock().expect("seen").push(model.clone());
        match model.as_str() {
            "first-model" => (StatusCode::INTERNAL_SERVER_ERROR, "no").into_response(),
            "late-model" => {
                tokio::time::sleep(Duration::from_millis(300)).await;
                (StatusCode::INTERNAL_SERVER_ERROR, "no").into_response()
            }
            _ => std::future::pending().await,
        }
    }
    let db = migrated().await;
    let seen = Seen::default();
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(Arc::clone(&seen));
    let mut fleet = Fleet::start().await;
    fleet.large = Stub {
        address: serve(app).await,
        seen: Arc::clone(&seen),
    };
    fleet.pool = Some(db.pool.clone());
    fleet.min_hop = Duration::from_millis(10);
    let tenants = [
        (
            "00000000-0000-4000-8000-0000000000a3",
            "first-model",
            TOKEN_A,
        ),
        (
            "00000000-0000-4000-8000-0000000000a4",
            "late-model",
            TOKEN_B,
        ),
    ];
    let mut routes = Vec::new();
    for (tenant, first, token) in tenants {
        let hop = |model: &str| json!({"target": {"kind": "platform", "provider": "vendor-flash"}, "model": model});
        let doc = json!({
            "schema": 1,
            "setup": "local",
            "tiers": {"large": [hop(first), hop("second-model")]},
        });
        sqlx::query(
            "INSERT INTO tenant_inference_policy_version
                (tenant_id, version, doc, doc_sha256, actor_kind, actor_ref_hash)
             VALUES ($1::uuid, 1, $2, 'test', 'test', 'test')",
        )
        .bind(tenant)
        .bind(doc)
        .execute(&db.pool)
        .await
        .expect("the version row");
        sqlx::query(
            "INSERT INTO tenant_inference_policy (tenant_id, active_version) VALUES ($1::uuid, 1)",
        )
        .bind(tenant)
        .execute(&db.pool)
        .await
        .expect("the active row");
        routes.push((
            token.to_owned(),
            licence_payload(
                tenant,
                LICENSE_A,
                &[LARGE_ENTITLEMENT],
                json!([paid_addon(5000, 1000, true)]),
            ),
        ));
    }
    let licences = start_licences(routes).await;
    let settings = [REQUIRED, ("INFERENCE_ROUTER_POLICY_MODE", "on")];
    let hops = |events: &[HashMap<&'static str, String>]| -> Vec<(i64, String, String, bool)> {
        events
            .iter()
            .map(|event| {
                let extra: Value = serde_json::from_str(&event["usage_extra"]).expect("json");
                assert_eq!(event["budget_scope"], "paid_only");
                (
                    extra["hop_index"].as_i64().expect("hop"),
                    extra["hop_reason"].as_str().expect("reason").to_owned(),
                    event["input_tokens"].clone(),
                    extra["estimated"] == 1,
                )
            })
            .collect()
    };
    // One estimate per call: the first hop that may charge books it, and the failover hops of the
    // same call book nothing more.
    let booked = |index: i64, reason: &str, tokens: &str, estimated: bool| {
        (index, reason.to_owned(), tokens.to_owned(), estimated)
    };

    for stream in [false, true] {
        // The caller leaves while the second hop works: both hops had the call.
        seen.lock().expect("seen").clear();
        let cost = Arc::new(CostWire::default());
        let state = fleet
            .state_with(
                licences,
                Arc::new(RecordingGate::new()),
                cost.clone(),
                &settings,
            )
            .with_paid_calls(PaidCalls::with_limits(LONG, Duration::from_secs(1)));
        hang_up_as(&state, &caller(TOKEN_A), stream, || {
            seen.lock().expect("seen").len() == 2
        })
        .await;
        assert!(state.stream_tasks().wait_idle(Duration::from_secs(5)).await);
        assert_eq!(
            hops(&cost.take()),
            [
                booked(0, "first", "10", true),
                booked(1, "failover_error", "0", false)
            ],
            "stream={stream}"
        );

        // The caller leaves during the first hop: the second is never asked.
        seen.lock().expect("seen").clear();
        hang_up_as(&state, &caller(TOKEN_B), stream, || {
            seen.lock().expect("seen").len() == 1
        })
        .await;
        assert!(state.stream_tasks().wait_idle(Duration::from_secs(5)).await);
        tokio::time::sleep(Duration::from_millis(400)).await;
        assert_eq!(seen.lock().expect("seen").as_slice(), ["late-model"]);
        assert_eq!(
            hops(&cost.take()),
            [booked(0, "first", "10", true)],
            "stream={stream}"
        );

        // The caller waits: the second hop gets what the first left of the time.
        seen.lock().expect("seen").clear();
        let state = fleet
            .state_with(
                licences,
                Arc::new(RecordingGate::new()),
                cost.clone(),
                &settings,
            )
            .with_paid_calls(PaidCalls::with_limits(Duration::from_secs(1), LONG));
        let asked = std::time::Instant::now();
        let answer = tokio::time::timeout(
            Duration::from_secs(10),
            ask_ten_tokens(&state, &caller(TOKEN_B), stream),
        )
        .await
        .expect("the hops end with the call");
        assert!(asked.elapsed() < Duration::from_secs(3));
        assert_eq!(
            answer.status,
            StatusCode::GATEWAY_TIMEOUT,
            "{}",
            answer.text
        );
        assert_eq!(
            answer.classification.as_deref(),
            Some("paid_call_out_of_time")
        );
        assert_eq!(
            seen.lock().expect("seen").as_slice(),
            ["late-model", "second-model"]
        );
        assert!(state.stream_tasks().wait_idle(Duration::from_secs(5)).await);
        assert_eq!(
            hops(&cost.take()),
            [
                booked(0, "first", "10", true),
                booked(1, "failover_error", "0", false)
            ],
            "stream={stream}"
        );
    }
}

/// A paid call that fails over books one estimate for the whole call: the first attempt that may
/// charge books the prompt estimate and every later attempt of the same call books nothing more,
/// while a served attempt books what it actually used. Each call keeps its own estimate, and an
/// overloaded attempt never books one.
#[tokio::test]
async fn a_paid_call_that_fails_over_books_one_estimate_for_the_call() {
    async fn handler(State(seen): State<Seen>, Json(body): Json<Value>) -> Response {
        let model = body["model"].as_str().unwrap_or_default().to_owned();
        seen.lock().expect("seen").push(model.clone());
        match model.as_str() {
            "fail-model" => (StatusCode::INTERNAL_SERVER_ERROR, "no").into_response(),
            "overload-model" => (StatusCode::from_u16(529).expect("529"), "no").into_response(),
            "serve-model" => Json(json!({
                "id": "c",
                "model": model,
                "choices": [{
                    "index": 0,
                    "message": {"role": "assistant", "content": "ok"},
                    "finish_reason": "stop"
                }],
                "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
            }))
            .into_response(),
            _ => std::future::pending().await,
        }
    }
    let db = migrated().await;
    let seen = Seen::default();
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(Arc::clone(&seen));
    let mut fleet = Fleet::start().await;
    fleet.large = Stub {
        address: serve(app).await,
        seen: Arc::clone(&seen),
    };
    fleet.pool = Some(db.pool.clone());
    fleet.min_hop = Duration::from_millis(10);

    // (models, expected row status, expected events as (input, output, estimated)).
    let cases: &[(&[&str], &str, &[(&str, &str, bool)])] = &[
        (
            &["fail-model", "fail-model"],
            "503",
            &[("10", "0", true), ("0", "0", false)],
        ),
        (
            &["fail-model", "serve-model"],
            "ok",
            &[("10", "0", true), ("7", "3", false)],
        ),
        (
            &["overload-model", "serve-model"],
            "ok",
            &[("0", "0", false), ("7", "3", false)],
        ),
        (
            &["fail-model", "overload-model"],
            "503",
            &[("10", "0", true), ("0", "0", false)],
        ),
        (&["serve-model"], "ok", &[("7", "3", false)]),
    ];
    for (case, (models, row_status, expected)) in cases.iter().enumerate() {
        let tenant = format!("00000000-0000-4000-8000-0000000000{:02x}", case + 1);
        let hop = |model: &str| json!({"target": {"kind": "platform", "provider": "vendor-flash"}, "model": model});
        let doc = json!({
            "schema": 1,
            "setup": "local",
            "tiers": {"large": models.iter().copied().map(hop).collect::<Vec<_>>()},
        });
        sqlx::query(
            "INSERT INTO tenant_inference_policy_version
                (tenant_id, version, doc, doc_sha256, actor_kind, actor_ref_hash)
             VALUES ($1::uuid, 1, $2, 'test', 'test', 'test')",
        )
        .bind(&tenant)
        .bind(doc)
        .execute(&db.pool)
        .await
        .expect("the version row");
        sqlx::query(
            "INSERT INTO tenant_inference_policy (tenant_id, active_version) VALUES ($1::uuid, 1)",
        )
        .bind(&tenant)
        .execute(&db.pool)
        .await
        .expect("the active row");
        let licences = start_licences(vec![(
            TOKEN_A.to_owned(),
            licence_payload(
                &tenant,
                LICENSE_A,
                &[LARGE_ENTITLEMENT],
                json!([paid_addon(5000, 1000, true)]),
            ),
        )])
        .await;
        let settings = [REQUIRED, ("INFERENCE_ROUTER_POLICY_MODE", "on")];
        let cost = Arc::new(CostWire::default());
        let state = fleet
            .state_with(
                licences,
                Arc::new(RecordingGate::new()),
                cost.clone(),
                &settings,
            )
            .with_paid_calls(PaidCalls::with_limits(LONG, Duration::from_secs(1)));
        seen.lock().expect("seen").clear();
        let answer = ask_ten_tokens(&state, &caller(TOKEN_A), false).await;
        assert!(state.stream_tasks().wait_idle(Duration::from_secs(5)).await);
        let _ = answer;
        let events = cost.take();
        assert_eq!(events.len(), expected.len(), "case {case}: {events:?}");
        for (event, (input, output, estimated)) in events.iter().zip(expected.iter().copied()) {
            assert_eq!(event["budget_scope"], "paid_only", "case {case}");
            assert_eq!(&event["input_tokens"], input, "case {case}");
            assert_eq!(&event["output_tokens"], output, "case {case}");
            assert_eq!(
                event["usage_extra"].contains("\"estimated\":1"),
                *estimated,
                "case {case}"
            );
            assert_eq!(
                event["reservation_id"], "00000000-0000-4000-8000-0000000000d1",
                "case {case}"
            );
        }
        let rows: Vec<Value> = sqlx::query_scalar("SELECT to_jsonb(t) FROM inference_call t")
            .fetch_all(&db.pool)
            .await
            .expect("rows");
        assert_eq!(rows.len(), 1, "case {case}");
        assert_eq!(rows[0]["status"], *row_status, "case {case}");
        sqlx::query("DELETE FROM inference_call")
            .execute(&db.pool)
            .await
            .expect("an empty ledger");
    }

    // Two separate calls over the same policy each book their own estimate.
    let tenant = "00000000-0000-4000-8000-0000000000f0".to_owned();
    let doc = json!({
        "schema": 1,
        "setup": "local",
        "tiers": {"large": [{"target": {"kind": "platform", "provider": "vendor-flash"}, "model": "fail-model"}]},
    });
    sqlx::query(
        "INSERT INTO tenant_inference_policy_version
            (tenant_id, version, doc, doc_sha256, actor_kind, actor_ref_hash)
         VALUES ($1::uuid, 1, $2, 'test', 'test', 'test')",
    )
    .bind(&tenant)
    .bind(doc)
    .execute(&db.pool)
    .await
    .expect("the version row");
    sqlx::query(
        "INSERT INTO tenant_inference_policy (tenant_id, active_version) VALUES ($1::uuid, 1)",
    )
    .bind(&tenant)
    .execute(&db.pool)
    .await
    .expect("the active row");
    let licences = start_licences(vec![(
        TOKEN_A.to_owned(),
        licence_payload(
            &tenant,
            LICENSE_A,
            &[LARGE_ENTITLEMENT],
            json!([paid_addon(5000, 1000, true)]),
        ),
    )])
    .await;
    let settings = [REQUIRED, ("INFERENCE_ROUTER_POLICY_MODE", "on")];
    let cost = Arc::new(CostWire::default());
    let state = fleet
        .state_with(
            licences,
            Arc::new(RecordingGate::new()),
            cost.clone(),
            &settings,
        )
        .with_paid_calls(PaidCalls::with_limits(LONG, Duration::from_secs(1)));
    for _ in 0..2 {
        let answer = ask_ten_tokens(&state, &caller(TOKEN_A), false).await;
        assert!(!answer.status.is_success());
        assert!(state.stream_tasks().wait_idle(Duration::from_secs(5)).await);
    }
    let events = cost.take();
    assert_eq!(events.len(), 2, "{events:?}");
    for event in &events {
        assert_eq!(event["input_tokens"], "10");
        assert_eq!(event["output_tokens"], "0");
        assert!(event["usage_extra"].contains("\"estimated\":1"));
    }
}

#[tokio::test]
async fn an_anthropic_call_that_times_out_is_booked_at_an_estimate() {
    check_anthropic(Fails::TimesOut, figures("10", "0", true)).await;
}

#[tokio::test]
async fn an_anthropic_overload_is_booked_at_zero() {
    // The error event is the one of <https://platform.claude.com/docs/en/build-with-claude/streaming>.
    for fails in [
        Fails::Status(529),
        Fails::Says(503, ANTHROPIC_OVERLOADED),
        Fails::Streams(concat!(
            "event: error\n",
            r#"data: {"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
            "\n\n"
        )),
        Fails::Streams(concat!(
            r#"data: {"type":"message_start","message":{"id":"m","usage":{"input_tokens":7}}}"#,
            "\n\n",
            r#"data: {"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
            "\n\n"
        )),
    ] {
        check_anthropic(fails, figures("0", "0", false)).await;
    }
}

/// Once the model began to answer, also with thinking that the router does not relay, an error
/// event is booked at what is known. An error that is not an overload is, from the start.
#[tokio::test]
async fn an_anthropic_stream_that_breaks_after_it_began_is_booked_at_an_estimate() {
    for (events, output) in [
        (
            concat!(
                r#"data: {"type":"message_start","message":{"id":"m","usage":{"input_tokens":7}}}"#,
                "\n\n",
                r#"data: {"type":"content_block_start","index":0,"content_block":{"type":"thinking","thinking":""}}"#,
                "\n\n",
                r#"data: {"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
                "\n\n"
            ),
            "0",
        ),
        (
            concat!(
                r#"data: {"type":"message_start","message":{"id":"m","usage":{"input_tokens":7}}}"#,
                "\n\n",
                r#"data: {"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}"#,
                "\n\n",
                r#"data: {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"12345678"}}"#,
                "\n\n",
                r#"data: {"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
                "\n\n"
            ),
            "2",
        ),
        (
            concat!(
                r#"data: {"type":"message_start","message":{"id":"m","usage":{"input_tokens":7}}}"#,
                "\n\n",
                r#"data: {"type":"error","error":{"type":"api_error","message":"overloaded_error"}}"#,
                "\n\n"
            ),
            "0",
        ),
    ] {
        check_anthropic(Fails::Streams(events), figures("10", output, true)).await;
    }
}

#[tokio::test]
async fn an_anthropic_rate_limit_is_booked_at_zero() {
    check_anthropic(Fails::Status(429), figures("0", "0", false)).await;
}

#[tokio::test]
async fn an_unreachable_anthropic_provider_is_booked_at_zero() {
    check_anthropic(Fails::Unreachable, figures("0", "0", false)).await;
}

/// The Anthropic protocol follows the same rule: an estimate when the provider had the call, zero
/// when the connection was refused or the provider turned it down.
async fn check_anthropic(fails: Fails, expected: (String, String, bool)) {
    let licences = two_licences().await;
    let streams = matches!(fails, Fails::Streams(_));
    for stream in [false, true] {
        if streams && !stream {
            continue;
        }
        let case = format!("{fails:?} stream={stream}");
        let mut fleet = Fleet::start().await;
        fleet.large = start_failing_provider(fails).await;
        // The selection takes the time limit from the entry with a key for the same host.
        fleet.large_options = "    timeout: 0.3\n    api_key_env: PAID_ADDON_TEST_NO_KEY\n";
        let cost = Arc::new(CostWire::default());
        let gate = Arc::new(RecordingGate::new());
        let state = fleet.state_with(licences, gate, cost.clone(), &[REQUIRED]);
        // A catalog entry speaks openai; the operator's selection brings this protocol in.
        provider::allow_loopback_targets_for_tests();
        let outcome = state.router().apply_platform_models(vec![PlatformModel {
            tier: PaidTier::Large,
            provider: "acme".to_owned(),
            protocol: Protocol::Anthropic,
            base_url: format!("http://{}/v1", fleet.large.address),
            model: "acme-model".to_owned(),
            api_key: Some("test-key".to_owned()),
            cost_input_per_1m: 1.0,
            cost_cached_input_per_1m: None,
            cost_output_per_1m: 2.0,
            usable: true,
        }]);
        assert!(matches!(outcome, ReloadOutcome::Applied { .. }), "{case}");
        let response = call_large(&state, stream).await;
        let status = response.status();
        assert!(streams || !status.is_success(), "{case}");
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 20).await;
        let text = String::from_utf8_lossy(&bytes.expect("body")).into_owned();
        // An answer that broke must not look like a whole one.
        assert!(!text.contains("[DONE]"), "{case}: {text}");
        assert!(
            !status.is_success() || text.contains("\"error\""),
            "{case}: {text}"
        );
        assert!(
            state.stream_tasks().wait_idle(Duration::from_secs(5)).await,
            "{case}"
        );
        let booked = only_paid_event_of("acme-large", &cost, &case);
        assert_eq!(booked, expected, "{case}");
        let dialled = usize::from(fails != Fails::Unreachable);
        assert_eq!(fleet.large.models().len(), dialled, "{case}");
    }
}

/// A blank answer that is asked for again still generated what it generated: without figures from
/// the provider both answers are booked with their characters.
#[tokio::test]
async fn a_retried_blank_answer_is_booked_with_what_it_generated() {
    async fn handler(Json(body): Json<Value>) -> Json<Value> {
        Json(json!({
            "id": "c",
            "model": body["model"],
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": " ".repeat(41)},
                "finish_reason": "stop"
            }],
        }))
    }
    let licences = two_licences().await;
    let mut fleet = Fleet::start().await;
    fleet.large = Stub {
        address: serve(Router::new().route("/v1/chat/completions", post(handler))).await,
        seen: Seen::default(),
    };
    let cost = Arc::new(CostWire::default());
    let gate = Arc::new(RecordingGate::new());
    let state = fleet.state_with(licences, gate, cost.clone(), &[REQUIRED]);
    let response = call_large(&state, false).await;
    assert!(!response.status().is_success());
    let events = cost.take();
    assert_eq!(events.len(), 2);
    // The first attempt books the estimate; the retry of the same call books nothing more.
    assert_eq!(events[0]["input_tokens"], "10");
    assert_eq!(events[0]["output_tokens"], "11");
    assert!(events[0]["usage_extra"].contains("\"estimated\":1"));
    assert_eq!(events[1]["input_tokens"], "0");
    assert_eq!(events[1]["output_tokens"], "0");
    assert!(!events[1]["usage_extra"].contains("\"estimated\":1"));
}

/// Where a paid call is when the router is told to stop.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Open {
    Waiting,
    Abandoned,
    StreamBeforeTheHead,
    StreamKeptAlive,
    StreamMidAnswer,
}

/// A router that stops books every paid call that is still open, once, and then ends. A call on the
/// shared budget is not cut short: its caller gets the whole answer.
#[tokio::test]
async fn open_paid_calls_are_booked_when_the_router_stops() {
    let licences = two_licences().await;
    let client = reqwest::Client::new();
    for open in [
        Open::Waiting,
        Open::Abandoned,
        Open::StreamBeforeTheHead,
        Open::StreamKeptAlive,
        Open::StreamMidAnswer,
    ] {
        let case = format!("{open:?}");
        let mut fleet = Fleet::start().await;
        fleet.large = match open {
            Open::StreamMidAnswer => start_unending_provider(Duration::ZERO).await,
            _ => start_unending_provider(Duration::from_secs(60)).await,
        };
        let mut settings = vec![
            REQUIRED,
            ("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "0.05"),
            ("INFERENCE_ROUTER_STREAM_KEEPALIVE_MS", "20"),
        ];
        if open == Open::StreamKeptAlive {
            settings.push(("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS", "50"));
        }
        let cost = Arc::new(CostWire::default());
        let gate = Arc::new(RecordingGate::new());
        let state = fleet.state_with(licences, gate, cost.clone(), &settings);
        // A call nobody waits for is not given the drain time.
        let drain = match open {
            Open::Abandoned => Duration::from_secs(60),
            _ => Duration::from_millis(100),
        };
        let (url, stop, served) = start_router(&state, drain).await;
        let stream = !matches!(open, Open::Waiting | Open::Abandoned);
        let call = tokio::spawn(post_large(&client, &url, stream));
        reached(|| !fleet.large.models().is_empty()).await;
        match open {
            Open::Abandoned => call.abort(),
            Open::StreamKeptAlive | Open::StreamMidAnswer => {
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
            _ => {}
        }
        assert!(cost.take().is_empty(), "{case}");

        stop.send(()).expect("the router runs");
        tokio::time::timeout(Duration::from_secs(5), served)
            .await
            .unwrap_or_else(|_| panic!("the router did not stop: {case}"))
            .expect("join")
            .expect("served");
        assert!(
            state.stream_tasks().wait_idle(Duration::from_secs(5)).await,
            "{case}"
        );
        let output = if open == Open::StreamMidAnswer {
            "11"
        } else {
            "0"
        };
        assert_eq!(
            only_paid_event(&cost, &case),
            figures("10", output, true),
            "{case}"
        );
        match open {
            Open::Abandoned => {}
            Open::Waiting | Open::StreamBeforeTheHead => {
                let (status, _) = call.await.expect("join");
                assert_eq!(status, 503, "{case}");
            }
            _ => {
                let (status, text) = call.await.expect("join");
                assert_eq!(status, 200, "{case}");
                assert!(text.contains("\"error\""), "{case}: {text}");
                assert!(!text.contains("[DONE]"), "{case}: {text}");
            }
        }
    }

    for stream in [true, false] {
        let mut fleet = Fleet::start().await;
        fleet.large = start_late_provider(Duration::from_millis(500), true).await;
        let cost = Arc::new(CostWire::default());
        let gate = Arc::new(RecordingGate::new());
        let state = fleet.state_with(licences, gate, cost.clone(), &[]);
        let (url, stop, served) = start_router(&state, Duration::ZERO).await;
        let call = tokio::spawn(post_large(&client, &url, stream));
        reached(|| !fleet.large.models().is_empty()).await;
        stop.send(()).expect("the router runs");
        let (status, text) = call.await.expect("join");
        assert_eq!(status, 200, "stream={stream}: {text}");
        assert_eq!(text.contains("[DONE]"), stream, "{text}");
        served.await.expect("join").expect("served");
        assert!(state.stream_tasks().wait_idle(Duration::from_secs(5)).await);
        let events = cost.take();
        assert_eq!(events.len(), 1, "stream={stream}");
        assert_eq!(events[0]["input_tokens"], "7", "stream={stream}");
        assert!(!events[0].contains_key("budget_scope"), "stream={stream}");
    }
}

type Served = tokio::task::JoinHandle<std::io::Result<()>>;

/// The router on a real socket, as the binary serves it.
async fn start_router(
    state: &AppState,
    drain: Duration,
) -> (String, tokio::sync::oneshot::Sender<()>, Served) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the router");
    let address = listener.local_addr().expect("address");
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let stopped = async move {
        let _ = stopped.await;
    };
    let served = conveyor_inference_router::serve::serve(listener, state.clone(), stopped, drain);
    (
        format!("http://{address}/api/chat/completions"),
        stop,
        tokio::spawn(served),
    )
}

fn post_large(
    client: &reqwest::Client,
    url: &str,
    stream: bool,
) -> impl Future<Output = (u16, String)> + Send + use<> {
    let request = client
        .post(url)
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {TOKEN_A}"))
        .header("connection", "close")
        .body(large_body(stream).to_string());
    async move {
        let response = request.send().await.expect("the router answers");
        let status = response.status().as_u16();
        (status, response.text().await.unwrap_or_default())
    }
}

/// The built binary, stopped as a deployment stops it: after the configured drain the paid calls
/// that are still open are booked in the ledger and on the cost stream, their callers are told,
/// and the process ends by itself.
#[tokio::test]
async fn the_binary_books_its_open_paid_calls_on_sigterm() {
    async fn reserve(Json(body): Json<Value>) -> Json<Value> {
        Json(json!({"data": {
            "allowed": true,
            "scope": body["scope"],
            "remaining_tokens": 1000,
            "cap_tokens": 5000,
            "reservation_id": "00000000-0000-4000-8000-0000000000d1"
        }}))
    }
    let redis_url = std::env::var("REDIS_URL").expect("REDIS_URL names a Redis for this test");
    let db = migrated().await;
    let licences = two_licences().await;
    let billing = serve(Router::new().route("/api/budget/reserve", post(reserve))).await;
    let mut fleet = Fleet::start().await;
    fleet.large = start_unending_provider(Duration::ZERO).await;
    let run = uuid::Uuid::now_v7();
    let providers = std::env::temp_dir().join(format!("router-{run}.yaml"));
    std::fs::write(&providers, catalog_yaml(&fleet)).expect("the catalog file");
    let costs = format!("test:costs:{run}");
    let address = {
        let free = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
        free.local_addr().expect("address").to_string()
    };
    let mut router = tokio::process::Command::new(env!("CARGO_BIN_EXE_conveyor-inference-router"))
        .env_clear()
        .env("BIND_ADDR", &address)
        .env("INFERENCE_ROUTER_DATABASE_URL", &db.url)
        .env("INFERENCE_ROUTER_PROVIDERS_CONFIG_PATH", &providers)
        .env("INFERENCE_ROUTER_INTROSPECT_MODE", "enforce")
        .env(
            "INFERENCE_ROUTER_LICENSE_INTROSPECT_URL",
            format!("http://{licences}/license/introspect"),
        )
        .env(
            "INFERENCE_ROUTER_BUDGET_GATE_BILLING_BASE_URL",
            format!("http://{billing}"),
        )
        .env("INFERENCE_ROUTER_BUDGET_GATE_TIMEOUT_SECONDS", "5")
        .env("INFERENCE_ROUTER_METERING_REDIS_URL", &redis_url)
        .env("INFERENCE_ROUTER_METERING_COSTS_ENABLED", "true")
        .env("INFERENCE_ROUTER_METERING_COSTS_STREAM", &costs)
        .env("INFERENCE_ROUTER_PAID_ADDON_REQUIRED", "true")
        .env("INFERENCE_ROUTER_PAID_SHUTDOWN_DRAIN_SECONDS", "1")
        // Its log would end up inside the test harness's own output.
        .stdout(std::process::Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("the binary starts");
    let client = reqwest::Client::new();
    let up = tokio::time::timeout(Duration::from_secs(30), async {
        while client
            .get(format!("http://{address}/health/live"))
            .send()
            .await
            .is_err()
        {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    });
    up.await.expect("the binary serves");

    let url = format!("http://{address}/api/chat/completions");
    let buffered = tokio::spawn(post_large(&client, &url, false));
    let streamed = tokio::spawn(post_large(&client, &url, true));
    reached(|| fleet.large.models().len() == 2).await;
    tokio::time::sleep(Duration::from_millis(300)).await;

    let stopped = std::time::Instant::now();
    let signalled = tokio::process::Command::new("kill")
        .args(["-TERM", &router.id().expect("it runs").to_string()])
        .status()
        .await
        .expect("kill");
    assert!(signalled.success());
    let ended = tokio::time::timeout(Duration::from_secs(20), router.wait())
        .await
        .expect("the binary ends after its drain")
        .expect("wait");
    assert!(ended.success(), "{ended}");
    assert!(stopped.elapsed() >= Duration::from_secs(1));
    std::fs::remove_file(&providers).expect("remove the catalog file");

    let (status, text) = buffered.await.expect("join");
    assert_eq!(status, 503, "{text}");
    assert!(text.contains("shutting down"), "{text}");
    let (status, text) = streamed.await.expect("join");
    assert_eq!(status, 200, "{text}");
    assert!(text.contains("shutting down"), "{text}");

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call")
        .fetch_one(&db.pool)
        .await
        .expect("rows");
    assert_eq!(rows, 2);
    let mut redis = redis::Client::open(redis_url)
        .expect("redis url")
        .get_multiplexed_async_connection()
        .await
        .expect("redis");
    let events: redis::streams::StreamRangeReply = redis::cmd("XRANGE")
        .arg(&costs)
        .arg("-")
        .arg("+")
        .query_async(&mut redis)
        .await
        .expect("the cost stream");
    let _: i64 = redis::cmd("DEL")
        .arg(&costs)
        .query_async(&mut redis)
        .await
        .expect("remove the cost stream");
    let mut booked: Vec<_> = events
        .ids
        .iter()
        .map(|event| {
            let field = |name: &str| event.get::<String>(name).unwrap_or_default();
            assert_eq!(field("budget_scope"), "paid_only");
            assert_eq!(field("license_id"), LICENSE_A);
            assert!(field("usage_extra").contains("\"estimated\":1"));
            (field("input_tokens"), field("output_tokens"))
        })
        .collect();
    booked.sort();
    let tokens = |output: &str| ("10".to_owned(), output.to_owned());
    assert_eq!(booked, [tokens("0"), tokens("11")]);
}
