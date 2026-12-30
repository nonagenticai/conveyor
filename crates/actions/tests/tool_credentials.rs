//! T13 — a binding's credential alias resolves to its sealed profile through the destination's
//! auth adapter, and the plaintext never reaches the result (SPEC_V2 §11.3; issue #2092, P1.5).
//!
//! A toolkit whose `auth_adapter` is `bearer` requires the binding to name a sealed credential.
//! The broker forwards that alias to the destination action, and `invoke_external` resolves it
//! ahead of the tenant-wide `<service>.token`. Two sealed profiles are present: the alias target
//! and the tenant default a broken resolution would send instead. The local destination records
//! the `Authorization` it received out of band, so the assertion is on the wire and the result
//! document never carries the secret.

use crate::support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// What the destination stub recorded about the calls it received.
#[derive(Clone)]
struct Recorded {
    hits: Arc<AtomicUsize>,
    auth: Arc<Mutex<Option<String>>>,
}

/// A local destination that records the bearer it received and answers a benign document.
struct AuthStub {
    base: String,
    recorded: Recorded,
    task: tokio::task::JoinHandle<()>,
}

impl AuthStub {
    async fn start() -> AuthStub {
        let recorded = Recorded {
            hits: Arc::new(AtomicUsize::new(0)),
            auth: Arc::new(Mutex::new(None)),
        };
        let app = axum::Router::new()
            .fallback(answer)
            .with_state(recorded.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the destination stub");
        let addr = listener.local_addr().expect("stub address");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        AuthStub {
            base: format!("http://{addr}"),
            recorded,
            task,
        }
    }

    fn hits(&self) -> usize {
        self.recorded.hits.load(Ordering::SeqCst)
    }

    fn auth(&self) -> Option<String> {
        self.recorded
            .auth
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }
}

impl Drop for AuthStub {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn answer(State(recorded): State<Recorded>, headers: HeaderMap) -> Json<Value> {
    recorded.hits.fetch_add(1, Ordering::SeqCst);
    let auth = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    *recorded
        .auth
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = auth;
    Json(json!({"ok": true}))
}

/// Seal one named tenant secret, the way a registration or a broker grant writes a credential.
async fn seal(pg: &support::Pg, tenant: TenantId, name: &str, value: &str) {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the secret write");
    conveyor_store::secret::create_secret_tx(&mut tx, tenant, name, value.as_bytes(), "tenant")
        .await
        .expect("seal the credential");
    tx.commit().await.expect("commit the secret write");
}

/// A project and a running run — the binding's first-class target.
async fn seed_run(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("a scoped write");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("CRED-{}", Uuid::now_v7().simple()))
    .bind("Credential proof")
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the run");
    tx.commit().await.expect("commit the run");
    run_id
}

/// One published, credential-requiring toolkit, its tool, and a run-scoped binding naming
/// `alias` as its sealed credential.
async fn seed_credentialed_tool(pg: &support::Pg, tenant: TenantId, run_id: Uuid, alias: &str) {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("a scoped write");
    let toolkit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status)
         VALUES ($1, 'coding', 1, 'coding toolkit', 'coding', 'bearer', 'platform', 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert the toolkit");
    sqlx::query(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                           handler_action, status)
         VALUES ($1, $2, 'jobs.create', $3, 'write', 30, 'coding_jobs.create', 'published')",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .bind(coding_schema())
    .execute(&mut *tx)
    .await
    .expect("insert the tool");
    sqlx::query(
        "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling, enabled,
                                   credential_alias)
         VALUES ($1, $2, $3, 'write', true, $4)",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(toolkit_id)
    .bind(alias)
    .execute(&mut *tx)
    .await
    .expect("insert the binding");
    tx.commit().await.expect("commit the tool fixture");
}

fn coding_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "kind": {"type": "string"},
            "input": {"type": "object"}
        },
        "required": ["kind", "input"],
        "additionalProperties": false
    })
}

// @verify=TOOL.15
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_alias_resolves_to_the_sealed_profile() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = AuthStub::start().await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);

    let run_id = seed_run(&pg, seeded.tenant).await;
    seed_credentialed_tool(&pg, seeded.tenant, run_id, "svc.binding").await;
    // Two sealed profiles: the alias target and the tenant-wide default a broken resolution
    // would send instead.
    seal(&pg, seeded.tenant, "svc.default", "default-token").await;
    seal(&pg, seeded.tenant, "svc.binding", "binding-token").await;

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({
                "run_id": run_id,
                "tool": "coding.jobs.create",
                "input": {"kind": "test", "input": {"source": {"kind": "inline", "files": []}}}
            }),
            None,
            None,
            None,
        )
        .await;

    assert_eq!(status, 200, "the credentialed tool call executes: {body}");
    assert_eq!(stub.hits(), 1, "exactly one destination call: {body}");
    assert_eq!(
        stub.auth().as_deref(),
        Some("Bearer binding-token"),
        "the alias resolves to its sealed profile through the auth adapter: {body}"
    );
    assert_ne!(
        stub.auth().as_deref(),
        Some("Bearer default-token"),
        "the tenant-wide secret must not be sent instead: {body}"
    );

    // The plaintext stays out of the result the caller receives.
    let text = body.to_string();
    assert!(
        !text.contains("binding-token") && !text.contains("default-token"),
        "the result must not carry the sealed plaintext: {text}"
    );

    running.shutdown().await;
}

/// RQ-07 / AS-25 svc-25.4 — a binding whose alias names no sealed secret fails closed: a typed
/// `409 tool_not_ready` naming the alias, no destination call, no `tool_call` row, and never the
/// tenant's own `coding.token` in its place.
// @verify=T13.RQ07.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unsealed_alias_fails_closed_and_names_the_alias() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = AuthStub::start().await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);

    let run_id = seed_run(&pg, seeded.tenant).await;
    seed_credentialed_tool(&pg, seeded.tenant, run_id, "svc.missing").await;
    // The engine's fallback credential IS sealed: a broker that let the call through would send
    // this one, and the call would look healthy.
    seal(&pg, seeded.tenant, "coding.token", "fallback-token").await;

    let running = support::Running::start(&pg).await;
    let call = json!({
        "run_id": run_id,
        "tool": "coding.jobs.create",
        "input": {"kind": "test", "input": {"source": {"kind": "inline", "files": []}}}
    });
    let (status, body) = running
        .invoke("tools.call", "dev:alice", call.clone(), None, None, None)
        .await;

    assert_eq!(status, 409, "an unsealed alias is not ready: {body}");
    assert_eq!(body["type"], "tool_not_ready", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("svc.missing")),
        "the refusal names the missing alias: {body}"
    );
    assert_eq!(body["errors"][0]["field"], "credential_alias", "{body}");
    assert_eq!(stub.hits(), 0, "no destination call: {body}");
    assert_eq!(stub.auth(), None, "no credential left the process: {body}");
    assert!(
        !body.to_string().contains("fallback-token"),
        "the refusal carries no sealed plaintext: {body}"
    );
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM tool_call WHERE tenant_id = $1")
        .bind(seeded.tenant.as_uuid())
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the ledger rows");
    assert_eq!(rows, 0, "a refusal before dispatch writes no tool_call row");

    // Sealing the named secret is the whole repair: the same call then executes with it.
    seal(&pg, seeded.tenant, "svc.missing", "binding-token").await;
    let (status, body) = running
        .invoke("tools.call", "dev:alice", call, None, None, None)
        .await;
    assert_eq!(status, 200, "the sealed alias is admitted: {body}");
    assert_eq!(stub.hits(), 1, "exactly one destination call: {body}");
    assert_eq!(stub.auth().as_deref(), Some("Bearer binding-token"));

    running.shutdown().await;
}

/// Point the one seeded binding at another alias.
async fn rebind(pg: &support::Pg, tenant: TenantId, alias: &str) {
    let changed = sqlx::query("UPDATE tool_binding SET credential_alias = $2 WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .bind(alias)
        .execute(&pg.super_pool)
        .await
        .expect("rebind the alias");
    assert_eq!(changed.rows_affected(), 1, "one seeded binding");
}

/// RQ-07 — a sealed alias that holds no bearer (a structured GitHub App document, an incomplete
/// envelope) is refused by name. The engine's own `coding.token` IS sealed, so a call that fell
/// through to it would succeed with a credential the binding never granted.
// @verify=T13.RQ07.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_alias_that_holds_no_bearer_is_refused_and_never_replaced() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = AuthStub::start().await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);

    let run_id = seed_run(&pg, seeded.tenant).await;
    seed_credentialed_tool(&pg, seeded.tenant, run_id, "svc.app").await;
    seal(&pg, seeded.tenant, "coding.token", "fallback-token").await;
    let structured = [
        (
            "svc.app",
            r#"{"app_id":"1","installation_id":"2","note":"sealed-document"}"#,
        ),
        (
            "svc.envelope",
            r#"{"expires_at":"2030-01-01T00:00:00Z","note":"sealed-document"}"#,
        ),
    ];

    let running = support::Running::start(&pg).await;
    for (alias, value) in structured {
        seal(&pg, seeded.tenant, alias, value).await;
        rebind(&pg, seeded.tenant, alias).await;
        let (status, body) = running
            .invoke(
                "tools.call",
                "dev:alice",
                call_document(run_id),
                None,
                None,
                None,
            )
            .await;
        assert_refused(&body, status, alias);
        assert!(
            !body.to_string().contains("sealed-document"),
            "{alias}: the refusal carries no sealed plaintext: {body}"
        );
        assert_eq!(stub.hits(), 0, "{alias}: no destination call: {body}");
    }
    assert_eq!(
        ledger_rows(&pg, seeded.tenant).await,
        0,
        "nothing was called"
    );

    running.shutdown().await;
}

/// RQ-07 — a minted licence envelope is valid only for the deployment's standard URL. Named by a
/// binding whose call goes elsewhere, it is refused by name, not swapped for `coding.token`.
// @verify=T13.RQ07.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_minted_alias_for_another_destination_is_refused_and_never_replaced() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = AuthStub::start().await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);

    let run_id = seed_run(&pg, seeded.tenant).await;
    seed_credentialed_tool(&pg, seeded.tenant, run_id, "svc.minted").await;
    seal(&pg, seeded.tenant, "coding.token", "fallback-token").await;
    let envelope = json!({
        "token": "minted-token",
        "expires_at": "2030-01-01T00:00:00Z",
        "source": "licences",
    });
    seal(&pg, seeded.tenant, "svc.minted", &envelope.to_string()).await;

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "tools.call",
            "dev:alice",
            call_document(run_id),
            None,
            None,
            None,
        )
        .await;
    assert_refused(&body, status, "svc.minted");
    assert!(!body.to_string().contains("minted-token"), "{body}");
    assert_eq!(stub.hits(), 0, "no destination call: {body}");
    assert_eq!(
        ledger_rows(&pg, seeded.tenant).await,
        0,
        "nothing was called"
    );

    running.shutdown().await;
}

fn call_document(run_id: Uuid) -> Value {
    json!({
        "run_id": run_id,
        "tool": "coding.jobs.create",
        "input": {"kind": "test", "input": {"source": {"kind": "inline", "files": []}}}
    })
}

/// The one refusal shape: a typed `409` that names the alias and leaks no other credential.
fn assert_refused(body: &Value, status: u16, alias: &str) {
    assert_eq!(status, 409, "{alias} cannot serve the call: {body}");
    assert_eq!(body["type"], "tool_not_ready", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains(alias)),
        "the refusal names {alias}: {body}"
    );
    assert_eq!(body["errors"][0]["field"], "credential_alias", "{body}");
    assert!(!body.to_string().contains("fallback-token"), "{body}");
}

async fn ledger_rows(pg: &support::Pg, tenant: TenantId) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM tool_call WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the ledger rows")
}
