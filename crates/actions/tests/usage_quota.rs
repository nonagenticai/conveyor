//! The tenant usage quota (conveyor#2443 P2).
//!
//! @verify=QUOTA.1 — a tool call at the tenant's per-kind licence cap is refused
//! `429 usage_quota_exceeded` before any handler, network call or `usage_event` write.
//! @verify=QUOTA.2 — a turn under the cap dispatches and is charged once, and an entitlement that
//! names no per-kind cap is unlimited.
//!
//! The cap is the synced entitlement (`app_licence.raw.usage_caps.<kind>`) and the count is the
//! period's `usage_event` rows (calendar month, UTC). The stub router's hit counter is the
//! instrument for "refused before the backend"; the ledger is read back from `usage_event`, never
//! asserted from the broker's return value alone.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use conveyor_actions::{
    ActionError, Authority, InvokeOutcome, InvokeRequest, UsageContext, invoke, registry,
};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

/// One process-global router URL per test: the stub owns `CONVEYOR_EXTERNAL_INFERENCE_URL`, so
/// the suite takes turns.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

// ── the model stub ───────────────────────────────────────────────────────────────────────

#[derive(Clone)]
struct HitCounter(Arc<AtomicUsize>);

struct Router {
    base: String,
    hits: HitCounter,
}

async fn answer(axum::extract::State(hits): axum::extract::State<HitCounter>) -> axum::Json<Value> {
    hits.0.fetch_add(1, Ordering::SeqCst);
    axum::Json(json!({
        "id": "chatcmpl-usage-quota",
        "model": "local-llm",
        "choices": [{
            "index": 0,
            "message": {"role": "assistant", "content": "ok"},
            "finish_reason": "stop"
        }],
        "usage": {"prompt_tokens": 1, "completion_tokens": 0, "total_tokens": 1}
    }))
}

impl Router {
    async fn start() -> Router {
        let hits = HitCounter(Arc::new(AtomicUsize::new(0)));
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state(hits.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the model stub");
        let addr = listener.local_addr().expect("stub address");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Router {
            base: format!("http://{addr}"),
            hits,
        }
    }

    fn hits(&self) -> usize {
        self.hits.0.load(Ordering::SeqCst)
    }
}

// ── the fixture ──────────────────────────────────────────────────────────────────────────

struct Fixture {
    pg: support::Pg,
    tenant: TenantId,
    user_id: Uuid,
    run_id: Uuid,
    router: Router,
}

impl Fixture {
    async fn new(slug: &str) -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, slug, "alice", "Alice").await;
        let router = Router::start().await;
        support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router.base, None)
            .await;
        support::set_env(support::STUB_ENV, &router.base);
        let run_id = seed_run(&pg, seeded.tenant).await;
        seed_echo_tool(&pg, seeded.tenant, run_id).await;
        Fixture {
            pg,
            tenant: seeded.tenant,
            user_id: seeded.user_id,
            run_id,
            router,
        }
    }

    /// Declare the tenant's per-kind caps on the synced entitlement (`app_licence.raw`). The
    /// shared fixture already inserted the active `conveyor` row.
    async fn set_caps(&self, caps: Value) {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scope the entitlement write");
        sqlx::query(
            "UPDATE app_licence SET raw = $3, checked_at = now()
              WHERE tenant_id = $1 AND app_key = $2",
        )
        .bind(self.tenant.as_uuid())
        .bind("conveyor")
        .bind(json!({"active": true, "status": "active", "usage_caps": caps}))
        .execute(&mut *tx)
        .await
        .expect("declare the entitlement caps");
        tx.commit().await.expect("commit the entitlement caps");
    }

    fn request(&self, action: &str, input: Value, usage: UsageContext) -> InvokeRequest {
        InvokeRequest {
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: self.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: Authority::Role,
            request_id: Some("rid-usage-quota".to_owned()),
            trace_id: Some("trace-usage-quota".to_owned()),
            depth: 0,
            // The shared fixture's entitlement row is keyed `conveyor`.
            app_key: "conveyor".to_owned(),
            usage: Some(usage),
            credential_alias: None,
        }
    }

    /// A bound tool call through the broker — the dispatch metered as kind `tool_call`.
    async fn call_tool(&self) -> Result<InvokeOutcome, ActionError> {
        invoke(
            &self.pg.runtime,
            registry(),
            self.tenant,
            self.request(
                "tools.call",
                json!({
                    "run_id": self.run_id,
                    "tool": "fixtures.echo",
                    "input": {"message": "ping"}
                }),
                attribution(Some(self.run_id), None),
            ),
        )
        .await
    }

    /// A model dispatch attributed to a turn — the dispatch metered as kind `turn`.
    async fn call_turn_model(&self, turn_id: Uuid) -> Result<InvokeOutcome, ActionError> {
        invoke(
            &self.pg.runtime,
            registry(),
            self.tenant,
            self.request(
                "completions.create",
                json!({
                    "model": "local-llm",
                    "messages": [{"role": "user", "content": "hello"}]
                }),
                attribution(None, Some(turn_id)),
            ),
        )
        .await
    }

    async fn seed_usage_event(&self, kind: &str, subject: &str) {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scope the usage seed");
        sqlx::query(
            "INSERT INTO usage_event (tenant_id, kind, subject, quantity) VALUES ($1, $2, $3, 1)",
        )
        .bind(self.tenant.as_uuid())
        .bind(kind)
        .bind(subject)
        .execute(&mut *tx)
        .await
        .expect("seed a usage event");
        tx.commit().await.expect("commit the seeded usage event");
    }

    async fn usage_events(&self, kind: &str) -> i64 {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scope the usage read");
        let count = sqlx::query_scalar(
            "SELECT count(*) FROM usage_event WHERE tenant_id = $1 AND kind = $2",
        )
        .bind(self.tenant.as_uuid())
        .bind(kind)
        .fetch_one(&mut *tx)
        .await
        .expect("count the usage events");
        tx.rollback().await.expect("close the usage read");
        count
    }

    async fn inference_calls(&self) -> i64 {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scope the inference read");
        let count = sqlx::query_scalar("SELECT count(*) FROM inference_call WHERE tenant_id = $1")
            .bind(self.tenant.as_uuid())
            .fetch_one(&mut *tx)
            .await
            .expect("count the inference calls");
        tx.rollback().await.expect("close the inference read");
        count
    }

    /// One metered turn: `append_turn_tx` writes exactly one `usage_event` of kind `turn`.
    async fn seed_turn(&self) -> Uuid {
        let mut tx = store::begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scope the turn");
        let conversation: Uuid = sqlx::query_scalar(
            "INSERT INTO conversation (tenant_id, user_id, title)
             VALUES ($1, $2, 'quota') RETURNING id",
        )
        .bind(self.tenant.as_uuid())
        .bind(self.user_id)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the conversation");
        let turn = store::copilot::append_turn_tx(
            &mut tx,
            self.tenant,
            &store::copilot::NewTurn {
                conversation_id: conversation,
                role: "user".to_owned(),
                body: "hello".to_owned(),
                meta: json!({}),
                trace_id: None,
            },
        )
        .await
        .expect("append the metered turn");
        tx.commit().await.expect("commit the turn");
        turn.id
    }
}

fn attribution(run_id: Option<Uuid>, turn_id: Option<Uuid>) -> UsageContext {
    UsageContext {
        caller_kind: CallerKind::ProcessStep,
        run_id,
        run_step_id: None,
        conversation_turn_id: turn_id,
        eval_run_id: None,
        prompt_ref: None,
        prompt_version: None,
        prompt_sha256: None,
        correlation_id: None,
        benchmark_case_id: None,
        call_role: None,
    }
}

async fn seed_run(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let mut tx = store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the run fixture");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Quota board') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("QUOTA-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the run");
    tx.commit().await.expect("commit the run fixture");
    run_id
}

/// One run-bound `fixtures.echo` tool: a read tool whose handler reaches the stub, so the hit
/// counter proves a refused dispatch never ran it.
async fn seed_echo_tool(pg: &support::Pg, tenant: TenantId, run_id: Uuid) {
    let mut tx = store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the tool fixture");
    let toolkit: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status)
         VALUES ($1, 'fixtures', 1, 'Fixtures toolkit', 'fixtures', 'none', 'platform',
                 'published') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert the toolkit");
    let schema = json!({
        "type": "object",
        "properties": {"message": {"type": "string"}},
        "required": ["message"],
        "additionalProperties": false
    });
    sqlx::query(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                           handler_action, status)
         VALUES ($1, $2, 'echo', $3, 'read', 30, 'fixtures.echo', 'published')",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit)
    .bind(&schema)
    .execute(&mut *tx)
    .await
    .expect("insert the tool");
    sqlx::query(
        "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling, enabled)
         VALUES ($1, $2, $3, 'read', true)",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(toolkit)
    .execute(&mut *tx)
    .await
    .expect("insert the tool binding");
    tx.commit().await.expect("commit the tool fixture");
}

// ── QUOTA.1 — the tool call at the cap is refused before dispatch ───────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tool_call_over_the_licence_cap_is_refused_429_before_dispatch() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new("usage-quota-cap").await;
    fixture.set_caps(json!({"tool_call": 1})).await;
    // The period's one permitted tool call is already recorded.
    fixture
        .seed_usage_event(store::usage::TOOL_CALL, "already-counted")
        .await;
    let hits_before = fixture.router.hits();
    let events_before = fixture.usage_events(store::usage::TOOL_CALL).await;

    let error = fixture
        .call_tool()
        .await
        .expect_err("the tenant is at its tool-call cap");

    assert_eq!(error.status, 429, "{error:?}");
    assert_eq!(error.code, "usage_quota_exceeded", "{error:?}");
    assert!(
        error.detail.contains("tool_call"),
        "the refusal names the metered kind: {}",
        error.detail
    );
    assert_eq!(
        fixture.router.hits(),
        hits_before,
        "no handler or network call may run for a refused unit"
    );
    assert_eq!(
        fixture.usage_events(store::usage::TOOL_CALL).await,
        events_before,
        "a refused unit writes no usage_event"
    );
}

// ── QUOTA.2 — under the cap proceeds and is charged once; no cap is unlimited ───────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_turn_under_the_cap_is_dispatched_and_charged_once() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new("usage-quota-turn").await;
    fixture.set_caps(json!({"turn": 2})).await;
    // The turn itself is metered first: one `usage_event` of kind turn, subject = turn id.
    let turn_id = fixture.seed_turn().await;
    assert_eq!(
        fixture.usage_events(store::usage::TURN).await,
        1,
        "the turn append wrote exactly one usage_event"
    );

    let outcome = fixture
        .call_turn_model(turn_id)
        .await
        .expect("one turn under a cap of two is admitted");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(
        fixture.inference_calls().await,
        1,
        "the model call inside the turn is recorded once in inference_call"
    );
    assert_eq!(
        fixture.usage_events(store::usage::TURN).await,
        1,
        "the model call is not a second turn event"
    );

    // An entitlement that names no cap leaves the kind unlimited — never a silent zero.
    fixture.set_caps(json!({})).await;
    let again = fixture
        .call_turn_model(turn_id)
        .await
        .expect("no declared cap is unlimited");
    assert_eq!(again.status, 200, "{}", again.body);
}
