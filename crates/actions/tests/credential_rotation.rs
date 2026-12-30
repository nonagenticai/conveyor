//! conveyor#2359 P8 — a repeatedly refused credential alias is quarantined.
//!
//! The broker forwards a binding's sealed `credential_alias` to the destination action; when the
//! destination answers 401/403 twice inside the window, the external-call engine quarantines the
//! alias and the next call answers `409 credential_rotation_required` BEFORE any dispatch. A
//! success after the window clears the counters. Each quarantine doubles its window up to 1 h.
//!
//! @verify=ROTATE.1 — `two_refusals_quarantine_the_alias`
//! @verify=ROTATE.2 — `success_clears_refusals`

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};
use conveyor_actions::{Authority, InvokeRequest};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// A local destination whose answer a test can flip between 401 and 200, counting the calls it
/// actually received (a quarantined call must not reach it).
#[derive(Clone)]
struct StubState {
    hits: Arc<AtomicUsize>,
    refuse: Arc<AtomicBool>,
}

async fn answer(State(state): State<StubState>) -> Response {
    state.hits.fetch_add(1, Ordering::SeqCst);
    if state.refuse.load(Ordering::SeqCst) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"detail": "token_not_found"})),
        )
            .into_response();
    }
    Json(json!({"ok": true})).into_response()
}

struct Stub {
    base: String,
    state: StubState,
    task: tokio::task::JoinHandle<()>,
}

impl Stub {
    async fn start() -> Stub {
        let state = StubState {
            hits: Arc::new(AtomicUsize::new(0)),
            refuse: Arc::new(AtomicBool::new(true)),
        };
        // The external action is declared `POST /api/jobs` (crates/actions/src/integrations/
        // external.rs): only that method and path answer; anything else is 404, so a wrong path
        // or method cannot pass this test through a catch-all.
        let app = axum::Router::new()
            .route("/api/jobs", axum::routing::post(answer))
            .fallback(|| async { StatusCode::NOT_FOUND })
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the destination stub");
        let addr = listener.local_addr().expect("stub address");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            state,
            task,
        }
    }

    fn hits(&self) -> usize {
        self.state.hits.load(Ordering::SeqCst)
    }

    fn succeed(&self) {
        self.state.refuse.store(false, Ordering::SeqCst);
    }
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.task.abort();
    }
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
    .bind(format!("ROTATE-{}", Uuid::now_v7().simple()))
    .bind("Credential rotation")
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
/// `alias` as its sealed credential. Returns the tool id (the event's aggregate).
async fn seed_credentialed_tool(
    pg: &support::Pg,
    tenant: TenantId,
    run_id: Uuid,
    alias: &str,
) -> Uuid {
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
    let tool_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                           handler_action, status)
         VALUES ($1, $2, 'jobs.create', $3, 'write', 30, 'coding_jobs.create', 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .bind(coding_schema())
    .fetch_one(&mut *tx)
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
    tool_id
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

fn call_document(run_id: Uuid) -> Value {
    json!({
        "run_id": run_id,
        "tool": "coding.jobs.create",
        "input": {"kind": "test", "input": {}}
    })
}

/// The health row: `(refusal_count, quarantined_until, quarantine_count)`.
async fn health(
    pg: &support::Pg,
    tenant: TenantId,
    alias: &str,
) -> (i32, Option<DateTime<Utc>>, i32) {
    sqlx::query_as(
        "SELECT refusal_count, quarantined_until, quarantine_count
           FROM tool_credential_health
          WHERE tenant_id = $1 AND credential_alias = $2",
    )
    .bind(tenant.as_uuid())
    .bind(alias)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the credential health row")
}

/// Expire the quarantine without sleeping: a new call is then dispatched again.
async fn expire(pg: &support::Pg, tenant: TenantId, alias: &str) {
    sqlx::query(
        "UPDATE tool_credential_health
            SET quarantined_until = now() - interval '1 second'
          WHERE tenant_id = $1 AND credential_alias = $2",
    )
    .bind(tenant.as_uuid())
    .bind(alias)
    .execute(&pg.super_pool)
    .await
    .expect("expire the quarantine");
}

// @verify=ROTATE.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_refusals_quarantine_the_alias() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = Stub::start().await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);

    let run_id = seed_run(&pg, seeded.tenant).await;
    let tool_id = seed_credentialed_tool(&pg, seeded.tenant, run_id, "svc.binding").await;
    seal(&pg, seeded.tenant, "svc.binding", "binding-token").await;

    let running = support::Running::start(&pg).await;
    let call = call_document(run_id);

    let (first, body) = running
        .invoke("tools.call", "dev:alice", call.clone(), None, None, None)
        .await;
    assert_eq!(first, 403, "the destination refused the credential: {body}");
    let (second, body) = running
        .invoke("tools.call", "dev:alice", call.clone(), None, None, None)
        .await;
    assert_eq!(second, 403, "the second refusal: {body}");
    assert_eq!(
        stub.hits(),
        2,
        "both refusals reached the destination: {body}"
    );

    let (count, until, _) = health(&pg, seeded.tenant, "svc.binding").await;
    assert_eq!(count, 2, "two refusals are counted");
    assert!(until.is_some(), "the alias is quarantined");

    // The next call is refused BEFORE dispatch.
    let (third, body) = running
        .invoke("tools.call", "dev:alice", call, None, None, None)
        .await;
    assert_eq!(third, 409, "the quarantined alias is refused: {body}");
    assert!(
        body.to_string().contains("credential_rotation_required"),
        "the problem names the rotation requirement: {body}"
    );
    assert_eq!(
        stub.hits(),
        2,
        "a quarantined call is never dispatched: {body}"
    );

    // The refusal is an audited fact on the tool's topic, and the existing audit row mechanism
    // records it too.
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND topic = $2 AND type = 'tool.credential_refused'",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(format!("tool:{tool_id}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the credential_refused events");
    assert!(events >= 2, "each refusal is on the tool's topic: {events}");
    let audits: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_event
          WHERE tenant_id = $1 AND action = 'coding_jobs.create' AND status = 'refused'",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the audit rows");
    assert!(
        audits >= 2,
        "the audit row mechanism recorded them: {audits}"
    );

    running.shutdown().await;
}

// @verify=ROTATE.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn quarantine_backs_off_and_expires() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = Stub::start().await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);

    let run_id = seed_run(&pg, seeded.tenant).await;
    seed_credentialed_tool(&pg, seeded.tenant, run_id, "svc.binding").await;
    seal(&pg, seeded.tenant, "svc.binding", "binding-token").await;

    let running = support::Running::start(&pg).await;
    let call = call_document(run_id);
    for _ in 0..2 {
        let (status, body) = running
            .invoke("tools.call", "dev:alice", call.clone(), None, None, None)
            .await;
        assert_eq!(status, 403, "a refused call: {body}");
    }

    let (_, first_until, quarantines) = health(&pg, seeded.tenant, "svc.binding").await;
    let first_until = first_until.expect("quarantined");
    let first_window = (first_until - Utc::now()).num_seconds();
    assert!(
        (50..=70).contains(&first_window),
        "the first window is one minute: {first_window}s"
    );
    assert_eq!(quarantines, 1);

    // The window expires: the next call is dispatched again, and the second quarantine doubles.
    expire(&pg, seeded.tenant, "svc.binding").await;
    let (status, body) = running
        .invoke("tools.call", "dev:alice", call, None, None, None)
        .await;
    assert_eq!(status, 403, "the expired window dispatches again: {body}");
    assert_eq!(stub.hits(), 3, "the call after expiry reached the stub");

    let (_, second_until, quarantines) = health(&pg, seeded.tenant, "svc.binding").await;
    let second_until = second_until.expect("re-quarantined");
    let second_window = (second_until - Utc::now()).num_seconds();
    assert!(
        (100..=140).contains(&second_window),
        "the backoff doubles to two minutes: {second_window}s"
    );
    assert_eq!(quarantines, 2, "the quarantine count grew");

    running.shutdown().await;
}

/// The engine itself keeps the rule, whoever calls it: a named alias that is not sealed is refused
/// before dispatch, the tenant's own `coding.token` is not sent in its place, and the alias is not
/// quarantined for a refusal no destination ever gave (RQ-07; validator finding on P8). The
/// refusal releases the idempotency key, so the same key works once the secret is sealed.
// @verify=T13.RQ07.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_engine_never_sends_a_fallback_for_a_named_alias() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = Stub::start().await;
    stub.succeed();
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);

    // The requested alias is deliberately NOT sealed; the tenant's own secret is.
    seal(&pg, seeded.tenant, "coding.token", "fallback-token").await;
    let request = || InvokeRequest {
        idempotency_key: Some("credential-repair".to_owned()),
        ..engine_request(seeded.user_id, "svc.binding")
    };

    for _ in 0..2 {
        let error = conveyor_actions::invoke(
            &pg.runtime,
            conveyor_actions::registry(),
            seeded.tenant,
            request(),
        )
        .await
        .expect_err("an unsealed alias is refused");
        assert_eq!(error.status, 409, "{}", error.detail);
        assert_eq!(error.code, "tool_not_ready", "{}", error.detail);
        assert!(error.detail.contains("svc.binding"), "{}", error.detail);
    }
    assert_eq!(stub.hits(), 0, "no credential reached the destination");

    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM tool_credential_health
          WHERE tenant_id = $1 AND credential_alias = 'svc.binding'",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the credential health rows");
    assert_eq!(rows, 0, "no destination refused the alias");

    seal(&pg, seeded.tenant, "svc.binding", "binding-token").await;
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(),
    )
    .await
    .expect("the same key works after the repair");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(stub.hits(), 1, "exactly one destination call");
}

/// The engine request the broker would build for `coding_jobs.create` with this alias.
fn engine_request(actor: Uuid, alias: &str) -> InvokeRequest {
    InvokeRequest {
        action: "coding_jobs.create".to_owned(),
        input: json!({"kind": "test", "input": {}}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: conveyor_auth::ScopePolicy::default(),
        authority: Authority::Internal,
        request_id: None,
        trace_id: None,
        depth: 1,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: Some(alias.to_owned()),
    }
}

// @verify=ROTATE.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn success_clears_refusals() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let stub = Stub::start().await;
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &stub.base);

    let run_id = seed_run(&pg, seeded.tenant).await;
    seed_credentialed_tool(&pg, seeded.tenant, run_id, "svc.binding").await;
    seal(&pg, seeded.tenant, "svc.binding", "binding-token").await;

    let running = support::Running::start(&pg).await;
    let call = call_document(run_id);
    for _ in 0..2 {
        let (status, body) = running
            .invoke("tools.call", "dev:alice", call.clone(), None, None, None)
            .await;
        assert_eq!(status, 403, "a refused call: {body}");
    }
    let (count, until, _) = health(&pg, seeded.tenant, "svc.binding").await;
    assert_eq!(count, 2);
    assert!(until.is_some());

    // After the window, a successful call clears the alias.
    expire(&pg, seeded.tenant, "svc.binding").await;
    stub.succeed();
    let (status, body) = running
        .invoke("tools.call", "dev:alice", call, None, None, None)
        .await;
    assert_eq!(status, 200, "the credential works again: {body}");

    let (count, until, quarantines) = health(&pg, seeded.tenant, "svc.binding").await;
    assert_eq!(count, 0, "the refusal count is reset");
    assert!(until.is_none(), "the quarantine is cleared");
    assert_eq!(quarantines, 0, "the backoff counter is reset");
    let first: Option<DateTime<Utc>> = sqlx::query_scalar(
        "SELECT first_refused_at FROM tool_credential_health
          WHERE tenant_id = $1 AND credential_alias = $2",
    )
    .bind(seeded.tenant.as_uuid())
    .bind("svc.binding")
    .fetch_one(&pg.super_pool)
    .await
    .expect("read first_refused_at");
    assert!(first.is_none(), "the first-refusal time is reset");

    running.shutdown().await;
}
