//! @verify=RESB.6 — the broker's spend gate beside its per-minute rate gate.
//!
//! Two refusals on the one governed path: a spend-class call with no declared budget is
//! `429 tool_budget_exceeded`, and a tool whose binding declares `rate_limit_per_min` is
//! `429 tool_rate_limited` once this run has used that many calls in the last 60 seconds. Both
//! happen before the destination, so the stub router's hit counter and the `tool_call` ledger are
//! the instruments: a refused call moves neither.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use conveyor_actions::{
    ActionError, Authority, InvokeOutcome, InvokeRequest, UsageContext, invoke, registry,
};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

/// The stub router owns a process-global env var, so the suite takes turns.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

// ── the instrument ───────────────────────────────────────────────────────────────────────

#[derive(Clone)]
struct HitCounter(Arc<AtomicUsize>);

struct Router {
    base: String,
    hits: HitCounter,
}

async fn answer(axum::extract::State(hits): axum::extract::State<HitCounter>) -> axum::Json<Value> {
    hits.0.fetch_add(1, Ordering::SeqCst);
    axum::Json(json!({
        "id": "chatcmpl-tool-spend-budget",
        "model": "local-llm",
        "choices": [{
            "index": 0,
            "message": {"role": "assistant", "content": "ok"},
            "finish_reason": "stop"
        }],
        "usage": {
            "prompt_tokens": 1_000_000,
            "completion_tokens": 0,
            "total_tokens": 1_000_000
        }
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
            .expect("bind the router stub");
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
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let router = Router::start().await;
        support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router.base, None)
            .await;
        support::set_env(support::STUB_ENV, &router.base);
        let run_id = seed_run(&pg, seeded.tenant).await;
        // The spend tool's run declares no `limits.cost_budget_usd`: the spend gate must refuse.
        seed_tool(
            &pg,
            seeded.tenant,
            run_id,
            "inference",
            "generate",
            "completions.create",
            "spend",
            completion_schema(),
            None,
        )
        .await;
        // A read tool whose binding declares one call per minute: its second call in the window
        // must be refused although the first succeeded.
        seed_tool(
            &pg,
            seeded.tenant,
            run_id,
            "fixtures",
            "echo",
            "fixtures.echo",
            "read",
            echo_schema(),
            Some(1),
        )
        .await;
        Fixture {
            pg,
            tenant: seeded.tenant,
            user_id: seeded.user_id,
            run_id,
            router,
        }
    }

    fn request(&self, tool: &str, input: Value) -> InvokeRequest {
        InvokeRequest {
            credential_alias: None,
            action: "tools.call".to_owned(),
            input: json!({"run_id": self.run_id, "tool": tool, "input": input}),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: self.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: Authority::Role,
            request_id: Some("rid-tool-spend-budget".to_owned()),
            trace_id: Some("trace-tool-spend-budget".to_owned()),
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: Some(UsageContext {
                caller_kind: CallerKind::ProcessStep,
                run_id: Some(self.run_id),
                run_step_id: None,
                conversation_turn_id: None,
                eval_run_id: None,
                prompt_ref: None,
                prompt_version: None,
                prompt_sha256: None,
                correlation_id: None,
                benchmark_case_id: None,
                call_role: Some("attempt".to_owned()),
            }),
        }
    }

    async fn call(&self, tool: &str, input: Value) -> Result<InvokeOutcome, ActionError> {
        invoke(
            &self.pg.runtime,
            registry(),
            self.tenant,
            self.request(tool, input),
        )
        .await
    }

    /// Every `tool_call` row the run owns — a refusal must add none.
    async fn ledger_rows(&self) -> i64 {
        let mut tx = begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scope the ledger read");
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM tool_call WHERE tenant_id = $1 AND run_id = $2",
        )
        .bind(self.tenant.as_uuid())
        .bind(self.run_id)
        .fetch_one(&mut *tx)
        .await
        .expect("count the run's tool calls");
        tx.commit().await.expect("commit the ledger read");
        count
    }
}

async fn seed_run(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the run fixture");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("RESB6-{}", Uuid::now_v7().simple()))
    .bind("RESB.6 proof")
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
    tx.commit().await.expect("commit the run fixture");
    run_id
}

fn completion_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "model": {"type": "string"},
            "messages": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "role": {"type": "string"},
                        "content": {"type": "string"}
                    },
                    "required": ["role", "content"]
                }
            }
        },
        "required": ["messages"],
        "additionalProperties": false
    })
}

fn echo_schema() -> Value {
    json!({
        "type": "object",
        "properties": {"message": {"type": "string"}},
        "required": ["message"],
        "additionalProperties": false
    })
}

/// One toolkit version, one tool and one run-scoped binding carrying `rate_limit_per_min`.
#[allow(clippy::too_many_arguments)] // a fixture: each argument is one column of the row it seeds
async fn seed_tool(
    pg: &support::Pg,
    tenant: TenantId,
    run_id: Uuid,
    toolkit_key: &str,
    tool_key: &str,
    handler_action: &str,
    effect: &str,
    input_schema: Value,
    rate_limit_per_min: Option<i32>,
) {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the tool fixture");
    let toolkit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status)
         VALUES ($1, $2, 1, $3, $4, 'none', 'platform', 'published') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_key)
    .bind(format!("{toolkit_key} toolkit"))
    .bind(toolkit_key)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the toolkit");
    sqlx::query(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                           handler_action, status)
         VALUES ($1, $2, $3, $4, $5, 30, $6, 'published')",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .bind(tool_key)
    .bind(&input_schema)
    .bind(effect)
    .bind(handler_action)
    .execute(&mut *tx)
    .await
    .expect("insert the tool");
    sqlx::query(
        "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling,
                                   rate_limit_per_min, enabled)
         VALUES ($1, $2, $3, $4, $5, true)",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(toolkit_id)
    .bind(effect)
    .bind(rate_limit_per_min)
    .execute(&mut *tx)
    .await
    .expect("insert the binding");
    tx.commit().await.expect("commit the tool fixture");
}

// ── RESB.6(a) — no declared budget refuses the spend call before dispatch ──────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_spend_call_with_no_budget_is_refused_tool_budget_exceeded() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let before = fixture.router.hits();

    let error = fixture
        .call(
            "inference.generate",
            json!({
                "model": "local-llm",
                "messages": [{"role": "user", "content": "hello"}]
            }),
        )
        .await
        .expect_err("no declared budget is no spend authority");

    assert_eq!(error.status, 429, "{error:?}");
    assert_eq!(error.code, "tool_budget_exceeded", "{error:?}");
    assert_eq!(
        fixture.router.hits(),
        before,
        "the refused spend never reached the backend"
    );
    assert_eq!(
        fixture.ledger_rows().await,
        0,
        "a refusal before dispatch leaves no tool_call row"
    );
}

// ── RESB.6(b) — the binding's per-minute limit refuses the second call ────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rate_limited_tool_is_refused_on_its_second_call_in_the_window() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    // Call 1: inside the binding's one-per-minute limit, and it leaves its ledger row.
    let outcome = fixture
        .call("fixtures.echo", json!({"message": "ping"}))
        .await
        .expect("the first call is inside the rate limit");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(fixture.router.hits(), 1);
    assert_eq!(fixture.ledger_rows().await, 1);

    // Call 2: the window already holds one row, so the limit is reached and the call is refused.
    let error = fixture
        .call("fixtures.echo", json!({"message": "ping"}))
        .await
        .expect_err("the second call inside the window is over the limit");

    assert_eq!(error.status, 429, "{error:?}");
    assert_eq!(error.code, "tool_rate_limited", "{error:?}");
    assert!(
        error.detail.contains("per minute"),
        "the refusal names the limit: {}",
        error.detail
    );
    assert_eq!(
        fixture.router.hits(),
        1,
        "the refused call never reached the backend"
    );
    assert_eq!(
        fixture.ledger_rows().await,
        1,
        "a refusal before dispatch writes no tool_call row"
    );
}
