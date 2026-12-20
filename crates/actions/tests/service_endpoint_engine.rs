//! conveyor#1725 P6: the engine resolves **tenant row → `CONVEYOR_EXTERNAL_<SERVICE>_URL` →
//! unconfigured** for every service key, and the credential order is
//! **run alias → tenant `<service>.token` → action `auth` secret → none when optional**.
//!
//! The destinations are local stubs. A tenant row must be `https` (the registry's invariant), so
//! the tenant-beats-env leg registers an unreachable `https` row and proves the environment stub
//! was NOT called: the row won before anything was sent. The credential legs run against the
//! environment stub, which records the `Authorization` it received.
//!
//! `produce.script` owns its transport rather than the declared-external path; it is proved here
//! too, because it used to call the model anonymously.

#[path = "support/mod.rs"]
mod support;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use conveyor_actions::{Authority, InvokeRequest};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const INFERENCE_ENV: &str = "CONVEYOR_EXTERNAL_INFERENCE_URL";
const MEDIA_ENV: &str = "CONVEYOR_EXTERNAL_MEDIA_DISCOVERY_URL";

/// What a stub records about the calls it received.
struct Recorder {
    hits: AtomicUsize,
    auth: Mutex<Option<String>>,
    reply: Value,
}

/// A local HTTP stub: counts calls, records the bearer and answers one fixed document.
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
}

impl Drop for Marker {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn answer(State(recorder): State<Arc<Recorder>>, headers: HeaderMap) -> Json<Value> {
    recorder.hits.fetch_add(1, Ordering::SeqCst);
    let auth = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    *recorder
        .auth
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = auth;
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

/// A direct engine request. Only the engine may set `credential_alias` (the broker does), which
/// is exactly why the alias leg is proved through `conveyor_actions::invoke`, not a transport.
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

/// The router-shaped answer a non-streamed completion stub returns.
fn completion(content: &str) -> Value {
    json!({"choices": [{"finish_reason": "stop", "message": {"content": content}}]})
}

/// @verify=CONN.P3.1 — the tenant row beats the environment and the platform hint, and the
/// credential order (run alias, then tenant token, then the action secret) holds.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_tenant_row_wins_and_the_credential_order_holds() {
    support::init_s09_env();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let _carol = support::seed(&pg, "dev-c", "carol", "Carol").await;

    let platform = Marker::start(completion("hi")).await;
    support::unset_env(INFERENCE_ENV);
    let running = support::Running::start(&pg).await;
    let input = json!({"messages": [{"role": "user", "content": "hi"}]});

    // No row and no environment: the typed refusal, never a guessed host.
    let (status, body) = running
        .invoke(
            "completions.create",
            "dev:carol",
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "action-service-unconfigured");

    // Environment beats unconfigured; inference declares its credential optional, so no bearer.
    support::set_env(INFERENCE_ENV, &platform.base);
    let (status, body) = running
        .invoke(
            "completions.create",
            "dev:carol",
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(platform.hits(), 1);
    assert_eq!(
        platform.auth(),
        None,
        "an optional credential was not invented"
    );

    // Tenant row beats the environment. The row must be https, so it is deliberately
    // unreachable: the environment stub staying untouched is the proof the row won.
    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url)
         VALUES ($1, 'inference', 'https://127.0.0.1:1/v1')",
    )
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("register the tenant's unreachable row");
    let (status, body) = running
        .invoke(
            "completions.create",
            "dev:alice",
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 502, "{body}");
    assert_eq!(body["type"], "action-upstream-unreachable");
    assert_eq!(
        platform.hits(),
        1,
        "the environment stub was not called: the tenant row resolved first"
    );

    // Removing the row restores the environment fallback.
    sqlx::query(
        "DELETE FROM tenant_service_endpoint WHERE tenant_id = $1 AND service = 'inference'",
    )
    .bind(alice.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("remove the tenant's row");
    let (status, body) = running
        .invoke(
            "completions.create",
            "dev:alice",
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(platform.hits(), 2);

    // Tenant `<service>.token` is the default bearer...
    seal(&pg, alice.tenant, "inference.token", "tenant-token").await;
    let (status, body) = running
        .invoke(
            "completions.create",
            "dev:alice",
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(platform.auth().as_deref(), Some("Bearer tenant-token"));

    // ...and the run's `credential_alias` wins over it (the broker's grant).
    seal(&pg, alice.tenant, "run.alias", "alias-token").await;
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        alice.tenant,
        request(
            "completions.create",
            alice.user_id,
            input.clone(),
            Some("run.alias"),
        ),
    )
    .await
    .expect("the aliased completion");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(platform.auth().as_deref(), Some("Bearer alias-token"));

    // The tenant's `<service>.token` also beats the action's declared `auth` secret: the media
    // discovery action declares `licence.token`, but the tenant sealed `media_discovery.token`.
    let media = Marker::start(json!({"results": []})).await;
    support::set_env(MEDIA_ENV, &media.base);
    seal(
        &pg,
        alice.tenant,
        "media_discovery.token",
        "tenant-md-token",
    )
    .await;
    seal(&pg, alice.tenant, "licence.token", "licence-token").await;
    let (status, body) = running
        .invoke(
            "media_discovery.sources",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(media.auth().as_deref(), Some("Bearer tenant-md-token"));

    // Without the tenant's token, the action's own declared secret is opened.
    sqlx::query("DELETE FROM secret WHERE tenant_id = $1 AND name = 'media_discovery.token'")
        .bind(alice.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("remove the tenant token");
    let (status, body) = running
        .invoke(
            "media_discovery.sources",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(media.auth().as_deref(), Some("Bearer licence-token"));

    // `produce.script` now resolves its tenant row / environment and sends `inference.token`.
    let script = Marker::start(completion("{\"storyline\": \"a\", \"shots\": []}")).await;
    support::set_env(INFERENCE_ENV, &script.base);
    sqlx::query("DELETE FROM secret WHERE tenant_id = $1 AND name = 'inference.token'")
        .bind(alice.tenant_id)
        .execute(&pg.super_pool)
        .await
        .expect("replace the inference credential for the script leg");
    seal(&pg, alice.tenant, "inference.token", "script-token").await;
    let (status, body) = running
        .invoke(
            "produce.script",
            "dev:alice",
            json!({
                "brief": "a short film about a lighthouse",
                "target_duration_ms": 4000,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(script.hits(), 1, "the router was called once");
    assert_eq!(
        script.auth().as_deref(),
        Some("Bearer script-token"),
        "produce.script sends the tenant inference credential"
    );

    support::unset_env(INFERENCE_ENV);
    support::unset_env(MEDIA_ENV);
}
