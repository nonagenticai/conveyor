//! AS-20 — a usage read is tenant-scoped.
//!
//! @verify=SHACC.8 `metrics_usage_returns_only_the_callers_tenant_at_every_level`
//!
//! Two layers keep one tenant's ledger out of another's figures: the `tenant_id` predicate in the
//! aggregate and forced row-level security. Through the action either layer hides the loss of the
//! other, so the test reads through the action first and then through each layer alone.

use crate::support;

use chrono::{DateTime, Duration, Utc};
use conveyor_domain::TenantId;
use conveyor_store::begin_scoped_read_only;
use conveyor_store::metrics::{MeteringLevel, usage_by_level_tx};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

const LEVELS: [&str; 8] = [
    "tenant",
    "department",
    "programme",
    "project",
    "job",
    "run",
    "step",
    "call",
];

/// One metering row: key, model calls, tokens, tool calls.
type Row = (String, i64, i64, i64);

/// One model call and one tool call attributed at every level: `$1` tenant, `$2` department,
/// `$3` prompt tokens.
const SEED: &str = "
WITH programme_row AS (
    INSERT INTO programme (tenant_id, name) VALUES ($1, 'Usage') RETURNING id
), project_row AS (
    INSERT INTO project (tenant_id, key, name, programme_id)
    SELECT $1, 'USAGE', 'Usage', id FROM programme_row RETURNING id
), industry_row AS (
    INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'usage', 'Usage') RETURNING id
), department_row AS (
    INSERT INTO department (tenant_id, name) VALUES ($1, $2) RETURNING id
), job_row AS (
    INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title, status)
    SELECT $1, 'usage_lead', id, 'Usage lead', 'active' FROM industry_row RETURNING id
), placement AS (
    INSERT INTO job_department (tenant_id, job_id, department_id, ordinal, is_primary)
    SELECT $1, job_row.id, department_row.id, 1, true FROM job_row, department_row
), release_row AS (
    INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
    SELECT $1, id, repeat('b', 64), '{}'::jsonb FROM job_row RETURNING id
), process_row AS (
    INSERT INTO process (tenant_id, key, title) VALUES ($1, 'usage', 'Usage') RETURNING id
), binding_row AS (
    INSERT INTO job_binding (tenant_id, job_id, release_id, release_hash, release_snapshot,
                             process_id, executor_kind, status)
    SELECT $1, job_row.id, release_row.id, repeat('b', 64), '{}'::jsonb,
           process_row.id, 'procedure', 'active'
      FROM job_row, release_row, process_row RETURNING id
), run_row AS (
    INSERT INTO run (tenant_id, project_id, job_binding_id, status)
    SELECT $1, project_row.id, binding_row.id, 'succeeded' FROM project_row, binding_row
    RETURNING id
), step_row AS (
    INSERT INTO run_step (tenant_id, run_id, position, action)
    SELECT $1, id, 1, 'agent.run' FROM run_row RETURNING id
), model_call AS (
    INSERT INTO inference_call (tenant_id, caller_kind, model, prompt_tokens, completion_tokens,
                                run_id, run_step_id, created_at)
    SELECT $1, 'agent_run', 'usage-scope', $3, 0, run_row.id, step_row.id,
           now() - interval '1 hour'
      FROM run_row, step_row RETURNING id
), toolkit_row AS (
    INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, owner)
    VALUES ($1, 'usage_scope', 1, 'Usage scope', 'usage_scope', 'test') RETURNING id
), tool_row AS (
    INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, handler_action)
    SELECT $1, id, 'call', '{}'::jsonb, 'read', 'tools.probe' FROM toolkit_row RETURNING id
), tool_use AS (
    INSERT INTO tool_call (tenant_id, run_id, run_step_id, tool_id, tool_key, toolkit_key,
                           toolkit_version, input_hash, status, latency_ms, created_at)
    SELECT $1, run_row.id, step_row.id, tool_row.id, 'usage_scope.call', 'usage_scope',
           1, repeat('a', 64), 'ok', 5, now() - interval '1 hour'
      FROM run_row, step_row, tool_row RETURNING id
)
SELECT programme_row.id, project_row.id, binding_row.id, run_row.id, step_row.id,
       model_call.id, tool_use.id
  FROM programme_row, project_row, binding_row, run_row, step_row, model_call, tool_use";

struct Activity {
    department: &'static str,
    tokens: i32,
    programme: Uuid,
    project: Uuid,
    binding: Uuid,
    run: Uuid,
    step: Uuid,
    model_call: Uuid,
    tool_call: Uuid,
}

impl Activity {
    async fn seed(
        pg: &support::Pg,
        tenant: TenantId,
        department: &'static str,
        tokens: i32,
    ) -> Self {
        let (programme, project, binding, run, step, model_call, tool_call) =
            sqlx::query_as::<_, (Uuid, Uuid, Uuid, Uuid, Uuid, Uuid, Uuid)>(SEED)
                .bind(tenant.as_uuid())
                .bind(department)
                .bind(tokens)
                .fetch_one(&pg.super_pool)
                .await
                .expect("seed one tenant's usage");
        Self {
            department,
            tokens,
            programme,
            project,
            binding,
            run,
            step,
            model_call,
            tool_call,
        }
    }

    /// The rows this activity alone produces at a level.
    fn rows(&self, level: &str) -> Vec<Row> {
        let tokens = i64::from(self.tokens);
        let key = match level {
            "tenant" => "tenant".to_owned(),
            "department" => self.department.to_owned(),
            "programme" => self.programme.to_string(),
            "project" => self.project.to_string(),
            "job" => self.binding.to_string(),
            "run" => self.run.to_string(),
            "step" => self.step.to_string(),
            "call" => {
                let mut rows = vec![
                    (self.model_call.to_string(), 1, tokens, 0),
                    (self.tool_call.to_string(), 0, 0, 1),
                ];
                rows.sort();
                return rows;
            }
            other => panic!("no expectation for level {other}"),
        };
        vec![(key, 1, tokens, 1)]
    }

    /// The id a caller passes to narrow a level, where the level takes one.
    fn filter(&self, level: &str) -> Option<Uuid> {
        match level {
            "programme" => Some(self.programme),
            "project" => Some(self.project),
            "job" => Some(self.binding),
            "run" | "step" | "call" => Some(self.run),
            _ => None,
        }
    }
}

/// `metrics.usage` over HTTP as one principal.
async fn read(running: &support::Running, token: &str, level: &str, id: Option<Uuid>) -> Vec<Row> {
    let mut input = json!({"level": level});
    if let Some(id) = id {
        input["id"] = json!(id);
    }
    let (status, body) = running
        .invoke("metrics.usage", token, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{level} as {token}: {body}");
    let number = |row: &Value, field: &str| row[field].as_i64().expect("a count");
    let mut rows: Vec<Row> = body["output"]["rows"]
        .as_array()
        .expect("the usage rows")
        .iter()
        .map(|row| {
            (
                row["key"].as_str().expect("a key").to_owned(),
                number(row, "calls"),
                number(row, "tokens"),
                number(row, "tool_calls"),
            )
        })
        .collect();
    rows.sort();
    rows
}

/// The aggregate itself, on a connection whose row-level security the caller chose.
async fn aggregate(conn: &mut PgConnection, tenant: TenantId, level: &str) -> Vec<Row> {
    let now: DateTime<Utc> = Utc::now();
    let level = MeteringLevel::parse(level).expect("a metering level");
    let mut rows: Vec<Row> = usage_by_level_tx(
        conn,
        tenant,
        level,
        now - Duration::days(1),
        now + Duration::hours(1),
        None,
    )
    .await
    .expect("the usage aggregate")
    .into_iter()
    .map(|row| (row.key, row.calls, row.tokens, row.tool_calls))
    .collect();
    rows.sort();
    rows
}

// @verify=SHACC.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn metrics_usage_returns_only_the_callers_tenant_at_every_level() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let running = support::Running::start(&pg).await;
    let a = Activity::seed(&pg, alice.tenant, "Alpha", 1500).await;

    // Only A has usage: A reads it at every level, and B reads nothing, even naming A's own ids.
    for level in LEVELS {
        assert_eq!(
            read(&running, "dev:alice", level, None).await,
            a.rows(level),
            "A reads its own usage at level {level}"
        );
        assert_eq!(
            read(&running, "dev:bob", level, None).await,
            Vec::<Row>::new(),
            "B has no usage at level {level}"
        );
        if let Some(id) = a.filter(level) {
            assert_eq!(
                read(&running, "dev:alice", level, Some(id)).await,
                a.rows(level),
                "A narrows level {level} to its own id"
            );
            assert_eq!(
                read(&running, "dev:bob", level, Some(id)).await,
                Vec::<Row>::new(),
                "B names A's id at level {level}"
            );
        }
    }

    // Both have usage: neither tenant's figures move by the other's.
    let b = Activity::seed(&pg, bob.tenant, "Beta", 7).await;
    for level in LEVELS {
        for (token, own) in [("dev:alice", &a), ("dev:bob", &b)] {
            assert_eq!(
                read(&running, token, level, None).await,
                own.rows(level),
                "{token} reads exactly its own usage at level {level}"
            );
        }
    }

    // The predicate alone: a superuser connection bypasses row-level security.
    let mut unscoped = pg
        .super_pool
        .acquire()
        .await
        .expect("a superuser connection");
    let visible: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call")
        .fetch_one(&mut *unscoped)
        .await
        .expect("count both tenants' calls");
    assert_eq!(visible, 2, "the superuser connection sees both tenants");
    for level in LEVELS {
        assert_eq!(
            aggregate(&mut unscoped, bob.tenant, level).await,
            b.rows(level),
            "the tenant predicate alone at level {level}"
        );
    }

    // Row-level security alone: the aggregate is asked for A inside B's scope.
    let mut scoped = begin_scoped_read_only(&pg.runtime, bob.tenant)
        .await
        .expect("scope a transaction to B");
    for level in LEVELS {
        assert_eq!(
            aggregate(&mut scoped, alice.tenant, level).await,
            Vec::<Row>::new(),
            "row-level security alone at level {level}"
        );
        assert_eq!(
            aggregate(&mut scoped, bob.tenant, level).await,
            b.rows(level),
            "B's scope still reads B at level {level}"
        );
    }
    scoped.rollback().await.expect("roll back");
}
