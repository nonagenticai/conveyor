//! One real call through the estate inference router writes exactly one `inference_call` row
//! carrying a served model — the live rehearsal the S16 plan never had (P0 finding `v1-s16-1`).
//!
//! ```sh
//! CONVEYOR_LIVE_ROUTER_TOKEN=… ~/.claude/scripts/cargo-guard.py test -p conveyor-actions --test inference_live -- --ignored --nocapture
//! ```
//!
//! The caller's licence token is read from `CONVEYOR_LIVE_ROUTER_TOKEN` at run time — no
//! checked-in file carries it — and it is never logged or printed. `CONVEYOR_LIVE_ROUTER_URL`
//! names the internal router base; it has no checked-in default because this repository is
//! public (`scripts/ci/no-private-refs.sh`).
//!
//! The token is minted on a scratch tenant of the licensing service (create → bundle ensure →
//! a 60-minute `bundle-token` for app `inference-router` as the bundle minter), used once here,
//! then its licence is revoked, the tenant archived and erased. The receipt this test prints
//! (`S16LIVE-RECEIPT`) carries no credential; `docs/evidence/S16-live-completions-capture.md`
//! is the committed record of one real run.
//!
//! On success the test prints one `S16LIVE-RECEIPT` line comparing the stored row with the
//! router's own `usage` object and asserting the D23 cache class.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::integrations::inference::INFERENCE_TOKEN_SECRET;
use conveyor_actions::{InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::inference::{CacheStatus, CallerKind, Usage};
use conveyor_store::inference::{ListCalls, list_calls_tx};
use conveyor_store::{begin_scoped, begin_scoped_read_only};
use serde_json::{Value, json};
use uuid::Uuid;

/// The router's reserved platform model: the name its catalogue serves for the estate's own
/// weights (`apps/inference-router/src/policy.rs`, `PLATFORM_MODEL`).
const MODEL: &str = "local-llm";

/// The router base for this live rehearsal, resolved from the environment.
///
/// There is no checked-in default: the internal tailnet hostname must not appear in this public
/// tree, and falling back to the public edge is the ~100 s timeout trap this test removes.
fn live_router_url_from(env: Option<String>) -> Result<String, &'static str> {
    match env.as_deref().map(str::trim) {
        Some(url) if !url.is_empty() => Ok(url.to_owned()),
        _ => Err(
            "CONVEYOR_LIVE_ROUTER_URL must name the internal inference-router base; no default \
             is checked in because this repository is public",
        ),
    }
}

fn live_router_url() -> String {
    live_router_url_from(std::env::var("CONVEYOR_LIVE_ROUTER_URL").ok())
        .unwrap_or_else(|message| panic!("{message}"))
}

/// @verify=IRINTERNAL.1
#[test]
fn default_router_url_is_the_internal_route() {
    // The route is caller-supplied and has no checked-in default: an absent or empty variable is
    // refused rather than silently falling back to the public edge.
    assert!(live_router_url_from(None).is_err());
    assert!(live_router_url_from(Some("   ".to_owned())).is_err());
    assert_eq!(
        live_router_url_from(Some(" https://router.example.com ".to_owned())).unwrap(),
        "https://router.example.com"
    );
}

/// The two live scenarios this run evidences (conveyor#2317).
/// @verify=S16LIVE-CALL
/// @verify=S16LIVE-CACHE
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "needs a real inference router and a licence token"]
async fn one_real_call_through_the_router_writes_one_ledger_row_with_a_served_model() {
    // The licence credential exists only in the environment: hold it in memory, never print it.
    let token = match std::env::var("CONVEYOR_LIVE_ROUTER_TOKEN") {
        Ok(token) if !token.trim().is_empty() => token.trim().to_owned(),
        _ => panic!(
            "CONVEYOR_LIVE_ROUTER_TOKEN is not set; export the inference router's licence token \
             to run this ignored test (the value is never printed)"
        ),
    };
    let router = live_router_url();
    // Set before any client is constructed: the action resolves its base URL from the process
    // environment, and the engine appends `/api/chat/completions`.
    support::set_env("CONVEYOR_EXTERNAL_INFERENCE_URL", &router);

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // The engine opens the tenant's sealed secret and sends it as the bearer, so the tenant is
    // configured exactly as a real BYO tenant would be.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped secret tx");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        INFERENCE_TOKEN_SECRET,
        token.as_bytes(),
        "tenant",
    )
    .await
    .expect("seal the router token");
    tx.commit().await.expect("commit the sealed token");

    let request = InvokeRequest {
        credential_alias: None,
        action: "completions.create".to_owned(),
        input: json!({
            "model": MODEL,
            "messages": [{"role": "user", "content": "say ok"}],
        }),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-inference-live".to_owned()),
        trace_id: Some("trace-inference-live".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        // A usage context is what the capture seam records: without it the engine writes no row.
        usage: Some(UsageContext {
            caller_kind: CallerKind::ProcessStep,
            run_id: Some(Uuid::now_v7()),
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: None,
            prompt_version: None,
            prompt_sha256: None,
            correlation_id: Some(Uuid::now_v7().to_string()),
            benchmark_case_id: None,
            call_role: Some("attempt".to_owned()),
        }),
    };
    let outcome = invoke(&pg.runtime, registry(), seeded.tenant, request)
        .await
        .expect("the live router call");
    assert_eq!(outcome.status, 200, "{}", outcome.body);

    let message = outcome.body["output"]["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or_default();
    assert!(
        !message.trim().is_empty(),
        "the router answered no assistant message: {}",
        outcome.body
    );

    // The scoped read: RLS confines it to the tenant, and a fresh tenant made exactly one call.
    let mut read = begin_scoped_read_only(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped ledger read");
    let calls = list_calls_tx(
        &mut read,
        seeded.tenant,
        &ListCalls {
            limit: 10,
            ..ListCalls::default()
        },
    )
    .await
    .expect("the tenant's inference ledger");
    read.commit().await.expect("close the ledger read");

    assert_eq!(
        calls.len(),
        1,
        "one real call must write exactly one inference_call row, got {}",
        calls.len()
    );
    let call = &calls[0];
    assert_eq!(call.model, MODEL, "the requested model is ledgered");
    assert_eq!(call.outcome, "ok", "a served call is ledgered as ok");
    assert!(
        call.served_model
            .as_deref()
            .is_some_and(|served| !served.trim().is_empty()),
        "the router's own served model must be recorded, not null: {:?}",
        call.served_model
    );

    // S16's gate: the stored row is asserted against the router's own response, field for
    // field — the same usage numbers and the cache class the D23 rule derives from them. A
    // fixture cannot prove the capture seam; this comparison can.
    let response = &outcome.body["output"];
    let usage = Usage::from_response(response)
        .expect("the router's response carries a usage object for a served call");
    assert_eq!(
        call.prompt_tokens, usage.prompt_tokens,
        "prompt_tokens must equal the router's usage"
    );
    assert_eq!(
        call.completion_tokens, usage.completion_tokens,
        "completion_tokens must equal the router's usage"
    );
    assert_eq!(
        call.total_tokens, usage.total_tokens,
        "total_tokens must equal the router's usage"
    );
    assert_eq!(
        call.cache_creation_input_tokens, usage.cache_creation_input_tokens,
        "cache_creation_input_tokens must equal the router's usage"
    );
    assert_eq!(
        call.cache_read_input_tokens, usage.cache_read_input_tokens,
        "cache_read_input_tokens must equal the router's usage"
    );
    let expected_cache = CacheStatus::of(Some(&usage));
    assert_eq!(
        call.cache_status,
        expected_cache.as_str(),
        "the ledger's cache_status must be the D23 derivation of the router's counters"
    );

    // The receipt is the evidence the run leaves behind. It carries no credential.
    println!(
        "S16LIVE-RECEIPT {}",
        json!({
            "tenant": seeded.tenant.to_string(),
            "caller_kind": call.caller_kind,
            "prompt_ref": call.prompt_ref,
            "model": call.model,
            "served_model": call.served_model,
            "created_at": call.created_at.to_rfc3339(),
            "outcome": call.outcome,
            "latency_ms": call.latency_ms,
            "prompt_tokens": call.prompt_tokens,
            "completion_tokens": call.completion_tokens,
            "total_tokens": call.total_tokens,
            "cache_creation_input_tokens": call.cache_creation_input_tokens,
            "cache_read_input_tokens": call.cache_read_input_tokens,
            "cache_status": call.cache_status,
            "router_response_usage": response.get("usage").cloned().unwrap_or(Value::Null),
        })
    );
}
