//! conveyor#3209 P1 — tenant services registry v2 acceptance (@verify P1.1–P1.4).
//!
//! The four scenarios of the issue's P1 part:
//!  - P1.1 a model service without a tenant row is typed `unconfigured`, no upstream call;
//!  - P1.2 migration 0232 copies `inference` → `llm_medium` and `laya` → `decision_model` with
//!    their destinations and sealed tokens;
//!  - P1.3 an `llm_small` `openai_chat` row drives the adapter and normalizes usage for the
//!    ledger (the engine ledger is also exercised through the `llm_medium` tier);
//!  - P1.4 an unsafe destination (loopback, or a rebinding connect address) is refused before
//!    any socket is opened.

mod support;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use conveyor_actions::service_endpoint::destination;
use conveyor_actions::service_endpoint::gateway::{self, ModelRegistration};
use conveyor_actions::{Authority, InvokeRequest, UsageContext};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use serde_json::{Value, json};
use uuid::Uuid;

static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const ALLOW_LOOPBACK: &str = "CONVEYOR_PROBE_ALLOW_LOOPBACK";

#[derive(Clone)]
struct Observed {
    hits: Arc<AtomicUsize>,
    path: Arc<Mutex<Option<String>>>,
    auth: Arc<Mutex<Option<String>>>,
    body: Arc<Mutex<Option<Value>>>,
    reply: Value,
}

impl Observed {
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
    fn path(&self) -> Option<String> {
        self.path.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }
    fn auth(&self) -> Option<String> {
        self.auth.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }
    fn last_body(&self) -> Option<Value> {
        self.body.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }
}

async fn stub(reply: Value) -> (String, Observed, tokio::task::JoinHandle<()>) {
    let observed = Observed {
        hits: Arc::new(AtomicUsize::new(0)),
        path: Arc::new(Mutex::new(None)),
        auth: Arc::new(Mutex::new(None)),
        body: Arc::new(Mutex::new(None)),
        reply,
    };
    let state = observed.clone();
    let app = axum::Router::new()
        .fallback(
            move |State(observed): State<Observed>,
                  uri: axum::http::Uri,
                  headers: HeaderMap,
                  Json(body): Json<Value>| {
                async move {
                    observed.hits.fetch_add(1, Ordering::SeqCst);
                    *observed.path.lock().unwrap_or_else(|p| p.into_inner()) =
                        Some(uri.path().to_owned());
                    *observed.auth.lock().unwrap_or_else(|p| p.into_inner()) = headers
                        .get(axum::http::header::AUTHORIZATION)
                        .and_then(|value| value.to_str().ok())
                        .map(str::to_owned);
                    *observed.body.lock().unwrap_or_else(|p| p.into_inner()) = Some(body);
                    Json(observed.reply.clone())
                }
            },
        )
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("address"));
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, observed, task)
}

async fn register_row(
    pg: &support::Pg,
    tenant: TenantId,
    service: &str,
    destination_url: &str,
    provider: &str,
    api_format: &str,
    model: &str,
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
    .bind(destination_url)
    .bind(provider)
    .bind(api_format)
    .bind(model)
    .execute(&pg.super_pool)
    .await
    .expect("register endpoint row");
}

fn request_with_usage(
    action: &str,
    actor: Uuid,
    input: Value,
    usage: Option<UsageContext>,
) -> InvokeRequest {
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
        usage,
        credential_alias: None,
    }
}

/// @verify=P1.1 — a tenant with no llm_medium row gets the typed unconfigured error and no
/// upstream call is made.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_model_row_is_unconfigured() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::unset_env(ALLOW_LOOPBACK);
    support::set_env("CONVEYOR_EXTERNAL_INFERENCE_URL", "http://127.0.0.1:1");
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "completions.create",
            "dev:alice",
            json!({"messages": [{"role": "user", "content": "hello"}]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "unconfigured", "{body}");

    let (status, body) = running
        .invoke(
            "service_endpoint.get",
            "dev:alice",
            json!({"service": "llm_medium"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "unconfigured");
    assert_eq!(body["output"]["token_present"], false);

    support::unset_env("CONVEYOR_EXTERNAL_INFERENCE_URL");
}

/// @verify=P1.2 — migration 0232 maps the legacy inference/laya rows and copies their sealed
/// tokens byte-for-byte to the canonical service keys.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn migration_maps_inference_and_laya() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seal_tenant_secret(&pg, alice.tenant, "inference.token", "old-inference-token").await;
    support::seal_tenant_secret(&pg, alice.tenant, "laya.token", "old-laya-token").await;
    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url, settings)
         VALUES ($1, 'inference', 'https://router.example/v1',
                 '{\"model\":\"router-model\"}'::jsonb),
                ($1, 'laya', 'https://laya.example/v1', NULL)",
    )
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("seed the pre-0232 rows");

    let old_tokens: Vec<(String, Vec<u8>)> = sqlx::query_as(
        "SELECT name, ciphertext FROM secret
          WHERE tenant_id = $1 AND name IN ('inference.token', 'laya.token')
          ORDER BY name",
    )
    .bind(alice.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the old sealed tokens");
    assert_eq!(old_tokens.len(), 2);

    // Re-run the idempotent migration body against the seeded legacy rows.
    let sql = include_str!("../../../migrations/0232_tenant_service_endpoint_v2.sql");
    sqlx::raw_sql(sql)
        .execute(&pg.owner)
        .await
        .expect("run migration 0232 over the legacy rows");

    let (destination, format, model): (String, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT destination_url, api_format, model FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'llm_medium'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("llm_medium row");
    assert_eq!(destination, "https://router.example/v1");
    assert_eq!(format.as_deref(), Some("inference_router"));
    assert_eq!(model.as_deref(), Some("router-model"));

    let (destination, format, model): (String, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT destination_url, api_format, model FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'decision_model'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("decision_model row");
    assert_eq!(destination, "https://laya.example/v1");
    assert_eq!(format.as_deref(), Some("systemone_jev"));
    assert_eq!(model.as_deref(), Some("jev-latest"));

    let new_tokens: Vec<(String, Vec<u8>)> = sqlx::query_as(
        "SELECT name, ciphertext FROM secret
          WHERE tenant_id = $1 AND name IN ('llm_medium.token', 'decision_model.token')
          ORDER BY name",
    )
    .bind(alice.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the copied sealed tokens");
    assert_eq!(
        new_tokens,
        vec![
            (
                "decision_model.token".to_owned(),
                old_tokens
                    .iter()
                    .find(|(name, _)| name == "laya.token")
                    .expect("old laya token")
                    .1
                    .clone()
            ),
            (
                "llm_medium.token".to_owned(),
                old_tokens
                    .iter()
                    .find(|(name, _)| name == "inference.token")
                    .expect("old inference token")
                    .1
                    .clone()
            ),
        ]
    );
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope the secret open");
    assert_eq!(
        conveyor_store::secret::open_named_tx(&mut tx, alice.tenant, "llm_medium.token")
            .await
            .expect("open copied inference token"),
        b"old-inference-token"
    );
    assert_eq!(
        conveyor_store::secret::open_named_tx(&mut tx, alice.tenant, "decision_model.token")
            .await
            .expect("open copied laya token"),
        b"old-laya-token"
    );
    tx.rollback().await.expect("rollback");
}

/// @verify=P1.3 — an llm_small `openai_chat` row drives the adapter, sends the provider request
/// and normalizes usage for ledger capture.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn openai_chat_adapter() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::set_env(ALLOW_LOOPBACK, "1");
    support::unset_env("CONVEYOR_EXTERNAL_INFERENCE_URL");
    let (base, observed, task) = stub(json!({
        "id": "chatcmpl-1",
        "object": "chat.completion",
        "model": "provider-served",
        "choices": [{
            "index": 0,
            "finish_reason": "stop",
            "message": {"role": "assistant", "content": "hello"}
        }],
        "usage": {
            "prompt_tokens": 5,
            "completion_tokens": 3,
            "total_tokens": 8,
            "cache_read_input_tokens": 2
        }
    }))
    .await;
    register_row(
        &pg,
        alice.tenant,
        "llm_small",
        &base,
        "acme",
        "openai_chat",
        "model-small",
    )
    .await;
    support::seal_tenant_secret(&pg, alice.tenant, "llm_small.token", "tok-small").await;

    let registration = ModelRegistration {
        service: "llm_small".to_owned(),
        destination_url: base.clone(),
        provider: Some("acme".to_owned()),
        api_format: "openai_chat".to_owned(),
        model: Some("model-small".to_owned()),
        settings: json!({}),
    };
    let output = gateway::complete(
        &registration,
        Some("tok-small"),
        &json!({"messages": [{"role": "user", "content": "hi"}]}),
    )
    .await
    .expect("the adapter call");
    assert_eq!(observed.hits(), 1);
    assert_eq!(observed.path().as_deref(), Some("/v1/chat/completions"));
    assert_eq!(observed.auth().as_deref(), Some("Bearer tok-small"));
    let sent = observed.last_body();
    assert_eq!(
        sent.as_ref().and_then(|body| body["model"].as_str()),
        Some("model-small")
    );
    assert_eq!(output["choices"][0]["message"]["content"], "hello");
    assert_eq!(output["usage"]["prompt_tokens"], 5);
    assert_eq!(output["usage"]["completion_tokens"], 3);
    assert_eq!(output["usage"]["total_tokens"], 8);
    assert_eq!(output["usage"]["cache_read_input_tokens"], 2);
    let captured = conveyor_domain::inference::capture(Some("model-small"), &output, None);
    assert_eq!(captured.model, "model-small");
    assert_eq!(captured.served_model.as_deref(), Some("provider-served"));
    assert_eq!(captured.usage.expect("usage").total_tokens, 8);
    assert_eq!(captured.cache_status.as_str(), "hit");

    // Through the engine, the same adapter feeds one normalized `inference_call` row.
    register_row(
        &pg,
        alice.tenant,
        "llm_medium",
        &base,
        "acme",
        "openai_chat",
        "model-medium",
    )
    .await;
    support::seal_tenant_secret(&pg, alice.tenant, "llm_medium.token", "tok-medium").await;
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        alice.tenant,
        request_with_usage(
            "completions.create",
            alice.user_id,
            json!({"messages": [{"role": "user", "content": "hello"}]}),
            Some(UsageContext {
                caller_kind: CallerKind::Other,
                run_id: None,
                run_step_id: None,
                conversation_turn_id: None,
                eval_run_id: None,
                prompt_ref: None,
                prompt_version: None,
                prompt_sha256: None,
                call_role: None,
                correlation_id: Some("corr-v2".to_owned()),
                benchmark_case_id: None,
            }),
        ),
    )
    .await
    .expect("the engine completion");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let row: (i32, i32, i32, i32, String, Option<String>, String) = sqlx::query_as(
        "SELECT prompt_tokens, completion_tokens, total_tokens, cache_read_input_tokens,
                model, served_model, cache_status
           FROM inference_call
          WHERE tenant_id = $1
          ORDER BY created_at DESC LIMIT 1",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the ledger row");
    assert_eq!(row.0, 5);
    assert_eq!(row.1, 3);
    assert_eq!(row.2, 8);
    assert_eq!(row.3, 2);
    assert_eq!(row.4, "model-medium");
    assert_eq!(row.5.as_deref(), Some("provider-served"));
    assert_eq!(row.6, "hit");

    task.abort();
    support::unset_env(ALLOW_LOOPBACK);
}

/// @verify=P1.4 — an unsafe destination is refused before connect: a loopback row on the call
/// path issues no request, and a rebinding connect address is refused `dns_rebinding`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn destination_guard_refuses_rebinding() {
    let _serial = SERIAL.lock().await;
    support::unset_env(ALLOW_LOOPBACK);

    let allow_initial: Vec<std::net::IpAddr> = vec!["93.184.216.34".parse().expect("public")];
    let connect = vec!["169.254.169.254".parse().expect("metadata")];
    let refused = destination::evaluate(
        "https://rebind.example.com/v1",
        &allow_initial,
        Some(&connect),
    )
    .expect_err("a rebinding connect address is refused");
    assert_eq!(refused.reason_code, "dns_rebinding");

    let loopback = destination::evaluate(
        "https://127.0.0.1/v1",
        &["127.0.0.1".parse().expect("loopback")],
        None,
    )
    .expect_err("loopback is refused");
    assert_eq!(loopback.reason_code, "loopback");

    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, observed, task) = stub(json!({
        "choices": [{"message": {"role": "assistant", "content": "should not happen"}}]
    }))
    .await;
    register_row(
        &pg,
        alice.tenant,
        "llm_medium",
        &base,
        "acme",
        "openai_chat",
        "model-medium",
    )
    .await;
    support::seal_tenant_secret(&pg, alice.tenant, "llm_medium.token", "tok-medium").await;

    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        alice.tenant,
        request_with_usage(
            "completions.create",
            alice.user_id,
            json!({"messages": [{"role": "user", "content": "hi"}]}),
            None,
        ),
    )
    .await
    .expect_err("the loopback destination is refused before connect");
    assert_eq!(outcome.status, 422);
    assert_eq!(outcome.code, "destination_not_allowed");
    assert_eq!(
        observed.hits(),
        0,
        "no request reached the unsafe destination"
    );

    task.abort();
}
