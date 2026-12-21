//! conveyor#2359 P4 — the per-step fail-closed gate.
//!
//! `cargo test -p conveyor-actions --test run_step_gate`
//!
//! GATE.1 (`timeout_fails_closed`): a gate that does not answer within its budget fails the step
//! `503 gate_unavailable`, and no model or tool is called.
//!
//! GATE.2 (`pending_is_deferred`): a gate that answers pending defers the step — a retryable 5xx
//! the step executors already map to `Deferred`. `destructive_still_approval_gated` proves the
//! gate never replaces `require_approval_tx`: a destructive action still needs its approval.

use crate::support;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use conveyor_actions::workflow::agent::run_step;
use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use uuid::Uuid;

/// Serialises every test that binds a process-global stub URL.
static STUBS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// A gate stub answering `verdict` after `delay`, recording every ask.
async fn stub_gate(verdict: &'static str, delay: Duration) -> (String, Arc<Mutex<usize>>) {
    let hits: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    let state = hits.clone();
    let app = axum::Router::new().route(
        "/v1/step-gate",
        axum::routing::post(move || {
            let state = state.clone();
            async move {
                *state.lock().expect("hits") += 1;
                if !delay.is_zero() {
                    tokio::time::sleep(delay).await;
                }
                axum::Json(json!({"verdict": verdict, "reason": "the stub's verdict"}))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind gate stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits)
}

/// A router stub counting the model calls it answers. The loop must make none when the gate fails.
async fn stub_router() -> (String, Arc<Mutex<usize>>) {
    let hits: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    let state = hits.clone();
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move || {
            let state = state.clone();
            async move {
                *state.lock().expect("hits") += 1;
                axum::Json(json!({
                    "id": "chatcmpl-gate",
                    "choices": [{"index": 0,
                                 "message": {"role": "assistant", "content": "x"},
                                 "finish_reason": "stop"}],
                    "usage": {"total_tokens": 1}
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind router stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, hits)
}

/// Opt the tenant in, pointing at the gate stub's step path.
async fn enable_gate(pg: &support::Pg, tenant: TenantId, base: &str) {
    sqlx::query(
        "UPDATE tenant
            SET settings = jsonb_build_object('run_gate',
                jsonb_build_object('enabled', true, 'destination', $2))
          WHERE id = $1",
    )
    .bind(tenant.as_uuid())
    .bind(format!("{base}/v1/step-gate"))
    .execute(&pg.super_pool)
    .await
    .expect("enable the per-step gate");
}

/// A project and a running run row: the verdict table's FK needs a real run, and the loop only
/// gates a live run.
async fn project_and_run(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Gate fixture') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("GATE-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("project");
    sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("run")
}

fn step_input(model: &str) -> Value {
    json!({"model": model, "messages": [{"role": "user", "content": "go"}]})
}

/// A direct engine invocation, as the executor makes it.
fn request(action: &str, input: Value, actor_id: Uuid) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id,
        actor_kind: "service".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(format!("run-step-gate:{action}")),
        trace_id: Some("run-step-gate".to_owned()),
        depth: 1,
        app_key: "conveyor".to_owned(),
        usage: None,
    }
}

// @verify=RUN-GATE.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn timeout_fails_closed() {
    let _guard = STUBS.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (router, router_hits) = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    // The stub never answers within the gate's two-second budget.
    let (gate, gate_hits) = stub_gate("allow", Duration::from_secs(5)).await;
    enable_gate(&pg, seeded.tenant, &gate).await;
    let run = project_and_run(&pg, seeded.tenant).await;

    let error = run_step(
        &pg.runtime,
        seeded.tenant,
        run,
        None,
        None,
        "conveyor",
        None,
        1,
        &step_input("router/medium"),
    )
    .await
    .expect_err("a silent gate must fail the step closed");

    assert_eq!(error.status, 503, "{error}");
    assert_eq!(error.code, "gate_unavailable");
    assert_eq!(
        *gate_hits.lock().expect("hits"),
        1,
        "the gate was asked once"
    );
    assert_eq!(
        *router_hits.lock().expect("hits"),
        0,
        "no model or tool is called on an unanswered gate"
    );
}

// @verify=RUN-GATE.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pending_is_deferred() {
    let _guard = STUBS.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (router, router_hits) = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    let (gate, _) = stub_gate("pending", Duration::ZERO).await;
    enable_gate(&pg, seeded.tenant, &gate).await;
    let run = project_and_run(&pg, seeded.tenant).await;

    let error = run_step(
        &pg.runtime,
        seeded.tenant,
        run,
        None,
        None,
        "conveyor",
        None,
        1,
        &step_input("router/medium"),
    )
    .await
    .expect_err("a pending gate defers the step");

    // The step executors map any `>= 500` to `Deferred`/retryable (workflow/node.rs `run_agent` and
    // process/step.rs), so a pending verdict is retryable, never a failed step.
    assert!(
        error.status >= 500,
        "a deferral is retryable, got {} {}",
        error.status,
        error.code
    );
    assert_eq!(error.code, "gate_pending");
    assert_eq!(
        *router_hits.lock().expect("hits"),
        0,
        "a pending gate defers before any model or tool call"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn destructive_still_approval_gated() {
    let _guard = STUBS.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (gate, _) = stub_gate("allow", Duration::ZERO).await;
    enable_gate(&pg, seeded.tenant, &gate).await;
    let run = project_and_run(&pg, seeded.tenant).await;

    // The gate allows this step ...
    let allowed = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "run.gate",
            json!({"run_id": run, "position": 1}),
            seeded.user_id,
        ),
    )
    .await
    .expect("the gate allows the step");
    assert_eq!(output(&allowed.body)["verdict"], "allow");
    assert_eq!(output(&allowed.body)["enabled"].as_bool(), Some(true));

    // ... and a destructive action with no approval is still refused by `require_approval_tx`:
    // the gate authorises a step, never the destructive effect itself.
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("cards.archive", json!({"id": Uuid::nil()}), seeded.user_id),
    )
    .await
    .expect_err("a destructive action still needs an approval");
    assert_eq!(error.status, 403, "{error}");
    assert_eq!(error.code, "approval_required");
}
