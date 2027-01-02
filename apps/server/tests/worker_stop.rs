//! The worker stops cleanly on SIGTERM (WSTOP.1 to WSTOP.4).
//!
//! Every test runs the real `conveyor worker` binary against its own database and sends it a real
//! SIGTERM. The limits are the ones production uses, so a test that passes also shows that they
//! fit in the grace period.
//!
//! A table lock held by the test is what makes the moments exact: the worker waits on it at a
//! known statement for as long as the test wants.

use crate::common;

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use conveyor_server::worker::DRAIN_LIMIT;
use sqlx::AssertSqlSafe;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use uuid::Uuid;

/// The time Kubernetes gives a pod between SIGTERM and SIGKILL when the manifest names no other.
const GRACE: Duration = Duration::from_secs(30);

/// How long a test waits for the worker to reach the moment it wants.
const REACHED: Duration = Duration::from_secs(30);

const BINARY: &str = env!("CARGO_BIN_EXE_conveyor");

async fn a_tenant(db: &common::TestDb) -> Uuid {
    sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ('stop-a', 'Stop A') RETURNING id")
        .fetch_one(&db.super_pool)
        .await
        .expect("seed a tenant")
}

async fn enqueue(db: &common::TestDb, tenant: Uuid, kind: &str, max_attempts: i32) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO job (tenant_id, kind, dedupe_key, payload, max_attempts)
         VALUES ($1, $2, 'worker-stop', '{}', $3)
         RETURNING id",
    )
    .bind(tenant)
    .bind(kind)
    .bind(max_attempts)
    .fetch_one(&db.super_pool)
    .await
    .expect("enqueue the job")
}

/// `(status, attempts, leased)` of one job.
async fn job_state(db: &common::TestDb, id: Uuid) -> (String, i32, bool) {
    sqlx::query_as("SELECT status, attempts, lease_token IS NOT NULL FROM job WHERE id = $1")
        .bind(id)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the job row")
}

/// Lock `table` against every other use until the returned transaction ends.
async fn lock_table(
    db: &common::TestDb,
    table: &str,
) -> sqlx::Transaction<'static, sqlx::Postgres> {
    let mut tx = db.super_pool.begin().await.expect("begin the lock");
    sqlx::query(AssertSqlSafe(format!(
        "LOCK TABLE {table} IN ACCESS EXCLUSIVE MODE"
    )))
    .execute(&mut *tx)
    .await
    .expect("lock the table");
    tx
}

/// Wait until a statement of the worker is held up by the lock on `table`.
async fn wait_until_blocked_on(db: &common::TestDb, table: &str) {
    common::wait_for("the worker to wait on the lock", REACHED, || async {
        sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (
                 SELECT 1 FROM pg_locks
                  WHERE database = (SELECT oid FROM pg_database
                                     WHERE datname = current_database())
                    AND relation = to_regclass($1)
                    AND NOT granted)",
        )
        .bind(table)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the locks")
    })
    .await;
}

/// A licence service whose answers take `delay`, and the number of calls it got.
async fn slow_licence_service(delay: Duration) -> (String, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let app = Router::new().route(
        "/licenses/active",
        get(move || {
            let calls = counter.clone();
            async move {
                calls.fetch_add(1, Ordering::SeqCst);
                tokio::time::sleep(delay).await;
                (
                    StatusCode::OK,
                    r#"{"active":true,"status":"active","expires_at":null}"#,
                )
            }
        }),
    );
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("stub server");
    });
    (format!("http://{addr}"), calls)
}

/// Copy bytes one way; while `frozen` is true nothing is passed on and nothing is closed.
async fn pump(
    mut from: impl AsyncReadExt + Unpin,
    mut to: impl AsyncWriteExt + Unpin,
    mut frozen: watch::Receiver<bool>,
) {
    let mut buffer = vec![0u8; 16 * 1024];
    loop {
        let read = from.read(&mut buffer).await.unwrap_or(0);
        let open = frozen.wait_for(|frozen| !*frozen).await.is_ok();
        if !open || read == 0 || to.write_all(&buffer[..read]).await.is_err() {
            return;
        }
    }
}

/// A TCP proxy in front of the test database that can stop answering, as a host behind a dead
/// link does: connections stay open and new ones are accepted, but no byte comes back.
async fn freezable_database(db: &common::TestDb) -> (String, watch::Sender<bool>) {
    let options = db.runtime.connect_options();
    let upstream = (options.get_host().to_owned(), options.get_port());
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the proxy");
    let addr: SocketAddr = listener.local_addr().expect("addr");
    let (freeze, frozen) = watch::channel(false);
    tokio::spawn(async move {
        while let Ok((client, _)) = listener.accept().await {
            let Ok(server) = TcpStream::connect(upstream.clone()).await else {
                continue;
            };
            let (client_read, client_write) = client.into_split();
            let (server_read, server_write) = server.into_split();
            tokio::spawn(pump(client_read, server_write, frozen.clone()));
            tokio::spawn(pump(server_read, client_write, frozen.clone()));
        }
    });
    let (credentials, rest) = db.runtime_url.rsplit_once('@').expect("credentials");
    let (_, database) = rest.split_once('/').expect("a database name");
    (format!("{credentials}@{addr}/{database}"), freeze)
}

/// @verify=WSTOP.1 — the signal arrives while a round is under way; the round must not go on to claim.
#[tokio::test(flavor = "multi_thread")]
async fn a_signal_during_a_round_is_noticed() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    let mut worker = common::WorkerChild::spawn(BINARY, &db).await;
    // Two more rounds: the worker has been idle in between, as it is in production.
    for _ in 0..2 {
        let mark = common::worker_heartbeat_mark(&db.super_pool).await;
        common::wait_worker_ready(&db.super_pool, mark).await;
    }

    // The heartbeat is the first statement of a round, and nothing else uses its table.
    let round = lock_table(&db, "worker_heartbeat").await;
    wait_until_blocked_on(&db, "worker_heartbeat").await;
    let job = enqueue(&db, tenant, "idempotency.sweep", 5).await;

    let signalled = Instant::now();
    worker.terminate();
    // The signal is delivered while the round is still held up; only then may the round go on.
    tokio::time::sleep(Duration::from_millis(500)).await;
    round.commit().await.expect("let the round go on");

    let status = worker
        .ended_within(GRACE.saturating_sub(signalled.elapsed()))
        .await
        .expect("the worker must end within the grace period");
    assert!(status.success(), "a clean stop, got {status:?}");
    assert_eq!(
        job_state(&db, job).await,
        ("pending".to_owned(), 0, false),
        "a job that was due in that round must not be claimed after the signal"
    );
}

/// @verify=WSTOP.2 — a handler that is done before the drain limit is finished, not dropped.
#[tokio::test(flavor = "multi_thread")]
async fn a_running_job_may_finish() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    let (licences, calls) = slow_licence_service(Duration::from_secs(5)).await;
    let job = enqueue(&db, tenant, "licence.sync", 5).await;
    let env = [("LICENCES_BASE_URL", licences.as_str())];
    let mut worker = common::WorkerChild::spawn_with_env(BINARY, &db, &env).await;
    common::wait_for("the handler to start", REACHED, || async {
        calls.load(Ordering::SeqCst) == 1
    })
    .await;

    worker.terminate();

    let status = worker
        .ended_within(GRACE)
        .await
        .expect("the worker must end within the grace period");
    assert!(status.success(), "a clean stop, got {status:?}");
    assert_eq!(
        job_state(&db, job).await,
        ("succeeded".to_owned(), 1, false),
        "the running job finishes on its first attempt"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1, "the handler ran once");
}

/// @verify=WSTOP.3 — a handler that needs longer is dropped and its job is free at once.
///
/// The lease is ten minutes, so the next worker can only get the job through a hand-back, and the
/// job is on its last attempt, so a hand-back that spent one would leave it dead.
#[tokio::test(flavor = "multi_thread")]
async fn a_job_that_takes_too_long_is_handed_back() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    let env = [("JOB_LEASE_SECS", "600")];
    let handler = lock_table(&db, "idempotency_key").await;
    let job = enqueue(&db, tenant, "idempotency.sweep", 1).await;
    let mut worker = common::WorkerChild::spawn_with_env(BINARY, &db, &env).await;
    wait_until_blocked_on(&db, "idempotency_key").await;
    assert_eq!(job_state(&db, job).await, ("running".to_owned(), 1, true));

    let signalled = Instant::now();
    worker.terminate();
    let status = worker
        .ended_within(GRACE)
        .await
        .expect("the worker must end within the grace period");
    let took = signalled.elapsed();
    assert!(status.success(), "a clean stop, got {status:?}");
    assert!(
        took >= DRAIN_LIMIT,
        "the handler gets the whole drain limit, but the worker ended after {took:?}"
    );
    assert_eq!(
        job_state(&db, job).await,
        ("pending".to_owned(), 1, false),
        "the job is handed back on the attempt it was on"
    );

    handler.commit().await.expect("let the handler work again");
    let _next = common::WorkerChild::spawn_with_env(BINARY, &db, &env).await;
    common::wait_for("the next worker to finish the job", REACHED, || async {
        job_state(&db, job).await.0 == "succeeded"
    })
    .await;
    assert_eq!(
        job_state(&db, job).await,
        ("succeeded".to_owned(), 1, false),
        "the second run is the same attempt"
    );
}

/// @verify=WSTOP.4 — with a job under way and a database that no longer answers, the worker still ends.
#[tokio::test(flavor = "multi_thread")]
async fn the_worker_ends_when_the_database_does_not_answer() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    let (licences, calls) = slow_licence_service(Duration::from_secs(8)).await;
    let (database, freeze) = freezable_database(&db).await;
    enqueue(&db, tenant, "licence.sync", 5).await;
    let env = [
        ("LICENCES_BASE_URL", licences.as_str()),
        ("DATABASE_URL", database.as_str()),
    ];
    let mut worker = common::WorkerChild::spawn_with_env(BINARY, &db, &env).await;
    common::wait_for("the handler to start", REACHED, || async {
        calls.load(Ordering::SeqCst) >= 1
    })
    .await;

    freeze.send_replace(true);
    // Longer than one poll interval, so a round is waiting for the database when the signal comes.
    tokio::time::sleep(Duration::from_millis(1_500)).await;
    worker.terminate();

    let status = worker
        .ended_within(GRACE)
        .await
        .expect("the worker must end within the grace period");
    assert!(status.success(), "a clean stop, got {status:?}");
}
