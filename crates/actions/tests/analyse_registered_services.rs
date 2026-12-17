//! #2484 — `analyse.vision` and `analyse.ocr` over the tenant's registered `vlm` / `ocr` rows.
//!
//! The actions are declared external (the engine owns the destination, the bearer, the timeout,
//! the breaker and the audit row), so these tests prove the declaration against a local HTTP
//! stub: the tenant's row reaches the provider, the sealed `<service>.token` is its bearer,
//! the alias wins over the tenant token, a missing destination is the typed `unconfigured`
//! 503 naming the service, and the credential never appears in the response or the audit.

mod support;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, Uri};
use conveyor_actions::{Authority, InvokeRequest};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// What a stub records about the calls it received.
struct Recorder {
    hits: AtomicUsize,
    auth: Mutex<Option<String>>,
    path: Mutex<Option<String>>,
    body: Mutex<Value>,
    reply: Value,
}

/// A local HTTP stub: counts calls, records the path, bearer and JSON body, answers one document.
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
            body: Mutex::new(Value::Null),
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

    fn body(&self) -> Value {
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
    uri: Uri,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Json<Value> {
    recorder.hits.fetch_add(1, Ordering::SeqCst);
    let auth = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    *recorder
        .auth
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = auth;
    *recorder
        .path
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = Some(uri.path().to_owned());
    *recorder
        .body
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = body;
    Json(recorder.reply.clone())
}

/// Seal one named secret directly, the way a registration or a broker grant would.
async fn seal(pg: &support::Pg, tenant: TenantId, name: &str, value: &str) {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the secret write");
    conveyor_store::secret::create_secret_tx(&mut tx, tenant, name, value.as_bytes(), "tenant")
        .await
        .expect("seal the credential");
    tx.commit().await.expect("commit the secret write");
}

/// Register the tenant's destination row for `service` (the test inserts the loopback row the
/// same way the store does; `service_endpoint.set` enforces https at the API boundary).
async fn register(pg: &support::Pg, tenant_id: Uuid, service: &str, destination: &str) {
    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url)
         VALUES ($1, $2, $3)
         ON CONFLICT (tenant_id, service) DO UPDATE SET destination_url = EXCLUDED.destination_url",
    )
    .bind(tenant_id)
    .bind(service)
    .bind(destination)
    .execute(&pg.super_pool)
    .await
    .expect("register the tenant endpoint");
}

/// A direct engine request. Only the engine may set `credential_alias` (the broker does).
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

/// @verify=U8.P1.1 — the tenant's vlm receives the call, the prompt and the sealed bearer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_tenant_vlm_receives_the_call_and_the_bearer() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = Marker::start(json!({"answer": "a cat", "model": "stub-vlm"})).await;
    register(&pg, seeded.tenant_id, "vlm", &stub.base).await;
    seal(&pg, seeded.tenant, "vlm.token", "vlm-tenant-token").await;

    let input = json!({
        "document_id": "0192f5b0-0000-7000-8000-000000000000",
        "prompt": "what is in this image?"
    });
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request("analyse.vision", seeded.user_id, input.clone(), None),
    )
    .await
    .expect("the tenant's vlm answers");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(stub.hits(), 1, "the tenant's destination received the call");
    assert_eq!(stub.path().as_deref(), Some("/v1/chat/completions"));
    assert_eq!(
        stub.auth().as_deref(),
        Some("Bearer vlm-tenant-token"),
        "the tenant's sealed vlm.token is the bearer"
    );
    assert_eq!(stub.body(), input, "the action's input is the request body");
    assert_eq!(
        outcome.body["output"],
        json!({"answer": "a cat", "model": "stub-vlm"}),
        "the provider's typed answer is returned unchanged"
    );
}

/// @verify=U8.P1.2 — no destination is a typed 503 naming vlm, never a default host.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_destination_is_a_typed_unconfigured() {
    support::init_s09_env();
    support::unset_env("CONVEYOR_EXTERNAL_VLM_URL");
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.vision",
            seeded.user_id,
            json!({"document_id": "0192f5b0-0000-7000-8000-000000000000", "prompt": "hi"}),
            None,
        ),
    )
    .await
    .expect_err("no destination must refuse");

    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(error.code, "action-service-unconfigured");
    assert!(error.detail.contains("vlm"), "{}", error.detail);
}

/// @verify=U8.P2.1 — the tenant's ocr receives the document and the sealed bearer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_tenant_ocr_receives_the_document_and_the_bearer() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reply = json!({
        "text": "extracted text",
        "blocks": [{"text": "extracted text", "box": [0, 0, 1, 1]}]
    });
    let stub = Marker::start(reply.clone()).await;
    register(&pg, seeded.tenant_id, "ocr", &stub.base).await;
    seal(&pg, seeded.tenant, "ocr.token", "ocr-tenant-token").await;

    let input = json!({"document_id": "0192f5b0-0000-7000-8000-000000000002"});
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request("analyse.ocr", seeded.user_id, input.clone(), None),
    )
    .await
    .expect("the tenant's ocr answers");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(stub.hits(), 1, "the tenant's destination received the call");
    assert_eq!(stub.path().as_deref(), Some("/v1/ocr"));
    assert_eq!(
        stub.auth().as_deref(),
        Some("Bearer ocr-tenant-token"),
        "the tenant's sealed ocr.token is the bearer"
    );
    assert_eq!(stub.body(), input, "the action's input is the request body");
    assert_eq!(outcome.body["output"], reply);
}

/// @verify=U8.P2.2 — no ocr destination is a typed 503 naming ocr; media.ocr is unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_ocr_destination_is_a_typed_unconfigured() {
    support::init_s09_env();
    support::unset_env("CONVEYOR_EXTERNAL_OCR_URL");
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.ocr",
            seeded.user_id,
            json!({"document_id": "0192f5b0-0000-7000-8000-000000000002"}),
            None,
        ),
    )
    .await
    .expect_err("no destination must refuse");

    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(error.code, "action-service-unconfigured");
    assert!(error.detail.contains("ocr"), "{}", error.detail);
    assert_eq!(
        conveyor_actions::registry()
            .get("media.ocr")
            .expect("the existing media.ocr executor action is unchanged")
            .name
            .as_ref(),
        "media.ocr"
    );
}

/// @verify=U8.P3.1 — the run's credential_alias wins over the tenant's vlm.token; the tenant
/// row still supplies the destination.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_alias_wins_over_the_tenant_token() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = Marker::start(json!({"answer": "aliased"})).await;
    register(&pg, seeded.tenant_id, "vlm", &stub.base).await;
    seal(&pg, seeded.tenant, "vlm.token", "tenant-token").await;
    seal(&pg, seeded.tenant, "run.alias", "alias-token").await;

    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.vision",
            seeded.user_id,
            json!({"document_id": "0192f5b0-0000-7000-8000-000000000000", "prompt": "hi"}),
            Some("run.alias"),
        ),
    )
    .await
    .expect("the aliased vision call");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(stub.hits(), 1, "the tenant row supplied the destination");
    assert_eq!(
        stub.auth().as_deref(),
        Some("Bearer alias-token"),
        "the alias's token is attached, not the tenant token"
    );
}

/// @verify=U8.P3.2 — the credential never appears in the response or the audit record.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_credential_is_never_echoed() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = Marker::start(json!({"answer": "clean"})).await;
    register(&pg, seeded.tenant_id, "vlm", &stub.base).await;
    seal(&pg, seeded.tenant, "vlm.token", "secret-vlm-token-value").await;

    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            "analyse.vision",
            seeded.user_id,
            json!({"document_id": "0192f5b0-0000-7000-8000-000000000000", "prompt": "hi"}),
            None,
        ),
    )
    .await
    .expect("the vision call");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert!(
        !outcome.body.to_string().contains("secret-vlm-token-value"),
        "the response never carries the credential: {}",
        outcome.body
    );

    let invocations: Vec<String> = sqlx::query_scalar(
        "SELECT row_to_json(a)::text FROM action_invocation a
          WHERE tenant_id = $1 AND action = 'analyse.vision'",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the action_invocation rows");
    assert!(!invocations.is_empty(), "the invocation was recorded");
    let audits: Vec<String> =
        sqlx::query_scalar("SELECT row_to_json(e)::text FROM audit_event e WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_all(&pg.super_pool)
            .await
            .expect("the audit rows");
    for record in invocations.iter().chain(audits.iter()) {
        assert!(
            !record.contains("secret-vlm-token-value"),
            "an audit record carries the credential: {record}"
        );
    }
}
