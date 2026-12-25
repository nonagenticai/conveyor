//! WP-CB — campaign-programme spend budget, read-time usage roll-up and crossing approval path
//! (M5A.5, M3.3, D9).
//!
//! Source-complete integration tests; runtime execution is pending preflight
//! (`cargo test -p conveyor-actions --test integration campaign_budget`).
//!
//! @verify=CBUDGET.2 `campaign.budget_set/get/list` store and read one campaign-programme USD
//!                 budget; `campaign.usage_get` rolls up real `inference_call`, `tool_call` and
//!                 `usage_event` rows at read time; a crossed budget refuses a paid call before
//!                 dispatch; crossing opens an existing `approvals.*` gate that a person decides
//!                 (the requester cannot decide) and an approved increase admits the call; a
//!                 campaign without a budget keeps the existing behaviour; budgets and usage are
//!                 tenant-scoped under ENABLE + FORCE RLS with composite tenant FKs; no caller
//!                 metric is accepted.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use conveyor_actions::{
    ActionError, Authority, InvokeOutcome, InvokeRequest, UsageContext, invoke, registry,
};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use uuid::Uuid;

/// One stub-router URL per test: the stub owns `CONVEYOR_EXTERNAL_FIXTURES_URL`.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Migration 0045's seeded price for `local-llm`, per 1M input tokens.
const LOCAL_LLM_INPUT_USD_PER_1M: f64 = 0.14;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|database| database.code())
        .map(|code| code.into_owned())
}

// ── the stub model router ────────────────────────────────────────────────────────────────

#[derive(Clone)]
struct HitCounter(Arc<AtomicUsize>);

struct Router {
    base: String,
    hits: HitCounter,
}

async fn answer(axum::extract::State(hits): axum::extract::State<HitCounter>) -> axum::Json<Value> {
    hits.0.fetch_add(1, Ordering::SeqCst);
    axum::Json(json!({
        "id": "chatcmpl-campaign-budget",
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

// ── requests ─────────────────────────────────────────────────────────────────────────────

fn request_as(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some("rid-campaign-budget".to_owned()),
        trace_id: Some("trace-campaign-budget".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    }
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

fn tool_request(actor: Uuid, run_id: Uuid, tool: &str, input: Value) -> InvokeRequest {
    let mut request = model_request(actor, run_id);
    request.action = "tools.call".to_owned();
    request.input = json!({"run_id": run_id, "tool": tool, "input": input});
    request.request_id = Some("rid-campaign-budget-tool".to_owned());
    request.trace_id = Some("trace-campaign-budget-tool".to_owned());
    request
}

fn model_request(actor: Uuid, run_id: Uuid) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: "completions.create".to_owned(),
        input: json!({
            "model": "local-llm",
            "messages": [{"role": "user", "content": "hello"}]
        }),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some("rid-campaign-budget-model".to_owned()),
        trace_id: Some("trace-campaign-budget-model".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: Some(UsageContext {
            caller_kind: CallerKind::ProcessStep,
            run_id: Some(run_id),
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

// ── the fixture ──────────────────────────────────────────────────────────────────────────

struct Fixture {
    pg: support::Pg,
    tenant: TenantId,
    tenant_id: Uuid,
    user_id: Uuid,
    reviewer_id: Uuid,
    programme_id: Uuid,
    project_id: Uuid,
    campaign_id: Uuid,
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
        let programme_id: Uuid = sqlx::query_scalar(
            "INSERT INTO programme (tenant_id, name, owner_user_id)
             VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(format!(
            "Campaign budget programme {}",
            Uuid::now_v7().simple()
        ))
        .bind(seeded.user_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the campaign budget programme");
        let project_id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, programme_id)
             VALUES ($1, $2, 'Campaign budget project', $3) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(format!("CBUD-{}", Uuid::now_v7().simple()))
        .bind(programme_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the campaign budget project");
        let campaign_id: Uuid = sqlx::query_scalar(
            "INSERT INTO campaign
                 (tenant_id, name, accountable_seat, programme_id, project_id)
             VALUES ($1, 'Budget campaign', $2, $3, $4) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(seeded.user_id)
        .bind(programme_id)
        .bind(project_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the campaign budget campaign");
        let run_id: Uuid = sqlx::query_scalar(
            "INSERT INTO run (tenant_id, project_id, status, inputs)
             VALUES ($1, $2, 'running', $3) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(project_id)
        .bind(json!({"limits": {"cost_budget_usd": 10.0}}))
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the campaign budget run");
        let reviewer_id = support::reviewer_id(&pg).await;
        Fixture {
            pg,
            tenant: seeded.tenant,
            tenant_id: seeded.tenant_id,
            user_id: seeded.user_id,
            reviewer_id,
            programme_id,
            project_id,
            campaign_id,
            run_id,
            router,
        }
    }

    async fn call_as_user(&self, action: &str, input: Value) -> Result<InvokeOutcome, ActionError> {
        self.call_as(self.user_id, action, input).await
    }

    async fn call_as_reviewer(
        &self,
        action: &str,
        input: Value,
    ) -> Result<InvokeOutcome, ActionError> {
        self.call_as(self.reviewer_id, action, input).await
    }

    async fn call_as(
        &self,
        actor: Uuid,
        action: &str,
        input: Value,
    ) -> Result<InvokeOutcome, ActionError> {
        invoke(
            &self.pg.runtime,
            registry(),
            self.tenant,
            request_as(actor, action, input),
        )
        .await
    }

    async fn model_call(&self) -> Result<InvokeOutcome, ActionError> {
        invoke(
            &self.pg.runtime,
            registry(),
            self.tenant,
            model_request(self.user_id, self.run_id),
        )
        .await
    }

    async fn tools_call(&self, tool: &str, input: Value) -> Result<InvokeOutcome, ActionError> {
        invoke(
            &self.pg.runtime,
            registry(),
            self.tenant,
            tool_request(self.user_id, self.run_id, tool, input),
        )
        .await
    }

    /// One run-scoped spend tool over `completions.create`, for the broker's spend gate.
    async fn seed_spend_tool(&self) {
        let toolkit_id: Uuid = sqlx::query_scalar(
            "INSERT INTO toolkit
                 (tenant_id, key, toolkit_version, title, service, auth_adapter, owner, status)
             VALUES ($1, 'inference', 1, 'Inference toolkit', 'inference', 'none', 'platform',
                     'published')
             RETURNING id",
        )
        .bind(self.tenant_id)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the inference toolkit");
        sqlx::query(
            "INSERT INTO tool
                 (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                  handler_action, status)
             VALUES ($1, $2, 'generate', $3, 'spend', 30, 'completions.create', 'published')",
        )
        .bind(self.tenant_id)
        .bind(toolkit_id)
        .bind(completion_schema())
        .execute(&self.pg.super_pool)
        .await
        .expect("insert the inference tool");
        sqlx::query(
            "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling, enabled)
             VALUES ($1, $2, $3, 'spend', true)",
        )
        .bind(self.tenant_id)
        .bind(self.run_id)
        .bind(toolkit_id)
        .execute(&self.pg.super_pool)
        .await
        .expect("insert the spend tool binding");
    }

    async fn set_budget(&self, ceiling_usd: f64, threshold_usd: Option<f64>) -> InvokeOutcome {
        let mut input = json!({
            "campaign_id": self.campaign_id,
            "ceiling_usd": ceiling_usd
        });
        if let Some(threshold_usd) = threshold_usd {
            input["approval_threshold_usd"] = json!(threshold_usd);
        }
        self.call_as_user("campaign.budget_set", input)
            .await
            .expect("campaign.budget_set succeeds")
    }

    /// One priced `inference_call` for the run: 1M prompt tokens at the seeded `local-llm` rate.
    async fn seed_inference_spend(&self) {
        sqlx::query(
            "INSERT INTO inference_call
                 (tenant_id, caller_kind, run_id, model, served_model, prompt_tokens,
                  completion_tokens, total_tokens, cache_status, outcome)
             VALUES ($1, 'process_step', $2, 'local-llm', 'local-llm', 1000000, 0, 1000000,
                     'unknown', 'ok')",
        )
        .bind(self.tenant_id)
        .bind(self.run_id)
        .execute(&self.pg.super_pool)
        .await
        .expect("insert the priced inference call");
    }

    /// One non-capturing `tool_call` with a real cost and its metered `usage_event` row.
    async fn seed_tool_spend(&self, cost_usd: f64) {
        let toolkit_id: Uuid = sqlx::query_scalar(
            "INSERT INTO toolkit
                 (tenant_id, key, toolkit_version, title, service, auth_adapter, owner, status)
             VALUES ($1, $2, 1, 'Budget toolkit', 'fixtures', 'none', 'platform', 'published')
             RETURNING id",
        )
        .bind(self.tenant_id)
        .bind(format!("budget_toolkit_{}", Uuid::now_v7().simple()))
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the toolkit");
        let tool_id: Uuid = sqlx::query_scalar(
            "INSERT INTO tool
                 (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                  handler_action, status)
             VALUES ($1, $2, 'echo', '{}'::jsonb, 'read', 30, 'fixtures.echo', 'published')
             RETURNING id",
        )
        .bind(self.tenant_id)
        .bind(toolkit_id)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the tool");
        let cost = Decimal::try_from(cost_usd).expect("a decimal fixture cost");
        let tool_call_id: Uuid = sqlx::query_scalar(
            "INSERT INTO tool_call
                 (tenant_id, run_id, tool_id, tool_key, toolkit_key, toolkit_version,
                  input_hash, status, latency_ms, cost)
             VALUES ($1, $2, $3, 'echo', 'fixtures', 1, $4, 'ok', 1, $5)
             RETURNING id",
        )
        .bind(self.tenant_id)
        .bind(self.run_id)
        .bind(tool_id)
        .bind("b".repeat(64))
        .bind(cost)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("insert the tool call");
        sqlx::query(
            "INSERT INTO usage_event (tenant_id, kind, subject, quantity)
             VALUES ($1, 'tool_call', $2, 1)",
        )
        .bind(self.tenant_id)
        .bind(tool_call_id.to_string())
        .execute(&self.pg.super_pool)
        .await
        .expect("insert the metered tool_call usage event");
    }

    async fn inference_call_count(&self) -> i64 {
        sqlx::query_scalar(
            "SELECT count(*)::bigint FROM inference_call
              WHERE tenant_id = $1 AND run_id = $2",
        )
        .bind(self.tenant_id)
        .bind(self.run_id)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("count the run's inference calls")
    }

    async fn tool_call_count(&self) -> i64 {
        sqlx::query_scalar(
            "SELECT count(*)::bigint FROM tool_call WHERE tenant_id = $1 AND run_id = $2",
        )
        .bind(self.tenant_id)
        .bind(self.run_id)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("count the run's tool calls")
    }
}

async fn call_in(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        tenant,
        request_as(actor, action, input),
    )
    .await
}

/// Wait until a backend in this test database is blocked on a lock, so a test can commit the
/// transaction holding the row lock at the exact moment the competing write reaches its UPDATE.
async fn wait_for_lock_waiter(pg: &support::Pg) {
    for _ in 0..500 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*)::bigint
               FROM pg_stat_activity
              WHERE datname = current_database()
                AND pid <> pg_backend_pid()
                AND wait_event_type = 'Lock'",
        )
        .fetch_one(&pg.super_pool)
        .await
        .expect("read pg_stat_activity");
        if waiting > 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("the competing budget update never blocked on the row lock");
}

// ── tests ─────────────────────────────────────────────────────────────────────────────────

/// @verify=CBUDGET.2 — set/get/list one budget, and read-time usage from real ledger rows.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_campaign_budget_is_set_read_listed_and_rolls_up_real_ledger_rows() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let set = fixture.set_budget(1.5, Some(1.0)).await;
    assert_eq!(set.status, 201, "{}", set.body);
    let out = output(&set.body);
    let budget_id = text(out, "id");
    assert_eq!(out["campaign_id"], json!(fixture.campaign_id.to_string()));
    assert_eq!(out["programme_id"], json!(fixture.programme_id.to_string()));
    assert_eq!(out["project_id"], json!(fixture.project_id.to_string()));
    assert_eq!(out["ceiling_usd"].as_f64(), Some(1.5));
    assert_eq!(out["effective_ceiling_usd"].as_f64(), Some(1.5));
    assert_eq!(out["approval_threshold_usd"].as_f64(), Some(1.0));
    assert_eq!(out["spent_usd"].as_f64(), Some(0.0));
    assert_eq!(out["remaining_usd"].as_f64(), Some(1.5));
    assert_eq!(out["state"], json!("within_budget"));

    let got = fixture
        .call_as_user(
            "campaign.budget_get",
            json!({"campaign_id": fixture.campaign_id}),
        )
        .await
        .expect("campaign.budget_get");
    assert_eq!(got.status, 200, "{}", got.body);
    assert_eq!(output(&got.body)["id"], json!(budget_id));
    assert_eq!(output(&got.body)["state"], json!("within_budget"));

    let listed = fixture
        .call_as_user("campaign.budget_list", json!({}))
        .await
        .expect("campaign.budget_list");
    assert_eq!(listed.status, 200, "{}", listed.body);
    let items = output(&listed.body)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{}", listed.body);
    assert_eq!(items[0]["id"], json!(budget_id));
    assert_eq!(items[0]["ceiling_usd"].as_f64(), Some(1.5));

    // Two real ledger sources: one priced inference row (0.14) and one priced tool row (0.25),
    // with the tool_call's metered usage_event row.
    fixture.seed_inference_spend().await;
    fixture.seed_tool_spend(0.25).await;

    let usage = fixture
        .call_as_user(
            "campaign.usage_get",
            json!({"campaign_id": fixture.campaign_id}),
        )
        .await
        .expect("campaign.usage_get");
    assert_eq!(usage.status, 200, "{}", usage.body);
    let u = output(&usage.body);
    let spent = u["spent_usd"].as_f64().expect("spent_usd");
    assert!(
        (spent - (LOCAL_LLM_INPUT_USD_PER_1M + 0.25)).abs() < 1e-9,
        "read-time spend is inference + tool cost: {u}"
    );
    assert!(
        (u["inference_cost_usd"].as_f64().expect("inference cost") - LOCAL_LLM_INPUT_USD_PER_1M)
            .abs()
            < 1e-9,
        "{u}"
    );
    assert!(
        (u["tool_cost_usd"].as_f64().expect("tool cost") - 0.25).abs() < 1e-9,
        "{u}"
    );
    assert_eq!(u["inference_calls"], json!(1));
    assert_eq!(u["priced_inference_calls"], json!(1));
    assert_eq!(u["tool_calls"], json!(1));
    assert_eq!(u["priced_tool_calls"], json!(1));
    assert_eq!(u["usage_events"], json!(1));
    assert_eq!(u["runs"], json!(1));
    assert_eq!(u["budget_id"], json!(budget_id));
    assert_eq!(u["state"], json!("within_budget"));

    // The usage input schema is closed to `campaign_id`; a caller-supplied metric is refused.
    let registry = conveyor_actions::registry::registry();
    let spec = registry
        .get("campaign.usage_get")
        .expect("campaign.usage_get is registered");
    let schema = spec.input.json();
    let mut properties: Vec<String> = schema["properties"]
        .as_object()
        .expect("properties")
        .keys()
        .cloned()
        .collect();
    properties.sort();
    assert_eq!(properties, vec!["campaign_id".to_owned()], "{schema}");
    let refused = fixture
        .call_as_user(
            "campaign.usage_get",
            json!({
                "campaign_id": fixture.campaign_id,
                "spent_usd": 0.0,
                "inference_calls": 999
            }),
        )
        .await
        .expect_err("a caller-supplied metric is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert!(
        refused
            .errors
            .iter()
            .any(|error| error.field == "spent_usd" && error.code == "unknown_field"),
        "{refused:?}"
    );
}

/// @verify=CBUDGET.2 — a crossed ceiling refuses a paid call before dispatch.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_crossed_campaign_budget_refuses_a_paid_call_before_dispatch() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let set = fixture.set_budget(0.01, None).await;
    assert_eq!(set.status, 201, "{}", set.body);
    fixture.seed_inference_spend().await;

    let hits_before = fixture.router.hits();
    let calls_before = fixture.inference_call_count().await;
    let error = fixture
        .model_call()
        .await
        .expect_err("the campaign budget ceiling is crossed");
    assert_eq!(error.status, 429, "{error:?}");
    assert_eq!(error.code, "campaign_budget_exceeded", "{error:?}");
    assert!(
        error.detail.contains("refused before dispatch"),
        "the refusal names the pre-dispatch boundary: {}",
        error.detail
    );
    assert_eq!(
        fixture.router.hits(),
        hits_before,
        "the refused paid call must not reach the model"
    );
    assert_eq!(
        fixture.inference_call_count().await,
        calls_before,
        "a refusal records no charge"
    );

    // The broker's spend gate applies the same campaign budget before dispatch.
    fixture.seed_spend_tool().await;
    let broker_error = fixture
        .tools_call(
            "inference.generate",
            json!({"model": "local-llm", "messages": [{"role": "user", "content": "hello"}]}),
        )
        .await
        .expect_err("the brokered spend call is refused by the campaign budget");
    assert_eq!(broker_error.status, 429, "{broker_error:?}");
    assert_eq!(
        broker_error.code, "campaign_budget_exceeded",
        "{broker_error:?}"
    );
    assert_eq!(
        fixture.router.hits(),
        hits_before,
        "a broker refusal must not reach the backend"
    );
    assert_eq!(
        fixture.tool_call_count().await,
        0,
        "a broker refusal writes no tool_call row"
    );

    let usage = fixture
        .call_as_user(
            "campaign.usage_get",
            json!({"campaign_id": fixture.campaign_id}),
        )
        .await
        .expect("campaign.usage_get");
    assert_eq!(output(&usage.body)["state"], json!("budget_exceeded"));
}

/// @verify=CBUDGET.2 — crossing routes to a person's approval; the requester cannot decide and
/// the gate never auto-approves.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_budget_crossing_routes_to_a_persons_approval_and_the_requester_cannot_decide() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let set = fixture.set_budget(0.01, None).await;
    assert_eq!(set.status, 201, "{}", set.body);
    fixture.seed_inference_spend().await;

    let error = fixture
        .model_call()
        .await
        .expect_err("the campaign budget ceiling is crossed");
    assert_eq!(error.status, 429, "{error:?}");
    assert_eq!(error.code, "campaign_budget_exceeded", "{error:?}");

    // Raising the ceiling directly is refused: a person's approved approval is required.
    let refused_raise = fixture
        .call_as_user(
            "campaign.budget_set",
            json!({"campaign_id": fixture.campaign_id, "ceiling_usd": 5.0}),
        )
        .await
        .expect_err("a direct raise is refused");
    assert_eq!(refused_raise.status, 403, "{refused_raise:?}");
    assert_eq!(refused_raise.code, "budget_approval_required");

    // The crossing opens the existing approval gate; the requester is the authenticated user.
    let requested = fixture
        .call_as_user(
            "campaign.budget_approval_request",
            json!({
                "campaign_id": fixture.campaign_id,
                "proposed_ceiling_usd": 5.0,
                "reason": "launch needs more generation spend"
            }),
        )
        .await
        .expect("campaign.budget_approval_request");
    assert_eq!(requested.status, 201, "{}", requested.body);
    let req = output(&requested.body);
    let approval_id = text(req, "approval_id");
    assert_eq!(req["status"], json!("pending"));
    assert_eq!(req["trigger"], json!("ceiling"));
    assert_eq!(req["requested_by"], json!(fixture.user_id.to_string()));
    assert_eq!(req["proposed_ceiling_usd"].as_f64(), Some(5.0));
    assert!(
        (req["observed_spent_usd"].as_f64().expect("observed spend") - LOCAL_LLM_INPUT_USD_PER_1M)
            .abs()
            < 1e-9,
        "{req}"
    );
    assert!(
        req["target"]
            .as_str()
            .expect("target")
            .contains(&fixture.campaign_id.to_string()),
        "{req}"
    );

    // One pending crossing approval per campaign budget; a second request is a conflict.
    let duplicate = fixture
        .call_as_user(
            "campaign.budget_approval_request",
            json!({
                "campaign_id": fixture.campaign_id,
                "proposed_ceiling_usd": 6.0
            }),
        )
        .await
        .expect_err("a duplicate pending approval is refused");
    assert_eq!(duplicate.status, 409, "{duplicate:?}");
    assert_eq!(duplicate.code, "campaign_budget_approval_pending");

    // The requester cannot decide their own gate (store separation of duties).
    let self_decide = fixture
        .call_as_user(
            "approvals.decide",
            json!({"approval_id": approval_id, "decision": "approve"}),
        )
        .await
        .expect_err("the requester cannot decide their own gate");
    assert_eq!(self_decide.status, 409, "{self_decide:?}");
    assert_eq!(self_decide.code, "conflict");
    assert!(
        self_decide.detail.contains("requester cannot decide"),
        "{self_decide:?}"
    );

    // A pending approval is not an approval: the paid call is still refused.
    let still_refused = fixture
        .model_call()
        .await
        .expect_err("a pending approval authorises nothing");
    assert_eq!(still_refused.status, 429, "{still_refused:?}");
    assert_eq!(still_refused.code, "campaign_budget_exceeded");

    // A distinct person decides the gate through the existing approvals path.
    let decided = fixture
        .call_as_reviewer(
            "approvals.decide",
            json!({"approval_id": approval_id, "decision": "approve"}),
        )
        .await
        .expect("the distinct reviewer decides the gate");
    assert_eq!(decided.status, 200, "{}", decided.body);
    assert_eq!(output(&decided.body)["status"], json!("approved"));

    // The approved increase raises the effective ceiling at read time; the base ceiling is
    // still raised only by naming that approved approval.
    let got = fixture
        .call_as_user(
            "campaign.budget_get",
            json!({"campaign_id": fixture.campaign_id}),
        )
        .await
        .expect("campaign.budget_get");
    let g = output(&got.body);
    assert_eq!(g["ceiling_usd"].as_f64(), Some(0.01));
    assert_eq!(g["effective_ceiling_usd"].as_f64(), Some(5.0));
    assert_eq!(g["approved_approval_id"], json!(approval_id));
    assert!(g["pending_approval_id"].is_null(), "{g}");
    assert_eq!(g["state"], json!("within_budget"));

    let raised = fixture
        .call_as_user(
            "campaign.budget_set",
            json!({
                "campaign_id": fixture.campaign_id,
                "ceiling_usd": 5.0,
                "approval_id": approval_id
            }),
        )
        .await
        .expect("the approved increase applies to the base ceiling");
    assert_eq!(raised.status, 200, "{}", raised.body);
    assert_eq!(output(&raised.body)["ceiling_usd"].as_f64(), Some(5.0));
    assert_eq!(output(&raised.body)["state"], json!("within_budget"));
    assert!(
        output(&raised.body)["approved_approval_id"].is_null(),
        "the applied approval is consumed: {}",
        raised.body
    );

    // The approved increase admits the paid call, which reaches the model and is metered.
    let admitted = fixture
        .model_call()
        .await
        .expect("the approved ceiling admits the paid call");
    assert_eq!(admitted.status, 200, "{}", admitted.body);
    assert_eq!(
        fixture.router.hits(),
        1,
        "the admitted call reaches the model"
    );
    assert_eq!(fixture.inference_call_count().await, 2);

    // The consumed approval neither pins the effective ceiling nor applies twice: lowering
    // takes effect immediately and reusing the old approval to raise again is refused.
    let lowered = fixture
        .call_as_user(
            "campaign.budget_set",
            json!({"campaign_id": fixture.campaign_id, "ceiling_usd": 1.0}),
        )
        .await
        .expect("lowering the base ceiling needs no approval");
    assert_eq!(lowered.status, 200, "{}", lowered.body);
    let lowered_out = output(&lowered.body);
    assert_eq!(lowered_out["ceiling_usd"].as_f64(), Some(1.0));
    assert_eq!(lowered_out["effective_ceiling_usd"].as_f64(), Some(1.0));
    assert!(
        lowered_out["approved_approval_id"].is_null(),
        "{lowered_out}"
    );
    let reuse = fixture
        .call_as_user(
            "campaign.budget_set",
            json!({
                "campaign_id": fixture.campaign_id,
                "ceiling_usd": 5.0,
                "approval_id": approval_id
            }),
        )
        .await
        .expect_err("the consumed approval cannot raise the ceiling a second time");
    assert_eq!(reuse.status, 409, "{reuse:?}");
    assert_eq!(reuse.code, "budget_approval_already_applied", "{reuse:?}");
}

/// @verify=CBUDGET.2 — each campaign-budget approval refusal names its reason: an increase
/// request for a campaign with no budget, a request at or below the effective ceiling, an
/// unlinked approval, an approval for another ceiling, a pending approval and an approval
/// opened for another gate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn campaign_budget_approval_refusals_name_the_reason() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    // A campaign with no budget refuses an increase request with the actionable reason.
    let other_campaign: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign (tenant_id, name, accountable_seat, programme_id, project_id)
         VALUES ($1, 'Unbudgeted campaign', $2, $3, $4) RETURNING id",
    )
    .bind(fixture.tenant_id)
    .bind(fixture.user_id)
    .bind(fixture.programme_id)
    .bind(fixture.project_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("insert the unbudgeted campaign");
    let missing = fixture
        .call_as_user(
            "campaign.budget_approval_request",
            json!({"campaign_id": other_campaign, "proposed_ceiling_usd": 5.0}),
        )
        .await
        .expect_err("a campaign without a budget cannot request an increase");
    assert_eq!(missing.status, 409, "{missing:?}");
    assert_eq!(missing.code, "campaign_budget_missing", "{missing:?}");

    let set = fixture.set_budget(10.0, None).await;
    assert_eq!(set.status, 201, "{}", set.body);

    let not_needed = fixture
        .call_as_user(
            "campaign.budget_approval_request",
            json!({"campaign_id": fixture.campaign_id, "proposed_ceiling_usd": 10.0}),
        )
        .await
        .expect_err("a request at or below the effective ceiling is refused");
    assert_eq!(not_needed.status, 422, "{not_needed:?}");
    assert_eq!(
        not_needed.code, "budget_increase_not_needed",
        "{not_needed:?}"
    );

    let unlinked = fixture
        .call_as_user(
            "campaign.budget_set",
            json!({
                "campaign_id": fixture.campaign_id,
                "ceiling_usd": 20.0,
                "approval_id": Uuid::now_v7()
            }),
        )
        .await
        .expect_err("a random approval id is not a linked crossing approval");
    assert_eq!(unlinked.status, 403, "{unlinked:?}");
    assert_eq!(unlinked.code, "budget_approval_unlinked", "{unlinked:?}");

    let requested = fixture
        .call_as_user(
            "campaign.budget_approval_request",
            json!({"campaign_id": fixture.campaign_id, "proposed_ceiling_usd": 20.0}),
        )
        .await
        .expect("campaign.budget_approval_request");
    assert_eq!(requested.status, 201, "{}", requested.body);
    let pending_id = text(output(&requested.body), "approval_id");

    let wrong_target = fixture
        .call_as_user(
            "campaign.budget_set",
            json!({
                "campaign_id": fixture.campaign_id,
                "ceiling_usd": 21.0,
                "approval_id": pending_id
            }),
        )
        .await
        .expect_err("an approval for another ceiling does not authorise this raise");
    assert_eq!(wrong_target.status, 403, "{wrong_target:?}");
    assert_eq!(
        wrong_target.code, "budget_approval_wrong_target",
        "{wrong_target:?}"
    );

    let not_approved = fixture
        .call_as_user(
            "campaign.budget_set",
            json!({
                "campaign_id": fixture.campaign_id,
                "ceiling_usd": 20.0,
                "approval_id": pending_id
            }),
        )
        .await
        .expect_err("a pending approval authorises no raise");
    assert_eq!(not_approved.status, 403, "{not_approved:?}");
    assert_eq!(
        not_approved.code, "budget_approval_not_approved",
        "{not_approved:?}"
    );

    // A linked approval opened under another gate is refused as the wrong gate.
    let budget_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM campaign_budget WHERE tenant_id = $1 AND campaign_id = $2",
    )
    .bind(fixture.tenant_id)
    .bind(fixture.campaign_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("read the budget id");
    let target = format!("campaign_budget/{}/ceiling/25", fixture.campaign_id);
    let foreign_approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, requested_by, meta)
         VALUES ($1, 'other.gate', 'gate', 'pending', $2, jsonb_build_object('target', $3::text))
         RETURNING id",
    )
    .bind(fixture.tenant_id)
    .bind(fixture.user_id)
    .bind(&target)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("insert a foreign-gate approval");
    sqlx::query(
        "INSERT INTO campaign_budget_approval
             (tenant_id, budget_id, campaign_id, approval_id, trigger_kind,
              proposed_ceiling_usd, observed_spent_usd, target, requested_by)
         VALUES ($1, $2, $3, $4, 'ceiling', 25.0, 0, $5, $6)",
    )
    .bind(fixture.tenant_id)
    .bind(budget_id)
    .bind(fixture.campaign_id)
    .bind(foreign_approval)
    .bind(&target)
    .bind(fixture.user_id)
    .execute(&fixture.pg.super_pool)
    .await
    .expect("link the foreign-gate approval to the budget");
    let wrong_gate = fixture
        .call_as_user(
            "campaign.budget_set",
            json!({
                "campaign_id": fixture.campaign_id,
                "ceiling_usd": 25.0,
                "approval_id": foreign_approval
            }),
        )
        .await
        .expect_err("an approval opened for another gate authorises nothing");
    assert_eq!(wrong_gate.status, 403, "{wrong_gate:?}");
    assert_eq!(
        wrong_gate.code, "budget_approval_wrong_gate",
        "{wrong_gate:?}"
    );
}

/// @verify=CBUDGET.2 — an earlier threshold requires approval before the ceiling is reached.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_threshold_crossing_requires_approval_before_the_ceiling() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let set = fixture.set_budget(10.0, Some(0.1)).await;
    assert_eq!(set.status, 201, "{}", set.body);
    fixture.seed_inference_spend().await;

    let usage = fixture
        .call_as_user(
            "campaign.usage_get",
            json!({"campaign_id": fixture.campaign_id}),
        )
        .await
        .expect("campaign.usage_get");
    assert_eq!(
        output(&usage.body)["state"],
        json!("approval_threshold_reached")
    );
    let error = fixture
        .model_call()
        .await
        .expect_err("the approval threshold is crossed");
    assert_eq!(error.status, 429, "{error:?}");
    assert_eq!(error.code, "campaign_budget_approval_required", "{error:?}");

    let requested = fixture
        .call_as_user(
            "campaign.budget_approval_request",
            json!({
                "campaign_id": fixture.campaign_id,
                "proposed_ceiling_usd": 20.0
            }),
        )
        .await
        .expect("campaign.budget_approval_request");
    assert_eq!(requested.status, 201, "{}", requested.body);
    let req = output(&requested.body);
    assert_eq!(req["trigger"], json!("threshold"));
    let approval_id = text(req, "approval_id");
    let decided = fixture
        .call_as_reviewer(
            "approvals.decide",
            json!({"approval_id": approval_id, "decision": "approve"}),
        )
        .await
        .expect("the reviewer decides the threshold increase");
    assert_eq!(output(&decided.body)["status"], json!("approved"));

    let admitted = fixture
        .model_call()
        .await
        .expect("the approved threshold increase admits the paid call");
    assert_eq!(admitted.status, 200, "{}", admitted.body);
    assert_eq!(fixture.router.hits(), 1);
}

/// @verify=CBUDGET.2 — a campaign with no budget keeps the existing run-budget behaviour.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_campaign_without_a_budget_keeps_the_existing_run_budget_behaviour() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let admitted = fixture
        .model_call()
        .await
        .expect("no campaign budget leaves the run-budget path unchanged");
    assert_eq!(admitted.status, 200, "{}", admitted.body);
    assert_eq!(fixture.router.hits(), 1);
    assert_eq!(fixture.inference_call_count().await, 1);

    let usage = fixture
        .call_as_user(
            "campaign.usage_get",
            json!({"campaign_id": fixture.campaign_id}),
        )
        .await
        .expect("campaign.usage_get");
    let u = output(&usage.body);
    assert_eq!(u["state"], json!("no_budget"));
    assert!(u["budget_id"].is_null(), "{u}");
    assert!(
        (u["spent_usd"].as_f64().expect("spent") - LOCAL_LLM_INPUT_USD_PER_1M).abs() < 1e-9,
        "{u}"
    );
}

/// @verify=CBUDGET.2 — budgets, usage and the composite FKs are tenant-scoped under forced RLS.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_campaign_budget_and_its_usage_are_tenant_scoped() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let set = fixture.set_budget(1.0, None).await;
    assert_eq!(set.status, 201, "{}", set.body);
    fixture.seed_inference_spend().await;

    let other = support::seed(&fixture.pg, "dev-b", "bob", "Bob").await;
    let other_get = call_in(
        &fixture.pg,
        other.tenant,
        other.user_id,
        "campaign.budget_get",
        json!({"campaign_id": fixture.campaign_id}),
    )
    .await
    .expect_err("a foreign tenant cannot read the budget");
    assert_eq!(other_get.status, 404, "{other_get:?}");

    let other_usage = call_in(
        &fixture.pg,
        other.tenant,
        other.user_id,
        "campaign.usage_get",
        json!({"campaign_id": fixture.campaign_id}),
    )
    .await
    .expect_err("a foreign tenant cannot read the usage");
    assert_eq!(other_usage.status, 404, "{other_usage:?}");

    let other_set = call_in(
        &fixture.pg,
        other.tenant,
        other.user_id,
        "campaign.budget_set",
        json!({"campaign_id": fixture.campaign_id, "ceiling_usd": 100.0}),
    )
    .await
    .expect_err("a foreign tenant cannot set the budget");
    assert_eq!(other_set.status, 404, "{other_set:?}");

    let other_list = call_in(
        &fixture.pg,
        other.tenant,
        other.user_id,
        "campaign.budget_list",
        json!({}),
    )
    .await
    .expect("the other tenant lists its own budgets");
    assert_eq!(other_list.status, 200, "{}", other_list.body);
    assert_eq!(output(&other_list.body)["items"], json!([]));

    // Both new tables carry ENABLE + FORCE row-level security.
    for table in ["campaign_budget", "campaign_budget_approval"] {
        let (enabled, forced): (bool, bool) = sqlx::query_as(
            "SELECT relrowsecurity, relforcerowsecurity FROM pg_class WHERE relname = $1",
        )
        .bind(table)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("pg_class row");
        assert!(enabled, "{table} has ENABLE ROW LEVEL SECURITY");
        assert!(forced, "{table} has FORCE ROW LEVEL SECURITY");
    }

    // A composite tenant FK refuses a budget pointing at another tenant's campaign even with
    // RLS bypassed.
    let cross = sqlx::query(
        "INSERT INTO campaign_budget (tenant_id, campaign_id, ceiling_usd)
         VALUES ($1, $2, 1.0)",
    )
    .bind(other.tenant_id)
    .bind(fixture.campaign_id)
    .execute(&fixture.pg.super_pool)
    .await;
    assert_eq!(
        cross.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23503"),
        "the tenant-composite FK refuses a cross-tenant campaign: {cross:?}"
    );
}

/// @verify=CBUDGET.2 — a stale expected version is refused and the newer ceiling survives.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stale_budget_version_update_is_refused_without_overwriting_the_newer_ceiling() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let set = fixture.set_budget(1.0, None).await;
    assert_eq!(set.status, 201, "{}", set.body);
    let set_out = output(&set.body);
    let budget_id = Uuid::parse_str(&text(set_out, "id")).expect("budget id");
    let initial_version = set_out["version"].as_i64().expect("budget version");
    assert_eq!(initial_version, 1, "{set_out}");

    let mut tx = conveyor_store::begin_scoped(&fixture.pg.runtime, fixture.tenant)
        .await
        .expect("scoped transaction");
    let newer = conveyor_store::campaign_budget::update_campaign_budget_tx(
        &mut tx,
        fixture.tenant,
        budget_id,
        initial_version,
        Decimal::new(2, 0),
        None,
    )
    .await
    .expect("the first update wins the compare-and-set");
    assert_eq!(newer.version, initial_version + 1);
    assert_eq!(newer.ceiling_usd, Decimal::new(2, 0));

    let stale = conveyor_store::campaign_budget::update_campaign_budget_tx(
        &mut tx,
        fixture.tenant,
        budget_id,
        initial_version,
        Decimal::new(999, 0),
        None,
    )
    .await
    .expect_err("a stale expected version is refused");
    match stale {
        conveyor_store::campaign_budget::CampaignBudgetStoreError::VersionConflict {
            expected,
            current,
        } => {
            assert_eq!(expected, initial_version);
            assert_eq!(current, initial_version + 1);
        }
        other => panic!("expected a version conflict, got {other:?}"),
    }

    let stored = conveyor_store::campaign_budget::get_campaign_budget_tx(
        &mut tx,
        fixture.tenant,
        fixture.campaign_id,
    )
    .await
    .expect("read the budget back")
    .expect("the budget exists");
    assert_eq!(
        stored.ceiling_usd,
        Decimal::new(2, 0),
        "the newer ceiling survives the refused write"
    );
    assert_eq!(
        stored.version,
        initial_version + 1,
        "the refused write did not bump the version"
    );

    let missing = conveyor_store::campaign_budget::update_campaign_budget_tx(
        &mut tx,
        fixture.tenant,
        Uuid::now_v7(),
        initial_version,
        Decimal::new(3, 0),
        None,
    )
    .await
    .expect_err("an unknown budget is not found");
    assert!(
        matches!(
            missing,
            conveyor_store::campaign_budget::CampaignBudgetStoreError::NotFound
        ),
        "{missing:?}"
    );
    tx.rollback().await.expect("roll back the test transaction");
}

/// @verify=CBUDGET.2 — a concurrent writer wins; the stale approved raise is refused, its
/// approval consumption rolls back, and the retry applies that approval exactly once.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stale_budget_raise_rolls_back_approval_consumption_and_the_retry_applies_once() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let set = fixture.set_budget(1.0, None).await;
    assert_eq!(set.status, 201, "{}", set.body);
    let set_out = output(&set.body);
    let budget_id = Uuid::parse_str(&text(set_out, "id")).expect("budget id");
    let initial_version = set_out["version"].as_i64().expect("budget version");
    assert_eq!(initial_version, 1, "{set_out}");

    // One approved raise from 1.0 to 5.0 USD.
    let requested = fixture
        .call_as_user(
            "campaign.budget_approval_request",
            json!({
                "campaign_id": fixture.campaign_id,
                "proposed_ceiling_usd": 5.0
            }),
        )
        .await
        .expect("campaign.budget_approval_request");
    assert_eq!(requested.status, 201, "{}", requested.body);
    let approval_id = text(output(&requested.body), "approval_id");
    let approval_uuid = Uuid::parse_str(&approval_id).expect("approval id");
    let decided = fixture
        .call_as_reviewer(
            "approvals.decide",
            json!({"approval_id": approval_id, "decision": "approve"}),
        )
        .await
        .expect("the reviewer approves the raise");
    assert_eq!(output(&decided.body)["status"], json!("approved"));

    // A newer writer (lowering to 0.5 USD) holds the row lock on the version the raise read.
    let mut newer_write = conveyor_store::begin_scoped(&fixture.pg.runtime, fixture.tenant)
        .await
        .expect("scoped transaction");
    let newer = conveyor_store::campaign_budget::update_campaign_budget_tx(
        &mut newer_write,
        fixture.tenant,
        budget_id,
        initial_version,
        Decimal::new(5, 1),
        None,
    )
    .await
    .expect("the newer update wins the row");
    assert_eq!(newer.version, initial_version + 1);

    // The action reads the old version (1.0 USD, v1), consumes the approved raise inside its
    // transaction, then blocks on the compare-and-set UPDATE behind the newer writer.
    let runtime = fixture.pg.runtime.clone();
    let tenant = fixture.tenant;
    let actor = fixture.user_id;
    let campaign_id = fixture.campaign_id;
    let approval_for_action = approval_id.clone();
    let stale_raise = tokio::spawn(async move {
        invoke(
            &runtime,
            registry(),
            tenant,
            request_as(
                actor,
                "campaign.budget_set",
                json!({
                    "campaign_id": campaign_id,
                    "ceiling_usd": 5.0,
                    "approval_id": approval_for_action
                }),
            ),
        )
        .await
    });
    wait_for_lock_waiter(&fixture.pg).await;
    newer_write.commit().await.expect("commit the newer write");

    let refused = stale_raise
        .await
        .expect("the action task joins")
        .expect_err("the stale raise is refused");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(
        refused.code, "campaign_budget_version_conflict",
        "{refused:?}"
    );

    // The newer ceiling and version survive; the approval was not consumed by the rolled-back
    // transaction and still raises the ceiling at read time.
    let got = fixture
        .call_as_user(
            "campaign.budget_get",
            json!({"campaign_id": fixture.campaign_id}),
        )
        .await
        .expect("campaign.budget_get");
    let got_out = output(&got.body);
    assert_eq!(got_out["ceiling_usd"].as_f64(), Some(0.5), "{got_out}");
    assert_eq!(got_out["version"], json!(initial_version + 1), "{got_out}");
    assert_eq!(
        got_out["effective_ceiling_usd"].as_f64(),
        Some(5.0),
        "{got_out}"
    );
    assert_eq!(
        got_out["approved_approval_id"],
        json!(approval_id),
        "{got_out}"
    );
    let applied: bool = sqlx::query_scalar(
        "SELECT meta ? 'campaign_budget_applied_at'
           FROM approval WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant_id)
    .bind(approval_uuid)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("read the approval stamp");
    assert!(
        !applied,
        "a failed compare-and-set must roll back the approval consumption"
    );

    // Re-reading and retrying applies the same approval once.
    let retried = fixture
        .call_as_user(
            "campaign.budget_set",
            json!({
                "campaign_id": fixture.campaign_id,
                "ceiling_usd": 5.0,
                "approval_id": approval_id
            }),
        )
        .await
        .expect("the retried approved raise succeeds");
    assert_eq!(retried.status, 200, "{}", retried.body);
    let retried_out = output(&retried.body);
    assert_eq!(
        retried_out["ceiling_usd"].as_f64(),
        Some(5.0),
        "{retried_out}"
    );
    assert_eq!(
        retried_out["effective_ceiling_usd"].as_f64(),
        Some(5.0),
        "{retried_out}"
    );
    assert!(
        retried_out["approved_approval_id"].is_null(),
        "the applied approval is consumed: {retried_out}"
    );
    assert_eq!(
        retried_out["version"],
        json!(initial_version + 2),
        "{retried_out}"
    );
    let applied_at: Option<String> = sqlx::query_scalar(
        "SELECT meta->>'campaign_budget_applied_at'
           FROM approval WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant_id)
    .bind(approval_uuid)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("read the applied stamp");
    assert!(
        applied_at.is_some(),
        "the successful retry stamps the approval applied"
    );

    // A second consumption is refused: the approval applies once, never twice.
    let mut replay = conveyor_store::begin_scoped(&fixture.pg.runtime, fixture.tenant)
        .await
        .expect("scoped transaction");
    let replay_error = conveyor_store::campaign_budget::consume_budget_increase_approval_tx(
        &mut replay,
        fixture.tenant,
        approval_uuid,
    )
    .await
    .expect_err("a second consumption is refused");
    assert!(
        matches!(
            replay_error,
            conveyor_store::campaign_budget::CampaignBudgetStoreError::ApprovalAlreadyApplied
        ),
        "{replay_error:?}"
    );
    replay
        .rollback()
        .await
        .expect("roll back the replay transaction");
}
