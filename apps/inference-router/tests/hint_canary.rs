//! Guarded deterministic-hint enforce canary: guard decisions, deterministic sampling,
//! kill switch, timeout/5xx/connect fallback and per-provider metrics/attribution.

mod common;

use std::net::{SocketAddr, TcpListener};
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
use conveyor_inference_router::config::{Config, ConfigError, RouteHintMode};
use conveyor_inference_router::contract::schemas::ChatCompletionRequest;
use conveyor_inference_router::metering::{CostEvent, CostSink};
use conveyor_inference_router::metrics::{preseed, router as metrics_router};
use conveyor_inference_router::provider::BoxFuture;
use conveyor_inference_router::route_hint::{
    CANARY_DEFAULT_MAX_COMPLETION_TOKENS, CANARY_DEFAULT_MAX_PROMPT_TOKENS,
    CANARY_DEFAULT_PROVIDER, CANARY_DEFAULT_TENANT, CANARY_DEFAULT_TIMEOUT_MS, CanarySkip,
    HintCanaryPolicy, RouteHint, TIER_MEDIUM, TIER_SMALL, canary_bucket, canary_selected, compute,
};
use conveyor_inference_router::router::router as api_router;
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use serde_json::{Value, json};
use tower::ServiceExt;

const CANARY_TENANT: &str = "svc-strata-rag";

// ── stubs and helpers ────────────────────────────────────────────────────────────────────────

#[derive(Default)]
struct Recorder(Mutex<Vec<CostEvent>>);

impl Recorder {
    fn events(&self) -> Vec<CostEvent> {
        self.0.lock().expect("recorder").clone()
    }
}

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
    name: String,
    status: u16,
    delay: Duration,
    hits: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<String>>>,
}

struct Stub {
    address: SocketAddr,
    hits: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<String>>>,
}

impl Stub {
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }

    fn seen(&self) -> Vec<String> {
        self.seen.lock().expect("seen").clone()
    }
}

async fn start_provider(name: &'static str, status: u16, delay: Duration) -> Stub {
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let state = ProviderState {
        name: name.to_owned(),
        status,
        delay,
        hits: Arc::clone(&hits),
        seen: Arc::clone(&seen),
    };
    async fn handler(State(state): State<ProviderState>, Json(body): Json<Value>) -> Response {
        state.hits.fetch_add(1, Ordering::SeqCst);
        if let Some(model) = body.get("model").and_then(Value::as_str) {
            state.seen.lock().expect("seen").push(model.to_owned());
        }
        if !state.delay.is_zero() {
            tokio::time::sleep(state.delay).await;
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
            "id": format!("chatcmpl-{}", state.name),
            "model": model,
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": format!("answer from {}", state.name)},
                "finish_reason": "stop"
            }],
            "usage": {"prompt_tokens": 4, "completion_tokens": 2, "total_tokens": 6}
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

fn catalog(mini3: SocketAddr, pgx: SocketAddr) -> Catalog {
    Catalog::from_yaml(&format!(
        r#"
providers:
  - name: mini3-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{mini3}/v1
    model: mini3-model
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
    .expect("canary catalog")
}

fn pgx_only_catalog(pgx: SocketAddr) -> Catalog {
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
default_chain: [pgx-local]
"#
    ))
    .expect("pgx-only catalog")
}

fn config(pairs: &[(&str, &str)]) -> Config {
    let pairs: Vec<(String, String)> = pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    Config::from_lookup(move |key| {
        pairs
            .iter()
            .find(|(name, _)| name.as_str() == key)
            .map(|(_, value)| value.clone())
    })
    .expect("config parses")
}

fn enforce_config(percent: u8) -> Config {
    let percent = percent.to_string();
    config(&[
        ("INFERENCE_ROUTER_ROUTE_HINT", "enforce"),
        (
            "INFERENCE_ROUTER_ROUTE_HINT_CANARY_PERCENT",
            percent.as_str(),
        ),
    ])
}

fn router_service(catalog: Catalog) -> RouterService {
    RouterService::new(catalog, Duration::from_millis(50)).expect("router")
}

fn state_with(config: Config, router: RouterService, recorder: Arc<Recorder>) -> AppState {
    preseed(&[]);
    AppState::with_deps(
        config,
        router,
        AppDeps {
            cost: recorder,
            ..AppDeps::default()
        },
    )
}

async fn post_completion(
    state: AppState,
    body: &Value,
    headers: &[(&str, &str)],
) -> (StatusCode, Value) {
    let mut builder =
        Request::post("/api/chat/completions").header("content-type", "application/json");
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let response = api_router(state)
        .oneshot(builder.body(Body::from(body.to_string())).expect("request"))
        .await
        .expect("router answers");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .expect("body");
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

fn eligible_body() -> Value {
    json!({
        "model": "local-llm",
        "messages": [{"role": "user", "content": "short prompt"}],
        "max_tokens": 64
    })
}

fn parse_request(value: Value) -> ChatCompletionRequest {
    serde_json::from_value(value).expect("request")
}

fn guard_policy() -> HintCanaryPolicy {
    HintCanaryPolicy {
        mode: RouteHintMode::Enforce,
        percent: 100,
        tenant: CANARY_TENANT.to_owned(),
        provider: CANARY_DEFAULT_PROVIDER.to_owned(),
        max_prompt_tokens: CANARY_DEFAULT_MAX_PROMPT_TOKENS,
        max_completion_tokens: CANARY_DEFAULT_MAX_COMPLETION_TOKENS,
        timeout: Duration::from_millis(CANARY_DEFAULT_TIMEOUT_MS),
    }
}

fn hint_for(request: &ChatCompletionRequest) -> Option<RouteHint> {
    compute(RouteHintMode::Enforce, request, 1500)
}

fn selected(policy: &HintCanaryPolicy, request: &ChatCompletionRequest) -> Result<(), CanarySkip> {
    canary_selected(
        policy,
        request,
        hint_for(request),
        Some(CANARY_TENANT),
        None,
        false,
    )
}

// ── P1: guard, kill switch, sampling, config ─────────────────────────────────────────────────

/// @verify=HC.1
#[tokio::test]
async fn hc1_kill_switch_off_keeps_the_current_route() {
    let configs = [
        ("default", config(&[])),
        (
            "off with percent 100",
            config(&[
                ("INFERENCE_ROUTER_ROUTE_HINT", "off"),
                ("INFERENCE_ROUTER_ROUTE_HINT_CANARY_PERCENT", "100"),
            ]),
        ),
        (
            "shadow with percent 100",
            config(&[
                ("INFERENCE_ROUTER_ROUTE_HINT", "shadow"),
                ("INFERENCE_ROUTER_ROUTE_HINT_CANARY_PERCENT", "100"),
            ]),
        ),
        (
            "enforce with default percent 0",
            config(&[("INFERENCE_ROUTER_ROUTE_HINT", "enforce")]),
        ),
        ("enforce with percent 0", enforce_config(0)),
    ];
    for (label, config) in configs {
        let mini3 = start_provider("mini3-local", 200, Duration::ZERO).await;
        let pgx = start_provider("pgx-local", 200, Duration::ZERO).await;
        let recorder = Arc::new(Recorder::default());
        let state = state_with(
            config,
            router_service(catalog(mini3.address, pgx.address)),
            Arc::clone(&recorder),
        );
        let (status, response) =
            post_completion(state, &eligible_body(), &[("x-tenant-id", CANARY_TENANT)]).await;
        assert_eq!(status, StatusCode::OK, "{label}: {response}");
        assert_eq!(
            response["served_provider"], "pgx-local",
            "{label}: {response}"
        );
        assert_eq!(mini3.hits(), 0, "{label}: mini3 must not be called");
        assert_eq!(pgx.hits(), 1, "{label}: pgx serves exactly once");
        let events = recorder.events();
        assert_eq!(events.len(), 1, "{label}: {events:?}");
        assert_eq!(events[0].provider, "pgx-local", "{label}");
    }
}

/// @verify=HC.2
#[tokio::test]
async fn hc2_guards_reject_each_violation() {
    let base = guard_policy();
    let request = parse_request(eligible_body());
    assert_eq!(selected(&base, &request), Ok(()));

    let mut policy = base.clone();
    policy.mode = RouteHintMode::Off;
    assert_eq!(selected(&policy, &request), Err(CanarySkip::ModeNotEnforce));
    let mut policy = base.clone();
    policy.mode = RouteHintMode::Shadow;
    assert_eq!(selected(&policy, &request), Err(CanarySkip::ModeNotEnforce));
    let mut policy = base.clone();
    policy.percent = 0;
    assert_eq!(selected(&policy, &request), Err(CanarySkip::SampleZero));

    let mut streaming = request.clone();
    streaming.stream = true;
    assert_eq!(selected(&base, &streaming), Err(CanarySkip::Streaming));

    assert_eq!(
        canary_selected(
            &base,
            &request,
            hint_for(&request),
            Some("other-tenant"),
            None,
            false
        ),
        Err(CanarySkip::TenantMismatch)
    );
    assert_eq!(
        canary_selected(&base, &request, hint_for(&request), None, None, false),
        Err(CanarySkip::TenantMismatch)
    );

    let tools = parse_request(json!({
        "model": "local-llm",
        "messages": [{"role": "user", "content": "short prompt"}],
        "max_tokens": 64,
        "tools": [{"type": "function", "function": {"name": "lookup", "parameters": {}}}]
    }));
    assert_eq!(selected(&base, &tools), Err(CanarySkip::ToolBearing));

    let mut other_model = request.clone();
    other_model.model = "medium".to_owned();
    assert_eq!(
        selected(&base, &other_model),
        Err(CanarySkip::ModelNotLocal)
    );

    assert_eq!(
        canary_selected(
            &base,
            &request,
            hint_for(&request),
            Some(CANARY_TENANT),
            Some("pgx-local"),
            false
        ),
        Err(CanarySkip::ExplicitProvider)
    );
    assert_eq!(
        canary_selected(
            &base,
            &request,
            hint_for(&request),
            Some(CANARY_TENANT),
            None,
            true
        ),
        Err(CanarySkip::PolicyRouted)
    );
    assert_eq!(
        canary_selected(
            &base,
            &request,
            Some(RouteHint {
                tier: TIER_MEDIUM,
                reason: "long_prompt"
            }),
            Some(CANARY_TENANT),
            None,
            false
        ),
        Err(CanarySkip::NotShortPrompt)
    );

    let long_short = parse_request(json!({
        "model": "local-llm",
        "messages": [{"role": "user", "content": "x".repeat(400)}],
        "max_tokens": 64
    }));
    let mut small_ceiling = base.clone();
    small_ceiling.max_prompt_tokens = 50;
    assert_eq!(
        canary_selected(
            &small_ceiling,
            &long_short,
            Some(RouteHint {
                tier: TIER_SMALL,
                reason: "short_prompt"
            }),
            Some(CANARY_TENANT),
            None,
            false
        ),
        Err(CanarySkip::PromptTooLarge)
    );

    let missing_max = parse_request(json!({
        "model": "local-llm",
        "messages": [{"role": "user", "content": "short prompt"}]
    }));
    assert_eq!(
        selected(&base, &missing_max),
        Err(CanarySkip::MaxTokensMissing)
    );
    let over_max = parse_request(json!({
        "model": "local-llm",
        "messages": [{"role": "user", "content": "short prompt"}],
        "max_tokens": 2049
    }));
    assert_eq!(
        selected(&base, &over_max),
        Err(CanarySkip::MaxTokensTooLarge)
    );
    let at_max = parse_request(json!({
        "model": "local-llm",
        "messages": [{"role": "user", "content": "short prompt"}],
        "max_tokens": 2048
    }));
    assert_eq!(selected(&base, &at_max), Ok(()));

    let mut one_percent = base.clone();
    one_percent.percent = 1;
    let mut sampled_out_checked = false;
    for n in 0..200 {
        let probe = parse_request(json!({
            "model": "local-llm",
            "messages": [{"role": "user", "content": format!("prompt {n}")}],
            "max_tokens": 64
        }));
        if canary_bucket(&probe) >= 1 {
            assert_eq!(selected(&one_percent, &probe), Err(CanarySkip::SampledOut));
            sampled_out_checked = true;
            break;
        }
    }
    assert!(sampled_out_checked, "expected a request outside bucket 0");

    // HTTP spot checks: the same guard violations all keep today's pgx-local route.
    let mini3 = start_provider("mini3-local", 200, Duration::ZERO).await;
    let pgx = start_provider("pgx-local", 200, Duration::ZERO).await;
    let cases: Vec<(Value, Vec<(&str, &str)>)> = vec![
        (eligible_body(), vec![("x-tenant-id", "other-tenant")]),
        (
            json!({
                "model": "local-llm",
                "messages": [{"role": "user", "content": "short prompt"}],
                "max_tokens": 64,
                "tools": [{"type": "function", "function": {"name": "lookup", "parameters": {}}}]
            }),
            vec![("x-tenant-id", CANARY_TENANT)],
        ),
        (
            json!({
                "model": "local-llm",
                "messages": [{"role": "user", "content": "short prompt"}],
                "max_tokens": 4096
            }),
            vec![("x-tenant-id", CANARY_TENANT)],
        ),
        (
            json!({
                "model": "local-llm",
                "messages": [{"role": "user", "content": "short prompt"}]
            }),
            vec![("x-tenant-id", CANARY_TENANT)],
        ),
        (
            eligible_body(),
            vec![("x-tenant-id", CANARY_TENANT), ("x-provider", "pgx-local")],
        ),
        (
            json!({
                "model": "local-llm",
                "messages": [{"role": "user", "content": "x".repeat(8000)}],
                "max_tokens": 64
            }),
            vec![("x-tenant-id", CANARY_TENANT)],
        ),
        (
            json!({
                "model": "medium",
                "messages": [{"role": "user", "content": "short prompt"}],
                "max_tokens": 64
            }),
            vec![("x-tenant-id", CANARY_TENANT)],
        ),
    ];
    let expected_pgx = cases.len();
    for (body, headers) in &cases {
        let state = state_with(
            enforce_config(100),
            router_service(catalog(mini3.address, pgx.address)),
            Arc::new(Recorder::default()),
        );
        let (status, response) = post_completion(state, body, headers.as_slice()).await;
        assert_eq!(status, StatusCode::OK, "{response}");
        assert_eq!(response["served_provider"], "pgx-local", "{response}");
    }
    assert_eq!(
        mini3.hits(),
        0,
        "no guard-violating request may reach mini3"
    );
    assert_eq!(pgx.hits(), expected_pgx);

    // Prompt ceiling above `small_max_tokens` is still rejected by the canary guard.
    let mini3 = start_provider("mini3-local", 200, Duration::ZERO).await;
    let pgx = start_provider("pgx-local", 200, Duration::ZERO).await;
    let state = state_with(
        config(&[
            ("INFERENCE_ROUTER_ROUTE_HINT", "enforce"),
            ("INFERENCE_ROUTER_ROUTE_HINT_CANARY_PERCENT", "100"),
            ("INFERENCE_ROUTER_ROUTE_HINT_SMALL_MAX_TOKENS", "50000"),
            (
                "INFERENCE_ROUTER_ROUTE_HINT_CANARY_MAX_PROMPT_TOKENS",
                "100",
            ),
        ]),
        router_service(catalog(mini3.address, pgx.address)),
        Arc::new(Recorder::default()),
    );
    let (status, response) = post_completion(
        state,
        &json!({
            "model": "local-llm",
            "messages": [{"role": "user", "content": "x".repeat(404)}],
            "max_tokens": 64
        }),
        &[("x-tenant-id", CANARY_TENANT)],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "pgx-local", "{response}");
    assert_eq!(mini3.hits(), 0);
    assert_eq!(pgx.hits(), 1);

    // A request whose bucket is outside the configured sample keeps the current route.
    let mini3 = start_provider("mini3-local", 200, Duration::ZERO).await;
    let pgx = start_provider("pgx-local", 200, Duration::ZERO).await;
    let mut sampled_out = None;
    for n in 0..200 {
        let body = json!({
            "model": "local-llm",
            "messages": [{"role": "user", "content": format!("sample probe {n}")}],
            "max_tokens": 64
        });
        let request = parse_request(body.clone());
        if canary_bucket(&request) >= 10 {
            sampled_out = Some(body);
            break;
        }
    }
    let sampled_out = sampled_out.expect("a request outside the 10% bucket");
    let state = state_with(
        enforce_config(10),
        router_service(catalog(mini3.address, pgx.address)),
        Arc::new(Recorder::default()),
    );
    let (status, response) =
        post_completion(state, &sampled_out, &[("x-tenant-id", CANARY_TENANT)]).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "pgx-local", "{response}");
    assert_eq!(mini3.hits(), 0);
    assert_eq!(pgx.hits(), 1);
}

/// @verify=HC.3
#[test]
fn hc3_canary_bucket_is_deterministic_and_monotonic() {
    let base = guard_policy();
    let request = parse_request(json!({
        "model": "local-llm",
        "messages": [{"role": "user", "content": "same prompt"}],
        "max_tokens": 64
    }));
    let bucket = canary_bucket(&request);
    assert_eq!(bucket, canary_bucket(&request));
    assert!(bucket < 100);
    for _ in 0..5 {
        assert_eq!(canary_bucket(&request), bucket);
    }
    for percent in [0u8, 1, 10, 50, 99, 100] {
        let mut policy = base.clone();
        policy.percent = percent;
        let result = selected(&policy, &request);
        if percent == 0 {
            assert_eq!(result, Err(CanarySkip::SampleZero));
        } else if bucket < percent {
            assert_eq!(result, Ok(()), "bucket {bucket} percent {percent}");
        } else {
            assert_eq!(
                result,
                Err(CanarySkip::SampledOut),
                "bucket {bucket} percent {percent}"
            );
        }
    }
    let mut first_selected = None;
    for percent in 1..=100u8 {
        let mut policy = base.clone();
        policy.percent = percent;
        if selected(&policy, &request).is_ok() && first_selected.is_none() {
            first_selected = Some(percent);
        }
    }
    assert_eq!(first_selected, Some(bucket + 1));

    // Find one request inside the 10% bucket and one outside the 50% bucket. The same request
    // keeps its decision at 10% and remains selected once the percent is raised to 50%.
    let mut low = None;
    let mut high = None;
    for n in 0..500 {
        let probe = parse_request(json!({
            "model": "local-llm",
            "messages": [{"role": "user", "content": format!("bucket probe {n}")}],
            "max_tokens": 64
        }));
        let probe_bucket = canary_bucket(&probe);
        if probe_bucket < 10 && low.is_none() {
            low = Some(probe);
        }
        if probe_bucket >= 50 && high.is_none() {
            high = Some(probe);
        }
        if low.is_some() && high.is_some() {
            break;
        }
    }
    let low = low.expect("a request inside the 10% bucket");
    let high = high.expect("a request outside the 50% bucket");
    let mut ten = base.clone();
    ten.percent = 10;
    let mut fifty = base.clone();
    fifty.percent = 50;
    assert_eq!(selected(&ten, &low), Ok(()));
    assert_eq!(selected(&ten, &low), Ok(()));
    assert_eq!(selected(&fifty, &low), Ok(()));
    assert_eq!(selected(&ten, &high), Err(CanarySkip::SampledOut));
    assert_eq!(selected(&fifty, &high), Err(CanarySkip::SampledOut));
    assert_eq!(selected(&base, &high), Ok(()));
}

/// @verify=HC.4
#[test]
fn hc4_canary_config_defaults_and_bounds() {
    let defaults = config(&[]);
    assert_eq!(defaults.route_hint_mode, RouteHintMode::Off);
    assert_eq!(defaults.route_hint_canary_percent, 0);
    assert_eq!(defaults.route_hint_canary_tenant, CANARY_DEFAULT_TENANT);
    assert_eq!(defaults.route_hint_canary_provider, CANARY_DEFAULT_PROVIDER);
    assert_eq!(
        defaults.route_hint_canary_max_prompt_tokens,
        CANARY_DEFAULT_MAX_PROMPT_TOKENS
    );
    assert_eq!(
        defaults.route_hint_canary_max_tokens,
        CANARY_DEFAULT_MAX_COMPLETION_TOKENS
    );
    assert_eq!(
        defaults.route_hint_canary_timeout_ms,
        CANARY_DEFAULT_TIMEOUT_MS
    );
    assert_eq!(defaults.route_hint_canary_percent, 0);

    let configured = config(&[
        ("INFERENCE_ROUTER_ROUTE_HINT", "enforce"),
        ("INFERENCE_ROUTER_ROUTE_HINT_CANARY_PERCENT", "10"),
        ("INFERENCE_ROUTER_ROUTE_HINT_CANARY_TENANT", "tenant-x"),
        (
            "INFERENCE_ROUTER_ROUTE_HINT_CANARY_PROVIDER",
            "small-provider",
        ),
        (
            "INFERENCE_ROUTER_ROUTE_HINT_CANARY_MAX_PROMPT_TOKENS",
            "1000",
        ),
        ("INFERENCE_ROUTER_ROUTE_HINT_CANARY_MAX_TOKENS", "512"),
        ("INFERENCE_ROUTER_ROUTE_HINT_CANARY_TIMEOUT_MS", "1500"),
    ]);
    assert_eq!(configured.route_hint_mode, RouteHintMode::Enforce);
    assert_eq!(configured.route_hint_canary_percent, 10);
    assert_eq!(configured.route_hint_canary_tenant, "tenant-x");
    assert_eq!(configured.route_hint_canary_provider, "small-provider");
    assert_eq!(configured.route_hint_canary_max_prompt_tokens, 1000);
    assert_eq!(configured.route_hint_canary_max_tokens, 512);
    assert_eq!(configured.route_hint_canary_timeout_ms, 1500);

    fn only(key: &'static str, value: &'static str) -> Result<Config, ConfigError> {
        Config::from_lookup(|candidate| (candidate == key).then(|| value.to_owned()))
    }
    assert_eq!(
        only("INFERENCE_ROUTER_ROUTE_HINT_CANARY_PERCENT", "101"),
        Err(ConfigError::InvalidCanaryPercent("101".to_owned()))
    );
    assert_eq!(
        only("INFERENCE_ROUTER_ROUTE_HINT_CANARY_PERCENT", "many"),
        Err(ConfigError::InvalidCanaryPercent("many".to_owned()))
    );
    assert_eq!(
        only("INFERENCE_ROUTER_ROUTE_HINT_CANARY_MAX_PROMPT_TOKENS", "0"),
        Err(ConfigError::InvalidCanaryMaxPromptTokens("0".to_owned()))
    );
    assert_eq!(
        only("INFERENCE_ROUTER_ROUTE_HINT_CANARY_MAX_TOKENS", "0"),
        Err(ConfigError::InvalidCanaryMaxTokens("0".to_owned()))
    );
    assert_eq!(
        only("INFERENCE_ROUTER_ROUTE_HINT_CANARY_TIMEOUT_MS", "0"),
        Err(ConfigError::InvalidCanaryTimeout("0".to_owned()))
    );
}

// ── P2: dispatch and fallback ────────────────────────────────────────────────────────────────

/// @verify=HC.5
#[tokio::test]
async fn hc5_eligible_request_routes_to_mini3() {
    let mini3 = start_provider("mini3-local", 200, Duration::ZERO).await;
    let pgx = start_provider("pgx-local", 200, Duration::ZERO).await;
    let recorder = Arc::new(Recorder::default());
    let state = state_with(
        enforce_config(100),
        router_service(catalog(mini3.address, pgx.address)),
        Arc::clone(&recorder),
    );
    let (status, response) =
        post_completion(state, &eligible_body(), &[("x-tenant-id", CANARY_TENANT)]).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "mini3-local", "{response}");
    assert_eq!(mini3.hits(), 1);
    assert_eq!(pgx.hits(), 0);
    assert_eq!(mini3.seen(), vec!["mini3-model".to_owned()]);
    let events = recorder.events();
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0].provider, "mini3-local");
    assert!(!events[0].fallback_used);
    assert_eq!(events[0].tenant_id.as_deref(), Some(CANARY_TENANT));
}

/// @verify=HC.6
#[tokio::test]
async fn hc6_5xx_falls_back_to_pgx_with_attribution() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let mini3 = start_provider("mini3-local", 500, Duration::ZERO).await;
    let pgx = start_provider("pgx-local", 200, Duration::ZERO).await;
    let recorder = Arc::new(Recorder::default());
    preseed(&[]);
    let state = AppState::with_deps(
        enforce_config(100),
        router_service(catalog(mini3.address, pgx.address)),
        AppDeps {
            ledger: Some(db.pool.clone()),
            cost: recorder.clone(),
            ..AppDeps::default()
        },
    );
    let (status, response) =
        post_completion(state, &eligible_body(), &[("x-tenant-id", CANARY_TENANT)]).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "pgx-local", "{response}");
    assert_eq!(mini3.hits(), 1);
    assert_eq!(pgx.hits(), 1);
    let events = recorder.events();
    assert_eq!(events.len(), 2, "{events:?}");
    assert_eq!(events[0].provider, "mini3-local");
    assert!(!events[0].fallback_used);
    assert_eq!(events[1].provider, "pgx-local");
    assert!(events[1].fallback_used);
    assert_eq!(events[1].tenant_id.as_deref(), Some(CANARY_TENANT));
    let row: Value = sqlx::query_scalar(
        "SELECT to_jsonb(c) FROM inference_call c ORDER BY created_at DESC LIMIT 1",
    )
    .fetch_one(&db.pool)
    .await
    .expect("ledger row");
    assert_eq!(row["served_provider"], "pgx-local", "{row}");
    assert_eq!(row["route_hint_reason"], "short_prompt", "{row}");
}

/// @verify=HC.7
#[tokio::test]
async fn hc7_connect_failure_falls_back_to_pgx() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind dead port");
    let dead = listener.local_addr().expect("dead address");
    drop(listener);
    let pgx = start_provider("pgx-local", 200, Duration::ZERO).await;
    let recorder = Arc::new(Recorder::default());
    let state = state_with(
        enforce_config(100),
        router_service(catalog(dead, pgx.address)),
        Arc::clone(&recorder),
    );
    let (status, response) =
        post_completion(state, &eligible_body(), &[("x-tenant-id", CANARY_TENANT)]).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "pgx-local", "{response}");
    assert_eq!(pgx.hits(), 1);
    let events = recorder.events();
    assert_eq!(events.len(), 2, "{events:?}");
    assert_eq!(events[0].provider, "mini3-local");
    assert_eq!(events[1].provider, "pgx-local");
    assert!(events[1].fallback_used);
}

/// @verify=HC.8
#[tokio::test]
async fn hc8_timeout_falls_back_to_pgx() {
    let mini3 = start_provider("mini3-local", 200, Duration::from_millis(500)).await;
    let pgx = start_provider("pgx-local", 200, Duration::ZERO).await;
    let recorder = Arc::new(Recorder::default());
    let state = state_with(
        config(&[
            ("INFERENCE_ROUTER_ROUTE_HINT", "enforce"),
            ("INFERENCE_ROUTER_ROUTE_HINT_CANARY_PERCENT", "100"),
            ("INFERENCE_ROUTER_ROUTE_HINT_CANARY_TIMEOUT_MS", "50"),
        ]),
        router_service(catalog(mini3.address, pgx.address)),
        Arc::clone(&recorder),
    );
    let (status, response) =
        post_completion(state, &eligible_body(), &[("x-tenant-id", CANARY_TENANT)]).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "pgx-local", "{response}");
    assert_eq!(mini3.hits(), 1);
    assert_eq!(pgx.hits(), 1);
    let events = recorder.events();
    assert_eq!(events.len(), 2, "{events:?}");
    assert_eq!(events[0].provider, "mini3-local");
    assert_eq!(events[1].provider, "pgx-local");
    assert!(events[1].fallback_used);
}

/// @verify=HC.9
#[tokio::test]
async fn hc9_unconfigured_or_unhealthy_provider_skips_canary() {
    // Unconfigured: the cfg names mini3-local but the catalog does not declare it.
    let pgx = start_provider("pgx-local", 200, Duration::ZERO).await;
    let state = state_with(
        enforce_config(100),
        router_service(pgx_only_catalog(pgx.address)),
        Arc::new(Recorder::default()),
    );
    let (status, response) =
        post_completion(state, &eligible_body(), &[("x-tenant-id", CANARY_TENANT)]).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "pgx-local", "{response}");
    assert_eq!(pgx.hits(), 1);

    // Unhealthy: the scheduler breaker for mini3-local is open after three failures.
    let mini3 = start_provider("mini3-local", 200, Duration::ZERO).await;
    let pgx = start_provider("pgx-local", 200, Duration::ZERO).await;
    let router = router_service(catalog(mini3.address, pgx.address));
    for _ in 0..3 {
        router.scheduler().record_failure("mini3-local");
    }
    assert!(router.scheduler().is_open("mini3-local"));
    let state = state_with(enforce_config(100), router, Arc::new(Recorder::default()));
    let (status, response) =
        post_completion(state, &eligible_body(), &[("x-tenant-id", CANARY_TENANT)]).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "pgx-local", "{response}");
    assert_eq!(mini3.hits(), 0);
    assert_eq!(pgx.hits(), 1);
}

// ── P3: metrics ──────────────────────────────────────────────────────────────────────────────

fn metric_line<'a>(body: &'a str, family: &str, labels: &[&str]) -> Option<&'a str> {
    body.lines().find(|line| {
        !line.starts_with('#')
            && line.starts_with(family)
            && labels.iter().all(|label| line.contains(*label))
    })
}

/// @verify=HC.10
#[tokio::test]
async fn hc10_canary_metrics_are_per_provider_and_bounded() {
    preseed(&[]);
    let mini3 = start_provider("mini3-local", 200, Duration::ZERO).await;
    let pgx = start_provider("pgx-local", 200, Duration::ZERO).await;
    let state = state_with(
        enforce_config(100),
        router_service(catalog(mini3.address, pgx.address)),
        Arc::new(Recorder::default()),
    );
    let (status, _) =
        post_completion(state, &eligible_body(), &[("x-tenant-id", CANARY_TENANT)]).await;
    assert_eq!(status, StatusCode::OK);

    let mini3_fail = start_provider("mini3-local", 500, Duration::ZERO).await;
    let pgx_ok = start_provider("pgx-local", 200, Duration::ZERO).await;
    let state = state_with(
        enforce_config(100),
        router_service(catalog(mini3_fail.address, pgx_ok.address)),
        Arc::new(Recorder::default()),
    );
    let (status, _) = post_completion(
        state,
        &json!({
            "model": "local-llm",
            "messages": [{"role": "user", "content": "prompt for the fallback metric"}],
            "max_tokens": 64
        }),
        &[("x-tenant-id", CANARY_TENANT)],
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let response = metrics_router()
        .oneshot(
            Request::builder()
                .uri("/metrics")
                .body(Body::empty())
                .expect("metrics request"),
        )
        .await
        .expect("metrics answers");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 4 * 1024 * 1024)
        .await
        .expect("metrics body");
    let scrape = String::from_utf8(bytes.to_vec()).expect("metrics utf8");

    assert!(
        metric_line(
            &scrape,
            "inference_router_hint_canary_attempts_total",
            &["provider=\"mini3-local\""]
        )
        .is_some(),
        "missing attempts series\n{scrape}"
    );
    assert!(
        metric_line(
            &scrape,
            "inference_router_hint_canary_served_total",
            &["provider=\"mini3-local\"", "fallback=\"false\""]
        )
        .is_some(),
        "missing served success series\n{scrape}"
    );
    assert!(
        metric_line(
            &scrape,
            "inference_router_hint_canary_served_total",
            &["provider=\"pgx-local\"", "fallback=\"true\""]
        )
        .is_some(),
        "missing served fallback series\n{scrape}"
    );
    assert!(
        metric_line(
            &scrape,
            "inference_router_hint_canary_fallbacks_total",
            &["from=\"mini3-local\"", "to=\"pgx-local\""]
        )
        .is_some(),
        "missing fallback series\n{scrape}"
    );
    assert!(
        metric_line(
            &scrape,
            "inference_router_hint_canary_errors_total",
            &["provider=\"mini3-local\"", "reason=\"upstream_5xx\""]
        )
        .is_some(),
        "missing error series\n{scrape}"
    );
    assert!(
        metric_line(
            &scrape,
            "inference_router_hint_canary_latency_seconds_count",
            &["provider=\"mini3-local\""]
        )
        .is_some(),
        "missing latency series\n{scrape}"
    );
    assert!(
        !scrape.contains(CANARY_TENANT),
        "tenant identifier leaked into metrics labels"
    );
}
