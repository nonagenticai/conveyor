//! RQ-08 — a project's runs reconcile with the model ledger and their declared budgets.
//!
//! @verify=SHACC.7
//! `the_model_ledger_reconciliation_names_a_missing_row_and_a_missing_budget`
//!
//! `tool_budget.rs` proves the gate BEFORE a call. The ledger write itself never fails a call
//! that already succeeded, so what a project's runs left behind has to be checked afterwards:
//! `scripts/model-ledger-reconcile.sql` is that check, and this test executes the shipped file
//! over a run whose model call really went through the engine.

use crate::support;

use conveyor_actions::{Authority, InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use conveyor_store::begin_scoped_read_only;
use serde_json::{Value, json};
use uuid::Uuid;

const RECONCILE: &str = include_str!("../../../scripts/model-ledger-reconcile.sql");
const MODEL_ACTION: &str = "completions.create";

/// One violation: its name, the run and the step (absent for a run-level violation).
type Violation = (String, Uuid, Option<Uuid>);

/// A stub model endpoint answering one completion; returns its base URL.
async fn stub_model() -> String {
    let app = axum::Router::new().fallback(axum::routing::any(|| async {
        axum::Json(json!({
            "id": "chatcmpl-ledger",
            "model": "local-llm",
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": "ok"},
                "finish_reason": "stop"
            }],
            "usage": {"prompt_tokens": 10, "completion_tokens": 0, "total_tokens": 10}
        }))
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the model stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    format!("http://{address}")
}

async fn insert_project(pg: &support::Pg, tenant: TenantId) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Ledger') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("LEDGER-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project")
}

async fn insert_step(
    pg: &support::Pg,
    tenant: TenantId,
    run: Uuid,
    position: i32,
    action: &str,
    status: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action, status)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(run)
    .bind(position)
    .bind(action)
    .bind(status)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the run step")
}

async fn set_run_inputs(pg: &support::Pg, run: Uuid, inputs: Value) {
    sqlx::query("UPDATE run SET inputs = $2 WHERE id = $1")
        .bind(run)
        .bind(inputs)
        .execute(&pg.super_pool)
        .await
        .expect("set the run's inputs");
}

/// The shipped reconciliation with the live registry's capturing actions.
async fn reconcile(pg: &support::Pg, tenant: TenantId, project: Uuid) -> Vec<Violation> {
    let capturing: Vec<String> = registry()
        .iter()
        .filter(|spec| spec.captures_usage)
        .map(|spec| spec.name.to_string())
        .collect();
    assert!(
        capturing.iter().any(|name| name == MODEL_ACTION),
        "{MODEL_ACTION} no longer captures usage; the fixture proves nothing"
    );
    sqlx::query_as(RECONCILE)
        .bind(tenant.as_uuid())
        .bind(project)
        .bind(capturing)
        .fetch_all(&pg.super_pool)
        .await
        .expect("run scripts/model-ledger-reconcile.sql")
}

/// Whether the engine's own resolver finds a ceiling for the run.
async fn engine_finds_a_budget(pg: &support::Pg, tenant: TenantId, run: Uuid) -> bool {
    let mut tx = begin_scoped_read_only(&pg.runtime, tenant)
        .await
        .expect("scope the budget read");
    let budget = conveyor_store::inference::run_budget_tx(&mut tx, tenant, run, &[])
        .await
        .expect("read the run's budget");
    let _ = tx.rollback().await;
    budget.limit_usd.is_some()
}

// @verify=SHACC.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_model_ledger_reconciliation_names_a_missing_row_and_a_missing_budget() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = seeded.tenant;
    let model = stub_model().await;
    support::register_service_endpoint(&pg, tenant, "llm_medium", &model, None).await;

    let project = insert_project(&pg, tenant).await;
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the run");
    let budget = json!({"limits": {"cost_budget_usd": 1.0}});
    set_run_inputs(&pg, run, budget.clone()).await;
    let step = insert_step(&pg, tenant, run, 1, MODEL_ACTION, "succeeded").await;

    // Before the call the succeeded step has nothing behind it: that is the violation.
    let missing = |step: Uuid| ("model_step_without_ledger_row".to_owned(), run, Some(step));
    assert_eq!(reconcile(&pg, tenant, project).await, vec![missing(step)]);

    // A real model call for that step writes the ledger row, and the project reconciles.
    let outcome = invoke(
        &pg.runtime,
        registry(),
        tenant,
        InvokeRequest {
            credential_alias: None,
            action: MODEL_ACTION.to_owned(),
            input: json!({
                "model": "local-llm",
                "messages": [{"role": "user", "content": "hello"}]
            }),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: Authority::Role,
            request_id: Some("rid-model-ledger".to_owned()),
            trace_id: Some("trace-model-ledger".to_owned()),
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: Some(UsageContext {
                caller_kind: CallerKind::ProcessStep,
                run_id: Some(run),
                run_step_id: Some(step),
                conversation_turn_id: None,
                eval_run_id: None,
                prompt_ref: None,
                prompt_version: None,
                prompt_sha256: None,
                correlation_id: None,
                benchmark_case_id: None,
                call_role: Some("attempt".to_owned()),
            }),
        },
    )
    .await
    .expect("the budgeted model call");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    assert_eq!(reconcile(&pg, tenant, project).await, Vec::new());

    // A failed model step and a successful step that calls no model owe no ledger row.
    insert_step(&pg, tenant, run, 2, MODEL_ACTION, "failed").await;
    insert_step(&pg, tenant, run, 3, "fixtures.echo", "succeeded").await;
    assert_eq!(reconcile(&pg, tenant, project).await, Vec::new());

    // Another step's row does not cover a second model step.
    let uncovered = insert_step(&pg, tenant, run, 4, MODEL_ACTION, "succeeded").await;
    assert_eq!(
        reconcile(&pg, tenant, project).await,
        vec![missing(uncovered)]
    );
    // The finding belongs to its own project only.
    let other = insert_project(&pg, tenant).await;
    assert_eq!(reconcile(&pg, tenant, other).await, Vec::new());
    sqlx::query("UPDATE run_step SET status = 'failed' WHERE id = $1")
        .bind(uncovered)
        .execute(&pg.super_pool)
        .await
        .expect("retire the uncovered step");

    // No declared budget, or one that is not a non-negative number, is a violation; the engine's
    // own resolver agrees in every case, so the two readings of "budgeted" cannot drift apart.
    for (inputs, budgeted) in [
        (json!({}), false),
        (json!({"limits": {"cost_budget_usd": "1.0"}}), false),
        (json!({"limits": {"cost_budget_usd": -1}}), false),
        (json!({"limits": {"cost_budget_usd": 0}}), true),
        (budget, true),
    ] {
        set_run_inputs(&pg, run, inputs.clone()).await;
        assert_eq!(
            engine_finds_a_budget(&pg, tenant, run).await,
            budgeted,
            "the engine reads {inputs} differently"
        );
        let expected: Vec<Violation> = if budgeted {
            Vec::new()
        } else {
            vec![("model_run_without_budget".to_owned(), run, None)]
        };
        assert_eq!(
            reconcile(&pg, tenant, project).await,
            expected,
            "budget declaration {inputs}"
        );
    }
}
