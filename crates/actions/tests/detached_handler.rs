//! @verify=EXECTOOLS-P3.1 — a detached tool call runs without an open invocation transaction.
//!
//! The probe action is registered into the process registry with `inventory::submit!` and
//! dispatched through [`HandlerRef::Detached`]. Its handler waits until the test's own pool query
//! has completed; with a pool of exactly one connection that is only possible when the engine
//! committed the idempotency claim before the handler and holds no transaction while it runs.
//!
//! The same test asserts the engine's bookkeeping: exactly one `action_invocation` row and one
//! `audit_event`, a replay of the key returns the stored output without a second handler call, and
//! a non-`Internal` authority is refused before the handler.

mod support;

use std::borrow::Cow;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use conveyor_actions::invoke::{ActionError, Authority, HandlerCtx, InvokeRequest};
use conveyor_actions::spec::{
    ActionKind, ActionSpec, AgentHints, Confirm, DetachedFuture, Effect, HandlerOutput, HandlerRef,
    SchemaRef, Tenancy,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tokio::sync::Notify;

/// Set once the handler is running, so the test can prove the pool is free while it waits.
static STARTED: Notify = Notify::const_new();
/// Released by the test after its own pool query completes.
static GO: Notify = Notify::const_new();
/// How many times the handler actually ran.
static CALLS: AtomicUsize = AtomicUsize::new(0);

/// The probe input: closed, so an unexpected member is a schema refusal.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ProbeIn {
    #[serde(default)]
    #[allow(dead_code)]
    ping: Option<String>,
}

/// The probe output.
#[derive(Debug, serde::Serialize, JsonSchema)]
struct ProbeOut {
    ok: bool,
}

fn probe_input() -> schemars::Schema {
    schemars::schema_for!(ProbeIn)
}
fn probe_output() -> schemars::Schema {
    schemars::schema_for!(ProbeOut)
}

fn probe_handler(pool: &PgPool, _ctx: HandlerCtx, _input: Value) -> DetachedFuture<'_> {
    Box::pin(async move {
        CALLS.fetch_add(1, Ordering::SeqCst);
        STARTED.notify_one();
        GO.notified().await;
        // The handler's own one-statement query: it needs the pool, which the invocation
        // transaction would already be holding if the engine had not committed first.
        sqlx::query("SELECT 1")
            .execute(pool)
            .await
            .map_err(|error| {
                ActionError::new(
                    500,
                    "probe_database",
                    format!("the probe handler could not use the pool: {error}"),
                )
            })?;
        Ok(HandlerOutput::ok(json!(ProbeOut { ok: true })))
    })
}

fn probe_spec() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed("test.detached_probe"),
        version: 1,
        kind: ActionKind::Internal,
        input: SchemaRef::Compiled(probe_input),
        output: SchemaRef::Compiled(probe_output),
        scopes: Cow::Borrowed(&[]),
        idempotent: true,
        timeout_ms: 30_000,
        effect: Effect::Read,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints::default(),
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        handler: HandlerRef::Detached(probe_handler),
    }
}
inventory::submit! { conveyor_actions::registry::ActionRegistration::new(probe_spec) }

/// A detached handler that refuses: the engine must still ledger the failed invocation.
fn fail_handler(_pool: &PgPool, _ctx: HandlerCtx, _input: Value) -> DetachedFuture<'_> {
    Box::pin(async move {
        Err(ActionError::new(
            422,
            "probe_refused",
            "the probe refused this call",
        ))
    })
}

fn fail_spec() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed("test.detached_fail"),
        version: 1,
        kind: ActionKind::Internal,
        input: SchemaRef::Compiled(probe_input),
        output: SchemaRef::Compiled(probe_output),
        scopes: Cow::Borrowed(&[]),
        idempotent: true,
        timeout_ms: 30_000,
        effect: Effect::Read,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints::default(),
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        handler: HandlerRef::Detached(fail_handler),
    }
}
inventory::submit! { conveyor_actions::registry::ActionRegistration::new(fail_spec) }

fn request(seeded: &support::Seeded, key: &str) -> InvokeRequest {
    InvokeRequest {
        action: "test.detached_probe".to_owned(),
        input: json!({"ping": "x"}),
        precondition: None,
        idempotency_key: Some(key.to_owned()),
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "service".to_owned(),
        role: conveyor_auth::Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("probe".to_owned()),
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: None,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_detached_handler_runs_without_an_open_transaction() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // Exactly one connection: if the invocation transaction were still open while the handler
    // waits, the test's query below could not get one.
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(10))
        .connect(&pg.runtime_url)
        .await
        .expect("a single-connection runtime pool");

    let first = {
        let pool = pool.clone();
        let tenant = seeded.tenant;
        let request = request(&seeded, "probe-key");
        tokio::spawn(async move {
            conveyor_actions::invoke(&pool, conveyor_actions::registry(), tenant, request).await
        })
    };

    tokio::time::timeout(Duration::from_secs(15), STARTED.notified())
        .await
        .expect("the detached handler started");
    // THE assertion of P3.1: while the handler is running, the only connection is free. An open
    // invocation transaction would make this wait until the handler finished (the handler waits
    // for this query), and the acquire timeout would fire instead.
    sqlx::query("SELECT 1")
        .execute(&pool)
        .await
        .expect("the pool is free while the detached handler waits");
    GO.notify_one();

    let outcome = first
        .await
        .expect("the invocation task")
        .expect("the detached invocation succeeds");
    assert_eq!(outcome.status, 200);
    assert!(!outcome.replayed);
    assert!(outcome.invocation_id.is_some());
    assert_eq!(CALLS.load(Ordering::SeqCst), 1, "the handler ran once");

    // A replay of the same key returns the stored output without calling the handler again.
    let replay = conveyor_actions::invoke(
        &pool,
        conveyor_actions::registry(),
        seeded.tenant,
        request(&seeded, "probe-key"),
    )
    .await
    .expect("the replay");
    assert!(replay.replayed, "the second call is a replay");
    assert_eq!(
        replay.body, outcome.body,
        "a replay returns the stored body"
    );
    assert_eq!(
        CALLS.load(Ordering::SeqCst),
        1,
        "the replay did not re-run the handler"
    );

    // Exactly one invocation row and one audit event, both in the caller's tenant.
    let (invocations, audits): (i64, i64) = sqlx::query_as(
        "SELECT
             (SELECT count(*) FROM action_invocation
               WHERE tenant_id = $1 AND action = 'test.detached_probe'),
             (SELECT count(*) FROM audit_event
               WHERE tenant_id = $1 AND action = 'test.detached_probe')",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the bookkeeping rows");
    assert_eq!(
        (invocations, audits),
        (1, 1),
        "one invocation, one audit event"
    );

    // A non-Internal authority is refused before the handler: the sandbox tools are agent-loop
    // only, never an HTTP or MCP surface.
    let mut denied = request(&seeded, "probe-key-denied");
    denied.authority = Authority::Role;
    // A human admin holds every scope, so the refusal below is the detached arm's own: the
    // sandbox tools are agent-loop only.
    denied.role = conveyor_auth::Role::Admin;
    denied.actor_kind = "user".to_owned();
    let error =
        conveyor_actions::invoke(&pool, conveyor_actions::registry(), seeded.tenant, denied)
            .await
            .expect_err("a role caller is refused");
    assert_eq!(error.status, 403, "{error}");
    assert_eq!(error.code, "internal_action");
    assert_eq!(
        CALLS.load(Ordering::SeqCst),
        1,
        "the refusal reached no handler"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_detached_call_is_ledgered() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(10))
        .connect(&pg.runtime_url)
        .await
        .expect("a single-connection runtime pool");

    let mut req = request(&seeded, "fail-key");
    req.action = "test.detached_fail".to_owned();
    let error = conveyor_actions::invoke(&pool, conveyor_actions::registry(), seeded.tenant, req)
        .await
        .expect_err("the probe refuses");
    assert_eq!(error.status, 422, "{error}");
    assert_eq!(error.code, "probe_refused");

    let (invocations, audits): (i64, i64) = sqlx::query_as(
        "SELECT
             (SELECT count(*) FROM action_invocation
               WHERE tenant_id = $1 AND action = 'test.detached_fail'),
             (SELECT count(*) FROM audit_event
               WHERE tenant_id = $1 AND action = 'test.detached_fail')",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the failed call's bookkeeping");
    assert_eq!(
        (invocations, audits),
        (1, 1),
        "a refused call is ledgered exactly once"
    );
}

/// RQ-07 — a detached handler never sees the credential a binding names, so a call that carries one
/// is refused by name before the handler runs. The refusal claims nothing: the same idempotency
/// key then serves the call without an alias.
// @verify=T13.RQ07.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_detached_call_that_names_a_credential_is_refused_before_the_handler() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let call = |alias: Option<&str>| {
        let mut request = request(&seeded, "alias-key");
        request.action = "test.detached_fail".to_owned();
        request.credential_alias = alias.map(str::to_owned);
        conveyor_actions::invoke(
            &pg.runtime,
            conveyor_actions::registry(),
            seeded.tenant,
            request,
        )
    };

    let error = call(Some("svc.binding"))
        .await
        .expect_err("the alias cannot be honoured");
    assert_eq!(error.status, 409, "{error}");
    assert_eq!(error.code, "tool_not_ready");
    assert!(error.detail.contains("svc.binding"), "{error}");
    assert_eq!(error.errors[0].field, "credential_alias");
    assert_eq!(error.errors[0].code, "not_used_by_tool");

    let (invocations, audits): (i64, i64) = sqlx::query_as(
        "SELECT
             (SELECT count(*) FROM action_invocation
               WHERE tenant_id = $1 AND action = 'test.detached_fail' AND outcome = 'refused'),
             (SELECT count(*) FROM audit_event
               WHERE tenant_id = $1 AND action = 'test.detached_fail')",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the refused call's bookkeeping");
    assert_eq!(
        (invocations, audits),
        (1, 1),
        "the refusal is recorded once"
    );

    // The probe's own answer proves that the handler is reached without an alias.
    let error = call(None).await.expect_err("the probe refuses");
    assert_eq!(error.code, "probe_refused", "{error}");
}
