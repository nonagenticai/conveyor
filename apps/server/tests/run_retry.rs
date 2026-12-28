//! S06-1 — the run lifecycle over real actions, a real Postgres 18 and a real worker child.
//!
//! `cargo test -p conveyor-server --test run_retry`.
//!
//! Properties (S06 §7 c/d):
//! * `runs.create` is refused `409` while the card already has a live run, and the partial
//!   unique index is what makes that true even under a race;
//! * the worker's `run.execute` start hook moves `queued → running` exactly once and writes
//!   exactly one `run.started`;
//! * a dead driving job is reaped to `failed`/`crashed` with one `run.failed`, and the next
//!   `runs.create` for that card is `attempt = 2` while still one live run;
//! * with the andon cord pulled, `runs.create` is `409 andon-engaged` and a queued
//!   `run.execute` job stays `pending` until the cord is released.
//!
//! The action calls go through `conveyor_actions::invoke` — the same transaction, validator
//! and envelope the HTTP route uses — not through a handler directly. The worker is the real
//! `conveyor worker` binary (the pattern `jobs_kill.rs` established), so the andon pause is
//! proven on the poll loop that ships, not on a test-only tick.

use crate::common;

use std::process::{Child, Command, Stdio};
use std::time::Duration;

use conveyor_actions::InvokeRequest;
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store as store;
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx,
    job_create_tx, job_release_publish_tx,
};
use serde_json::{Value, json};
use uuid::Uuid;

/// One seeded board with one card, and the tenant whose actions run against it.
struct Fixture {
    db: common::TestDb,
    tenant: TenantId,
    user_id: Uuid,
    project_id: Uuid,
    card_id: Uuid,
}

impl Fixture {
    async fn new() -> Self {
        let db = common::TestDb::fresh().await;
        // `seed::catalogue` seeds the two dev slugs, so the tenant is created with one of
        // them and everything the board surface needs (project_type, card_type, template)
        // arrives with it.
        let tenant_id: Uuid = sqlx::query_scalar(
            "INSERT INTO tenant (slug, name) VALUES ('dev-a', 'Dev A') RETURNING id",
        )
        .fetch_one(&db.super_pool)
        .await
        .expect("insert the tenant");
        let user_id: Uuid = sqlx::query_scalar(
            "INSERT INTO app_user (oidc_subject, email, display_name)
             VALUES ('dev:alice', 'alice@dev.invalid', 'Alice') RETURNING id",
        )
        .fetch_one(&db.super_pool)
        .await
        .expect("insert the user");
        sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
            .bind(tenant_id)
            .bind(user_id)
            .execute(&db.super_pool)
            .await
            .expect("insert the membership");
        let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
        store::seed::catalogue(&db.owner)
            .await
            .expect("the catalogue seed");
        // The worker's maintenance rows (`card.lease_sweep`, `run.reap`, `approval.expire`,
        // the four pre-existing kinds) — the same seed `conveyor migrate` runs. A test then
        // makes one due instead of waiting for the next minute boundary.
        store::schedule::seed_defaults(&db.runtime)
            .await
            .expect("the schedule seed");

        let mut fixture = Self {
            tenant,
            user_id,
            project_id: Uuid::nil(),
            card_id: Uuid::nil(),
            db,
        };

        let (status, _, created) = fixture
            .call("projects.create", json!({"title": "Run retry"}))
            .await;
        assert_eq!(status, 201, "projects.create: {created}");
        fixture.project_id = id_of(&created["output"]["id"]);

        let (status, _, view) = fixture
            .call("projects.get", json!({"id": fixture.project_id}))
            .await;
        assert_eq!(status, 200, "projects.get: {view}");
        let board_id = id_of(&view["output"]["boards"][0]["id"]);

        let (status, _, board) = fixture.call("boards.get", json!({"id": board_id})).await;
        assert_eq!(status, 200, "boards.get: {board}");
        let list_id = board["output"]["lists"]
            .as_array()
            .expect("lists")
            .iter()
            .find(|row| row["list"]["kind"] == "active")
            .map(|row| id_of(&row["list"]["id"]))
            .expect("an active lane");

        let (status, _, card) = fixture
            .call(
                "cards.create",
                json!({
                    "board_id": board_id,
                    "list_id": list_id,
                    "name": "Retry me",
                    "card_type_code": "feature",
                }),
            )
            .await;
        assert_eq!(status, 201, "cards.create: {card}");
        fixture.card_id = id_of(&card["output"]["id"]);
        fixture
    }

    /// Invoke one action as the seeded owner and return `(status, etag, body)`.
    async fn call(&self, action: &str, input: Value) -> (u16, Option<String>, Value) {
        let request = InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: self.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: None,
            trace_id: None,
            depth: 0,
            app_key: "conveyor".to_owned(),
            usage: None,
        };
        match conveyor_actions::invoke(
            &self.db.runtime,
            conveyor_actions::registry(),
            self.tenant,
            request,
        )
        .await
        {
            Ok(outcome) => (outcome.status, outcome.etag, outcome.body),
            Err(error) => (error.status, None, error.problem(None, None)),
        }
    }
}

/// A real `conveyor worker` child, killed on drop.
struct WorkerChild {
    child: Child,
}

impl WorkerChild {
    async fn spawn(db: &common::TestDb) -> Self {
        let mark = common::worker_heartbeat_mark(&db.super_pool).await;
        let child = Command::new(env!("CARGO_BIN_EXE_conveyor"))
            .arg("worker")
            .env("APP_ENV", "test")
            .env("DATABASE_URL", &db.runtime_url)
            .env("DATABASE_LISTEN_URL", &db.runtime_url)
            .env("DATABASE_MIGRATE_URL", &db.runtime_url)
            .env("APP_KEY", "conveyor")
            .env("JOB_LEASE_SECS", "2")
            .env("RUST_LOG", "info")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn the conveyor worker binary");
        println!("spawned worker pid={}", child.id());
        common::wait_worker_ready(&db.super_pool, mark).await;
        Self { child }
    }
}

impl Drop for WorkerChild {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn id_of(value: &Value) -> Uuid {
    value
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("not a uuid: {value}"))
}

async fn wait_for<F, Fut>(what: &str, timeout: Duration, mut predicate: F)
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
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// `(status, attempt, error_class, started_at_is_set)`.
async fn run_row(db: &common::TestDb, run_id: Uuid) -> (String, i32, Option<String>, bool) {
    sqlx::query_as(
        "SELECT status, attempt, error_class, started_at IS NOT NULL FROM run WHERE id = $1",
    )
    .bind(run_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("the run row")
}

async fn job_row(db: &common::TestDb, run_id: Uuid) -> (Uuid, String, i32) {
    sqlx::query_as(
        "SELECT id, status, attempts FROM job
          WHERE kind = 'run.execute' AND dedupe_key = $1
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(format!("run:{run_id}"))
    .fetch_one(&db.super_pool)
    .await
    .expect("the run.execute job")
}

async fn event_count(db: &common::TestDb, run_id: Uuid, event_type: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM event WHERE type = $1 AND aggregate_id = $2")
        .bind(event_type)
        .bind(run_id)
        .fetch_one(&db.super_pool)
        .await
        .expect("count events")
}

async fn event_payload(db: &common::TestDb, run_id: Uuid, event_type: &str) -> Value {
    sqlx::query_scalar("SELECT payload FROM event WHERE type = $1 AND aggregate_id = $2")
        .bind(event_type)
        .bind(run_id)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the event payload")
}

/// How many `run` rows the card has, in any status.
async fn run_count(db: &common::TestDb, tenant: TenantId, card_id: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND card_id = $2")
        .bind(tenant.as_uuid())
        .bind(card_id)
        .fetch_one(&db.super_pool)
        .await
        .expect("count the card's runs")
}

async fn job_status_by_id(db: &common::TestDb, job_id: Uuid) -> String {
    sqlx::query_scalar("SELECT status FROM job WHERE id = $1")
        .bind(job_id)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the job status")
}

/// Pending jobs of one kind — the observable product of a worker tick.
async fn pending_jobs(db: &common::TestDb, tenant: TenantId, kind: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = $2 AND status = 'pending'",
    )
    .bind(tenant.as_uuid())
    .bind(kind)
    .fetch_one(&db.super_pool)
    .await
    .expect("count pending jobs")
}

/// Make one seeded schedule due now, so the next worker tick materialises its job.
async fn make_schedule_due(db: &common::TestDb, tenant: TenantId, kind: &str) {
    let rows = sqlx::query(
        "UPDATE schedule SET next_run_at = now() - interval '1 second'
          WHERE tenant_id = $1 AND kind = $2",
    )
    .bind(tenant.as_uuid())
    .bind(kind)
    .execute(&db.super_pool)
    .await
    .expect("make the schedule due")
    .rows_affected();
    assert_eq!(rows, 1, "the {kind} schedule row is seeded");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_second_create_for_a_live_card_is_409_and_one_run_remains() {
    let fixture = Fixture::new().await;

    let (status, etag, body) = fixture
        .call("runs.create", json!({"card_id": fixture.card_id}))
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(
        etag.as_deref(),
        Some("\"1\""),
        "a creation carries its ETag"
    );
    let run_id = id_of(&body["output"]["id"]);
    assert_eq!(body["output"]["status"], "queued");
    assert_eq!(body["output"]["attempt"], 1);
    assert_eq!(
        body["output"]["card_id"],
        json!(fixture.card_id.to_string())
    );
    assert_eq!(
        body["output"]["project_id"],
        json!(fixture.project_id.to_string())
    );
    assert_eq!(event_count(&fixture.db, run_id, "run.created").await, 1);
    assert_eq!(
        event_payload(&fixture.db, run_id, "run.created").await["attempt"],
        1
    );

    let (status, _, refused) = fixture
        .call("runs.create", json!({"card_id": fixture.card_id}))
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "conflict");

    let live: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run
          WHERE tenant_id = $1 AND card_id = $2
            AND status IN ('queued', 'running', 'waiting_approval')",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.card_id)
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("count live runs");
    assert_eq!(live, 1, "the partial unique index keeps one live run");

    let (_, job_status, _) = job_row(&fixture.db, run_id).await;
    assert_eq!(job_status, "pending", "create enqueues the driving job");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_worker_starts_a_queued_run_exactly_once() {
    let fixture = Fixture::new().await;
    let (status, _, body) = fixture
        .call("runs.create", json!({"card_id": fixture.card_id}))
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id = id_of(&body["output"]["id"]);

    let _worker = WorkerChild::spawn(&fixture.db).await;
    wait_for(
        "the worker to start the run",
        Duration::from_secs(30),
        || async { run_row(&fixture.db, run_id).await.0 == "running" },
    )
    .await;
    wait_for(
        "the driving job to finish",
        Duration::from_secs(30),
        || async { job_row(&fixture.db, run_id).await.1 == "succeeded" },
    )
    .await;

    let (status, attempt, error_class, started) = run_row(&fixture.db, run_id).await;
    assert_eq!(status, "running");
    assert_eq!(attempt, 1);
    assert_eq!(error_class, None);
    assert!(started, "the store stamps started_at on the transition");

    assert_eq!(event_count(&fixture.db, run_id, "run.started").await, 1);
    let payload = event_payload(&fixture.db, run_id, "run.started").await;
    assert_eq!(payload["attempt"], 1);
    assert_eq!(payload["run_id"], json!(run_id.to_string()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_dead_driving_job_is_reaped_as_crashed_and_the_next_attempt_is_two() {
    let fixture = Fixture::new().await;
    let (status, _, body) = fixture
        .call("runs.create", json!({"card_id": fixture.card_id}))
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id = id_of(&body["output"]["id"]);

    // Park the seeded reap schedule: this test triggers the one reap it wants, so a minute
    // boundary cannot sweep the run behind the assertions below.
    let parked = sqlx::query(
        "UPDATE schedule SET next_run_at = now() + interval '1 hour'
          WHERE tenant_id = $1 AND kind = 'run.reap'",
    )
    .bind(fixture.tenant.as_uuid())
    .execute(&fixture.db.super_pool)
    .await
    .expect("park the run.reap schedule")
    .rows_affected();
    assert_eq!(parked, 1, "the run.reap schedule row is seeded");

    let worker = WorkerChild::spawn(&fixture.db).await;
    wait_for(
        "the worker to start the run",
        Duration::from_secs(30),
        || async { run_row(&fixture.db, run_id).await.0 == "running" },
    )
    .await;
    wait_for(
        "the valid driving job to finish",
        Duration::from_secs(30),
        || async { job_row(&fixture.db, run_id).await.1 == "succeeded" },
    )
    .await;

    // A SIGKILLed worker leaves its job `running` until the lease expires; once its attempts
    // are spent the queue dead-letters it and the run has no driver left. Rather than
    // hand-writing that state, drive the queue's own dead-letter path: a second
    // `run.execute` for the same run whose payload has no `run_id`. The dedupe key is free
    // because the first job is terminal, the LIVE worker claims it, the handler's permanent
    // failure dead-letters it (`max_attempts = 1`), and only then does the sweep close the
    // run — no direct `run_kind` call anywhere.
    let bogus_job: Uuid = sqlx::query_scalar(
        "INSERT INTO job (tenant_id, kind, dedupe_key, payload, max_attempts)
         VALUES ($1, 'run.execute', $2, '{}'::jsonb, 1)
         RETURNING id",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(format!("run:{run_id}"))
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("insert the invalid driving job");
    wait_for(
        "the worker to dead-letter the invalid job",
        Duration::from_secs(30),
        || async { job_status_by_id(&fixture.db, bogus_job).await == "dead" },
    )
    .await;
    // A dead job alone does not move the run; only the sweep does.
    assert_eq!(run_row(&fixture.db, run_id).await.0, "running");

    // Let the seeded 60 s `run.reap` schedule fall due: the same worker materialises the
    // job, claims it, and the sweep fails the undriven run.
    make_schedule_due(&fixture.db, fixture.tenant, "run.reap").await;
    wait_for(
        "the reap tick to close the crashed run",
        Duration::from_secs(30),
        || async { event_count(&fixture.db, run_id, "run.failed").await == 1 },
    )
    .await;

    let (status, attempt, error_class, _) = run_row(&fixture.db, run_id).await;
    assert_eq!(status, "failed");
    assert_eq!(attempt, 1);
    assert_eq!(error_class.as_deref(), Some("crashed"));
    let payload = event_payload(&fixture.db, run_id, "run.failed").await;
    assert_eq!(payload["error_class"], "crashed");
    assert_eq!(payload["attempt"], 1);
    assert_eq!(event_count(&fixture.db, run_id, "run.failed").await, 1);
    assert_eq!(
        run_count(&fixture.db, fixture.tenant, fixture.card_id).await,
        1,
        "the crashed run is the card's only row"
    );

    // Stop the worker so its start hook cannot race the retry's representation.
    drop(worker);

    // The retry: a second row, attempt 2 read from that row, the crashed row untouched.
    let (status, _, retried) = fixture
        .call("runs.create", json!({"card_id": fixture.card_id}))
        .await;
    assert_eq!(status, 201, "{retried}");
    let retry_id = id_of(&retried["output"]["id"]);
    assert_ne!(retry_id, run_id);
    assert_eq!(
        run_count(&fixture.db, fixture.tenant, fixture.card_id).await,
        2,
        "two rows: the crashed attempt and the retry"
    );
    let (retry_status, retry_attempt, _, _) = run_row(&fixture.db, retry_id).await;
    assert_eq!(retry_status, "queued");
    assert_eq!(retry_attempt, 2, "read from the NEW run's own row");
    let (old_status, _, old_class, _) = run_row(&fixture.db, run_id).await;
    assert_eq!(old_status, "failed");
    assert_eq!(old_class.as_deref(), Some("crashed"));

    let live: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run
          WHERE tenant_id = $1 AND card_id = $2
            AND status IN ('queued', 'running', 'waiting_approval')",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.card_id)
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("count live runs");
    assert_eq!(live, 1, "two rows, never two live");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_andon_cord_refuses_creates_and_holds_a_queued_run_execute() {
    let fixture = Fixture::new().await;
    // Make the lease sweep fall due before the worker starts: while the cord is pulled its
    // job must APPEAR (proof the tick ran) and stay pending (proof the pause held). Its
    // materialisation is the positive liveness signal the old fixed sleep never had.
    make_schedule_due(&fixture.db, fixture.tenant, "card.lease_sweep").await;

    let (status, _, body) = fixture
        .call("runs.create", json!({"card_id": fixture.card_id}))
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id = id_of(&body["output"]["id"]);

    // Engage the cord as the andon singleton's own row (the state is a row, not a flag).
    sqlx::query(
        "INSERT INTO andon_state (tenant_id, engaged, engaged_at, reason)
         VALUES ($1, true, now(), 'test cord')",
    )
    .bind(fixture.tenant.as_uuid())
    .execute(&fixture.db.super_pool)
    .await
    .expect("engage the andon cord");

    let (status, _, refused) = fixture
        .call("runs.create", json!({"card_id": fixture.card_id}))
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "andon-engaged");

    let _worker = WorkerChild::spawn(&fixture.db).await;
    wait_for(
        "the engaged worker's tick to materialise the sweep job",
        Duration::from_secs(30),
        || async { pending_jobs(&fixture.db, fixture.tenant, "card.lease_sweep").await >= 1 },
    )
    .await;

    // The tick demonstrably ran; what holds the work is the pause, not a dead process.
    let (status, _, _, _) = run_row(&fixture.db, run_id).await;
    assert_eq!(status, "queued", "the poller skips an engaged tenant");
    assert_eq!(
        run_count(&fixture.db, fixture.tenant, fixture.card_id).await,
        1,
        "the refused create wrote no second run"
    );
    let (_, job_status, job_attempts) = job_row(&fixture.db, run_id).await;
    assert_eq!(job_status, "pending");
    assert_eq!(job_attempts, 0, "the job was never claimed while engaged");

    sqlx::query("UPDATE andon_state SET engaged = false, released_at = now() WHERE tenant_id = $1")
        .bind(fixture.tenant.as_uuid())
        .execute(&fixture.db.super_pool)
        .await
        .expect("release the andon cord");

    wait_for(
        "the released worker to start the run",
        Duration::from_secs(30),
        || async { run_row(&fixture.db, run_id).await.0 == "running" },
    )
    .await;
    let (status, attempt, _, _) = run_row(&fixture.db, run_id).await;
    assert_eq!(status, "running");
    assert_eq!(attempt, 1);
    assert_eq!(event_count(&fixture.db, run_id, "run.started").await, 1);
    // The worker fills the job row asynchronously after the run starts. Asserting
    // immediately reads "running" whenever the worker has not finished that write yet —
    // measured 2026-11-11 on the nextest switch (run 42992636306), where parallel test
    // processes changed the timing. Wait for the transition, as every other assertion in
    // this file does.
    wait_for(
        "the released worker to finish the run's job",
        Duration::from_secs(30),
        || async { job_row(&fixture.db, run_id).await.1 == "succeeded" },
    )
    .await;
    // And the non-allowed kind materialised while engaged drains on release too.
    wait_for(
        "the released worker to drain the sweep job",
        Duration::from_secs(30),
        || async { pending_jobs(&fixture.db, fixture.tenant, "card.lease_sweep").await == 0 },
    )
    .await;
}

// ── queue liveness: a reclaimed run.execute job resumes or fails (conveyor#2600) ─────────────

/// The inference URL is process-global; the two dispatch tests take turns binding it.
static DISPATCH_ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Point the tenant's `llm_medium` row at a closed port: an active agent's dispatch writes its
/// step row and then fails retryably (a transport outage), without paying for or needing a model.
async fn refuse_inference(fixture: &Fixture) {
    common::register_service_endpoint(
        &fixture.db,
        fixture.tenant.as_uuid(),
        "llm_medium",
        "http://127.0.0.1:1",
    )
    .await;
}

/// Seed an active `internal_agent` capability agent and an active binding pinning it.
async fn seed_agent_binding(fixture: &Fixture) -> Uuid {
    store::seed::prompts_for_tenant(&fixture.db.owner, fixture.tenant.as_uuid())
        .await
        .expect("seed the prompt catalogue");
    sqlx::query(
        "INSERT INTO app_licence (tenant_id, app_key, status, checked_at)
         VALUES ($1, 'conveyor', 'active', now())
         ON CONFLICT (tenant_id, app_key) DO UPDATE
             SET status = 'active', checked_at = now()",
    )
    .bind(fixture.tenant.as_uuid())
    .execute(&fixture.db.super_pool)
    .await
    .expect("seed the app licence");

    let capability_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, $2, 'Dispatch', 'active') RETURNING id",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(format!("cap.dispatch.{}", Uuid::now_v7().simple()))
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("insert the capability");
    let agent_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref,
              allowed_actions, max_iterations, timeout_secs)
         VALUES ($1, $2, 'dispatch', 'tool_agent', 'active', 'router/medium', 'agent@1',
                 '{}', 3, 60)
         RETURNING id",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(capability_id)
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("insert the capability agent");

    let mut tx = store::begin_scoped(&fixture.db.runtime, fixture.tenant)
        .await
        .expect("scope");
    let industry = industry_create_tx(
        &mut tx,
        fixture.tenant,
        &NewIndustry {
            key: format!("ind-{}", Uuid::now_v7().simple()),
            name: "Industry".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("industry");
    let department = store::actions::department_create(
        &mut tx,
        fixture.tenant,
        &store::actions::NewDepartment {
            name: "delivery",
            parent_id: None,
            industry_id: Some(industry.id),
            ordinal: Some(1),
            is_primary: true,
        },
    )
    .await
    .expect("department");
    let job = job_create_tx(
        &mut tx,
        fixture.tenant,
        &NewJob {
            job_key: format!("dispatch_{}", Uuid::now_v7().simple()),
            industry_id: industry.id,
            family: "engineering".to_owned(),
            title: "Dispatch job".to_owned(),
            status: "active".to_owned(),
            definition: json!({
                "executor_kind": "internal_agent",
                "prompt_recipe": "agent@1",
                "model_ref": "router/release",
                "title": "Dispatch job",
                "charter": "write a draft",
                "limits": {"cost_budget_usd": 100}
            }),
            meta: json!({}),
            departments: vec![PlacementIn {
                department_id: department.id,
                ordinal: 1,
                is_primary: true,
            }],
        },
    )
    .await
    .expect("job");
    let release = job_release_publish_tx(&mut tx, fixture.tenant, job.id)
        .await
        .expect("release");
    let binding = job_binding_create_tx(
        &mut tx,
        fixture.tenant,
        &NewBinding {
            job_id: job.id,
            release_id: release.id,
            executor_kind: ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(agent_id),
            capability_id: Some(capability_id),
            meta: json!({"limits": {"cost_budget_usd": 1.0}}),
            status: BindingStatus::Active,
        },
        &Registry::builtin(),
    )
    .await
    .expect("binding");
    tx.commit().await.expect("commit the binding");
    binding.id
}

/// Create a bound run in `queued` with its pending `run.execute` job.
async fn bound_run(fixture: &Fixture) -> (Uuid, Uuid) {
    let binding = seed_agent_binding(fixture).await;
    let (status, _, created) = fixture
        .call(
            "runs.create",
            json!({"card_id": fixture.card_id, "job_binding_id": binding}),
        )
        .await;
    assert_eq!(status, 201, "runs.create: {created}");
    let run_id = id_of(&created["output"]["id"]);
    let job_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM job
          WHERE tenant_id = $1 AND kind = 'run.execute' AND dedupe_key = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(format!("run:{run_id}"))
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("the run's run.execute job");
    (run_id, job_id)
}

/// Create a bound run, commit it `running` (with its one `run.started` event), and mark its
/// driving job reclaimed (a `running` row whose lease has expired) at `attempts`.
async fn reclaimed_bound_run(fixture: &Fixture, attempts: i32) -> (Uuid, Uuid, Uuid) {
    let (run_id, _job_id) = bound_run(fixture).await;

    sqlx::query(
        "UPDATE run SET status = 'running', started_at = now(), updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(run_id)
    .execute(&fixture.db.super_pool)
    .await
    .expect("commit the run running");
    sqlx::query(
        "INSERT INTO event (tenant_id, topic, type, aggregate_type, aggregate_id, payload)
         VALUES ($1, $2, 'run.started', 'run', $3, $4)",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(format!("run:{run_id}"))
    .bind(run_id)
    .bind(json!({"run_id": run_id, "attempt": 1}))
    .execute(&fixture.db.super_pool)
    .await
    .expect("record the start event the transition committed");

    let token = Uuid::now_v7();
    let job_id: Uuid = sqlx::query_scalar(
        "UPDATE job
            SET status = 'running', attempts = $3, lease_token = $4,
                lease_until = now() - interval '1 second', updated_at = now()
          WHERE tenant_id = $1 AND kind = 'run.execute' AND dedupe_key = $2
          RETURNING id",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(format!("run:{run_id}"))
    .bind(attempts)
    .bind(token)
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("the reclaimed run.execute job");
    (run_id, job_id, token)
}

async fn run_step_count(fixture: &Fixture, run_id: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM run_step WHERE tenant_id = $1 AND run_id = $2")
        .bind(fixture.tenant.as_uuid())
        .bind(run_id)
        .fetch_one(&fixture.db.super_pool)
        .await
        .expect("count run steps")
}

async fn run_job_count(fixture: &Fixture, run_id: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM job WHERE tenant_id = $1 AND payload->>'run_id' = $2")
        .bind(fixture.tenant.as_uuid())
        .bind(run_id.to_string())
        .fetch_one(&fixture.db.super_pool)
        .await
        .expect("count the run's jobs")
}

/// @verify=QL2.1 — a reclaimed job resumes dispatch exactly once or fails with a named cause.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reclaimed_job_resumes_or_fails() {
    let _env = DISPATCH_ENV.lock().await;
    let fixture = Fixture::new().await;
    refuse_inference(&fixture).await;
    let (run_id, job_id, _token) = reclaimed_bound_run(&fixture, 1).await;

    // The worker's claim reclaims the expired-lease row: attempts 1 -> 2.
    let claimed = store::jobs::claim_with(
        &fixture.db.runtime,
        fixture.tenant,
        60,
        Some(&["run.execute"]),
    )
    .await
    .expect("claim")
    .expect("the expired run.execute job is reclaimed");
    assert_eq!(claimed.id, job_id);
    assert_eq!(claimed.attempts, 2);
    let token = claimed.lease_token().expect("claim token");
    let started_before = event_count(&fixture.db, run_id, "run.started").await;
    assert_eq!(started_before, 1, "the committed start emitted one event");

    // Retrying the job resumes dispatch: the executor writes its step row before the inference
    // outage returns a retryable failure. Before the fix this returned Ok with zero steps.
    let failure = conveyor_actions::executor::execute_run(
        &fixture.db.runtime,
        fixture.tenant,
        "conveyor",
        run_id,
    )
    .await
    .expect_err("the resumed dispatch reaches the unreachable inference URL");
    assert!(failure.retryable, "{failure:?}");
    assert_eq!(
        run_step_count(&fixture, run_id).await,
        1,
        "the resumed dispatch wrote one step, not zero"
    );
    assert_eq!(
        event_count(&fixture.db, run_id, "run.started").await,
        started_before,
        "the bound resume path does not emit a second run.started"
    );

    // The worker records the retryable failure: the job stays live (pending) for its next try.
    let finish = store::jobs::fail(
        &fixture.db.runtime,
        fixture.tenant,
        claimed.id,
        token,
        &failure.detail,
        Duration::from_secs(30),
    )
    .await
    .expect("fail the job attempt");
    assert_eq!(finish.status.as_deref(), Some("pending"));
    let live_jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'run.execute' AND dedupe_key = $2
            AND status IN ('pending', 'running')",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(format!("run:{run_id}"))
    .fetch_one(&fixture.db.super_pool)
    .await
    .expect("count live run.execute jobs");
    assert_eq!(live_jobs, 1, "the run still has its driving job");
    let (status, _, _, _) = run_row(&fixture.db, run_id).await;
    assert_eq!(status, "running");

    // At the last attempt the reclaimed job fails the run with a named cause instead of
    // returning success and stranding it.
    let last_token = Uuid::now_v7();
    sqlx::query(
        "UPDATE job
            SET status = 'running', attempts = max_attempts, lease_token = $2,
                lease_until = now() + interval '1 minute', updated_at = now()
          WHERE tenant_id = $1 AND kind = 'run.execute' AND dedupe_key = $3",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(last_token)
    .bind(format!("run:{run_id}"))
    .execute(&fixture.db.super_pool)
    .await
    .expect("move the job to its last attempt");
    let started_at_before: chrono::DateTime<chrono::Utc> =
        sqlx::query_scalar("SELECT started_at FROM run_step WHERE tenant_id = $1 AND run_id = $2")
            .bind(fixture.tenant.as_uuid())
            .bind(run_id)
            .fetch_one(&fixture.db.super_pool)
            .await
            .expect("the step's started_at");
    conveyor_actions::executor::execute_run(
        &fixture.db.runtime,
        fixture.tenant,
        "conveyor",
        run_id,
    )
    .await
    .expect("an exhausted reclaim records the failure and returns Ok");
    let started_at_after: chrono::DateTime<chrono::Utc> =
        sqlx::query_scalar("SELECT started_at FROM run_step WHERE tenant_id = $1 AND run_id = $2")
            .bind(fixture.tenant.as_uuid())
            .bind(run_id)
            .fetch_one(&fixture.db.super_pool)
            .await
            .expect("the step's started_at");
    assert!(
        started_at_after > started_at_before,
        "the final allowed attempt still dispatched before failing the exhausted run"
    );

    let (status, _, error_class, _) = run_row(&fixture.db, run_id).await;
    assert_eq!(
        status, "failed",
        "the stranded run is failed, not left running"
    );
    assert_eq!(error_class.as_deref(), Some("dispatch_reclaimed"));
    assert_eq!(run_step_count(&fixture, run_id).await, 1);
    assert!(
        event_count(&fixture.db, run_id, "run.started").await <= 1,
        "run.started is emitted at most once on the bound resume path"
    );
}

/// @verify=QL2.2 — a duplicate retry does not dispatch twice.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn duplicate_retry_dispatches_once() {
    let _env = DISPATCH_ENV.lock().await;
    let fixture = Fixture::new().await;
    refuse_inference(&fixture).await;
    let (run_id, job_id) = bound_run(&fixture).await;

    // The first dispatch starts the run once, announces it once, and writes its step before
    // the unreachable inference URL returns a retryable failure.
    let first = conveyor_actions::executor::execute_run(
        &fixture.db.runtime,
        fixture.tenant,
        "conveyor",
        run_id,
    )
    .await
    .expect_err("the first dispatch reaches the unreachable inference URL");
    assert!(first.retryable, "{first:?}");
    assert_eq!(
        event_count(&fixture.db, run_id, "run.started").await,
        1,
        "the start is announced once"
    );
    assert_eq!(run_step_count(&fixture, run_id).await, 1);
    let step_id: Uuid =
        sqlx::query_scalar("SELECT id FROM run_step WHERE tenant_id = $1 AND run_id = $2")
            .bind(fixture.tenant.as_uuid())
            .bind(run_id)
            .fetch_one(&fixture.db.super_pool)
            .await
            .expect("the dispatched step");
    assert_eq!(run_job_count(&fixture, run_id).await, 1);

    // The worker stopped after the run committed `running` and dispatch wrote its work; its
    // job row is reclaimed with an expired lease.
    let token = Uuid::now_v7();
    sqlx::query(
        "UPDATE job
            SET status = 'running', attempts = 1, lease_token = $2,
                lease_until = now() - interval '1 second', updated_at = now()
          WHERE tenant_id = $1 AND id = $3",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(token)
    .bind(job_id)
    .execute(&fixture.db.super_pool)
    .await
    .expect("reclaim the run.execute job");

    // A retry of the same job arrives: dispatch replays under the same identity, with no
    // second start event, step or job.
    let retry = conveyor_actions::executor::execute_run(
        &fixture.db.runtime,
        fixture.tenant,
        "conveyor",
        run_id,
    )
    .await
    .expect_err("the resumed dispatch reaches the unreachable inference URL");
    assert!(retry.retryable, "{retry:?}");
    assert_eq!(
        event_count(&fixture.db, run_id, "run.started").await,
        1,
        "the bound resume path does not emit a second run.started"
    );
    assert_eq!(run_step_count(&fixture, run_id).await, 1, "no second step");
    let same_step: Uuid =
        sqlx::query_scalar("SELECT id FROM run_step WHERE tenant_id = $1 AND run_id = $2")
            .bind(fixture.tenant.as_uuid())
            .bind(run_id)
            .fetch_one(&fixture.db.super_pool)
            .await
            .expect("the dispatched step");
    assert_eq!(same_step, step_id, "the retry reuses the one step row");
    assert_eq!(
        run_job_count(&fixture, run_id).await,
        1,
        "no second job was created"
    );

    // A second retry of the same job arrives.
    let second = conveyor_actions::executor::execute_run(
        &fixture.db.runtime,
        fixture.tenant,
        "conveyor",
        run_id,
    )
    .await
    .expect_err("the replayed dispatch also reaches the unreachable inference URL");
    assert!(second.retryable, "{second:?}");
    assert_eq!(
        event_count(&fixture.db, run_id, "run.started").await,
        1,
        "run.started is emitted at most once"
    );
    assert_eq!(run_step_count(&fixture, run_id).await, 1, "no second step");
    assert_eq!(
        run_job_count(&fixture, run_id).await,
        1,
        "no second job was created"
    );
    let (status, _, _, _) = run_row(&fixture.db, run_id).await;
    assert_eq!(status, "running");
}

/// `runs.start` may move an unbound run `queued → running` before the worker claims the
/// `run.execute` job `runs.create` enqueued. That first claim is not a reclaim: the run stays
/// running and the job succeeds as it did before #2600.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn runs_start_before_worker_claim_leaves_unbound_run_running() {
    let fixture = Fixture::new().await;
    let (status, _, created) = fixture
        .call("runs.create", json!({"card_id": fixture.card_id}))
        .await;
    assert_eq!(status, 201, "runs.create: {created}");
    let run_id = id_of(&created["output"]["id"]);

    let (status, _, started) = fixture.call("runs.start", json!({"id": run_id})).await;
    assert_eq!(status, 200, "runs.start: {started}");
    assert_eq!(started["output"]["status"], "running");
    assert_eq!(event_count(&fixture.db, run_id, "run.started").await, 1);

    // The worker's first claim: attempts 0 -> 1, the run is already running from `runs.start`.
    let claimed = store::jobs::claim_with(
        &fixture.db.runtime,
        fixture.tenant,
        60,
        Some(&["run.execute"]),
    )
    .await
    .expect("claim")
    .expect("the queued run.execute job is claimable");
    assert_eq!(claimed.attempts, 1, "a first claim is not a reclaim");
    let token = claimed.lease_token().expect("claim token");

    conveyor_actions::executor::execute_run(
        &fixture.db.runtime,
        fixture.tenant,
        "conveyor",
        run_id,
    )
    .await
    .expect("a first claim after runs.start stays a benign no-op");

    let (status, _, error_class, _) = run_row(&fixture.db, run_id).await;
    assert_eq!(
        status, "running",
        "runs.start winning before the first claim leaves the run running"
    );
    assert_eq!(error_class, None);
    assert!(
        store::jobs::finish_succeeded(&fixture.db.runtime, fixture.tenant, claimed.id, token)
            .await
            .expect("finish the job"),
        "the benign first claim lets the job succeed"
    );
    assert_eq!(event_count(&fixture.db, run_id, "run.started").await, 1);
    let (_, job_status, _) = job_row(&fixture.db, run_id).await;
    assert_eq!(job_status, "succeeded");
}

/// A genuinely reclaimed unbound `run.execute` (a prior attempt was spent) has no executor to
/// resume and writes no step: it fails the run explicitly instead of returning success and
/// leaving a zero-step running run behind.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unbound_reclaimed_run_fails_explicitly() {
    let fixture = Fixture::new().await;
    let (status, _, created) = fixture
        .call("runs.create", json!({"card_id": fixture.card_id}))
        .await;
    assert_eq!(status, 201, "runs.create: {created}");
    let run_id = id_of(&created["output"]["id"]);

    sqlx::query(
        "UPDATE run SET status = 'running', started_at = now(), updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(run_id)
    .execute(&fixture.db.super_pool)
    .await
    .expect("commit the unbound run running");
    let token = Uuid::now_v7();
    sqlx::query(
        "UPDATE job
            SET status = 'running', attempts = 1, lease_token = $2,
                lease_until = now() - interval '1 second', updated_at = now()
          WHERE tenant_id = $1 AND kind = 'run.execute' AND dedupe_key = $3",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(token)
    .bind(format!("run:{run_id}"))
    .execute(&fixture.db.super_pool)
    .await
    .expect("park the job after its first attempt with an expired lease");
    let reclaimed = store::jobs::claim_with(
        &fixture.db.runtime,
        fixture.tenant,
        60,
        Some(&["run.execute"]),
    )
    .await
    .expect("reclaim")
    .expect("the expired unbound run.execute job is reclaimed");
    assert_eq!(
        reclaimed.attempts, 2,
        "a reclaim follows a spent attempt and increments attempts"
    );
    let started_before = event_count(&fixture.db, run_id, "run.started").await;

    conveyor_actions::executor::execute_run(
        &fixture.db.runtime,
        fixture.tenant,
        "conveyor",
        run_id,
    )
    .await
    .expect("the explicit failure is recorded and returned as Ok");

    let (status, _, error_class, _) = run_row(&fixture.db, run_id).await;
    assert_eq!(
        status, "failed",
        "the zero-step unbound run is failed, not left running"
    );
    assert_eq!(error_class.as_deref(), Some("dispatch_reclaimed"));
    assert_eq!(run_step_count(&fixture, run_id).await, 0);
    assert_eq!(
        event_count(&fixture.db, run_id, "run.started").await,
        started_before,
        "the reclaimed unbound retry emits no run.started"
    );
}

/// #2609: the T0 start hook never advances a card-less unbound run `queued → running` with zero
/// steps; it fails the run with a named class and emits no `run.started`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn card_less_queued_run_is_not_advanced_to_running() {
    let fixture = Fixture::new().await;
    let mut tx = store::begin_scoped(&fixture.db.runtime, fixture.tenant)
        .await
        .expect("scope the card-less run");
    let (run, created) =
        store::run::create_project_execution_tx(&mut tx, fixture.tenant, fixture.project_id)
            .await
            .expect("create the card-less run");
    assert!(created, "a fresh project has no live card-less run");
    store::run::enqueue_run_execute_tx(&mut tx, fixture.tenant, run.id)
        .await
        .expect("enqueue the run.execute job");
    tx.commit().await.expect("commit the card-less run");

    conveyor_actions::executor::execute_run(
        &fixture.db.runtime,
        fixture.tenant,
        "conveyor",
        run.id,
    )
    .await
    .expect("a card-less queued run is failed, not advanced");

    let (status, _, error_class, started_is_set) = run_row(&fixture.db, run.id).await;
    assert_eq!(
        status, "failed",
        "a card-less run is never left running with zero steps"
    );
    assert_eq!(error_class.as_deref(), Some("no_work_dispatched"));
    assert!(
        !started_is_set,
        "the queued → running transition did not happen"
    );
    assert_eq!(run_step_count(&fixture, run.id).await, 0);
    assert_eq!(
        event_count(&fixture.db, run.id, "run.started").await,
        0,
        "the refused card-less run emits no run.started"
    );
}
