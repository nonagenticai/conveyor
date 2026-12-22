//! conveyor#3209 P1: the engine resolves canonical tenant registrations only — a missing model
//! row is typed `unconfigured` with no environment fallback and no upstream call; a registered
//! `openai_chat`/`systemone_jev` row drives the format adapter with the canonical credential.

use crate::support;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use conveyor_actions::{Authority, InvokeRequest};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use uuid::Uuid;

static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const INFERENCE_ENV: &str = "CONVEYOR_EXTERNAL_INFERENCE_URL";
const LAYA_ENV: &str = "CONVEYOR_EXTERNAL_LAYA_URL";
const ALLOW_LOOPBACK: &str = "CONVEYOR_PROBE_ALLOW_LOOPBACK";

struct Recorder {
    hits: AtomicUsize,
    auth: Mutex<Option<String>>,
    path: Mutex<Option<String>>,
    body: Mutex<Option<Value>>,
    reply: Value,
}

struct Marker {
    base: String,
    recorder: Arc<Recorder>,
    task: tokio::task::JoinHandle<()>,
}

impl Marker {
    async fn start(reply: Value) -> Marker {
        let recorder = Arc::new(Recorder {
            hits: AtomicUsize::new(0),
            auth: Mutex::new(None),
            path: Mutex::new(None),
            body: Mutex::new(None),
            reply,
        });
        let app = axum::Router::new()
            .fallback(answer)
            .with_state(recorder.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the marker stub");
        let addr = listener.local_addr().expect("marker address");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Marker {
            base: format!("http://{addr}"),
            recorder,
            task,
        }
    }

    fn hits(&self) -> usize {
        self.recorder.hits.load(Ordering::SeqCst)
    }
    fn auth(&self) -> Option<String> {
        self.recorder
            .auth
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }
    fn path(&self) -> Option<String> {
        self.recorder
            .path
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }
    fn body(&self) -> Option<Value> {
        self.recorder
            .body
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }
}

impl Drop for Marker {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn answer(
    State(recorder): State<Arc<Recorder>>,
    uri: axum::http::Uri,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Json<Value> {
    recorder.hits.fetch_add(1, Ordering::SeqCst);
    *recorder.path.lock().unwrap_or_else(|p| p.into_inner()) = Some(uri.path().to_owned());
    *recorder.body.lock().unwrap_or_else(|p| p.into_inner()) = Some(body);
    *recorder.auth.lock().unwrap_or_else(|p| p.into_inner()) = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    Json(recorder.reply.clone())
}

async fn register_model_row(
    pg: &support::Pg,
    tenant: TenantId,
    service: &str,
    destination: &str,
    provider: &str,
    api_format: &str,
    model: Option<&str>,
) {
    sqlx::query(
        "INSERT INTO tenant_service_endpoint
            (tenant_id, service, destination_url, provider, api_format, model)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (tenant_id, service) DO UPDATE
            SET destination_url = excluded.destination_url,
                provider = excluded.provider,
                api_format = excluded.api_format,
                model = excluded.model",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .bind(destination)
    .bind(provider)
    .bind(api_format)
    .bind(model)
    .execute(&pg.super_pool)
    .await
    .expect("register the test model endpoint");
}

fn request(action: &str, actor: Uuid, input: Value, alias: Option<&str>) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: conveyor_auth::ScopePolicy::default(),
        authority: Authority::Role,
        request_id: None,
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: alias.map(str::to_owned),
    }
}

/// Completion answer with OpenAI-shaped usage.
fn completion(content: &str, model: &str) -> Value {
    json!({
        "id": "chatcmpl-test",
        "object": "chat.completion",
        "model": model,
        "choices": [{"index": 0, "finish_reason": "stop",
                     "message": {"role": "assistant", "content": content}}],
        "usage": {"prompt_tokens": 5, "completion_tokens": 3, "total_tokens": 8}
    })
}

/// @verify=TSVC.ENGINE.P1.1 — a model service without a tenant row is typed `unconfigured`, the deployment
/// environment variable is ignored, and no upstream call is made.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_model_row_is_unconfigured_and_env_is_ignored() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let platform = Marker::start(completion("hi", "platform")).await;
    support::set_env(INFERENCE_ENV, &platform.base);
    support::set_env(LAYA_ENV, &platform.base);
    support::unset_env(ALLOW_LOOPBACK);
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "completions.create",
            "dev:alice",
            json!({"messages": [{"role": "user", "content": "hi"}]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "unconfigured", "{body}");
    assert_eq!(
        platform.hits(),
        0,
        "the deployment env must not supply a model destination"
    );

    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        alice.tenant,
        request(
            "laya.judge",
            alice.user_id,
            json!({
                "model": "jev-latest",
                "state": "x",
                "questions": {"accept": {
                    "type": "score",
                    "instructions": "judge",
                    "criteria": ["rejected", "accepted"]
                }}
            }),
            None,
        ),
    )
    .await
    .expect_err("a missing decision_model row is unconfigured");
    assert_eq!(outcome.status, 503);
    assert_eq!(outcome.code, "unconfigured");
    assert_eq!(platform.hits(), 0);

    support::unset_env(INFERENCE_ENV);
    support::unset_env(LAYA_ENV);
}

/// @verify=TSVC.ENGINE.P1.3 — an llm_medium `openai_chat` row serves `completions.create` through its
/// adapter: provider path, bearer, registered model and normalized completion answer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_tenant_row_serves_the_tier_through_the_openai_adapter() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let provider = Marker::start(completion("hello", "provider-served")).await;
    support::set_env(ALLOW_LOOPBACK, "1");
    register_model_row(
        &pg,
        alice.tenant,
        "llm_medium",
        &provider.base,
        "acme",
        "openai_chat",
        Some("model-name"),
    )
    .await;
    support::seal_tenant_secret(&pg, alice.tenant, "llm_medium.token", "tenant-token").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "completions.create",
            "dev:alice",
            json!({"messages": [{"role": "user", "content": "hi"}]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["choices"][0]["message"]["content"], "hello");
    assert_eq!(provider.hits(), 1);
    assert_eq!(provider.path().as_deref(), Some("/v1/chat/completions"));
    assert_eq!(provider.auth().as_deref(), Some("Bearer tenant-token"));
    let sent = provider.body();
    assert_eq!(
        sent.as_ref().and_then(|body| body["model"].as_str()),
        Some("model-name"),
        "the tier's registered model is sent to the provider"
    );

    // The run's credential_alias wins over the tenant's canonical token.
    support::seal_tenant_secret(&pg, alice.tenant, "run.alias", "alias-token").await;
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        alice.tenant,
        request(
            "completions.create",
            alice.user_id,
            json!({"messages": [{"role": "user", "content": "hi again"}]}),
            Some("run.alias"),
        ),
    )
    .await
    .expect("the aliased completion");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(provider.auth().as_deref(), Some("Bearer alias-token"));

    support::unset_env(ALLOW_LOOPBACK);
}

/// @verify=TSVC.ENGINE.P1.2 — the canonical `decision_model` row with `systemone_jev` serves `laya.judge`
/// on `/v1/systemone` with the canonical token.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_decision_model_row_serves_systemone_jev() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let decision = Marker::start(json!({
        "answers": {"accept": {"score": 0.9, "reason": "fine"}}
    }))
    .await;
    support::set_env(ALLOW_LOOPBACK, "1");
    register_model_row(
        &pg,
        alice.tenant,
        "decision_model",
        &decision.base,
        "systemone",
        "systemone_jev",
        Some("jev-latest"),
    )
    .await;
    support::seal_tenant_secret(&pg, alice.tenant, "decision_model.token", "decision-token").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "laya.judge",
            "dev:alice",
            json!({
                "model": "jev-latest",
                "state": "the output",
                "questions": {"accept": {
                    "type": "score",
                    "instructions": "judge",
                    "criteria": ["rejected", "accepted"]
                }}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["answers"]["accept"]["score"], 0.9);
    assert_eq!(decision.hits(), 1);
    assert_eq!(decision.path().as_deref(), Some("/v1/systemone"));
    assert_eq!(decision.auth().as_deref(), Some("Bearer decision-token"));
    let sent = decision.body();
    assert_eq!(
        sent.as_ref().and_then(|body| body["model"].as_str()),
        Some("jev-latest")
    );

    support::unset_env(ALLOW_LOOPBACK);
}

/// @verify=TOKEN-CANONICAL.P2.5 — invoke resolves the fresh canonical tenant credential
/// (`llm_medium.token` / `decision_model.token`) over a stale legacy alias (`inference.token` /
/// `laya.token`) that migration 0232 copied and migration 0239 drops.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_canonical_fresh_token_wins_over_a_stale_legacy_alias() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let provider = Marker::start(completion("hello", "provider-served")).await;
    let decision = Marker::start(json!({
        "answers": {"accept": {"score": 0.9, "reason": "fine"}}
    }))
    .await;
    support::set_env(ALLOW_LOOPBACK, "1");
    register_model_row(
        &pg,
        alice.tenant,
        "llm_medium",
        &provider.base,
        "acme",
        "openai_chat",
        Some("model-name"),
    )
    .await;
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "inference.token",
        "stale-legacy-inference",
    )
    .await;
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "llm_medium.token",
        "fresh-canonical-medium",
    )
    .await;
    register_model_row(
        &pg,
        alice.tenant,
        "decision_model",
        &decision.base,
        "systemone",
        "systemone_jev",
        Some("jev-latest"),
    )
    .await;
    support::seal_tenant_secret(&pg, alice.tenant, "laya.token", "stale-legacy-laya").await;
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "decision_model.token",
        "fresh-canonical-decision",
    )
    .await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "completions.create",
            "dev:alice",
            json!({"messages": [{"role": "user", "content": "hi"}]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(provider.hits(), 1);
    assert_eq!(
        provider.auth().as_deref(),
        Some("Bearer fresh-canonical-medium"),
        "the canonical llm_medium.token is sent instead of the stale inference.token"
    );

    let (status, body) = running
        .invoke(
            "laya.judge",
            "dev:alice",
            json!({
                "model": "jev-latest",
                "state": "the output",
                "questions": {"accept": {
                    "type": "score",
                    "instructions": "judge",
                    "criteria": ["rejected", "accepted"]
                }}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(decision.hits(), 1);
    assert_eq!(
        decision.auth().as_deref(),
        Some("Bearer fresh-canonical-decision"),
        "the canonical decision_model.token is sent instead of the stale laya.token"
    );

    support::unset_env(ALLOW_LOOPBACK);
}

/// The legacy alias secret names (`inference.token` / `laya.token`) are not a runtime fallback:
/// after migration 0239 only the canonical `llm_medium.token` / `decision_model.token` rows are
/// read, and a legacy alias alone never supplies a bearer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn legacy_alias_secrets_are_not_a_runtime_fallback() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let provider = Marker::start(completion("hello", "provider-served")).await;
    let decision = Marker::start(json!({
        "answers": {"accept": {"score": 0.9, "reason": "fine"}}
    }))
    .await;
    support::set_env(ALLOW_LOOPBACK, "1");
    register_model_row(
        &pg,
        alice.tenant,
        "llm_medium",
        &provider.base,
        "acme",
        "openai_chat",
        Some("model-name"),
    )
    .await;
    register_model_row(
        &pg,
        alice.tenant,
        "decision_model",
        &decision.base,
        "systemone",
        "systemone_jev",
        Some("jev-latest"),
    )
    .await;
    support::seal_tenant_secret(&pg, alice.tenant, "inference.token", "legacy-inference").await;
    support::seal_tenant_secret(&pg, alice.tenant, "laya.token", "legacy-laya").await;
    let running = support::Running::start(&pg).await;

    // laya.judge requires its credential: the legacy laya.token row is not a fallback.
    let (status, body) = running
        .invoke(
            "laya.judge",
            "dev:alice",
            json!({
                "model": "jev-latest",
                "state": "the output",
                "questions": {"accept": {
                    "type": "score",
                    "instructions": "judge",
                    "criteria": ["rejected", "accepted"]
                }}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "unconfigured", "{body}");
    assert_eq!(
        decision.hits(),
        0,
        "the legacy laya.token row must not supply the decision-model bearer"
    );

    // completions.create is auth_optional: with no canonical token it calls unauthenticated, never
    // with the dropped legacy inference.token value.
    let (status, body) = running
        .invoke(
            "completions.create",
            "dev:alice",
            json!({"messages": [{"role": "user", "content": "hi"}]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(provider.hits(), 1);
    assert_eq!(
        provider.auth(),
        None,
        "the legacy inference.token row must not be sent as the bearer"
    );

    support::unset_env(ALLOW_LOOPBACK);
}
