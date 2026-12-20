//! #1606 P8 — `capability_agents.usage` over real HTTP.
//!
//! The report's whole point is that its numbers come from the ledgers: the run outcomes from
//! `run` rows naming the agent, the grants from `tool_binding`/`job_binding`, the principal from
//! `app_user`. This test therefore builds those rows through their real doors (the agent through
//! `capability_agents.create`, which mints the principal; the runs through `insert_run_tx`) and
//! asserts the report reproduces them, including an agent that has never run.

#[path = "support/mod.rs"]
mod support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

async fn fixture() -> (support::Pg, support::Seeded, support::Running) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, seeded, running)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn first_capability(running: &support::Running) -> String {
    let (status, body) = running
        .invoke(
            "capabilities.list",
            TOKEN,
            json!({"limit": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"]
        .as_array()
        .unwrap_or_else(|| panic!("no items array: {body}"));
    assert!(!items.is_empty(), "no capabilities seeded: {body}");
    text(&items[0], "id")
}

async fn create_agent(running: &support::Running, capability_id: &str, key: &str) -> String {
    let (status, body) = running
        .invoke(
            "capability_agents.create",
            TOKEN,
            json!({
                "capability_id": capability_id,
                "key": key,
                "model_ref": "local-llm",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_project(running: &support::Running) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Usage {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// One run naming `agent` (or none, to prove attribution is by `capability_agent_id`), moved to
/// a terminal `status`; `age` (a PostgreSQL interval literal) backdates it, for windowing.
async fn seed_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project_id: &str,
    agent_id: Option<Uuid>,
    status: &str,
    age: Option<&str>,
) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let run = conveyor_store::run::insert_run_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::run::NewRun {
            card_id: None,
            project_id: Uuid::parse_str(project_id).expect("project id"),
            attempt: 1,
            correlation_id: None,
            process_id: None,
            inputs: json!({}),
            capability_id: None,
            capability_agent_id: agent_id,
            parent_run_id: None,
            step_id: None,
            workflow_step_id: None,
            depth: 0,
            process_version: 1,
            kind: conveyor_store::run::RunKind::Project,
            job_binding_id: None,
            release_hash: None,
        },
    )
    .await
    .expect("insert run");
    sqlx::query(
        "UPDATE run
            SET status = $3,
                created_at = CASE WHEN $4::text IS NULL THEN created_at
                                  ELSE now() - $4::interval END,
                finished_at = CASE WHEN $4::text IS NULL THEN now()
                                   ELSE now() - $4::interval END
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(run.id)
    .bind(status)
    .bind(age)
    .execute(&mut *tx)
    .await
    .expect("set the run's terminal status");
    tx.commit().await.expect("commit");
}

/// One published toolkit and an enabled binding that targets the agent.
async fn seed_tool_grant(pg: &support::Pg, seeded: &support::Seeded, agent_id: Uuid) {
    let toolkit: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, owner, status)
         VALUES ($1, 'coding', 1, 'Coding', 'coding', 'platform', 'published') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert toolkit");
    sqlx::query(
        "INSERT INTO tool_binding (tenant_id, capability_agent_id, toolkit_id)
         VALUES ($1, $2, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(agent_id)
    .bind(toolkit)
    .execute(&pg.super_pool)
    .await
    .expect("insert the agent's tool binding");
}

/// One active internal-agent job binding naming the agent as its executor.
async fn seed_job_binding(pg: &support::Pg, seeded: &support::Seeded, agent_id: Uuid) {
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name)
         VALUES ($1, 'software', 'Software') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert industry");
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
         VALUES ($1, 'usage_agent', $2, 'Usage agent') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert job");
    let hash = "a".repeat(64);
    let release: Uuid = sqlx::query_scalar(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, '{}'::jsonb) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(job)
    .bind(&hash)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert release");
    sqlx::query(
        "INSERT INTO job_binding
             (tenant_id, job_id, release_id, release_hash, release_snapshot,
              capability_agent_id, executor_kind, status)
         VALUES ($1, $2, $3, $4, '{}'::jsonb, $5, 'internal_agent', 'active')",
    )
    .bind(seeded.tenant_id)
    .bind(job)
    .bind(release)
    .bind(&hash)
    .bind(agent_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert the agent's job binding");
}

/// @verify=AGLW.8.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn usage_reports_runs_and_grants() {
    let (pg, seeded, running) = fixture().await;
    let capability = first_capability(&running).await;
    let agent = create_agent(&running, &capability, "usage_agent").await;
    let agent_id = Uuid::parse_str(&agent).expect("agent id");
    let project = create_project(&running).await;

    // The window admits two outcomes; the failures of a run that named no agent do not belong
    // to anyone, and a run older than the window is outside it.
    seed_run(&pg, &seeded, &project, Some(agent_id), "failed", None).await;
    seed_run(&pg, &seeded, &project, Some(agent_id), "succeeded", None).await;
    seed_run(
        &pg,
        &seeded,
        &project,
        Some(agent_id),
        "succeeded",
        Some("40 days"),
    )
    .await;
    seed_run(&pg, &seeded, &project, None, "failed", None).await;
    seed_tool_grant(&pg, &seeded, agent_id).await;
    seed_job_binding(&pg, &seeded, agent_id).await;
    // A second agent with no run and no grant: the report must carry it as a row of zeros.
    let idle = create_agent(&running, &capability, "idle_agent").await;

    let (status, body) = running
        .invoke(
            "capability_agents.usage",
            TOKEN,
            json!({"window_days": 30}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = output(&body)["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("no rows: {body}"));
    let row = rows
        .iter()
        .find(|row| row["key"] == "usage_agent")
        .unwrap_or_else(|| panic!("the used agent is missing: {body}"));
    assert_eq!(row["succeeded"], 1, "{row}");
    assert_eq!(row["failed"], 1, "{row}");
    assert_eq!(row["cancelled"], 0, "{row}");
    assert_eq!(row["running"], 0, "{row}");
    assert!(
        row["last_run_at"].is_string(),
        "the last run is reported: {row}"
    );
    assert_eq!(
        row["last_run_status"], "succeeded",
        "the newest run's status is reported: {row}"
    );
    assert_eq!(row["bound_tools"], 1, "{row}");
    assert_eq!(row["bound_job_bindings"], 1, "{row}");
    assert_eq!(
        row["principal_subject"].as_str(),
        Some(format!("agent:{}:usage_agent", seeded.tenant_id).as_str()),
        "{row}"
    );

    let idle_row = rows
        .iter()
        .find(|row| row["key"] == "idle_agent")
        .unwrap_or_else(|| panic!("the idle agent is missing: {body}"));
    assert_eq!(idle_row["succeeded"], 0, "{idle_row}");
    assert_eq!(idle_row["failed"], 0, "{idle_row}");
    assert_eq!(idle_row["bound_tools"], 0, "{idle_row}");
    assert_eq!(idle_row["bound_job_bindings"], 0, "{idle_row}");
    assert!(
        idle_row["last_run_at"].is_null(),
        "an agent that never ran has no last run: {idle_row}"
    );
    assert_eq!(
        idle_row["principal_subject"].as_str(),
        Some(format!("agent:{}:idle_agent", seeded.tenant_id).as_str()),
        "the create path minted the idle agent's principal too: {idle_row}"
    );
    let _ = Uuid::parse_str(&idle).expect("idle agent id");
}
