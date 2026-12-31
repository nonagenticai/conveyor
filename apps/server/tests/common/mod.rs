//! Shared integration-test harness: an ephemeral Postgres 19 and per-test databases.
//!
//! CONTRACT §10 / the estate's test-DB standard:
//! - `TEST_DATABASE_URL` (a SUPERUSER URL) short-circuits; otherwise one throwaway
//!   `postgres:19` container per test binary on an OS-assigned host port.
//! - Every test gets a FRESH database on that server.
//! - A container that cannot start FAILS the test; it never skips.
//! - The compose database is never used, and `DATABASE_URL` is deliberately not consulted.
//!
//! Statics are never dropped, so the container is removed by a detached watcher: it polls
//! `kill -0 <test pid>` and runs `docker rm -f -v <id>` when the test process exits. That is
//! the `strata_rag` atexit hook without `unsafe` (this workspace forbids unsafe code).

#![allow(dead_code)]

use std::process::{Child, Command, Stdio};
use std::time::Duration;

use chrono::{DateTime, Utc};
use sqlx::postgres::PgPoolOptions;
use sqlx::{AssertSqlSafe, PgPool};
use tokio::sync::OnceCell;
use uuid::Uuid;

/// The image a test container runs.
const IMAGE: &str = "postgres:19";

/// `scripts/db-roles.sql`, read from the workspace. It is embedded in the TEST binary only:
/// the dev passwords must not be linked into the service image, so `conveyor-store` does not
/// carry this constant.
const ROLES_SQL: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../scripts/db-roles.sql"
));

/// The runtime role's password, from `scripts/db-roles.sql` (local development only).
pub const RUNTIME_PASSWORD: &str = "conveyor_runtime_dev";

/// The schema owner's password, from `scripts/db-roles.sql`.
pub const OWNER_PASSWORD: &str = "conveyor_migrate_dev";

/// The admin URL of the shared server (database `postgres`).
struct Server {
    base: String,
}

static SERVER: OnceCell<Server> = OnceCell::const_new();

/// One database setup at a time per PROCESS. The cross-database races are handled inside
/// `scripts/db-roles.sql`: the `pg_authid` role rows and the built-in `ts_match_vq` `pg_proc`
/// row are shared by every database, and PostgreSQL advisory locks are DATABASE-LOCAL (a lock
/// held in `postgres` does not conflict with the same key in another database), so that file
/// retries the loser of an `XX000 tuple concurrently updated` instead. This mutex only
/// serialises the tasks inside one process — cargo's in-binary thread pool — and is not, and
/// never was, a cross-process guard; under nextest every test is its own process.
static DB_SETUP: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Serialises every integration test that mutates or reads
/// `CONVEYOR_EXTERNAL_STRATA_RAG_URL` (process-wide). `memory_consolidate.rs` and
/// `upstream_tokens.rs` compile into the same test binary (`all.rs`), so a per-module lock would
/// let one module's env write race the other's resolve.
pub static STRATA_ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn server() -> &'static Server {
    SERVER
        .get_or_init(|| async {
            if let Ok(url) = std::env::var("TEST_DATABASE_URL")
                && !url.trim().is_empty()
            {
                return Server { base: url };
            }
            Server {
                base: start_container().await,
            }
        })
        .await
}

fn image() -> String {
    match std::env::var("TEST_PG_REGISTRY") {
        Ok(registry) if !registry.trim().is_empty() => {
            format!("{}/postgres:19", registry.trim_end_matches('/'))
        }
        _ => IMAGE.to_owned(),
    }
}

/// Start one throwaway Postgres 19 and return its admin URL.
async fn start_container() -> String {
    let image = image();
    let name = format!("conveyor-test-{}", uuid::Uuid::now_v7().simple());
    // Phase markers on stderr. libtest prints a failing test's captured output, so when
    // this path blocks the last marker names the step. The Docker path is CI-only
    // (`TEST_DATABASE_URL` bypasses it on the build host), which makes a CI-only hang
    // otherwise unreproducible and unbounded.
    eprintln!("harness: docker run {image}");
    let output = Command::new("docker")
        .args([
            "run",
            "-d",
            "--rm",
            "--name",
            &name,
            "--tmpfs",
            "/var/lib/postgresql",
            "-e",
            "POSTGRES_PASSWORD=postgres",
            "-p",
            "127.0.0.1::5432",
            &image,
            "-c",
            "fsync=off",
        ])
        .output()
        .expect("no TEST_DATABASE_URL and `docker` cannot run: integration tests fail closed");
    assert!(
        output.status.success(),
        "docker run {image} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let id = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    eprintln!("harness: container up, id={id}");
    // Watch from the moment the container exists, so a later panic still cleans up.
    spawn_watcher(&id);

    eprintln!("harness: resolving the published port");
    let port_output = Command::new("docker")
        .args(["port", &id, "5432/tcp"])
        .output()
        .expect("docker port");
    let mapping = String::from_utf8_lossy(&port_output.stdout).into_owned();
    let port = mapping
        .lines()
        .next()
        .and_then(|line| line.rsplit(':').next())
        .map(str::trim)
        .filter(|port| !port.is_empty())
        .unwrap_or_else(|| {
            remove(&name);
            panic!("no published port for {id}: {mapping:?}")
        })
        .to_owned();

    let base = format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres");
    eprintln!("harness: waiting for postgres on 127.0.0.1:{port} (90s budget)");
    let deadline = std::time::Instant::now() + Duration::from_secs(90);
    loop {
        match PgPool::connect(&base).await {
            Ok(pool) => {
                pool.close().await;
                return base;
            }
            Err(error) if std::time::Instant::now() > deadline => {
                remove(&name);
                panic!("postgres never became ready on port {port}: {error}");
            }
            Err(_) => tokio::time::sleep(Duration::from_millis(300)).await,
        }
    }
}

fn remove(container: &str) {
    let _ = Command::new("docker")
        .args(["rm", "-f", "-v", container])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Remove the container when the test process exits. The id is docker-generated hex and the
/// pid is numeric, so the shell script has no interpolated user input.
fn spawn_watcher(container: &str) {
    let pid = std::process::id();
    let script = format!(
        "i=0; while kill -0 {pid} 2>/dev/null && [ $i -lt 21600 ]; do sleep 1; i=$((i+1)); done; \
         docker rm -f -v {container} >/dev/null 2>&1"
    );
    let _ = Command::new("sh")
        .arg("-c")
        .arg(script)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

/// Replace the userinfo and database of an admin URL.
fn with_credentials(base: &str, user: &str, password: &str, database: &str) -> String {
    let after_scheme = base.split_once("://").map(|(_, rest)| rest).unwrap_or(base);
    let host_part = after_scheme
        .split_once('@')
        .map(|(_, host)| host)
        .unwrap_or(after_scheme);
    let host = host_part.split('/').next().unwrap_or(host_part);
    // ⛔ No parallel workers on test connections. Under nextest every test is its own
    // process, and PostgreSQL allocates DSM segments from the container's /dev/shm for
    // parallel query AND for parallel index builds (migrations do CREATE INDEX). Docker's
    // default shm is 64 MB; a few concurrent processes exhaust it and the server returns
    // `53100 could not resize shared memory segment ... No space left on device`
    // (measured 2026-11-11, run 42995623647, at 1049/1229 tests). The archetype now also
    // gives the container 1 GiB of shm; this is the belt to that braces, and these are
    // correctness tests — none needs a parallel plan.
    format!(
        "postgres://{user}:{password}@{host}/{database}?options=-c%20max_parallel_workers_per_gather%3D0%20-c%20max_parallel_maintenance_workers%3D0%20-c%20max_parallel_workers%3D0"
    )
}

/// A fresh migrated database with one pool per role.
pub struct TestDb {
    /// Superuser on the test database. The POSITIVE CONTROL: it bypasses RLS even with FORCE.
    pub super_pool: PgPool,
    /// `conveyor_migrate`: owns the schema, still subject to FORCE RLS.
    pub owner: PgPool,
    /// The schema owner's URL (a migration control session opens its own connection).
    pub owner_url: String,
    /// `conveyor_runtime`: NOSUPERUSER NOBYPASSRLS, the role every request runs as.
    pub runtime: PgPool,
    /// The runtime role's URL (an `AppState` uses it).
    pub runtime_url: String,
    /// The test database's name.
    pub name: String,
    /// The shared server's admin URL, so `Drop` can remove the database it created.
    pub server_base: String,
    /// Armed at `CREATE DATABASE`, dropped with the handle (see [`DbGuard`]).
    guard: DbGuard,
}

impl TestDb {
    /// Create a database, bootstrap the roles exactly as a developer does, and migrate.
    pub async fn fresh() -> TestDb {
        Self::fresh_with(None).await
    }

    /// As [`TestDb::fresh`], but apply only the embedded migrations with a version at or
    /// below `version` — the schema the prior release left, for a migration's backfill test.
    pub async fn fresh_at(version: i64) -> TestDb {
        Self::fresh_with(Some(version)).await
    }

    async fn fresh_with(target: Option<i64>) -> TestDb {
        let _setup = DB_SETUP.lock().await;
        let server = server().await;
        let admin = PgPool::connect(&server.base)
            .await
            .expect("connect to the shared test postgres server");
        let mut name = format!(
            "conveyor_t_{}_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos(),
            uuid::Uuid::now_v7().simple()
        );
        // PostgreSQL truncates an identifier to 63 bytes (NAMEDATALEN - 1) without an error. With
        // a five-digit pid this generator exceeds that, so CREATE DATABASE silently created the
        // shortened name while the handle kept the full string: a catalog probe for the full name
        // reported "absent" and db-guard.2 failed at apps/server/tests/db_guard.rs. Fit the name
        // here so CREATE, the guard's DROP and the probe all name the same database.
        name.truncate(63);
        sqlx::query(AssertSqlSafe(format!("CREATE DATABASE \"{name}\"")))
            .execute(&admin)
            .await
            .expect("create test database");
        // Arm the guard the instant the database exists — before any step below that can panic.
        let guard = DbGuard::new(&server.base, &name);
        admin.close().await;

        let super_url = with_credentials(&server.base, "postgres", "postgres", &name);
        let super_pool = PgPool::connect(&super_url)
            .await
            .expect("connect the test database as superuser");

        // The roles are created by a superuser, never by a migration (S2-D2).
        sqlx::raw_sql(ROLES_SQL)
            .execute(&super_pool)
            .await
            .expect("scripts/db-roles.sql as superuser");

        let owner_url = with_credentials(&server.base, "conveyor_migrate", OWNER_PASSWORD, &name);
        let owner = PgPool::connect(&owner_url)
            .await
            .expect("connect as conveyor_migrate");
        match target {
            Some(version) => {
                conveyor_store::assert_runtime_role(&owner, conveyor_store::RUNTIME_ROLE)
                    .await
                    .expect("assert the runtime role before a partial migration");
                conveyor_store::MIGRATOR
                    .run_to(version, &owner)
                    .await
                    .expect("migrate through the target version");
                conveyor_store::apply_runtime_grants(&owner)
                    .await
                    .expect("re-apply the runtime grants");
            }
            None => {
                conveyor_store::migrate(&owner)
                    .await
                    .expect("migrate as the schema owner");
            }
        }

        let runtime_url =
            with_credentials(&server.base, "conveyor_runtime", RUNTIME_PASSWORD, &name);
        let runtime = PgPool::connect(&runtime_url)
            .await
            .expect("connect as conveyor_runtime");

        TestDb {
            super_pool,
            owner,
            owner_url,
            runtime,
            runtime_url,
            name,
            server_base: server.base.clone(),
            guard,
        }
    }
}

/// A database created on the shared server, dropped on drop.
///
/// Armed the instant `CREATE DATABASE` succeeds — not when the rest of setup finishes — so a setup
/// panic (a failed migration `expect`, say) unwinds through this guard and still removes it.
///
/// The harness's original assumption was one throwaway container per test binary, which dies with
/// its databases. Under `TEST_DATABASE_URL` — which `scripts/ci/gate.sh` sets — every binary shares
/// one server instead, so the databases accumulated: measured 2026-11-15, `-p conveyor-api` alone
/// left **137 databases / 2.1 GB**, and the full suite overran the gate's Postgres.
///
/// `WITH (FORCE)` (PostgreSQL 13+) terminates the pools' backends, still open here. The thread is
/// joined — a detached drop would race the process exiting, which is the leak this exists to stop.
/// A failed drop is reported on stderr and never panics: this runs during unwinding too.
///
/// `pub` so the `db_guard` integration test can arm it directly.
pub struct DbGuard {
    server_base: String,
    name: String,
}

impl DbGuard {
    /// Arm a guard for `name` on the server at `server_base`.
    pub fn new(server_base: &str, name: &str) -> DbGuard {
        DbGuard {
            server_base: server_base.to_owned(),
            name: name.to_owned(),
        }
    }
}

impl Drop for DbGuard {
    fn drop(&mut self) {
        let base = self.server_base.clone();
        let name = self.name.clone();
        let _ = std::thread::spawn(move || {
            let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                eprintln!("test-db guard: no runtime to drop database {name}");
                return;
            };
            rt.block_on(async move {
                match PgPool::connect(&base).await {
                    Ok(admin) => {
                        if let Err(error) = sqlx::query(AssertSqlSafe(format!(
                            "DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"
                        )))
                        .execute(&admin)
                        .await
                        {
                            eprintln!("test-db guard: DROP DATABASE {name} failed: {error}");
                        }
                        admin.close().await;
                    }
                    Err(error) => {
                        eprintln!("test-db guard: could not connect to drop {name}: {error}");
                    }
                }
            });
        })
        .join();
    }
}

/// Register a tenant's canonical service destination row pointing at a loopback test stub.
///
/// The v2 registry's CHECK requires an `https` destination while the stubs speak plain HTTP on
/// loopback, so the disposable test database drops the shape constraint for fixture rows only.
/// The model gateway's destination guard is armed for this process with the test-only hatch; the
/// refusal itself is proved by the actions crate's own unit and integration tests.
pub async fn register_service_endpoint(
    db: &TestDb,
    tenant_id: Uuid,
    service: &str,
    destination: &str,
) {
    conveyor_store::allow_loopback_for_tests();
    sqlx::query(
        "ALTER TABLE tenant_service_endpoint
         DROP CONSTRAINT IF EXISTS tenant_service_endpoint_url_shape",
    )
    .execute(&db.super_pool)
    .await
    .expect("drop the https-only shape for a loopback stub row");
    // conveyor#3533 P4 makes `api_format` required for model services; fixture rows used to
    // leave it NULL and relied on the removed `inference_router` fallback. Stamp the format the
    // fallback used so these fixtures stay valid registrations with the same coverage.
    let api_format = match service {
        "llm_small" | "llm_medium" | "llm_large" => Some("inference_router"),
        "decision_model" => Some("systemone_jev"),
        _ => None,
    };
    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url, api_format)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (tenant_id, service) DO UPDATE
            SET destination_url = excluded.destination_url,
                api_format = COALESCE(tenant_service_endpoint.api_format, excluded.api_format),
                updated_at = now()",
    )
    .bind(tenant_id)
    .bind(service)
    .bind(destination)
    .bind(api_format)
    .execute(&db.super_pool)
    .await
    .expect("register the tenant service endpoint");
}

/// A child `conveyor worker` that is killed on drop, so a failed assertion cannot leave a
/// poller running against the test database.
pub struct WorkerChild {
    child: Child,
}

impl WorkerChild {
    /// Spawn `binary` (the caller's `env!("CARGO_BIN_EXE_conveyor")`, which only the integration
    /// test target defines) against `db` with a short job lease, and wait until the child has
    /// ticked once ([`wait_worker_ready`]).
    pub async fn spawn(binary: impl AsRef<std::ffi::OsStr>, db: &TestDb) -> Self {
        Self::spawn_with_env(binary, db, &[]).await
    }

    /// As [`WorkerChild::spawn`], plus extra environment for the child (a model stub's URL, a
    /// feature flag) — the caller owns those values' lifetime.
    pub async fn spawn_with_env(
        binary: impl AsRef<std::ffi::OsStr>,
        db: &TestDb,
        extra: &[(&str, &str)],
    ) -> Self {
        let mark = worker_heartbeat_mark(&db.super_pool).await;
        let mut command = Command::new(binary);
        command
            .arg("worker")
            .env("APP_ENV", "test")
            .env("DATABASE_URL", &db.runtime_url)
            .env("DATABASE_LISTEN_URL", &db.runtime_url)
            .env("DATABASE_MIGRATE_URL", &db.runtime_url)
            .env("APP_KEY", "conveyor")
            .env("JOB_LEASE_SECS", "2")
            .env("RUST_LOG", "info")
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        for (key, value) in extra {
            command.env(key, value);
        }
        let child = command.spawn().expect("spawn the conveyor worker binary");
        wait_worker_ready(&db.super_pool, mark).await;
        Self { child }
    }

    /// Send SIGTERM, as Kubernetes does when it stops a pod.
    pub fn terminate(&self) {
        let status = Command::new("kill")
            .args(["-TERM", &self.child.id().to_string()])
            .status()
            .expect("run kill");
        assert!(status.success(), "the worker could not be signalled");
    }

    /// The exit status, or `None` when the worker is still running after `limit`.
    pub async fn ended_within(&mut self, limit: Duration) -> Option<std::process::ExitStatus> {
        let deadline = std::time::Instant::now() + limit;
        loop {
            if let Some(status) = self.child.try_wait().expect("read the worker's state") {
                return Some(status);
            }
            if std::time::Instant::now() > deadline {
                return None;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
}

impl Drop for WorkerChild {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// How long a spawned `conveyor worker` child may take to reach its first poll tick.
///
/// The child builds the whole action registry (`assert_registry_consistent`), connects and
/// ticks once; on a loaded remote gate host that can outlast a test's functional timeout
/// (measured 2026-12-27: four gate runs failed on `conveyor-server::integration` timing tests
/// that started a 10–15 s wait at process spawn), so the functional wait starts after this
/// readiness wait rather than at spawn.
pub const WORKER_READY_TIMEOUT: Duration = Duration::from_secs(60);

/// The worker's liveness heartbeat as of now (`None` before any worker has ticked).
///
/// The poll loop upserts the `worker_heartbeat` row at the top of every tick, before any work
/// (`crates/store/src/worker_heartbeat.rs`), so a heartbeat newer than this mark proves a
/// worker spawned after the mark is up and polling. Read it BEFORE spawning the child and hand
/// it to [`wait_worker_ready`].
pub async fn worker_heartbeat_mark(pool: &PgPool) -> Option<DateTime<Utc>> {
    sqlx::query_scalar("SELECT max(last_seen_at) FROM worker_heartbeat")
        .fetch_one(pool)
        .await
        .expect("read the worker heartbeat mark")
}

/// Wait, bounded by `timeout`, until a worker child has ticked at least once after `mark`.
///
/// Returns the failure message instead of panicking so a test can assert it; the panicking
/// form is [`wait_worker_ready`].
pub async fn wait_worker_ready_within(
    pool: &PgPool,
    mark: Option<DateTime<Utc>>,
    timeout: Duration,
) -> Result<(), String> {
    let deadline = std::time::Instant::now() + timeout;
    loop {
        let now: Option<DateTime<Utc>> =
            sqlx::query_scalar("SELECT max(last_seen_at) FROM worker_heartbeat")
                .fetch_one(pool)
                .await
                .map_err(|error| format!("read the worker heartbeat: {error}"))?;
        let advanced = match (mark, now) {
            (None, Some(_)) => true,
            (Some(before), Some(after)) => after > before,
            _ => false,
        };
        if advanced {
            return Ok(());
        }
        if std::time::Instant::now() > deadline {
            return Err(format!(
                "the worker child recorded no worker heartbeat newer than {mark:?} within \
                 {timeout:?} — the spawned `conveyor worker` did not reach its first poll tick"
            ));
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// As [`wait_worker_ready_within`] with [`WORKER_READY_TIMEOUT`], panicking on timeout.
pub async fn wait_worker_ready(pool: &PgPool, mark: Option<DateTime<Utc>>) {
    if let Err(message) = wait_worker_ready_within(pool, mark, WORKER_READY_TIMEOUT).await {
        panic!("{message}");
    }
}

/// Poll `predicate` until it holds, panicking with `what` when `timeout` runs out.
pub async fn wait_for<F, Fut>(what: &str, timeout: Duration, mut predicate: F)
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

/// Install a `BEFORE <event>` trigger on `table` through the schema-owner pool that raises
/// `message` for every row matching `when` (a SQL predicate over `NEW`).
///
/// The identifiers are test constants, never dynamic input; the message's single quotes are
/// escaped. Returns the trigger function's name for [`drop_raising_trigger`].
pub async fn install_raising_trigger(
    owner: &PgPool,
    name: &str,
    table: &str,
    event: &str,
    when: Option<&str>,
    message: &str,
) -> String {
    let function = format!("{name}_fn");
    let escaped = message.replace('\'', "''");
    let create_function = format!(
        "CREATE OR REPLACE FUNCTION {function}() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             RAISE EXCEPTION '{escaped}';
         END $$"
    );
    sqlx::query(AssertSqlSafe(create_function))
        .execute(owner)
        .await
        .expect("create the fault-injection trigger function");
    let when_clause = when
        .map(|condition| format!("WHEN ({condition})"))
        .unwrap_or_default();
    let create_trigger = format!(
        "CREATE TRIGGER {name} BEFORE {event} ON {table} FOR EACH ROW {when_clause} \
         EXECUTE FUNCTION {function}()"
    );
    sqlx::query(AssertSqlSafe(create_trigger))
        .execute(owner)
        .await
        .expect("create the fault-injection trigger");
    function
}

/// Remove a trigger installed by [`install_raising_trigger`].
pub async fn drop_raising_trigger(owner: &PgPool, name: &str, table: &str, function: &str) {
    sqlx::query(AssertSqlSafe(format!(
        "DROP TRIGGER IF EXISTS {name} ON {table}"
    )))
    .execute(owner)
    .await
    .expect("drop the fault-injection trigger");
    sqlx::query(AssertSqlSafe(format!(
        "DROP FUNCTION IF EXISTS {function}()"
    )))
    .execute(owner)
    .await
    .expect("drop the fault-injection function");
}

/// A small pool that never connects: for routes that must not touch a database.
pub fn lazy_pool() -> PgPool {
    PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy("postgres://unused:unused@127.0.0.1:1/unused")
        .expect("lazy pool")
}

pub mod coach_fixture;
pub mod process_fixture;
