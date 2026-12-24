//! conveyor#3209 P1 — tenant services registry v2 acceptance (@verify TSVC.P1.1–TSVC.P1.4).
//!
//! The four scenarios of the issue's P1 part:
//!  - P1.1 a model service without a tenant row is typed `unconfigured`, no upstream call;
//!  - P1.2 migration 0232 copies `inference` → `llm_medium` and `laya` → `decision_model` with
//!    their destinations and sealed tokens;
//!  - P1.3 an `llm_small` `openai_chat` row drives the adapter and normalizes usage for the
//!    ledger (the engine ledger is also exercised through the `llm_medium` tier);
//!  - P1.4 an unsafe destination (loopback, or a rebinding connect address) is refused before
//!    any socket is opened.

use crate::support;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use conveyor_actions::integrations::slot_sync;
use conveyor_actions::integrations::strata_dependency::{self, StrataService};
use conveyor_actions::service_endpoint::destination;
use conveyor_actions::service_endpoint::gateway::{self, ModelRegistration};
use conveyor_actions::{Authority, InvokeRequest, UsageContext};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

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

/// @verify=TSVC.P1.1 — a tenant with no llm_medium row gets the typed unconfigured error and no
/// upstream call is made.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_model_row_is_unconfigured() {
    let _serial = support::PROBE_ENV.lock().await;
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

/// @verify=TSVC.P1.2 — migration 0232 maps the legacy inference/laya rows and copies their sealed
/// tokens byte-for-byte to the canonical service keys.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn migration_maps_inference_and_laya() {
    let _serial = support::PROBE_ENV.lock().await;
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

    let (destination, provider, format, model, settings): (
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<Value>,
    ) = sqlx::query_as(
        "SELECT destination_url, provider, api_format, model, settings
           FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'llm_medium'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("llm_medium row");
    assert_eq!(destination, "https://router.example/v1");
    assert_eq!(provider.as_deref(), Some("inference_router"));
    assert_eq!(format.as_deref(), Some("inference_router"));
    assert_eq!(model.as_deref(), Some("router-model"));
    assert_eq!(
        settings, None,
        "the legacy model setting moved to the top level"
    );

    let (destination, provider, format, model, settings): (
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<Value>,
    ) = sqlx::query_as(
        "SELECT destination_url, provider, api_format, model, settings
           FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'decision_model'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("decision_model row");
    assert_eq!(destination, "https://laya.example/v1");
    assert_eq!(provider.as_deref(), Some("systemone"));
    assert_eq!(format.as_deref(), Some("systemone_jev"));
    assert_eq!(model.as_deref(), Some("jev-latest"));
    assert_eq!(settings, None);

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

/// The migration backfill produces valid v2 rows: closed settings keep only their v2 keys,
/// provider/model move to the top level, and the legacy `llm` / `llm.token` aliases land on
/// `llm_medium` like `inference` did.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn migration_normalises_legacy_llm_and_closed_settings() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    support::seal_tenant_secret(&pg, bob.tenant, "llm.token", "old-llm-token").await;

    for (service, destination, settings) in [
        (
            "tts",
            "https://tts.example/",
            json!({"voice": "alloy", "language": "en-US", "model": "tts-1"}),
        ),
        (
            "image_gen",
            "https://image.example/",
            json!({"size": "1024x1024", "model": "img-1"}),
        ),
        (
            "video_gen",
            "https://video.example/v1",
            json!({"provider": "kling", "model": "vid-1"}),
        ),
        (
            "llm_medium",
            "https://router-canonical.example/v1",
            json!({"provider": "acme", "model": "m1"}),
        ),
    ] {
        sqlx::query(
            "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url, settings)
             VALUES ($1, $2, $3, $4)",
        )
        .bind(alice.tenant_id)
        .bind(service)
        .bind(destination)
        .bind(settings)
        .execute(&pg.super_pool)
        .await
        .expect("seed the legacy settings row");
    }
    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url, settings)
         VALUES ($1, 'llm', 'https://legacy-llm.example/v1', $2)",
    )
    .bind(bob.tenant_id)
    .bind(json!({"model": "alias-model"}))
    .execute(&pg.super_pool)
    .await
    .expect("seed the legacy llm alias row");

    let sql = include_str!("../../../migrations/0232_tenant_service_endpoint_v2.sql");
    for run in 0..2 {
        sqlx::raw_sql(sql)
            .execute(&pg.owner)
            .await
            .unwrap_or_else(|error| panic!("run migration 0232 (pass {run}): {error}"));
    }

    let (model, settings): (Option<String>, Option<Value>) = sqlx::query_as(
        "SELECT model, settings FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'tts'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("tts row");
    assert_eq!(model.as_deref(), Some("tts-1"));
    assert_eq!(
        settings,
        Some(json!({"voice": "alloy", "language": "en-US"}))
    );

    let (model, settings): (Option<String>, Option<Value>) = sqlx::query_as(
        "SELECT model, settings FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'image_gen'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("image_gen row");
    assert_eq!(model.as_deref(), Some("img-1"));
    assert_eq!(settings, Some(json!({"size": "1024x1024"})));

    let (provider, model, settings, format): (
        Option<String>,
        Option<String>,
        Option<Value>,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT provider, model, settings, api_format FROM tenant_service_endpoint
              WHERE tenant_id = $1 AND service = 'video_gen'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("video_gen row");
    assert_eq!(provider.as_deref(), Some("kling"));
    assert_eq!(model.as_deref(), Some("vid-1"));
    assert_eq!(settings, None);
    assert_eq!(format.as_deref(), Some("/v1/videos"));

    let (provider, model, settings): (Option<String>, Option<String>, Option<Value>) =
        sqlx::query_as(
            "SELECT provider, model, settings FROM tenant_service_endpoint
              WHERE tenant_id = $1 AND service = 'llm_medium'",
        )
        .bind(alice.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("canonical llm_medium row");
    assert_eq!(provider.as_deref(), Some("acme"));
    assert_eq!(model.as_deref(), Some("m1"));
    assert_eq!(settings, None);

    let (destination, provider, format, model, settings): (
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<Value>,
    ) = sqlx::query_as(
        "SELECT destination_url, provider, api_format, model, settings
           FROM tenant_service_endpoint
          WHERE tenant_id = $1 AND service = 'llm_medium'",
    )
    .bind(bob.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("llm alias row migrated to llm_medium");
    assert_eq!(destination, "https://legacy-llm.example/v1");
    assert_eq!(provider.as_deref(), Some("inference_router"));
    assert_eq!(format.as_deref(), Some("inference_router"));
    assert_eq!(model.as_deref(), Some("alias-model"));
    assert_eq!(settings, None);

    let mut tx = conveyor_store::begin_scoped(&pg.runtime, bob.tenant)
        .await
        .expect("scope the secret open");
    assert_eq!(
        conveyor_store::secret::open_named_tx(&mut tx, bob.tenant, "llm_medium.token")
            .await
            .expect("open copied llm token"),
        b"old-llm-token"
    );
    tx.rollback().await.expect("rollback");
}

/// @verify=TSVC.P1.3 — an llm_small `openai_chat` row drives the adapter, sends the provider request
/// and normalizes usage for ledger capture.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn openai_chat_adapter() {
    let _serial = support::PROBE_ENV.lock().await;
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
        None,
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

/// @verify=TSVC.P1.4 — an unsafe destination is refused before connect: a loopback row on the call
/// path issues no request, and a rebinding connect address is refused `dns_rebinding`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn destination_guard_refuses_rebinding() {
    let _serial = support::PROBE_ENV.lock().await;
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
    support::unset_env(ALLOW_LOOPBACK);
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

// ── P2: uniform strata dependency and provider-slot sync ─────────────────────────────────────

const RAG_URL_ENV: &str = "CONVEYOR_EXTERNAL_STRATA_RAG_URL";
const INGEST_URL_ENV: &str = "CONVEYOR_STRATA_INGEST_URL";
const LICENCES_ENV: &str = "LICENCES_BASE_URL";
const PACK_LEAF: &str = "0195f48b-d000-7000-8000-0000000000bb";

type HeaderRequest = (String, HashMap<String, String>);

#[derive(Clone, Default)]
struct HeaderCapture {
    hits: Arc<AtomicUsize>,
    requests: Arc<Mutex<Vec<HeaderRequest>>>,
}

fn header_map(headers: &HeaderMap) -> HashMap<String, String> {
    headers
        .iter()
        .filter_map(|(name, value)| {
            value
                .to_str()
                .ok()
                .map(|value| (name.as_str().to_owned(), value.to_owned()))
        })
        .collect()
}

impl HeaderCapture {
    fn record(&self, path: &str, headers: &HeaderMap) {
        self.hits.fetch_add(1, Ordering::SeqCst);
        self.requests
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push((path.to_owned(), header_map(headers)));
    }
}

async fn header_pack_stores(
    State(state): State<HeaderCapture>,
    uri: axum::http::Uri,
    headers: HeaderMap,
) -> Json<Value> {
    state.record(uri.path(), &headers);
    Json(json!({"stores": [{"id": PACK_LEAF, "kind": "leaf"}]}))
}

async fn header_query(
    State(state): State<HeaderCapture>,
    uri: axum::http::Uri,
    headers: HeaderMap,
    Json(_body): Json<Value>,
) -> Json<Value> {
    state.record(uri.path(), &headers);
    Json(json!({"results": [{"id": "hit-1", "text": "the answer"}]}))
}

async fn header_strata_stub() -> (String, HeaderCapture, tokio::task::JoinHandle<()>) {
    let capture = HeaderCapture::default();
    let app = axum::Router::new()
        .route(
            "/api/platform/packs/{key}/{version}/stores",
            axum::routing::get(header_pack_stores),
        )
        .route("/api/query", axum::routing::post(header_query))
        .with_state(capture.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind header stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, capture, task)
}

async fn hit_counter_stub() -> (String, Arc<AtomicUsize>, tokio::task::JoinHandle<()>) {
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let app = axum::Router::new().fallback(move || {
        let counter = counter.clone();
        async move {
            counter.fetch_add(1, Ordering::SeqCst);
            Json(json!({"stores": [], "results": []}))
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind hit stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits, task)
}

async fn bind_seeded_capability(pg: &support::Pg, running: &support::Running) -> String {
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the capability catalogue seed");
    let (status, body) = running
        .invoke(
            "capabilities.list",
            "dev:alice",
            json!({"limit": 50}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let capability = body["output"]["items"][0]["id"]
        .as_str()
        .expect("a seeded capability")
        .to_owned();
    let (status, body) = running
        .invoke(
            "capabilities.bind_knowledge",
            "dev:alice",
            json!({
                "capability_id": capability,
                "pack_key": "design",
                "pack_version": 1,
                "required": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    capability
}

#[derive(Clone, Default)]
struct LicenceStub {
    hits: Arc<AtomicUsize>,
    calls: Arc<Mutex<Vec<String>>>,
    token: String,
    refuse: bool,
}

impl LicenceStub {
    fn new(token: &str, refuse: bool) -> Self {
        Self {
            token: token.to_owned(),
            refuse,
            ..Self::default()
        }
    }
}

async fn licence_mint(
    State(state): State<LicenceStub>,
    uri: axum::http::Uri,
) -> (axum::http::StatusCode, Json<Value>) {
    state.hits.fetch_add(1, Ordering::SeqCst);
    state
        .calls
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(uri.to_string());
    if state.refuse {
        return (
            axum::http::StatusCode::FORBIDDEN,
            Json(json!({"detail": "no active licence"})),
        );
    }
    (
        axum::http::StatusCode::OK,
        Json(json!({
            "token": state.token,
            "expires_at": "2030-01-01T00:00:00Z",
            "license_id": "lic-strata"
        })),
    )
}

async fn licence_stub(
    token: &str,
    refuse: bool,
) -> (String, LicenceStub, tokio::task::JoinHandle<()>) {
    let state = LicenceStub::new(token, refuse);
    let app = axum::Router::new()
        .route(
            "/internal/tenants/{tenant}/bundle-token",
            axum::routing::post(licence_mint),
        )
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind licence stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, state, task)
}

/// @verify=TSVC.P2.1 — a tenant `strata_rag` row wins over the deployment URL, and every call
/// carries the tenant token plus `X-Tenant-Id`, `X-App-Id: conveyor` and the subject's
/// `X-Actor-Id`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strata_override_precedence() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (tenant_base, capture, tenant_task) = header_strata_stub().await;
    let (deployment_base, deployment_hits, deployment_task) = hit_counter_stub().await;

    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url)
         VALUES ($1, 'strata_rag', $2)",
    )
    .bind(alice.tenant_id)
    .bind(&tenant_base)
    .execute(&pg.super_pool)
    .await
    .expect("register the tenant strata_rag row");
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "strata_rag.token",
        "tenant-override-token",
    )
    .await;
    support::set_env(RAG_URL_ENV, &deployment_base);
    support::unset_env(LICENCES_ENV);
    strata_dependency::clear_minted_token_cache();

    let running = support::Running::start(&pg).await;
    let capability = bind_seeded_capability(&pg, &running).await;
    let (status, body) = running
        .invoke(
            "knowledge.query",
            "dev:alice",
            json!({"capability_id": capability, "query": "what is the answer", "top_k": 3}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["hits"][0]["text"], "the answer", "{body}");

    assert_eq!(
        deployment_hits.load(Ordering::SeqCst),
        0,
        "the tenant row destination wins; the deployment URL is never dialled"
    );
    let requests = capture
        .requests
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    assert!(
        !requests.is_empty(),
        "the tenant destination received the calls"
    );
    assert!(
        requests.iter().any(|(path, _)| path == "/api/query"),
        "the query reached the tenant override: {requests:?}"
    );
    let tenant_header = alice.tenant_id.to_string();
    let actor_header = alice.user_id.to_string();
    for (path, headers) in &requests {
        assert_eq!(
            headers.get("authorization").map(String::as_str),
            Some("Bearer tenant-override-token"),
            "tenant token header on {path}: {headers:?}"
        );
        assert_eq!(
            headers.get("x-tenant-id").map(String::as_str),
            Some(tenant_header.as_str()),
            "tenant header on {path}: {headers:?}"
        );
        assert_eq!(
            headers.get("x-app-id").map(String::as_str),
            Some("conveyor"),
            "app header on {path}: {headers:?}"
        );
        assert_eq!(
            headers.get("x-actor-id").map(String::as_str),
            Some(actor_header.as_str()),
            "the subject uuid is the actor on {path}: {headers:?}"
        );
    }

    tenant_task.abort();
    deployment_task.abort();
    support::unset_env(RAG_URL_ENV);
}

/// @verify=TSVC.P2.2 — a second slot sync without a new token omits `api_key` so strata keeps its
/// stored embedding provider secret.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn slot_sync_keeps_secret() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, providers, providers_task) = providers_stub().await;
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "strata_rag.token",
        "strata-platform-token",
    )
    .await;
    support::set_env(RAG_URL_ENV, &base);
    support::unset_env(LICENCES_ENV);
    strata_dependency::clear_minted_token_cache();

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "embedding",
                "destination_url": "https://embed.example/v1",
                "api_format": "openai_embeddings",
                "model": "embed-model",
                "token": "sk-embed-secret",
                "settings": {"dimensions": 1024},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        pending_slot_rows(&pg, alice.tenant_id, "embedding").await,
        1
    );

    let first = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
        .await
        .expect("first slot sync");
    assert!(first.failed.is_empty(), "{first:?}");
    assert_eq!(first.outcomes.len(), 1, "{first:?}");
    assert_eq!(first.outcomes[0].owner, "strata_rag");
    assert_eq!(first.outcomes[0].slot, "embed");
    assert!(first.outcomes[0].api_key_sent, "{first:?}");
    assert_eq!(
        providers.secret_of("embed").as_deref(),
        Some("sk-embed-secret")
    );
    let first_put = providers.last_put();
    assert_eq!(
        first_put["embed"]["api_key"],
        json!("sk-embed-secret"),
        "{first_put}"
    );
    assert_eq!(
        first_put["embed"]["base_url"],
        json!("https://embed.example/v1")
    );
    assert_eq!(first_put["embed"]["dialect"], json!("openai"));
    assert_eq!(first_put["embed"]["model"], json!("embed-model"));
    assert_eq!(first_put["embed"]["dims"], json!(1024));

    // Save again without a token (the stored tenant secret is preserved). The trigger enqueues
    // a new pending row; the slot sync must omit `api_key`.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "embedding",
                "destination_url": "https://embed.example/v1",
                "api_format": "openai_embeddings",
                "model": "embed-model-2",
                "settings": {"dimensions": 1024},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["token_present"], true, "{body}");
    assert_eq!(
        pending_slot_rows(&pg, alice.tenant_id, "embedding").await,
        1
    );

    let second = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
        .await
        .expect("second slot sync");
    assert!(second.failed.is_empty(), "{second:?}");
    assert_eq!(second.outcomes.len(), 1, "{second:?}");
    assert!(
        !second.outcomes[0].api_key_sent,
        "the unchanged token must not be resent: {second:?}"
    );
    let second_put = providers.last_put();
    assert!(
        second_put["embed"].get("api_key").is_none(),
        "the PUT body must omit api_key: {second_put}"
    );
    assert_eq!(second_put["embed"]["model"], json!("embed-model-2"));
    assert_eq!(
        providers.secret_of("embed").as_deref(),
        Some("sk-embed-secret"),
        "strata kept the stored provider secret"
    );

    providers_task.abort();
    support::unset_env(RAG_URL_ENV);
}

/// A delete and a `clear_token` on a slot-synced service both enqueue an update that removes
/// the tenant provider registration (`null`), following the contract's clear semantics.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn slot_sync_clear_and_delete_remove_registration() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, providers, providers_task) = providers_stub().await;
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "strata_rag.token",
        "strata-platform-token",
    )
    .await;
    support::set_env(RAG_URL_ENV, &base);
    support::unset_env(LICENCES_ENV);
    strata_dependency::clear_minted_token_cache();

    let running = support::Running::start(&pg).await;
    let set = |token: Option<&str>, clear: bool| {
        let mut body = json!({
            "service": "embedding",
            "destination_url": "https://embed.example/v1",
            "api_format": "openai_embeddings",
            "model": "embed-model",
            "settings": {"dimensions": 1024},
        });
        if let Some(token) = token {
            body["token"] = json!(token);
        }
        if clear {
            body["clear_token"] = json!(true);
        }
        body
    };
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            set(Some("sk-embed-secret"), false),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let first = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
        .await
        .expect("first sync");
    assert!(!first.outcomes[0].cleared, "{first:?}");

    let (status, body) = running
        .invoke(
            "service_endpoint.delete",
            "dev:alice",
            json!({"service": "embedding"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        pending_slot_rows(&pg, alice.tenant_id, "embedding").await,
        1
    );
    let deleted = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
        .await
        .expect("delete sync");
    assert!(deleted.outcomes[0].cleared, "{deleted:?}");
    assert_eq!(providers.last_put()["embed"], Value::Null);
    assert_eq!(providers.secret_of("embed"), None);

    // Save again, sync, then clear the token while the row remains.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            set(Some("sk-embed-secret-2"), false),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let restored = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
        .await
        .expect("restored sync");
    assert!(!restored.outcomes[0].cleared, "{restored:?}");
    assert_eq!(
        pending_slot_rows(&pg, alice.tenant_id, "embedding").await,
        0
    );

    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            set(None, true),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["token_present"], false, "{body}");
    assert_eq!(
        pending_slot_rows(&pg, alice.tenant_id, "embedding").await,
        1
    );
    let cleared = slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
        .await
        .expect("clear sync");
    assert!(cleared.outcomes[0].cleared, "{cleared:?}");
    assert_eq!(providers.last_put()["embed"], Value::Null);
    assert_eq!(providers.secret_of("embed"), None);

    providers_task.abort();
    support::unset_env(RAG_URL_ENV);
}

/// Two concurrent drains never push the same pending outbox row twice: the store claims the row
/// with `FOR UPDATE SKIP LOCKED`, so the loser skips it while the winner is mid-push.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_slot_drains_do_not_duplicate_a_push() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, providers, providers_task) = providers_stub().await;
    providers.set_get_delay(Some(std::time::Duration::from_millis(150)));
    support::seal_tenant_secret(
        &pg,
        alice.tenant,
        "strata_rag.token",
        "strata-platform-token",
    )
    .await;
    support::set_env(RAG_URL_ENV, &base);
    support::unset_env(LICENCES_ENV);
    strata_dependency::clear_minted_token_cache();

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "embedding",
                "destination_url": "https://embed.example/v1",
                "api_format": "openai_embeddings",
                "model": "embed-model",
                "token": "sk-embed-secret",
                "settings": {"dimensions": 1024},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        pending_slot_rows(&pg, alice.tenant_id, "embedding").await,
        1
    );

    let (first, second) = tokio::join!(
        slot_sync::drain_pending(&pg.runtime, alice.tenant, None),
        slot_sync::drain_pending(&pg.runtime, alice.tenant, None)
    );
    let first = first.expect("first drain");
    let second = second.expect("second drain");
    assert!(
        first.failed.is_empty() && second.failed.is_empty(),
        "{first:?} / {second:?}"
    );
    assert_eq!(
        first.outcomes.len() + second.outcomes.len(),
        1,
        "the pending row must be pushed exactly once: {first:?} / {second:?}"
    );
    assert_eq!(
        providers.gets.load(Ordering::SeqCst),
        1,
        "the losing drainer must skip the locked row instead of reading the provider set"
    );
    assert_eq!(
        providers
            .puts
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .len(),
        1,
        "one PUT for one pending row"
    );

    providers_task.abort();
    support::unset_env(RAG_URL_ENV);
}

/// URL precedence: tenant row URL, else the deployment standard dependency; token precedence:
/// tenant `<service>.token` before any mint.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strata_url_and_token_precedence() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::unset_env(RAG_URL_ENV);
    support::unset_env(LICENCES_ENV);
    strata_dependency::clear_minted_token_cache();

    let mut tx = begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope");
    let unresolved = strata_dependency::resolve_strata_dependency(
        &mut tx,
        alice.tenant,
        StrataService::Rag,
        Some(alice.user_id),
    )
    .await
    .expect_err("no row and no environment URL");
    assert!(
        matches!(
            unresolved,
            strata_dependency::StrataDependencyError::Unconfigured { .. }
        ),
        "{unresolved:?}"
    );
    tx.rollback().await.expect("rollback");

    // The deployment URL supplies the destination; the tenant secret supplies the token and
    // wins over the mint (the licences stub is never called).
    support::set_env(RAG_URL_ENV, "https://env-rag.internal:8092");
    let (licence_base, licence_stub, licence_task) =
        licence_stub("minted-should-not-be-used", false).await;
    support::set_env(LICENCES_ENV, &licence_base);
    support::seal_tenant_secret(&pg, alice.tenant, "strata_rag.token", "tenant-token").await;
    let mut tx = begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope");
    let env_dep = strata_dependency::resolve_strata_dependency(
        &mut tx,
        alice.tenant,
        StrataService::Rag,
        Some(alice.user_id),
    )
    .await
    .expect("env fallback");
    assert_eq!(env_dep.base_url, "https://env-rag.internal:8092");
    assert_eq!(env_dep.token, "tenant-token");
    assert_eq!(
        env_dep.token_origin,
        strata_dependency::TokenOrigin::TenantSecret
    );
    assert_eq!(
        env_dep.url_origin,
        strata_dependency::UrlOrigin::Environment(RAG_URL_ENV)
    );
    assert_eq!(env_dep.actor, Some(alice.user_id));
    tx.rollback().await.expect("rollback");
    assert_eq!(licence_stub.hits.load(Ordering::SeqCst), 0);

    // A tenant row URL now wins over the deployment URL.
    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url)
         VALUES ($1, 'strata_rag', 'https://row-rag.internal:8092')",
    )
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert the tenant row");
    let mut tx = begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope");
    let row_dep = strata_dependency::resolve_strata_dependency(
        &mut tx,
        alice.tenant,
        StrataService::Rag,
        Some(alice.user_id),
    )
    .await
    .expect("tenant row wins");
    assert_eq!(row_dep.base_url, "https://row-rag.internal:8092");
    assert_eq!(row_dep.url_origin, strata_dependency::UrlOrigin::TenantRow);
    assert_eq!(row_dep.token, "tenant-token");
    tx.rollback().await.expect("rollback");

    licence_task.abort();
    support::unset_env(RAG_URL_ENV);
    support::unset_env(LICENCES_ENV);
    strata_dependency::clear_minted_token_cache();
}

/// A token-only strata override (the row carries no destination URL) pairs with the deployment
/// URL, and its sealed tenant token wins over the minted bundle token.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn token_only_override_pairs_with_the_deployment_url() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::set_env(RAG_URL_ENV, "https://deployment-rag.internal:8092");
    support::unset_env(LICENCES_ENV);
    strata_dependency::clear_minted_token_cache();
    support::seal_tenant_secret(&pg, alice.tenant, "strata_rag.token", "tenant-only-token").await;
    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service) VALUES ($1, 'strata_rag')",
    )
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert the token-only override row");

    let mut tx = begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope");
    let dependency = strata_dependency::resolve_strata_dependency(
        &mut tx,
        alice.tenant,
        StrataService::Rag,
        Some(alice.user_id),
    )
    .await
    .expect("the token-only override pairs with the deployment URL");
    assert_eq!(dependency.base_url, "https://deployment-rag.internal:8092");
    assert_eq!(
        dependency.url_origin,
        strata_dependency::UrlOrigin::Environment(RAG_URL_ENV)
    );
    assert_eq!(dependency.token, "tenant-only-token");
    assert_eq!(
        dependency.token_origin,
        strata_dependency::TokenOrigin::TenantSecret
    );
    tx.rollback().await.expect("rollback");

    support::unset_env(RAG_URL_ENV);
    strata_dependency::clear_minted_token_cache();
}

/// Minted-token fallback: with no tenant secret, a cached bundle token for app `strata-rag`
/// (or `strata-ingest`) is minted with a 60-minute TTL and reused from cache.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strata_minted_token_fallback() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (strata_base, capture, strata_task) = header_strata_stub().await;
    let (licence_base, licences, licence_task) = licence_stub("minted-rag-token", false).await;
    support::set_env(RAG_URL_ENV, &strata_base);
    support::set_env(INGEST_URL_ENV, "https://ingest.internal:9135");
    support::set_env(LICENCES_ENV, &licence_base);
    strata_dependency::clear_minted_token_cache();

    let running = support::Running::start(&pg).await;
    let capability = bind_seeded_capability(&pg, &running).await;
    for _ in 0..2 {
        let (status, body) = running
            .invoke(
                "knowledge.query",
                "dev:alice",
                json!({"capability_id": capability, "query": "minted", "top_k": 2}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
    }
    assert_eq!(
        licences.hits.load(Ordering::SeqCst),
        1,
        "the second query reuses the cached bundle token"
    );
    let calls = licences
        .calls
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    assert!(
        calls
            .iter()
            .any(|call| call.contains("app=strata-rag") && call.contains("ttl_minutes=60")),
        "the mint names app=strata-rag and a 60-minute TTL: {calls:?}"
    );
    let requests = capture
        .requests
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    assert!(
        requests.iter().all(|(_, headers)| {
            headers.get("authorization").map(String::as_str) == Some("Bearer minted-rag-token")
        }),
        "strata_rag received the minted token: {requests:?}"
    );

    // strata_ingest uses its own app key and the same cached mint path.
    let mut tx = begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope");
    let ingest = strata_dependency::resolve_strata_dependency(
        &mut tx,
        alice.tenant,
        StrataService::Ingest,
        Some(alice.user_id),
    )
    .await
    .expect("minted ingest dependency");
    assert_eq!(ingest.token, "minted-rag-token");
    assert_eq!(
        ingest.token_origin,
        strata_dependency::TokenOrigin::MintedBundleToken
    );
    assert_eq!(ingest.base_url, "https://ingest.internal:9135");
    tx.rollback().await.expect("rollback");
    let calls = licences
        .calls
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    assert!(
        calls
            .iter()
            .any(|call| call.contains("app=strata-ingest") && call.contains("ttl_minutes=60")),
        "the ingest mint names app=strata-ingest: {calls:?}"
    );

    strata_task.abort();
    licence_task.abort();
    support::unset_env(RAG_URL_ENV);
    support::unset_env(INGEST_URL_ENV);
    support::unset_env(LICENCES_ENV);
    strata_dependency::clear_minted_token_cache();
}

/// A mint failure is the typed dependency error; it never falls back to another model and
/// never reaches the strata destination.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strata_mint_failure_is_typed_and_does_not_fall_back() {
    let _serial = support::PROBE_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (strata_base, strata_hits, strata_task) = hit_counter_stub().await;
    let (licence_base, licences, licence_task) = licence_stub("unused", true).await;
    support::set_env(RAG_URL_ENV, &strata_base);
    support::set_env(LICENCES_ENV, &licence_base);
    strata_dependency::clear_minted_token_cache();

    let running = support::Running::start(&pg).await;
    let capability = bind_seeded_capability(&pg, &running).await;
    let (status, body) = running
        .invoke(
            "knowledge.query",
            "dev:alice",
            json!({"capability_id": capability, "query": "no licence"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "strata_dependency_unavailable", "{body}");
    assert_eq!(licences.hits.load(Ordering::SeqCst), 1);
    assert_eq!(
        strata_hits.load(Ordering::SeqCst),
        0,
        "no fallback or upstream call after a mint failure"
    );

    strata_task.abort();
    licence_task.abort();
    support::unset_env(RAG_URL_ENV);
    support::unset_env(LICENCES_ENV);
    strata_dependency::clear_minted_token_cache();
}

// ── fake strata provider-set server for the slot-sync tests ───────────────────────────────

#[derive(Clone, Default)]
struct ProvidersStub {
    view: Arc<Mutex<Value>>,
    puts: Arc<Mutex<Vec<Value>>>,
    secrets: Arc<Mutex<HashMap<String, String>>>,
    headers: Arc<Mutex<Vec<HashMap<String, String>>>>,
    gets: Arc<AtomicUsize>,
    get_delay: Arc<Mutex<Option<std::time::Duration>>>,
}

impl ProvidersStub {
    fn set_get_delay(&self, delay: Option<std::time::Duration>) {
        *self.get_delay.lock().unwrap_or_else(|p| p.into_inner()) = delay;
    }

    fn last_put(&self) -> Value {
        self.puts
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .last()
            .cloned()
            .unwrap_or(Value::Null)
    }

    fn secret_of(&self, slot: &str) -> Option<String> {
        self.secrets
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(slot)
            .cloned()
    }
}

async fn providers_get(State(state): State<ProvidersStub>, headers: HeaderMap) -> Json<Value> {
    state.gets.fetch_add(1, Ordering::SeqCst);
    state
        .headers
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(header_map(&headers));
    let delay = *state.get_delay.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(delay) = delay {
        tokio::time::sleep(delay).await;
    }
    let view = state.view.lock().unwrap_or_else(|p| p.into_inner()).clone();
    Json(view)
}

async fn providers_put(
    State(state): State<ProvidersStub>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Json<Value> {
    state
        .headers
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(header_map(&headers));
    state
        .puts
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(body.clone());
    let mut view = state.view.lock().unwrap_or_else(|p| p.into_inner());
    if !view.is_object() {
        *view = json!({});
    }
    if let Some(inputs) = body.as_object() {
        for (slot, input) in inputs {
            if input.is_null() {
                state
                    .secrets
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .remove(slot);
                if let Some(object) = view.as_object_mut() {
                    object.insert(slot.clone(), json!({"source": "unconfigured"}));
                }
                continue;
            }
            let Some(input) = input.as_object() else {
                continue;
            };
            let mut capability = serde_json::Map::new();
            capability.insert("source".to_owned(), json!("tenant"));
            for field in [
                "base_url",
                "dialect",
                "model",
                "model_id",
                "dims",
                "regions",
                "zdr",
                "timeout_ms",
                "concurrency",
                "thinking",
                "temperature",
            ] {
                if let Some(value) = input.get(field).filter(|value| !value.is_null()) {
                    capability.insert(field.to_owned(), value.clone());
                }
            }
            if let Some(key) = input.get("api_key").and_then(Value::as_str) {
                state
                    .secrets
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .insert(slot.clone(), key.to_owned());
            }
            let has_key = state
                .secrets
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .contains_key(slot);
            capability.insert("has_api_key".to_owned(), json!(has_key));
            if let Some(object) = view.as_object_mut() {
                object.insert(slot.clone(), Value::Object(capability));
            }
        }
    }
    Json(view.clone())
}

async fn providers_stub() -> (String, ProvidersStub, tokio::task::JoinHandle<()>) {
    let state = ProvidersStub::default();
    let app = axum::Router::new()
        .route(
            "/api/tenant/providers",
            axum::routing::get(providers_get).put(providers_put),
        )
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind providers stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, state, task)
}

async fn pending_slot_rows(pg: &support::Pg, tenant: uuid::Uuid, service: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*)::bigint FROM slot_sync_outbox
          WHERE tenant_id = $1 AND service = $2 AND status = 'pending'",
    )
    .bind(tenant)
    .bind(service)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the slot_sync_outbox")
}
