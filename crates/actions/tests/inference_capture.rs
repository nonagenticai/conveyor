//! S16 — the engine's capture seam: one successful model call writes one ledger row, with the
//! router's own token counts, the four-way cache class, the prompt identity and the correlation
//! id the engine sent.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::Router;
use axum::routing::post;
use conveyor_actions::{InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::inference::{CacheStatus, CallerKind, Usage};
use serde_json::{Value, json};
use uuid::Uuid;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_real_external_call_records_the_router_usage_field_for_field() {
    let _router_env = support::ROUTER_ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // A stub that answers the router's path with a genuine `usage` block and echoes the
    // correlation id it received.
    let app =
        axum::Router::new().route(
            "/api/chat/completions",
            axum::routing::post(
                |headers: axum::http::HeaderMap,
                 axum::Json(_body): axum::Json<serde_json::Value>| async move {
                    let correlation = headers
                        .get("x-correlation-id")
                        .and_then(|value| value.to_str().ok())
                        .unwrap_or("missing")
                        .to_owned();
                    let actor = headers
                        .get("x-actor-id")
                        .and_then(|value| value.to_str().ok())
                        .unwrap_or("missing")
                        .to_owned();
                    let project = headers
                        .get("x-project-id")
                        .and_then(|value| value.to_str().ok())
                        .unwrap_or("missing")
                        .to_owned();
                    axum::Json(json!({
                        "id": "chatcmpl-test",
                        "model": "served-model",
                        "correlation": correlation,
                        "actor": actor,
                        "project": project,
                        "choices": [{
                            "index": 0,
                            "message": {"role": "assistant", "content": "ok"},
                            "finish_reason": "stop"
                        }],
                        "usage": {
                            "prompt_tokens": 11,
                            "completion_tokens": 3,
                            "total_tokens": 14,
                            "cache_creation_input_tokens": 0,
                            "cache_read_input_tokens": 6
                        }
                    }))
                },
            ),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    // conveyor#3769 P5: the attribution headers reach only the exact configured estate router.
    support::set_env(
        conveyor_actions::service_endpoint::attribution::INTERNAL_ROUTER_URL_ENV,
        &base,
    );

    let run_id = Uuid::now_v7();
    let step_id = Uuid::now_v7();
    let request = InvokeRequest {
        credential_alias: None,
        action: "completions.create".to_owned(),
        input: json!({
            "model": "alias-model",
            "messages": [{"role": "user", "content": "hello"}],
        }),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-capture".to_owned()),
        trace_id: Some("trace-capture".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: Some(UsageContext {
            caller_kind: CallerKind::ProcessStep,
            run_id: Some(run_id),
            run_step_id: Some(step_id),
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: None,
            prompt_version: None,
            prompt_sha256: None,
            correlation_id: Some("corr-1".to_owned()),
            benchmark_case_id: None,
            call_role: Some("attempt".to_owned()),
        }),
    };
    let outcome = invoke(&pg.runtime, registry(), seeded.tenant, request)
        .await
        .expect("the external call");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        outcome.body["output"]["actor"],
        json!(seeded.user_id.to_string()),
        "the router records the acting principal from X-Actor-Id"
    );
    assert_eq!(
        outcome.body["output"]["project"],
        json!(conveyor_actions::invoke::tenant_level_project_id(seeded.tenant).to_string()),
        "the router records the tenant-level project id from X-Project-Id"
    );

    #[derive(sqlx::FromRow)]
    struct LedgerRow {
        model: String,
        served_model: Option<String>,
        outcome: String,
        prompt_tokens: i32,
        completion_tokens: i32,
        total_tokens: i32,
        cache_read_input_tokens: i32,
        cache_status: String,
        caller_kind: String,
        correlation_id: Option<String>,
        prompt_ref: Option<String>,
        prompt_version: Option<String>,
        prompt_sha256: Option<String>,
        action_invocation_id: Option<Uuid>,
    }
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count");
    assert_eq!(rows, 1, "one model call writes exactly one ledger row");
    let row: LedgerRow = sqlx::query_as(
        "SELECT model, served_model, outcome, prompt_tokens, completion_tokens, total_tokens,
                cache_read_input_tokens, cache_status, caller_kind, correlation_id, prompt_ref,
                prompt_version, prompt_sha256, action_invocation_id
           FROM inference_call",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("the ledger row");
    assert_eq!(row.model, "alias-model", "the requested alias");
    assert_eq!(
        row.served_model.as_deref(),
        Some("served-model"),
        "the provider's answer"
    );
    assert_eq!(row.outcome, "ok", "a served call is ledgered as ok");
    assert_eq!(
        (
            row.prompt_tokens,
            row.completion_tokens,
            row.total_tokens,
            row.cache_read_input_tokens
        ),
        (11, 3, 14, 6),
        "the router's own usage, field for field"
    );
    assert_eq!(row.cache_status, "hit", "read > 0 is a hit");
    assert_eq!(row.caller_kind, "process_step");
    assert_eq!(
        row.correlation_id.as_deref(),
        Some("corr-1"),
        "X-Correlation-Id is stored"
    );
    assert!(
        row.prompt_ref.is_none(),
        "a caller with no compiled prompt records no prompt ref"
    );
    assert!(
        row.prompt_version.is_none(),
        "a caller with no compiled prompt records no prompt version"
    );
    assert!(
        row.prompt_sha256.is_none(),
        "a caller with no compiled prompt records no compiled hash — the messages array is the \
         full request, and its identity is not a prompt identity (S16 W7)"
    );
    assert!(
        row.action_invocation_id.is_some(),
        "the invocation id joins the row to its call"
    );
    support::unset_env(conveyor_actions::service_endpoint::attribution::INTERNAL_ROUTER_URL_ENV);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_call_without_a_usage_context_writes_no_row() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // The same action, invoked without a usage context (an ordinary HTTP call): the engine
    // captures only what the caller named.
    let request = InvokeRequest {
        credential_alias: None,
        action: "completions.create".to_owned(),
        input: json!({"messages": [{"role": "user", "content": "hello"}]}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: None,
        trace_id: None,
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    };
    let _ = invoke(&pg.runtime, registry(), seeded.tenant, request).await;
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count");
    assert_eq!(rows, 0);
}

/// P1.4 — the completeness guarantee is an explicit amendment, not a retry loop.
///
/// A ledger write can fail while the paid model call has already succeeded. The contract is: the
/// call keeps its success, the failure is logged, and the paid call is **never retried** merely to
/// repair its accounting (S16 W7). Break only the ledger and prove all three.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_capture_failure_keeps_the_call_and_never_retries_the_paid_request() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let app = Router::new().route(
        "/api/chat/completions",
        post(move |axum::Json(_body): axum::Json<Value>| {
            let counter = counter.clone();
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                axum::Json(json!({
                    "id": "chatcmpl-capture-failure",
                    "model": "served-model",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": "ok"},
                        "finish_reason": "stop"
                    }],
                    "usage": {
                        "prompt_tokens": 5,
                        "completion_tokens": 2,
                        "total_tokens": 7,
                        "cache_creation_input_tokens": 0,
                        "cache_read_input_tokens": 0
                    }
                }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;

    // Only the capture WRITE fails: the ledger itself stays readable, because the run-level
    // spend gate (§7.5/D45, #526) reads it before a capturing action dispatches. Breaking the
    // table would refuse the call at the gate — correctly — and prove nothing about the
    // capture's savepoint. Revoking INSERT leaves the invocation, audit and idempotency
    // bookkeeping intact, so a 200 still proves the capture rolled back to its own savepoint
    // instead of poisoning the caller's transaction.
    sqlx::query("REVOKE INSERT ON inference_call FROM conveyor_runtime")
        .execute(&pg.super_pool)
        .await
        .expect("break only the capture write");

    let request = InvokeRequest {
        credential_alias: None,
        action: "completions.create".to_owned(),
        input: json!({
            "model": "alias-model",
            "messages": [{"role": "user", "content": "hello"}],
        }),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-capture-failure".to_owned()),
        trace_id: None,
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: Some(UsageContext {
            caller_kind: CallerKind::ProcessStep,
            run_id: Some(Uuid::now_v7()),
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: None,
            prompt_version: None,
            prompt_sha256: None,
            correlation_id: Some("corr-capture-failure".to_owned()),
            benchmark_case_id: None,
            call_role: Some("attempt".to_owned()),
        }),
    };
    let outcome = invoke(&pg.runtime, registry(), seeded.tenant, request)
        .await
        .expect("a capture failure must not fail the paid call");
    assert_eq!(outcome.status, 200, "{}", outcome.body);

    assert_eq!(
        hits.load(Ordering::SeqCst),
        1,
        "the paid model call is never retried to repair accounting"
    );
    let invocations: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM action_invocation WHERE action = 'completions.create'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("count invocations");
    assert_eq!(
        invocations, 1,
        "the action's own bookkeeping still commits after the capture rolled back"
    );
}

/// The committed live capture (conveyor#2317) is itself a checked artefact.
///
/// @verify=S16LIVE-EVIDENCE
///
/// The evidence file records one real router call; this guard keeps the record falsifiable —
/// the receipt's counters must be the router's own numbers, and its cache class must be the
/// D23 derivation of them, so an edited evidence file cannot claim a class its counters deny.
#[test]
fn the_committed_live_capture_receipt_names_a_derived_cache_class() {
    const EVIDENCE: &str = include_str!("../../../docs/evidence/S16-live-completions-capture.md");
    let line = EVIDENCE
        .lines()
        .find(|line| line.starts_with("S16LIVE-RECEIPT "))
        .expect("the evidence file carries one S16LIVE-RECEIPT line");
    let receipt: Value = serde_json::from_str(line.trim_start_matches("S16LIVE-RECEIPT "))
        .expect("the receipt line is JSON");
    let usage = Usage::from_response(&json!({"usage": receipt["router_response_usage"]}))
        .expect("the receipt carries the router's usage object");
    for (field, expected) in [
        ("prompt_tokens", usage.prompt_tokens),
        ("completion_tokens", usage.completion_tokens),
        ("total_tokens", usage.total_tokens),
        (
            "cache_creation_input_tokens",
            usage.cache_creation_input_tokens,
        ),
        ("cache_read_input_tokens", usage.cache_read_input_tokens),
    ] {
        assert_eq!(
            receipt[field].as_i64(),
            Some(i64::from(expected)),
            "the receipt's {field} must equal the router's response"
        );
    }
    assert_eq!(
        receipt["cache_status"].as_str(),
        Some(CacheStatus::of(Some(&usage)).as_str()),
        "the receipt's cache_status must be the D23 derivation of its counters"
    );
    assert!(
        receipt["model"]
            .as_str()
            .is_some_and(|model| !model.is_empty()),
        "the receipt names the requested model"
    );
    assert!(
        receipt["served_model"]
            .as_str()
            .is_some_and(|model| !model.is_empty()),
        "the receipt names the served model"
    );
    assert!(
        receipt["tenant"]
            .as_str()
            .is_some_and(|tenant| !tenant.is_empty()),
        "the receipt names the ledger tenant"
    );
    assert!(
        receipt["created_at"]
            .as_str()
            .is_some_and(|stamp| stamp.contains('T')),
        "the receipt names the ledger timestamp"
    );
}
