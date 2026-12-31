//! S06 §5.5 / §7(d): the andon cord refuses new runs, pauses the worker, drains on release,
//! and is visible on the scrape as `conveyor_andon_engaged{tenant_id}` 1 → 0.
//!
//! The worker is a real `conveyor worker` child process (a job handler must be driven where
//! `CARGO_BIN_EXE_conveyor` exists); the HTTP surface is the real router bound in-process to
//! the harness's database, which is also what `/metrics` is scraped from.
//!
//! The `ANDONREFRESH` scenarios (#4639) prove the refresh behind those gauges: one drives the real
//! background task, the others run single passes so that every failure is placed exactly.

use crate::common;

use std::net::SocketAddr;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use conveyor_api::{AppState, Config};
use conveyor_domain::TenantId;
use conveyor_server::andon_refresh;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use uuid::Uuid;

/// A child worker that is killed on drop.
struct WorkerChild {
    child: Child,
}

impl WorkerChild {
    /// Spawn the worker and wait until it has ticked once (`common::wait_worker_ready`), so the
    /// caller's functional timeout starts from a live, polling worker rather than at spawn.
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

/// ⛔ EVERY request this test makes to the in-process app is bounded.
///
/// Without a timeout a blocked app task turns the whole CI job into a silent hang:
/// measured 2026-11-10 on run 42771580396, `cargo test` sat >30 minutes inside this
/// one test binary (`ps` showed it at 0.1% CPU with its Postgres container healthy),
/// the job was killed at its 90-minute ceiling, and **GitHub stores no log blob for a
/// cancelled job** — so the failure left no evidence at all. A bounded request panics
/// with the action name instead, which is the only way this class is diagnosable.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// A single poll inside `wait_for` must also be bounded: the deadline is only checked
/// BETWEEN polls, so a predicate whose query blocks would otherwise defeat it.
const CHECK_TIMEOUT: Duration = Duration::from_secs(10);

fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .build()
        .expect("a bounded HTTP client")
}

/// The served app on an ephemeral port, with the harness's database.
struct Served {
    addr: SocketAddr,
    state: AppState,
    tasks: Vec<tokio::task::JoinHandle<()>>,
}

impl Served {
    /// The app as `serve` runs it, with the gauge refresh beside the listener.
    async fn start(db: &common::TestDb) -> Served {
        let mut served = Self::without_refresh(db, &db.runtime_url).await;
        served.tasks.push(andon_refresh::spawn(
            served.state.metrics.clone(),
            served.state.pool.clone(),
        ));
        served
    }

    /// The app with its pool on `database_url` and no background refresh: a gauge changes only
    /// when the test calls [`Served::refresh`].
    async fn without_refresh(db: &common::TestDb, database_url: &str) -> Served {
        let config = Config::from_lookup({
            let (pooled, direct) = (database_url.to_owned(), db.runtime_url.clone());
            move |key| match key {
                "DATABASE_URL" => Some(pooled.clone()),
                "DATABASE_LISTEN_URL" | "DATABASE_MIGRATE_URL" => Some(direct.clone()),
                "CONVEYOR_DEV_AUTH" => Some("1".into()),
                "BIND_ADDR" => Some("127.0.0.1:0".into()),
                "APP_KEY" => Some("conveyor".into()),
                _ => None,
            }
        })
        .expect("test config");
        let state = AppState::connect(config).await.expect("AppState");
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind an ephemeral port");
        let addr = listener.local_addr().expect("local addr");
        let app = conveyor_api::app(state.clone());
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Served {
            addr,
            state,
            tasks: vec![task],
        }
    }

    /// One refresh pass; `true` when it was a full refresh.
    async fn refresh(&self, deadline: Duration) -> bool {
        self.state
            .metrics
            .refresh_gauges(&self.state.pool, deadline, AMPLE)
            .await
    }

    /// The first scrape whose refresh timestamp is not `previous`: what the next refresh to
    /// finish has published. `None` stands for a process without a full refresh.
    async fn scrape_after_refresh(&self, previous: Option<f64>) -> String {
        tokio::time::timeout(NEXT_REFRESH, async {
            loop {
                let text = self.metrics().await;
                let refreshed = plain_value(&text, LAST_REFRESH);
                if refreshed.is_some() && refreshed != previous {
                    return text;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        })
        .await
        .expect("the background task publishes its next full refresh")
    }

    fn base(&self) -> String {
        format!("http://{}", self.addr)
    }

    async fn invoke(&self, action: &str, token: &str, input: Value) -> (u16, Value) {
        let response = client()
            .post(format!("{}/api/actions/{action}/invocations", self.base()))
            .header("authorization", format!("Bearer {token}"))
            .json(&json!({"input": input}))
            .send()
            .await
            .unwrap_or_else(|e| {
                panic!("invoke `{action}` did not answer within {REQUEST_TIMEOUT:?}: {e}")
            });
        let status = response.status().as_u16();
        let body = response.json().await.unwrap_or(Value::Null);
        (status, body)
    }

    async fn metrics(&self) -> String {
        client()
            .get(format!("{}/metrics", self.base()))
            .send()
            .await
            .unwrap_or_else(|e| {
                panic!("scrape /metrics did not answer within {REQUEST_TIMEOUT:?}: {e}")
            })
            .text()
            .await
            .expect("the scrape is text")
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        for task in &self.tasks {
            task.abort();
        }
    }
}

#[derive(Clone, Debug)]
struct Fixture {
    tenant_id: Uuid,
    user: Uuid,
}

async fn seed(db: &common::TestDb) -> Fixture {
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('dev-a', 'Andon') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("seed tenant");
    let user: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, display_name) VALUES ('dev:alice', 'Alice')
         RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("seed app_user");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
        .bind(tenant_id)
        .bind(user)
        .execute(&db.super_pool)
        .await
        .expect("seed membership");
    sqlx::query(
        "INSERT INTO app_licence (tenant_id, app_key, status, checked_at)
         VALUES ($1, 'conveyor', 'active', now())",
    )
    .bind(tenant_id)
    .execute(&db.super_pool)
    .await
    .expect("seed licence");
    Fixture { tenant_id, user }
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn id_of(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn make_project(served: &Served, title: &str) -> String {
    let (status, body) = served
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": title, "project_type_code": "delivery"}),
        )
        .await;
    assert_eq!(status, 201, "{body}");
    id_of(output(&body), "id")
}

async fn make_card(served: &Served, project_id: &str) -> String {
    let (status, project) = served
        .invoke("projects.get", "dev:alice", json!({"id": project_id}))
        .await;
    assert_eq!(status, 200, "{project}");
    let board_id = id_of(&output(&project)["boards"][0], "id");
    let (status, board) = served
        .invoke("boards.get", "dev:alice", json!({"id": board_id}))
        .await;
    assert_eq!(status, 200, "{board}");
    let lanes = output(&board)["lists"].as_array().expect("lists");
    let active = lanes
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .and_then(|row| row["list"]["id"].as_str())
        .expect("an active lane")
        .to_owned();
    let (status, card) = served
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board_id,
                "list_id": active,
                "name": "Andon work",
                "card_type_code": "feature",
            }),
        )
        .await;
    assert_eq!(status, 201, "{card}");
    id_of(output(&card), "id")
}

async fn job_status(db: &common::TestDb, run_id: &str) -> Option<String> {
    sqlx::query_scalar("SELECT status FROM job WHERE kind = 'run.execute' AND dedupe_key = $1")
        .bind(format!("run:{run_id}"))
        .fetch_optional(&db.super_pool)
        .await
        .expect("read the run.execute job")
}

/// The `delivery.send` probe's state: it is an allowed kind, so the paused worker claims it.
async fn probe_status(db: &common::TestDb) -> Option<String> {
    sqlx::query_scalar(
        "SELECT status FROM job WHERE kind = 'delivery.send' AND dedupe_key = 'andon-probe'",
    )
    .fetch_optional(&db.super_pool)
    .await
    .expect("read the probe job")
}

async fn job_attempts(db: &common::TestDb, run_id: &str) -> i32 {
    sqlx::query_scalar("SELECT attempts FROM job WHERE kind = 'run.execute' AND dedupe_key = $1")
        .bind(format!("run:{run_id}"))
        .fetch_one(&db.super_pool)
        .await
        .expect("read the run.execute attempts")
}

async fn run_status(db: &common::TestDb, run_id: &str) -> String {
    sqlx::query_scalar("SELECT status FROM run WHERE id = $1")
        .bind(Uuid::parse_str(run_id).expect("a uuid"))
        .fetch_one(&db.super_pool)
        .await
        .expect("read the run")
}

async fn wait_for<F, Fut>(what: &str, timeout: Duration, mut predicate: F)
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = bool>,
{
    let deadline = std::time::Instant::now() + timeout;
    loop {
        match tokio::time::timeout(CHECK_TIMEOUT, predicate()).await {
            Ok(true) => return,
            Ok(false) => {}
            Err(_) => panic!("one {what} check did not finish within {CHECK_TIMEOUT:?}"),
        }
        if std::time::Instant::now() > deadline {
            panic!("timed out after {timeout:?} waiting for {what}");
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// The value of `metric{tenant_id="<id>"}` in a Prometheus exposition, if the sample exists.
fn gauge_value(text: &str, metric: &str, tenant_id: &str) -> Option<f64> {
    let label = format!("tenant_id=\"{tenant_id}\"");
    for line in text.lines() {
        let Some(rest) = line.strip_prefix(metric) else {
            continue;
        };
        // `conveyor_andon_engaged` is a prefix of `_at_seconds`; a real sample continues with
        // the label set.
        if !rest.starts_with('{') || !rest.contains(&label) {
            continue;
        }
        let (_, value) = rest.rsplit_once(' ')?;
        return value.trim().parse().ok();
    }
    None
}

/// The scenario's own steps take seconds and each gauge change appears by the end of the next
/// full refresh. This is a ceiling, not a budget.
///
/// The per-request and per-poll bounds below name *which* await blocked, but anything
/// outside them — the pool connect, a migration advisory lock, a child process that
/// never signals — would still hang the job silently, and a job cancelled at its
/// ceiling keeps NO log blob. This outer bound is what makes the failure always
/// debuggable.
const SCENARIO_TIMEOUT: Duration = Duration::from_secs(120);

/// @verify=WREADY.3 — the scenario waits on the worker heartbeat before its probe wait, and its
/// functional budgets are 30 s; every assertion is unchanged.
#[tokio::test(flavor = "multi_thread")]
async fn the_cord_refuses_new_runs_pauses_the_worker_drains_on_release_and_moves_the_gauge() {
    tokio::time::timeout(SCENARIO_TIMEOUT, andon_scenario())
        .await
        .expect("the andon scenario did not finish within SCENARIO_TIMEOUT — something is blocked");
}

async fn andon_scenario() {
    let db = common::TestDb::fresh().await;
    let fixture = seed(&db).await;
    conveyor_store::seed::catalogue(&db.owner)
        .await
        .expect("the catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let served = Served::start(&db).await;

    let project_id = make_project(&served, "Andon").await;
    let card_id = make_card(&served, &project_id).await;

    // ── a queued run.execute exists BEFORE the cord is pulled ────────────────────────────
    let (status, created) = served
        .invoke("runs.create", "dev:alice", json!({"card_id": card_id}))
        .await;
    assert_eq!(status, 201, "{created}");
    let run_id = id_of(output(&created), "id");
    assert_eq!(job_status(&db, &run_id).await.as_deref(), Some("pending"));

    // ── engage ──────────────────────────────────────────────────────────────────────────
    let (status, body) = served
        .invoke("andon.engage", "dev:alice", json!({"reason": "drill"}))
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["engaged"], true);
    assert_eq!(output(&body)["reason"], "drill");
    assert_eq!(output(&body)["engaged_by"], fixture.user.to_string());

    // A second engage is a 409 that carries the current state (CONTRACT §3).
    let (status, body) = served
        .invoke("andon.engage", "dev:alice", json!({"reason": "again"}))
        .await;
    assert_eq!(status, 409, "{body}");
    // P2 (#1258) made the repeat-engage refusal the same `andon-engaged` the cord's actions
    // use; the body still carries the current state.
    assert_eq!(body["type"], "andon-engaged", "{body}");
    assert_eq!(body["current"]["engaged"], true, "{body}");

    // `runs.create` is refused while the cord is pulled.
    let (status, body) = served
        .invoke("runs.create", "dev:alice", json!({"card_id": card_id}))
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "andon-engaged", "{body}");

    // ── the worker is paused for this tenant ────────────────────────────────────────────
    //
    // The negative proof is a PROCESSED SIBLING, not a long enough sleep: `delivery.send` is
    // one of the two kinds the worker may claim while the cord is pulled, so its row leaving
    // `pending` proves a tick ran for this tenant. The `run.execute` row must still be
    // untouched at that instant — pending AND never claimed (`attempts = 0`).
    sqlx::query(
        "INSERT INTO job (tenant_id, kind, dedupe_key, payload)
         VALUES ($1, 'delivery.send', 'andon-probe', '{}'::jsonb)",
    )
    .bind(fixture.tenant_id)
    .execute(&db.super_pool)
    .await
    .expect("seed the allowed-kind probe job");

    let _worker = WorkerChild::spawn(&db).await;
    wait_for(
        "the worker to claim the allowed probe job while the cord is pulled",
        Duration::from_secs(30),
        || async { probe_status(&db).await.as_deref() != Some("pending") },
    )
    .await;
    assert_eq!(
        job_status(&db, &run_id).await.as_deref(),
        Some("pending"),
        "an engaged tenant's run.execute must stay pending"
    );
    assert_eq!(
        job_attempts(&db, &run_id).await,
        0,
        "the paused worker must never have claimed the run.execute job"
    );
    assert_eq!(run_status(&db, &run_id).await, "queued");

    // ── the scrape reports the cord by the end of the next full refresh ────────────────
    let tenant = fixture.tenant_id.to_string();
    assert_engaged_by_the_next_full_refresh(&served, &tenant, 1.0).await;
    // The age gauge must derive from `engaged_at`, not a constant. The first scrape can
    // legitimately read 0 (the cord was pulled moments ago), so poll the scrape — bounded —
    // until it reaches a whole second; the released assertion below then proves it returns
    // to 0.
    wait_for(
        "the engaged-at gauge to report a positive age",
        Duration::from_secs(5),
        || async {
            let scrape = served.metrics().await;
            gauge_value(&scrape, "conveyor_andon_engaged_at_seconds", &tenant)
                .is_some_and(|seconds| seconds >= 1.0)
        },
    )
    .await;

    // ── release: the cord is down and the queue drains within a tick ────────────────────
    let (status, body) = served.invoke("andon.release", "dev:alice", json!({})).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["engaged"], false);
    assert!(output(&body)["released_at"].is_string(), "{body}");

    // A second release changes nothing and announces nothing.
    let (status, body) = served.invoke("andon.release", "dev:alice", json!({})).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["current"]["engaged"], false, "{body}");

    wait_for(
        "the queued run.execute to drain after the release",
        Duration::from_secs(30),
        || async { job_status(&db, &run_id).await.as_deref() == Some("succeeded") },
    )
    .await;
    assert_eq!(
        run_status(&db, &run_id).await,
        "running",
        "the drained handler started the run"
    );

    assert_engaged_by_the_next_full_refresh(&served, &tenant, 0.0).await;
    let text = served.metrics().await;
    assert_eq!(
        gauge_value(&text, "conveyor_andon_engaged_at_seconds", &tenant),
        Some(0.0),
        "a released cord reports age 0"
    );
}

/// The value of a sample that has no labels, if it exists.
fn plain_value(text: &str, metric: &str) -> Option<f64> {
    text.lines()
        .find_map(|line| line.strip_prefix(metric)?.strip_prefix(' '))
        .and_then(|value| value.trim().parse().ok())
}

const ENGAGED: &str = "conveyor_andon_engaged";
const ENGAGED_AGE: &str = "conveyor_andon_engaged_at_seconds";
const OUTBOX_SEQ: &str = "conveyor_outbox_seq";
const LAST_REFRESH: &str = "conveyor_andon_last_refresh_timestamp_seconds";

/// A deadline or limit that a healthy test database never reaches.
const AMPLE: Duration = Duration::from_secs(30);

/// The longest the background task may take to publish its next pass.
const NEXT_REFRESH: Duration =
    andon_refresh::REFRESH_PAUSE.saturating_add(andon_refresh::PASS_DEADLINE);

/// The tenant's cord reads `expected` by the end of the next full refresh. The first refresh to
/// finish may be a pass that had already read the tenant, so the second one must show it.
async fn assert_engaged_by_the_next_full_refresh(served: &Served, tenant: &str, expected: f64) {
    let mut text = served.metrics().await;
    for _ in 0..2 {
        if gauge_value(&text, ENGAGED, tenant) == Some(expected) {
            return;
        }
        text = served
            .scrape_after_refresh(plain_value(&text, LAST_REFRESH))
            .await;
    }
    assert_eq!(
        gauge_value(&text, ENGAGED, tenant),
        Some(expected),
        "the next full refresh must report the cord:\n{text}"
    );
}

/// The advisory-lock key of [`Gate`].
const GATE_KEY: i64 = 4639;

/// [`on_read`]: the read fails.
const RAISE: &str = "RAISE EXCEPTION 'injected read failure';";

/// [`on_read`]: the read waits while a [`Gate`] is closed.
const WAIT_AT_GATE: &str = "PERFORM pg_advisory_xact_lock_shared(4639);";

/// Test-only: run `statement` whenever a transaction scoped to `tenant` reads a row of `table`.
/// The policy is restrictive, so `tenant_isolation` stays in force.
async fn on_read(db: &common::TestDb, table: &str, tenant: Uuid, statement: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "CREATE FUNCTION test_on_read() RETURNS boolean LANGUAGE plpgsql AS $f$
         BEGIN
             IF app_current_tenant() = '{tenant}'::uuid THEN {statement} END IF;
             RETURN true;
         END $f$;
         GRANT EXECUTE ON FUNCTION test_on_read() TO conveyor_runtime;
         CREATE POLICY test_on_read ON {table} AS RESTRICTIVE FOR SELECT USING (test_on_read());"
    )))
    .execute(&db.super_pool)
    .await
    .expect("install the test-only policy");
}

/// Holds every read that [`WAIT_AT_GATE`] applies to, until it is opened.
struct Gate {
    conn: sqlx::pool::PoolConnection<sqlx::Postgres>,
}

impl Gate {
    async fn close(db: &common::TestDb) -> Gate {
        let mut conn = db.super_pool.acquire().await.expect("a connection");
        sqlx::query("SELECT pg_advisory_lock($1)")
            .bind(GATE_KEY)
            .execute(&mut *conn)
            .await
            .expect("close the gate");
        Gate { conn }
    }

    /// Wait until a read stands at the gate, and return its backend's pid.
    async fn waiting_backend(&self, db: &common::TestDb) -> i32 {
        tokio::time::timeout(NEXT_REFRESH, async {
            loop {
                let waiting: Option<i32> = sqlx::query_scalar(
                    "SELECT pid FROM pg_locks
                      WHERE locktype = 'advisory' AND NOT granted AND objid = $1::bigint::oid
                        AND database = (SELECT oid FROM pg_database
                                         WHERE datname = current_database())",
                )
                .bind(GATE_KEY)
                .fetch_optional(&db.super_pool)
                .await
                .expect("read the waiting locks");
                if let Some(pid) = waiting {
                    return pid;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("a read reaches the gate")
    }

    async fn open(mut self) {
        sqlx::query("SELECT pg_advisory_unlock($1)")
            .bind(GATE_KEY)
            .execute(&mut *self.conn)
            .await
            .expect("open the gate");
    }
}

/// `count` active tenants, in the order a refresh pass reads them.
async fn seed_tenants(db: &common::TestDb, count: usize) -> Vec<Uuid> {
    for n in 0..count {
        sqlx::query("INSERT INTO tenant (slug, name) VALUES ($1, $1)")
            .bind(format!("refresh-{n}"))
            .execute(&db.super_pool)
            .await
            .expect("seed a tenant");
    }
    sqlx::query_scalar("SELECT id FROM tenant WHERE slug LIKE 'refresh-%' ORDER BY id")
        .fetch_all(&db.super_pool)
        .await
        .expect("read the seeded tenants")
}

fn tenant_id(id: Uuid) -> TenantId {
    TenantId::from_uuid(id).expect("a tenant id")
}

async fn engage(db: &common::TestDb, tenant: Uuid) {
    let mut conn = db.super_pool.acquire().await.expect("a connection");
    conveyor_store::andon::engage_tx(&mut conn, tenant_id(tenant), None, "drill")
        .await
        .expect("engage the cord");
}

async fn release(db: &common::TestDb, tenant: Uuid) {
    let mut conn = db.super_pool.acquire().await.expect("a connection");
    conveyor_store::andon::release_tx(&mut conn, tenant_id(tenant))
        .await
        .expect("release the cord")
        .expect("the cord was engaged");
}

async fn seed_event(db: &common::TestDb, tenant: Uuid) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO event (tenant_id, topic, type, aggregate_type, aggregate_id, payload)
         VALUES ($1, 'tenant', 'card.moved', 'card', $2, '{}'::jsonb)
         RETURNING seq",
    )
    .bind(tenant)
    .bind(Uuid::now_v7())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed an event")
}

/// The timestamp has whole seconds, so let one pass: a timestamp that advanced must differ.
async fn let_the_clock_advance() {
    tokio::time::sleep(Duration::from_millis(1100)).await;
}

/// What the relay does with the bytes between the application and the database.
#[derive(Clone, Copy, Debug)]
enum Link {
    /// Forward at once.
    Open,
    /// Forward every chunk after this delay, in both directions.
    Slow(Duration),
    /// Keep connections open and forward nothing.
    Stalled,
    /// Close every connection.
    Cut,
}

/// An in-process TCP relay in front of the test database.
struct Relay {
    url: String,
    link: watch::Sender<Link>,
    task: tokio::task::JoinHandle<()>,
}

impl Relay {
    async fn start(database_url: &str) -> Relay {
        let (_, rest) = database_url.rsplit_once('@').expect("a URL with a user");
        let (upstream, _) = rest.split_once('/').expect("a URL with a database");
        let upstream = upstream.to_owned();
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the relay");
        let addr = listener.local_addr().expect("the relay's address");
        let url = database_url.replacen(&format!("@{upstream}/"), &format!("@{addr}/"), 1);
        let (link, mode) = watch::channel(Link::Open);
        let task = tokio::spawn(async move {
            while let Ok((client, _)) = listener.accept().await {
                if matches!(*mode.borrow(), Link::Cut) {
                    continue;
                }
                let Ok(server) = TcpStream::connect(&upstream).await else {
                    continue;
                };
                let (client_read, client_write) = client.into_split();
                let (server_read, server_write) = server.into_split();
                tokio::spawn(forward(client_read, server_write, mode.clone()));
                tokio::spawn(forward(server_read, client_write, mode.clone()));
            }
        });
        Relay { url, link, task }
    }

    fn set(&self, link: Link) {
        self.link.send_replace(link);
    }
}

impl Drop for Relay {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn forward(mut from: OwnedReadHalf, mut to: OwnedWriteHalf, mut mode: watch::Receiver<Link>) {
    let mut buffer = vec![0u8; 16 * 1024];
    while let Ok(read @ 1..) = from.read(&mut buffer).await {
        let Ok(link) = mode
            .wait_for(|link| !matches!(link, Link::Stalled))
            .await
            .map(|link| *link)
        else {
            return;
        };
        match link {
            Link::Slow(delay) => tokio::time::sleep(delay).await,
            Link::Cut => return,
            Link::Open | Link::Stalled => {}
        }
        if to.write_all(&buffer[..read]).await.is_err() {
            return;
        }
    }
}

/// @verify=ANDONREFRESH.1 — over a link on which one pass takes longer than 1 s, a scrape answers
/// within 1 s and carries every tenant's state, the outbox sequence and the refresh timestamp.
#[tokio::test(flavor = "multi_thread")]
async fn a_scrape_over_a_slow_link_carries_every_tenant_inside_its_budget() {
    let db = common::TestDb::fresh().await;
    let tenants = seed_tenants(&db, 8).await;
    let engaged = tenants[3];
    engage(&db, engaged).await;
    let seq = seed_event(&db, tenants[5]).await;
    let relay = Relay::start(&db.runtime_url).await;
    let served = Served::without_refresh(&db, &relay.url).await;

    relay.set(Link::Slow(Duration::from_millis(30)));
    let pass = std::time::Instant::now();
    assert!(served.refresh(AMPLE).await, "the pass is a full refresh");
    assert!(
        pass.elapsed() > Duration::from_secs(1),
        "the link must make one pass slower than the scrape budget: {:?}",
        pass.elapsed()
    );
    // The scrape's own probe needs a pooled connection, not a fresh handshake over this link.
    wait_for("an idle connection", Duration::from_secs(5), || async {
        served.state.pool.num_idle() > 0
    })
    .await;

    let client = client();
    let scrape = std::time::Instant::now();
    let text = client
        .get(format!("{}/metrics", served.base()))
        .send()
        .await
        .expect("the scrape answers")
        .text()
        .await
        .expect("the scrape is text");
    let elapsed = scrape.elapsed();
    assert!(elapsed < Duration::from_secs(1), "scraped in {elapsed:?}");

    for tenant in &tenants {
        let label = tenant.to_string();
        let expected = if *tenant == engaged { 1.0 } else { 0.0 };
        assert_eq!(
            gauge_value(&text, ENGAGED, &label),
            Some(expected),
            "{text}"
        );
        assert!(
            gauge_value(&text, ENGAGED_AGE, &label).is_some(),
            "{ENGAGED_AGE} for {label}:\n{text}"
        );
    }
    assert_eq!(plain_value(&text, OUTBOX_SEQ), Some(seq as f64), "{text}");
    assert!(plain_value(&text, LAST_REFRESH).is_some(), "{text}");
    // Each family is announced once, with its help text, as a gauge.
    for family in [ENGAGED, ENGAGED_AGE, OUTBOX_SEQ, LAST_REFRESH] {
        for line in [
            format!("# HELP {family} "),
            format!("# TYPE {family} gauge"),
        ] {
            assert_eq!(text.matches(&line).count(), 1, "{line}:\n{text}");
        }
    }
}

/// @verify=ANDONREFRESH.2 — after a pass that exceeds its deadline and a pass that fails, the
/// timestamp and the last state are those of the last full refresh.
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_refresh_keeps_the_timestamp_and_the_last_state() {
    let db = common::TestDb::fresh().await;
    let tenant = seed_tenants(&db, 1).await[0];
    engage(&db, tenant).await;
    let relay = Relay::start(&db.runtime_url).await;
    let served = Served::without_refresh(&db, &relay.url).await;
    assert!(served.refresh(AMPLE).await, "the first pass is full");
    let refreshed = plain_value(&served.metrics().await, LAST_REFRESH);
    assert!(refreshed.is_some());

    let_the_clock_advance().await;
    for (link, deadline) in [(Link::Stalled, Duration::from_secs(1)), (Link::Cut, AMPLE)] {
        relay.set(link);
        assert!(!served.refresh(deadline).await, "no full refresh: {link:?}");
        let text = served.metrics().await;
        assert_eq!(
            plain_value(&text, LAST_REFRESH),
            refreshed,
            "{link:?}:\n{text}"
        );
        assert_eq!(
            gauge_value(&text, ENGAGED, &tenant.to_string()),
            Some(1.0),
            "{link:?}:\n{text}"
        );
    }

    // The link recovers and so does the refresh: the timestamp was held, not frozen.
    relay.set(Link::Open);
    assert!(served.refresh(AMPLE).await, "a recovered link refreshes");
    assert!(plain_value(&served.metrics().await, LAST_REFRESH) > refreshed);
}

/// @verify=ANDONREFRESH.3 — with the real background task, an engage and a release that each land
/// just after the current pass has read the tenant appear by the end of the next full refresh.
///
/// A gate on a tenant that is read later holds the pass at that exact point. The scrapes are then
/// ordered by the refresh timestamp: the pass that was held publishes the state it read before
/// the change, and the next one publishes the change.
#[tokio::test(flavor = "multi_thread")]
async fn engage_and_release_appear_by_the_end_of_the_next_full_refresh() {
    assert!(
        andon_refresh::REFRESH_PAUSE <= Duration::from_secs(15),
        "a pass starts at most 15 s after the previous one ends"
    );
    let db = common::TestDb::fresh().await;
    let fixture = seed(&db).await;
    conveyor_store::seed::catalogue(&db.owner)
        .await
        .expect("the catalogue seed");
    let later = seed_tenants(&db, 1).await[0];
    assert!(fixture.tenant_id < later, "a pass reads tenants by id");
    engage(&db, later).await;
    on_read(&db, "andon_state", later, WAIT_AT_GATE).await;
    let tenant = fixture.tenant_id.to_string();

    let mut gate = Gate::close(&db).await;
    let served = Served::start(&db).await;
    let mut refreshed = None;
    for (action, input, old, new) in [
        ("andon.engage", json!({"reason": "drill"}), 0.0, 1.0),
        ("andon.release", json!({}), 1.0, 0.0),
    ] {
        gate.waiting_backend(&db).await;
        let (status, body) = served.invoke(action, "dev:alice", input).await;
        assert_eq!(status, 200, "{body}");
        gate.open().await;

        let current = served.scrape_after_refresh(refreshed).await;
        assert_eq!(
            gauge_value(&current, ENGAGED, &tenant),
            Some(old),
            "the held pass read the tenant before {action}:\n{current}"
        );
        let next = served
            .scrape_after_refresh(plain_value(&current, LAST_REFRESH))
            .await;
        // Closed at once: the task is in its pause, so the next pass meets the gate again.
        gate = Gate::close(&db).await;
        assert_eq!(
            gauge_value(&next, ENGAGED, &tenant),
            Some(new),
            "the next full refresh shows {action}:\n{next}"
        );
        if new == 0.0 {
            assert_eq!(gauge_value(&next, ENGAGED_AGE, &tenant), Some(0.0));
        }
        refreshed = plain_value(&next, LAST_REFRESH);
    }
    gate.open().await;
}

/// @verify=ANDONREFRESH.4 — a pass that reads one tenant and fails on the other shows the new
/// state of the first, the last state of the second, and the old timestamp and sequence.
#[tokio::test(flavor = "multi_thread")]
async fn a_partial_refresh_is_not_a_full_refresh() {
    let db = common::TestDb::fresh().await;
    let tenants = seed_tenants(&db, 2).await;
    // The failing tenant is read first, so the pass must go on past the failure.
    let (failing, read) = (tenants[0], tenants[1]);
    engage(&db, failing).await;
    let served = Served::without_refresh(&db, &db.runtime_url).await;
    assert!(served.refresh(AMPLE).await, "the first pass is full");
    let before = served.metrics().await;
    let (failing_label, read_label) = (failing.to_string(), read.to_string());
    assert_eq!(gauge_value(&before, ENGAGED, &failing_label), Some(1.0));
    assert_eq!(gauge_value(&before, ENGAGED, &read_label), Some(0.0));

    let_the_clock_advance().await;
    release(&db, failing).await;
    engage(&db, read).await;
    let seq = seed_event(&db, read).await;
    on_read(&db, "andon_state", failing, RAISE).await;

    assert!(!served.refresh(AMPLE).await, "a partial pass is not full");
    let partial = served.metrics().await;
    for metric in [LAST_REFRESH, OUTBOX_SEQ] {
        assert!(plain_value(&before, metric).is_some(), "{before}");
        assert_eq!(
            plain_value(&partial, metric),
            plain_value(&before, metric),
            "{metric} is unchanged:\n{partial}"
        );
    }
    assert_eq!(gauge_value(&partial, ENGAGED, &read_label), Some(1.0));
    assert_eq!(gauge_value(&partial, ENGAGED, &failing_label), Some(1.0));

    // Once both tenants can be read the next pass is full and everything moves.
    sqlx::query("DROP POLICY test_on_read ON andon_state")
        .execute(&db.super_pool)
        .await
        .expect("drop the failing policy");
    assert!(served.refresh(AMPLE).await, "the next pass is full");
    let after = served.metrics().await;
    assert!(plain_value(&after, LAST_REFRESH) > plain_value(&before, LAST_REFRESH));
    assert_eq!(plain_value(&after, OUTBOX_SEQ), Some(seq as f64));
    assert_eq!(gauge_value(&after, ENGAGED, &failing_label), Some(0.0));
}

/// A pass that reads every cord but not every outbox sequence is not a full refresh, and the
/// connection of the failed read does not go back to the pool.
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_outbox_read_is_not_a_full_refresh_and_closes_its_connection() {
    let db = common::TestDb::fresh().await;
    let tenant = seed_tenants(&db, 1).await[0];
    seed_event(&db, tenant).await;
    let metrics = conveyor_api::Metrics::install();
    // One slot, so the same backend answers for as long as its connection is returned.
    let pool = conveyor_store::connect_bounded(&db.runtime_url, 1)
        .await
        .expect("a pool of one connection");
    let backend = || async {
        sqlx::query_scalar::<_, i32>("SELECT pg_backend_pid()")
            .fetch_one(&pool)
            .await
            .expect("the pool answers")
    };
    let first = backend().await;
    assert!(metrics.refresh_gauges(&pool, AMPLE, AMPLE).await);
    assert_eq!(backend().await, first, "a complete read returns it");
    let before = metrics.render();
    assert!(plain_value(&before, LAST_REFRESH).is_some(), "{before}");

    let_the_clock_advance().await;
    engage(&db, tenant).await;
    seed_event(&db, tenant).await;
    on_read(&db, "event", tenant, RAISE).await;
    assert!(!metrics.refresh_gauges(&pool, AMPLE, AMPLE).await);
    assert_ne!(backend().await, first, "a failed read closes it");
    let after = metrics.render();
    for metric in [LAST_REFRESH, OUTBOX_SEQ] {
        assert_eq!(
            plain_value(&after, metric),
            plain_value(&before, metric),
            "{metric} is unchanged:\n{after}"
        );
    }
    assert_eq!(
        gauge_value(&after, ENGAGED, &tenant.to_string()),
        Some(1.0),
        "the cord itself was read:\n{after}"
    );
}

/// A tenant whose read exceeds the per-tenant limit keeps its last state and does not block the
/// others, and the cancelled read gives its pool slot back although its statement still waits.
#[tokio::test(flavor = "multi_thread")]
async fn a_tenant_over_its_limit_does_not_block_the_others_or_keep_a_pool_slot() {
    let db = common::TestDb::fresh().await;
    let tenants = seed_tenants(&db, 2).await;
    let (stuck, other) = (tenants[0], tenants[1]);
    engage(&db, stuck).await;
    let served = Served::without_refresh(&db, &db.runtime_url).await;
    assert!(served.refresh(AMPLE).await, "the first pass is full");
    let refreshed = plain_value(&served.metrics().await, LAST_REFRESH);

    let_the_clock_advance().await;
    release(&db, stuck).await;
    engage(&db, other).await;
    on_read(&db, "andon_state", stuck, WAIT_AT_GATE).await;
    let gate = Gate::close(&db).await;
    let pool = &served.state.pool;
    let (full, backend) = tokio::join!(
        served
            .state
            .metrics
            .refresh_gauges(pool, AMPLE, Duration::from_secs(2)),
        gate.waiting_backend(&db)
    );
    assert!(!full, "a tenant over its limit is not a full refresh");
    let text = served.metrics().await;
    assert_eq!(plain_value(&text, LAST_REFRESH), refreshed, "{text}");
    for tenant in [stuck, other] {
        // The last state of the stuck tenant, the new state of the other one.
        let label = tenant.to_string();
        assert_eq!(gauge_value(&text, ENGAGED, &label), Some(1.0), "{text}");
    }

    // The gate is still closed, so a slot that waited for the statement would stay taken.
    wait_for("every pool slot", Duration::from_secs(10), || async {
        pool.size() as usize == pool.num_idle()
    })
    .await;
    gate.open().await;
    wait_for("the cancelled backend to end", AMPLE, || async {
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM pg_stat_activity WHERE pid = $1")
            .bind(backend)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the backends")
            == 0
    })
    .await;
}

/// @verify=ANDONREFRESH.5 — before the first full refresh a scrape is a 200 with no timestamp and
/// no engaged sample, also when a pass was tried and did not complete.
#[tokio::test(flavor = "multi_thread")]
async fn a_process_without_a_refresh_exposes_no_state() {
    let db = common::TestDb::fresh().await;
    let tenant = seed_tenants(&db, 1).await[0];
    engage(&db, tenant).await;
    let served = Served::without_refresh(&db, &db.runtime_url).await;

    for tried in [false, true] {
        if tried {
            assert!(
                !served.refresh(Duration::ZERO).await,
                "a pass without time is not full"
            );
        }
        let response = client()
            .get(format!("{}/metrics", served.base()))
            .send()
            .await
            .expect("the scrape answers");
        assert_eq!(response.status().as_u16(), 200);
        let text = response.text().await.expect("the scrape is text");
        assert!(text.contains("conveyor_db_up"), "{text}");
        assert!(!text.contains(LAST_REFRESH), "{text}");
        assert!(!text.contains(ENGAGED), "{text}");
    }
}

/// @verify=ANDONREFRESH.6 — a tenant that is no longer active has no andon samples after the next
/// full refresh, and the other tenant keeps its samples.
#[tokio::test(flavor = "multi_thread")]
async fn an_inactive_tenant_leaves_the_scrape() {
    let db = common::TestDb::fresh().await;
    let tenants = seed_tenants(&db, 2).await;
    engage(&db, tenants[0]).await;
    engage(&db, tenants[1]).await;
    let (leaving, staying) = (tenants[0].to_string(), tenants[1].to_string());
    let served = Served::without_refresh(&db, &db.runtime_url).await;
    assert!(served.refresh(AMPLE).await, "the first pass is full");
    let text = served.metrics().await;
    assert_eq!(gauge_value(&text, ENGAGED, &leaving), Some(1.0), "{text}");
    assert_eq!(gauge_value(&text, ENGAGED, &staying), Some(1.0), "{text}");

    sqlx::query("UPDATE tenant SET status = 'suspended' WHERE id = $1")
        .bind(tenants[0])
        .execute(&db.super_pool)
        .await
        .expect("suspend the tenant");
    assert!(served.refresh(AMPLE).await, "the next pass is full");
    let text = served.metrics().await;
    assert!(!text.contains(&leaving), "{text}");
    assert_eq!(gauge_value(&text, ENGAGED, &staying), Some(1.0), "{text}");
    assert!(
        gauge_value(&text, ENGAGED_AGE, &staying).is_some(),
        "{text}"
    );
}

async fn attempts_of(db: &common::TestDb, kind: &str, dedupe: &str) -> i32 {
    sqlx::query_scalar("SELECT attempts FROM job WHERE kind = $1 AND dedupe_key = $2")
        .bind(kind)
        .bind(dedupe)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the job's attempts")
}

/// A STOP CONTROL MUST NOT DEPEND ON THE ENTITLEMENT IT MAY NEED TO STOP.
///
/// While the cord is pulled the only writer of `app_licence.checked_at` is `licence.sync`; when
/// that snapshot is stale (licences down, or the sync withheld) the licence gate must not refuse
/// the release. The control below proves the gate is still armed for every ordinary action, so
/// what is carved out is exactly the cord's own two actions — nothing else.
#[tokio::test(flavor = "multi_thread")]
async fn a_stale_entitlement_does_not_block_the_cord() {
    let db = common::TestDb::fresh().await;
    let fixture = seed(&db).await;
    conveyor_store::seed::catalogue(&db.owner)
        .await
        .expect("the catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let served = Served::start(&db).await;

    let (status, body) = served
        .invoke(
            "andon.engage",
            "dev:alice",
            json!({"reason": "stale entitlement drill"}),
        )
        .await;
    assert_eq!(status, 200, "{body}");

    sqlx::query(
        "UPDATE app_licence SET checked_at = now() - interval '2 hours' WHERE tenant_id = $1",
    )
    .bind(fixture.tenant_id)
    .execute(&db.super_pool)
    .await
    .expect("age the entitlement past STALE_AFTER");

    // The gate is armed: an ordinary action is refused while the snapshot is stale.
    let (status, body) = served
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "refused while stale", "project_type_code": "delivery"}),
        )
        .await;
    assert_eq!(
        status, 403,
        "the licence gate must still refuse an ordinary action: {body}"
    );
    assert_eq!(body["type"], "licence_required", "{body}");

    // The cord's own actions are not gated.
    let (status, body) = served.invoke("andon.release", "dev:alice", json!({})).await;
    assert_eq!(
        status, 200,
        "the release must not be gated by a stale entitlement: {body}"
    );
    assert_eq!(output(&body)["engaged"], false, "{body}");

    let released: bool =
        sqlx::query_scalar("SELECT released_at IS NOT NULL FROM andon_state WHERE tenant_id = $1")
            .bind(fixture.tenant_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the cord");
    assert!(
        released,
        "the cord is down in the row, not only the response"
    );
}

/// `licence.sync` starts no work, and it is the only writer of the entitlement snapshot the
/// release path depends on — so a pulled cord must NOT withhold it.
/// @verify=WREADY.4 — the licence-sync scenario waits on the worker heartbeat before its claim
/// wait, and its functional budget is 30 s; every assertion is unchanged.
#[tokio::test(flavor = "multi_thread")]
async fn the_pulled_cord_still_runs_the_licence_sync() {
    let db = common::TestDb::fresh().await;
    let fixture = seed(&db).await;
    conveyor_store::seed::catalogue(&db.owner)
        .await
        .expect("the catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let served = Served::start(&db).await;

    let (status, body) = served
        .invoke("andon.engage", "dev:alice", json!({"reason": "sync drill"}))
        .await;
    assert_eq!(status, 200, "{body}");

    // One sync (allowed) and one work-starting sibling (not), both due immediately.
    sqlx::query(
        "INSERT INTO job (tenant_id, kind, dedupe_key, payload)
         VALUES ($1, 'licence.sync', 'sync-probe', '{}'::jsonb),
                ($1, 'run.execute', 'run-probe', '{}'::jsonb)",
    )
    .bind(fixture.tenant_id)
    .execute(&db.super_pool)
    .await
    .expect("seed the sync and a work-starting sibling");

    let _worker = WorkerChild::spawn(&db).await;
    wait_for(
        "the worker to claim licence.sync while the cord is pulled",
        Duration::from_secs(30),
        || async { attempts_of(&db, "licence.sync", "sync-probe").await >= 1 },
    )
    .await;
    assert_eq!(
        attempts_of(&db, "run.execute", "run-probe").await,
        0,
        "a work-starting sibling must never be claimed under the cord"
    );
}
