//! Schedule catch-up against the one-live-run rule.
//!
//! A `catch_up` `workflow.start` schedule materialises one job per missed occurrence
//! (`crates/store/src/schedule.rs::materialise`). When the target project/card already holds a
//! live root run, the second and later starts hit `uq_run_live`/`uq_run_project_live` —
//! `RunStoreError::LiveRunExists`, a 409. The worker's scheduled start seam must treat that as a
//! WAIT (the job stays pending until the slot frees), never as a permanent refusal that
//! dead-letters the job after the schedule has already consumed its occurrence.

#[path = "../../../crates/actions/tests/support/mod.rs"]
mod support;

use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, TimeZone, Utc};
use conveyor_api::Config;
use conveyor_domain::TenantId;
use conveyor_server::worker::Worker;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn id_of(value: &Value, key: &str) -> String {
    value[key]
        .as_str()
        .unwrap_or_else(|| panic!("{key} is missing from {value}"))
        .to_owned()
}

fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, mo, d, h, mi, 0)
        .single()
        .expect("a valid UTC instant")
}

/// A fresh database with a project, one `feature` card, and a published one-action workflow.
struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    _running: support::Running,
    project_id: Uuid,
    card_id: Uuid,
    workflow_key: String,
}

impl Fixture {
    async fn new() -> Self {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        conveyor_store::seed::catalogue(&pg.owner)
            .await
            .expect("the catalogue seed");
        let running = support::Running::start(&pg).await;

        let (status, created) = running
            .invoke(
                "projects.create",
                "dev:alice",
                json!({"title": "Schedule catch-up"}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{created}");
        let project_id = Uuid::parse_str(&id_of(output(&created), "id")).expect("project uuid");

        let (status, view) = running
            .invoke(
                "projects.get",
                "dev:alice",
                json!({"id": project_id.to_string()}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{view}");
        let board_id = id_of(&output(&view)["boards"][0], "id");
        let (status, board) = running
            .invoke(
                "boards.get",
                "dev:alice",
                json!({"id": board_id}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{board}");
        let list_id = id_of(&output(&board)["lists"][1]["list"], "id");

        let (status, card) = running
            .invoke(
                "cards.create",
                "dev:alice",
                json!({
                    "board_id": board_id,
                    "list_id": list_id,
                    "name": "Scheduled card",
                    "card_type_code": "feature"
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{card}");
        let card_id = Uuid::parse_str(&id_of(output(&card), "id")).expect("card uuid");

        let workflow_key = format!("catch-up-{}", Uuid::now_v7().simple());
        let (status, created) = running
            .invoke(
                "workflows.create",
                "dev:alice",
                json!({
                    "key": workflow_key,
                    "title": "Catch-up workflow",
                    "definition": {
                        "schema": 1,
                        "nodes": [{
                            "id": "read",
                            "kind": "action",
                            "action": "cards.get",
                            "input_template": {"id": "{{card.id}}"}
                        }],
                        "edges": []
                    }
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{created}");
        let workflow_id = id_of(output(&created), "workflow_id");
        let (status, published) = running
            .invoke(
                "workflows.publish",
                "dev:alice",
                json!({"workflow_id": workflow_id}),
                Some("1"),
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{published}");

        Self {
            pg,
            seeded,
            _running: running,
            project_id,
            card_id,
            workflow_key,
        }
    }

    fn tenant(&self) -> TenantId {
        self.seeded.tenant
    }

    fn super_pool(&self) -> &sqlx::PgPool {
        &self.pg.super_pool
    }

    /// Insert a due `catch_up` `workflow.start` schedule for this fixture's workflow/card.
    async fn insert_schedule(&self, name: &str, next_run_at: DateTime<Utc>) -> Uuid {
        let payload = json!({
            "workflow_key": self.workflow_key,
            "project_id": self.project_id.to_string(),
            "card_id": self.card_id.to_string(),
        });
        sqlx::query_scalar(
            "INSERT INTO schedule (tenant_id, kind, name, cron, timezone, payload, enabled,
                                   next_run_at, catch_up_policy)
             VALUES ($1, 'workflow.start', $2, '0 * * * *', 'UTC', $3, true, $4, 'catch_up')
             RETURNING id",
        )
        .bind(self.tenant().as_uuid())
        .bind(name)
        .bind(payload)
        .bind(next_run_at)
        .fetch_one(self.super_pool())
        .await
        .expect("insert the workflow schedule")
    }

    /// Materialise the schedule at a fixed instant, then park it so worker ticks cannot
    /// materialise more occurrences while the test drives the jobs.
    async fn materialise(&self, schedule_id: Uuid, now: DateTime<Utc>) -> Vec<Uuid> {
        let created = store::schedule::materialise(&self.pg.runtime, self.tenant(), now)
            .await
            .expect("materialise the schedule");
        sqlx::query("UPDATE schedule SET enabled = false WHERE id = $1")
            .bind(schedule_id)
            .execute(self.super_pool())
            .await
            .expect("park the schedule");
        created
    }

    /// A live root run on the card holding the one-live-run slot.
    async fn insert_live_run(&self) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO run (tenant_id, card_id, project_id, status, attempt)
             VALUES ($1, $2, $3, 'running', 1) RETURNING id",
        )
        .bind(self.tenant().as_uuid())
        .bind(self.card_id)
        .bind(self.project_id)
        .fetch_one(self.super_pool())
        .await
        .expect("insert a busy live run")
    }

    async fn worker(&self) -> Arc<Worker> {
        let config: Config = support::config(&self.pg);
        Arc::new(Worker::connect(config).await.expect("connect the worker"))
    }

    async fn workflow_start_jobs(&self) -> Vec<(Uuid, String, i32, bool)> {
        sqlx::query_as(
            "SELECT id, status, attempts, continuation
               FROM job
              WHERE tenant_id = $1 AND kind = 'workflow.start'
              ORDER BY dedupe_key",
        )
        .bind(self.tenant().as_uuid())
        .fetch_all(self.super_pool())
        .await
        .expect("read workflow.start jobs")
    }

    async fn workflow_run_count(&self) -> i64 {
        sqlx::query_scalar(
            "SELECT count(*) FROM run
              WHERE tenant_id = $1 AND card_id = $2 AND workflow_id IS NOT NULL",
        )
        .bind(self.tenant().as_uuid())
        .bind(self.card_id)
        .fetch_one(self.super_pool())
        .await
        .expect("count workflow runs")
    }

    /// Wait until no `workflow.start` job is still leased by a spawned handler.
    async fn wait_start_jobs_settled(&self) {
        wait_until(
            "workflow.start jobs settle",
            Duration::from_secs(20),
            || async {
                let jobs = self.workflow_start_jobs().await;
                !jobs.is_empty() && jobs.iter().all(|(_, status, _, _)| status != "running")
            },
        )
        .await;
    }

    /// Release every live root run on this tenant (the busy run and any started workflow run).
    async fn free_live_runs(&self) {
        sqlx::query(
            "UPDATE run
                SET status = 'succeeded', finished_at = now(), updated_at = now()
              WHERE tenant_id = $1 AND status IN ('queued', 'running', 'waiting_approval')",
        )
        .bind(self.tenant().as_uuid())
        .execute(self.super_pool())
        .await
        .expect("free live runs");
    }

    async fn nudge_pending_start_jobs(&self) {
        sqlx::query(
            "UPDATE job
                SET run_after = now() - interval '1 second', updated_at = now()
              WHERE tenant_id = $1 AND kind = 'workflow.start' AND status = 'pending'",
        )
        .bind(self.tenant().as_uuid())
        .execute(self.super_pool())
        .await
        .expect("nudge pending workflow.start jobs");
    }
}

async fn wait_until<F, Fut>(what: &str, timeout: Duration, mut predicate: F)
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    let deadline = std::time::Instant::now() + timeout;
    loop {
        if predicate().await {
            return;
        }
        if std::time::Instant::now() > deadline {
            panic!("timed out after {timeout:?} waiting for {what}");
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// @verify=SCU1.1 — missed occurrences stay pending while the card is busy, then all execute.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missed_occurrences_against_busy_card_are_not_dropped() {
    let fx = Fixture::new().await;
    fx.insert_live_run().await;
    let now = at(2026, 12, 14, 12, 0);
    let schedule = fx
        .insert_schedule("catch-up", at(2026, 12, 14, 10, 0))
        .await;
    let created = fx.materialise(schedule, now).await;
    assert_eq!(
        created.len(),
        3,
        "three missed hourly occurrences materialise three jobs: {created:?}"
    );

    let worker = fx.worker().await;
    worker.poll_once().await.expect("worker tick");
    fx.wait_start_jobs_settled().await;

    let jobs = fx.workflow_start_jobs().await;
    assert_eq!(jobs.len(), 3);
    assert!(
        jobs.iter().all(|(_, status, _, _)| status == "pending"),
        "all three occurrences stay pending while the target is busy: {jobs:?}"
    );
    assert!(
        jobs.iter().all(|(_, _, attempts, _)| *attempts == 1),
        "a deferred occurrence spends one claim, not a dead retry: {jobs:?}"
    );
    assert_eq!(
        fx.workflow_run_count().await,
        0,
        "no workflow run starts while the busy slot is held"
    );

    // Free the slot and retry the pending occurrences until all three have executed.
    let mut rounds = 0;
    loop {
        fx.free_live_runs().await;
        let pending = fx
            .workflow_start_jobs()
            .await
            .iter()
            .filter(|(_, status, _, _)| status == "pending")
            .count();
        if pending == 0 {
            break;
        }
        rounds += 1;
        assert!(
            rounds <= 10,
            "the pending occurrences must eventually execute: {:?}",
            fx.workflow_start_jobs().await
        );
        fx.nudge_pending_start_jobs().await;
        worker.poll_once().await.expect("worker tick");
        fx.wait_start_jobs_settled().await;
    }

    let jobs = fx.workflow_start_jobs().await;
    assert_eq!(
        jobs.iter()
            .filter(|(_, status, _, _)| status == "succeeded")
            .count(),
        3,
        "every missed occurrence succeeded: {jobs:?}"
    );
    assert_eq!(
        jobs.iter()
            .filter(|(_, status, _, _)| status == "dead")
            .count(),
        0,
        "no occurrence was silently dead-lettered: {jobs:?}"
    );
    assert_eq!(
        fx.workflow_run_count().await,
        3,
        "each missed occurrence produced exactly one workflow run"
    );
}

/// @verify=SCU1.2 — a one-live-run 409 on a scheduled start defers the job as pending.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_live_run_defers_scheduled_start() {
    let fx = Fixture::new().await;
    let busy_run = fx.insert_live_run().await;
    let now = at(2026, 12, 14, 10, 0);
    let schedule = fx
        .insert_schedule("deferred", at(2026, 12, 14, 10, 0))
        .await;
    let created = fx.materialise(schedule, now).await;
    assert_eq!(created.len(), 1, "one due occurrence creates one job");

    let worker = fx.worker().await;
    worker.poll_once().await.expect("worker tick");
    fx.wait_start_jobs_settled().await;

    let jobs = fx.workflow_start_jobs().await;
    assert_eq!(jobs.len(), 1);
    assert_eq!(
        jobs[0].1, "pending",
        "the one-live-run 409 leaves the job pending, not dead: {jobs:?}"
    );
    assert_eq!(
        jobs[0].2, 1,
        "the first claim counted exactly one attempt: {jobs:?}"
    );
    assert!(
        jobs[0].3,
        "the pending row is a deferral continuation: {jobs:?}"
    );
    assert_eq!(
        fx.workflow_run_count().await,
        0,
        "no second live run is created while the busy run holds the slot"
    );

    // Release the busy slot, retry the same pending job, and the occurrence executes.
    sqlx::query("UPDATE run SET status = 'succeeded', finished_at = now(), updated_at = now() WHERE id = $1")
        .bind(busy_run)
        .execute(fx.super_pool())
        .await
        .expect("release the busy run");
    fx.nudge_pending_start_jobs().await;
    worker.poll_once().await.expect("worker tick");
    wait_until(
        "the deferred job succeeds",
        Duration::from_secs(20),
        || async {
            fx.workflow_start_jobs()
                .await
                .iter()
                .all(|(_, status, _, _)| status == "succeeded")
        },
    )
    .await;
    assert_eq!(
        fx.workflow_run_count().await,
        1,
        "the deferred occurrence starts its workflow once the slot frees"
    );
}

/// @verify=SCU1.3 — a normal missed occurrence still starts its workflow.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn normal_missed_occurrence_starts() {
    let fx = Fixture::new().await;
    let now = at(2026, 12, 14, 10, 0);
    let schedule = fx.insert_schedule("normal", at(2026, 12, 14, 10, 0)).await;
    let created = fx.materialise(schedule, now).await;
    assert_eq!(created.len(), 1, "one due occurrence creates one job");

    let worker = fx.worker().await;
    worker.poll_once().await.expect("worker tick");
    fx.wait_start_jobs_settled().await;
    wait_until(
        "the occurrence job succeeds",
        Duration::from_secs(20),
        || async {
            fx.workflow_start_jobs()
                .await
                .iter()
                .all(|(_, status, _, _)| status == "succeeded")
        },
    )
    .await;

    assert_eq!(
        fx.workflow_run_count().await,
        1,
        "the missed occurrence starts exactly one workflow run"
    );
}

/// @verify=SCU1.4 — a non-live-run 409 on a scheduled start stays a permanent failure.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn non_live_run_409_stays_permanent() {
    let fx = Fixture::new().await;
    sqlx::query("UPDATE project SET status = 'paused' WHERE tenant_id = $1 AND id = $2")
        .bind(fx.tenant().as_uuid())
        .bind(fx.project_id)
        .execute(fx.super_pool())
        .await
        .expect("pause the project");
    let now = at(2026, 12, 14, 10, 0);
    let schedule = fx.insert_schedule("paused", at(2026, 12, 14, 10, 0)).await;
    let created = fx.materialise(schedule, now).await;
    assert_eq!(created.len(), 1);

    let worker = fx.worker().await;
    worker.poll_once().await.expect("worker tick");
    fx.wait_start_jobs_settled().await;

    let jobs = fx.workflow_start_jobs().await;
    assert_eq!(jobs.len(), 1);
    assert_eq!(
        jobs[0].1, "dead",
        "a non-live-run 409 stays a permanent failure: {jobs:?}"
    );
    let last_error: Option<String> = sqlx::query_scalar("SELECT last_error FROM job WHERE id = $1")
        .bind(jobs[0].0)
        .fetch_one(fx.super_pool())
        .await
        .expect("read the job error");
    let last_error = last_error.unwrap_or_default();
    assert!(
        last_error.contains("project_not_active"),
        "the permanent failure names the refusal: {last_error:?}"
    );
    assert_eq!(
        fx.workflow_run_count().await,
        0,
        "no workflow run is created for the refused start"
    );
}
