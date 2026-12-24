//! conveyor#3356 P1 — service endpoint truthfulness (MECH.1.1, MECH.1.2).
//!
//!  - MECH.1.1: a tenant with no `llm_medium` registration that makes an authoring call needing
//!    the model gets the typed `503 unconfigured` refusal, and the platform-default environment
//!    destination receives zero requests (no silent fallback);
//!  - MECH.1.2: the endpoint secret is write-only — every read (`set` response, `get`, `list`)
//!    carries only `token_present` and never the token value — and a rotated token takes effect
//!    on the next model call.
//!
//! Both scenarios mutate the process-global service environment, so they serialise on [`SERIAL`].
//! The positive model path in MECH.1.2 points the stored row at a loopback recording stub via
//! fixture SQL because the write-time destination policy (correctly) refuses loopback and plain
//! HTTP destinations.

use crate::support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex as StdMutex};

use axum::http::HeaderMap;
use serde_json::{Value, json};
use uuid::Uuid;

/// Serialises the two tests: both set process-global environment variables.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Opens loopback destinations in test/debug builds only.
const ALLOW_LOOPBACK: &str = "CONVEYOR_PROBE_ALLOW_LOOPBACK";

/// Every environment variable a model or authoring call could read as a platform default.
const PLATFORM_DEFAULT_ENV_VARS: [&str; 7] = [
    "CONVEYOR_EXTERNAL_INFERENCE_URL",
    "CONVEYOR_EXTERNAL_LLM_URL",
    "CONVEYOR_EXTERNAL_LLM_SMALL_URL",
    "CONVEYOR_EXTERNAL_LLM_MEDIUM_URL",
    "CONVEYOR_EXTERNAL_LLM_LARGE_URL",
    "CONVEYOR_EXTERNAL_LAYA_URL",
    "CONVEYOR_EXTERNAL_DECISION_MODEL_URL",
];

/// A recording HTTP stub that answers every request (any method, any path) with one JSON reply.
#[derive(Clone, Default)]
struct Observed {
    hits: Arc<AtomicUsize>,
    path: Arc<StdMutex<Option<String>>>,
    bearer: Arc<StdMutex<Option<String>>>,
}

impl Observed {
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
    fn path(&self) -> Option<String> {
        self.path.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }
    fn bearer(&self) -> Option<String> {
        self.bearer
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }
}

async fn stub(reply: Value) -> (String, Observed) {
    let observed = Observed::default();
    let recorded = observed.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let base = format!("http://{}", listener.local_addr().expect("stub address"));
    let app = axum::Router::new().fallback(move |headers: HeaderMap, uri: axum::http::Uri| {
        let recorded = recorded.clone();
        let reply = reply.clone();
        async move {
            recorded.hits.fetch_add(1, Ordering::SeqCst);
            *recorded.path.lock().unwrap_or_else(|p| p.into_inner()) = Some(uri.path().to_owned());
            *recorded.bearer.lock().unwrap_or_else(|p| p.into_inner()) = headers
                .get(axum::http::header::AUTHORIZATION)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            axum::Json(reply)
        }
    });
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, observed)
}

/// An OpenAI-shaped chat completion answer the `openai_chat` adapter normalizes.
fn completion_reply() -> Value {
    json!({
        "id": "chatcmpl-truthfulness",
        "object": "chat.completion",
        "model": "model-x",
        "choices": [{
            "index": 0,
            "finish_reason": "stop",
            "message": {"role": "assistant", "content": "stub-answer"}
        }],
        "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
    })
}

/// Point the stored model endpoint at the recording stub. The write-time destination policy
/// refuses loopback/plain-HTTP destinations, so the fixture rewrites only `destination_url`; the
/// sealed token set through `service_endpoint.set` is left untouched.
async fn point_endpoint_at_stub(pg: &support::Pg, tenant: Uuid, service: &str, destination: &str) {
    sqlx::query(
        "UPDATE tenant_service_endpoint
            SET destination_url = $3
          WHERE tenant_id = $1 AND service = $2",
    )
    .bind(tenant)
    .bind(service)
    .bind(destination)
    .execute(&pg.super_pool)
    .await
    .expect("point the stored endpoint at the recording stub");
}

/// @verify=MECH.1.1 — an unset model endpoint is a typed 503 `unconfigured` refusal and no
/// request reaches any platform-default destination.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unset_endpoint_is_typed_refusal_no_fallback() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let _alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, observed) = stub(completion_reply()).await;
    for var in PLATFORM_DEFAULT_ENV_VARS {
        support::set_env(var, &base);
    }
    support::unset_env(ALLOW_LOOPBACK);
    let running = support::Running::start(&pg).await;

    // Tenancy sanity: no llm_medium registration exists, so the model service reads unconfigured.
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
    assert_eq!(body["output"]["source"], "unconfigured", "{body}");
    assert_eq!(body["output"]["token_present"], false, "{body}");

    // An open intake for the authoring call that needs the model.
    let (status, body) = running
        .invoke(
            "authoring.intake",
            "dev:alice",
            json!({
                "brief": "We run a health assessment business and need an intake classification.",
                "sources": [],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let intake_id = body["output"]["id"]
        .as_str()
        .expect("the intake id is a uuid string");

    let (status, body) = running
        .invoke(
            "authoring.classify",
            "dev:alice",
            json!({"intake_id": intake_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "unconfigured", "{body}");
    assert_eq!(
        observed.hits(),
        0,
        "an unset model endpoint must make no request to a platform default or env fallback"
    );

    for var in PLATFORM_DEFAULT_ENV_VARS {
        support::unset_env(var);
    }
}

/// @verify=MECH.1.2 — the endpoint secret is write-only on every read and a rotated token is
/// used on the next call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn secret_is_write_only_and_rotates() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (stub_base, observed) = stub(completion_reply()).await;
    support::set_env(ALLOW_LOOPBACK, "1");
    let running = support::Running::start(&pg).await;

    const ORIGINAL: &str = "tok-original-secret-3356";
    const ROTATED: &str = "tok-rotated-secret-3356";

    // Configure the tenant's llm_medium endpoint with its token (write-only). The destination is
    // a policy-admissible HTTPS URL for the PUT; the fixture points it at the stub before each
    // model call below.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "llm_medium",
                "destination_url": "https://router.example/v1",
                "provider": "acme",
                "api_format": "openai_chat",
                "model": "model-x",
                "token": ORIGINAL,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["source"], "tenant", "{body}");
    assert_eq!(body["output"]["token_present"], true, "{body}");
    assert!(
        body["output"].get("token").is_none(),
        "the PUT response carries only token_present: {body}"
    );
    assert!(
        !body.to_string().contains(ORIGINAL),
        "the PUT response leaked the token: {body}"
    );

    // The sealed row holds ciphertext, never the plaintext token.
    let ciphertext: Vec<u8> = sqlx::query_scalar(
        "SELECT ciphertext FROM secret
          WHERE tenant_id = $1 AND name = 'llm_medium.token'",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the sealed credential");
    assert!(!String::from_utf8_lossy(&ciphertext).contains(ORIGINAL));

    // The read never contains the token value and reports only presence.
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
    assert_eq!(body["output"]["token_present"], true, "{body}");
    assert!(
        body["output"].get("token").is_none(),
        "the read carries only token_present: {body}"
    );
    assert!(
        !body.to_string().contains(ORIGINAL),
        "the read leaked the token: {body}"
    );

    let (status, body) = running
        .invoke(
            "service_endpoint.list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        !body.to_string().contains(ORIGINAL),
        "the list leaked the token: {body}"
    );
    let row = body["output"]["services"]
        .as_array()
        .expect("the services array")
        .iter()
        .find(|row| row["service"] == "llm_medium")
        .expect("the llm_medium row");
    assert_eq!(row["source"], "tenant");
    assert_eq!(row["token_present"], true);
    assert!(
        row.get("token").is_none(),
        "list carries only token_present"
    );

    // The configured token is the bearer the model path sends.
    point_endpoint_at_stub(&pg, alice.tenant_id, "llm_medium", &stub_base).await;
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
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["choices"][0]["message"]["content"], "stub-answer",
        "{body}"
    );
    assert_eq!(observed.hits(), 1);
    assert_eq!(observed.path().as_deref(), Some("/v1/chat/completions"));
    assert_eq!(
        observed.bearer().as_deref(),
        Some("Bearer tok-original-secret-3356"),
        "the first call uses the stored token"
    );

    // Rotate the token through the same write-only endpoint action.
    let (status, body) = running
        .invoke(
            "service_endpoint.set",
            "dev:alice",
            json!({
                "service": "llm_medium",
                "destination_url": "https://router.example/v1",
                "provider": "acme",
                "api_format": "openai_chat",
                "model": "model-x",
                "token": ROTATED,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["token_present"], true, "{body}");
    assert!(body["output"].get("token").is_none(), "{body}");
    assert!(!body.to_string().contains(ORIGINAL), "{body}");
    assert!(!body.to_string().contains(ROTATED), "{body}");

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
    assert_eq!(body["output"]["token_present"], true, "{body}");
    assert!(!body.to_string().contains(ORIGINAL), "{body}");
    assert!(!body.to_string().contains(ROTATED), "{body}");

    // The audit event names the rotation and never the token.
    let payload: Value = sqlx::query_scalar(
        "SELECT payload FROM event
          WHERE tenant_id = $1 AND type = 'service_endpoint.set'
          ORDER BY seq DESC LIMIT 1",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the rotation event");
    assert_eq!(payload["service"], "llm_medium");
    assert_eq!(payload["token_updated"], true);
    assert!(!payload.to_string().contains(ORIGINAL), "{payload}");
    assert!(!payload.to_string().contains(ROTATED), "{payload}");

    // The next call uses the rotated token.
    point_endpoint_at_stub(&pg, alice.tenant_id, "llm_medium", &stub_base).await;
    let (status, body) = running
        .invoke(
            "completions.create",
            "dev:alice",
            json!({"messages": [{"role": "user", "content": "hello again"}]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(observed.hits(), 2);
    assert_eq!(
        observed.bearer().as_deref(),
        Some("Bearer tok-rotated-secret-3356"),
        "the next call uses the rotated token, not the old one"
    );

    // The stored sealed credential is the rotated value.
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, alice.tenant)
        .await
        .expect("scope the credential open");
    let opened = conveyor_store::secret::open_named_tx(&mut tx, alice.tenant, "llm_medium.token")
        .await
        .expect("open the rotated credential");
    tx.rollback().await.expect("rollback the open");
    assert_eq!(opened, ROTATED.as_bytes());

    support::unset_env(ALLOW_LOOPBACK);
}

/// @verify=TSFU.4.2 — a model row with no `api_format` is refused with a typed
/// `missing_required_field` naming `api_format` before any upstream request (it never silently
/// defaults to `inference_router`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn model_row_without_api_format_is_refused() {
    let _serial = SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (stub_base, observed) = stub(completion_reply()).await;
    support::set_env(ALLOW_LOOPBACK, "1");
    sqlx::query(
        "INSERT INTO tenant_service_endpoint
            (tenant_id, service, destination_url, provider, api_format, model)
         VALUES ($1, 'llm_medium', $2, 'acme', NULL, 'model-x')",
    )
    .bind(alice.tenant_id)
    .bind(&stub_base)
    .execute(&pg.super_pool)
    .await
    .expect("insert a model row without api_format");
    support::seal_tenant_secret(&pg, alice.tenant, "llm_medium.token", "tok-model").await;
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
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "missing_required_field", "{body}");
    assert_eq!(body["errors"][0]["field"], "api_format", "{body}");
    assert_eq!(
        observed.hits(),
        0,
        "a row without api_format must be refused before any upstream request"
    );

    support::unset_env(ALLOW_LOOPBACK);
}
