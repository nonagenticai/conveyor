//! TOOL.16 — a burst over the binding's per-minute rate limit is refused with 429.
//!
//! The limit is the grant's own (`tool_binding.rate_limit_per_min`), counted over that binding's
//! `tool_call` rows in the trailing sixty seconds. The test drives the production `tools.call`
//! action: calls inside the limit reach the destination and write their ledger rows; the first
//! call over the limit is refused with `429 rate_limit_exceeded` *before* any backend call and
//! leaves no row. That reason is deliberately distinct from `budget_exceeded` (the run's spend
//! budget), so an operator can tell a burst from an exhausted wallet.

mod support;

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

/// One process-global router URL per test: the stub owns `CONVEYOR_EXTERNAL_FIXTURES_URL`, so
/// this suite takes turns.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// The per-minute ceiling the fixture's binding declares.
const LIMIT_PER_MIN: i32 = 2;

#[derive(Clone)]
struct HitCounter(Arc<AtomicUsize>);

struct Router {
    base: String,
    hits: HitCounter,
}

async fn answer(axum::extract::State(hits): axum::extract::State<HitCounter>) -> axum::Json<Value> {
    hits.0.fetch_add(1, Ordering::SeqCst);
    axum::Json(json!({"ok": true}))
}

impl Router {
    async fn start() -> Router {
        let hits = HitCounter(Arc::new(AtomicUsize::new(0)));
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state(hits.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the fixtures stub");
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
        support::set_env(support::STUB_ENV, &router.base);
        let run_id = seed_run(&pg, seeded.tenant).await;
        seed_echo_tool(&pg, seeded.tenant, run_id, LIMIT_PER_MIN).await;
        Fixture {
            pg,
            tenant: seeded.tenant,
            user_id: seeded.user_id,
            run_id,
            router,
        }
    }

    fn request(&self) -> InvokeRequest {
        InvokeRequest {
            credential_alias: None,
            action: "tools.call".to_owned(),
            input: json!({
                "run_id": self.run_id,
                "tool": "fixtures.echo",
                "input": {"message": "ping"}
            }),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: self.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: Authority::Role,
            request_id: Some("rid-tool16".to_owned()),
            trace_id: Some("trace-tool16".to_owned()),
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: Some(UsageContext {
                caller_kind: CallerKind::ProcessStep,
                run_id: Some(self.run_id),
                run_step_id: None,
                conversation_turn_id: None,
                eval_run_id: None,
                prompt_ref: Some("process:tool16".to_owned()),
                prompt_version: Some("1".to_owned()),
                prompt_sha256: None,
                correlation_id: None,
                benchmark_case_id: None,
            }),
        }
    }

    async fn call_echo(&self) -> Result<InvokeOutcome, ActionError> {
        invoke(&self.pg.runtime, registry(), self.tenant, self.request()).await
    }

    /// Every `tool_call` row the run wrote — the ledger the rate window counts.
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

/// A run the broker call is made for.
async fn seed_run(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the run fixture");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("TOOL16-{}", Uuid::now_v7().simple()))
    .bind("Tool rate limit proof")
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

/// One toolkit version, one published read tool and one run-scoped binding that declares the
/// per-minute ceiling under test.
async fn seed_echo_tool(pg: &support::Pg, tenant: TenantId, run_id: Uuid, rate_limit_per_min: i32) {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the tool fixture");
    let toolkit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status)
         VALUES ($1, 'fixtures', 1, 'Fixtures', 'fixtures', 'none', 'platform', 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert the toolkit");
    sqlx::query(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                           handler_action, status)
         VALUES ($1, $2, 'echo', $3, 'read', 30, 'fixtures.echo', 'published')",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .bind(echo_schema())
    .execute(&mut *tx)
    .await
    .expect("insert the tool");
    sqlx::query(
        "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling,
                                   rate_limit_per_min, enabled)
         VALUES ($1, $2, $3, 'read', $4, true)",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(toolkit_id)
    .bind(rate_limit_per_min)
    .execute(&mut *tx)
    .await
    .expect("insert the binding");
    tx.commit().await.expect("commit the tool fixture");
}

fn echo_schema() -> Value {
    json!({
        "type": "object",
        "properties": {"message": {"type": "string"}},
        "required": ["message"],
        "additionalProperties": false
    })
}

/// @verify=TOOL.16
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_burst_over_the_binding_rate_limit_is_refused_with_429() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    // Calls inside the limit: both reach the destination and write their ledger row.
    for call in 1..=LIMIT_PER_MIN {
        let outcome = fixture
            .call_echo()
            .await
            .expect("a call inside the rate limit is admitted");
        assert_eq!(outcome.status, 200, "call {call}: {}", outcome.body);
    }
    assert_eq!(
        fixture.router.hits(),
        usize::try_from(LIMIT_PER_MIN).expect("a small limit"),
        "every admitted call reached the backend"
    );
    assert_eq!(
        fixture.ledger_rows().await,
        i64::from(LIMIT_PER_MIN),
        "one admitted call, one ledger row"
    );

    // The burst: the next call in the same minute is over the grant's ceiling.
    let before = fixture.router.hits();
    let error = fixture
        .call_echo()
        .await
        .expect_err("the binding's per-minute ceiling has been reached");
    assert_eq!(error.status, 429, "{error:?}");
    assert_eq!(error.code, "rate_limit_exceeded", "{error:?}");
    assert_ne!(
        error.code, "budget_exceeded",
        "a rate refusal must be distinguishable from spend-budget exhaustion"
    );
    assert_eq!(
        fixture.router.hits(),
        before,
        "the refusal must happen before any backend call"
    );
    assert_eq!(
        fixture.ledger_rows().await,
        i64::from(LIMIT_PER_MIN),
        "a refusal before dispatch writes no ledger row"
    );
}

/// @verify=TOOL.16-CONCURRENT
///
/// A simultaneous burst is the case a bare pre-dispatch count cannot hold: every caller reads the
/// window before any of them has written its ledger row, so all of them see "below the limit". The
/// admission must instead commit a reservation before dispatch, so exactly `LIMIT_PER_MIN`
/// callers are admitted and the rest are refused with `429 rate_limit_exceeded` — with no backend
/// hit for a refused call and no ledger row for it either.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_simultaneous_burst_admits_exactly_the_limit() {
    let _serial = SERIAL.lock().await;
    let fixture = Arc::new(Fixture::new().await);

    const K: usize = 6;
    let limit = usize::try_from(LIMIT_PER_MIN).expect("a small limit");
    assert!(
        K > limit,
        "the burst must exceed the limit to exercise the race"
    );

    // Release every caller at the same instant, so they all reach the admission gate together.
    let barrier = Arc::new(tokio::sync::Barrier::new(K));
    let mut set = tokio::task::JoinSet::new();
    for _ in 0..K {
        let fixture = Arc::clone(&fixture);
        let barrier = Arc::clone(&barrier);
        set.spawn(async move {
            barrier.wait().await;
            fixture.call_echo().await
        });
    }

    let mut admitted = 0usize;
    let mut refused = 0usize;
    while let Some(joined) = set.join_next().await {
        match joined.expect("a call task panicked") {
            Ok(outcome) => {
                assert_eq!(outcome.status, 200, "{}", outcome.body);
                admitted += 1;
            }
            Err(error) => {
                assert_eq!(
                    error.status, 429,
                    "a call over the limit is a rate refusal: {error:?}"
                );
                assert_eq!(error.code, "rate_limit_exceeded", "{error:?}");
                refused += 1;
            }
        }
    }

    assert_eq!(
        admitted, limit,
        "exactly the limit is admitted under the burst"
    );
    assert_eq!(refused, K - limit, "every call over the limit is refused");
    assert_eq!(
        fixture.router.hits(),
        limit,
        "only admitted calls reach the backend; a refusal happens before dispatch"
    );
    assert_eq!(
        fixture.ledger_rows().await,
        i64::from(LIMIT_PER_MIN),
        "one admitted call, one ledger row; a refusal writes none"
    );
}
