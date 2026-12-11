//! Shared integration-test harness: an ephemeral Postgres 18 and a fresh database per test.
//!
//! The estate's test-DB standard:
//! - `TEST_DATABASE_URL` (a superuser URL) short-circuits; otherwise one throwaway `postgres:19`
//!   container per test binary on an OS-assigned host port.
//! - Every test gets a FRESH database on that server.
//! - A container that cannot start FAILS the test; it never skips.
//!
//! The pattern is the one `apps/server/tests/common` established; the inference-router tests need
//! none of that harness's roles or RLS plumbing.

#![allow(dead_code)]

use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use sqlx::{AssertSqlSafe, PgPool};
use tokio::sync::OnceCell;

const IMAGE: &str = "postgres:19";

/// Disambiguates databases created in the same clock tick.
///
/// `pid + SystemTime::as_nanos()` is not unique on its own: the kernel's clock has a coarse
/// underlying tick, so two tests starting together in one process (cargo runs them on parallel
/// threads) can read the SAME nanosecond and both issue `CREATE DATABASE <same name>`. Measured
/// 2026-11-13: `baseline_refuses_a_different_alembic_head` panicked with
/// `duplicate key value violates unique constraint "pg_database_datname_index"`.
static NEXT_DB: AtomicU64 = AtomicU64::new(0);

struct Server {
    base: String,
}

static SERVER: OnceCell<Server> = OnceCell::const_new();

/// One database per test, dropped with the container at process exit.
pub struct TestDb {
    pub pool: PgPool,
    pub url: String,
    pub name: String,
    /// The shared server's admin URL, so `Drop` can remove the database it created.
    pub server_base: String,
    /// Armed at `CREATE DATABASE`, dropped with the handle (see [`DbGuard`]).
    guard: DbGuard,
}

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

async fn start_container() -> String {
    let image = image();
    let name = format!(
        "lic-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    );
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
    spawn_watcher(&id);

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

/// Remove the container when the test process exits.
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

fn with_database(base: &str, name: &str) -> String {
    let (head, _) = base.rsplit_once('/').expect("a database path");
    format!("{head}/{name}")
}

/// A fresh, empty database on the shared test server.
pub async fn fresh() -> TestDb {
    let server = server().await;
    let admin = PgPool::connect(&server.base)
        .await
        .expect("connect to the shared test postgres server");
    let name = format!(
        "lic_t_{}_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos(),
        NEXT_DB.fetch_add(1, Ordering::Relaxed)
    );
    sqlx::query(AssertSqlSafe(format!("CREATE DATABASE \"{name}\"")))
        .execute(&admin)
        .await
        .expect("create test database");
    // Arm the guard the instant the database exists — before any step below that can panic.
    let guard = DbGuard::new(&server.base, &name);
    admin.close().await;

    let mut url = with_database(&server.base, &name);
    // No parallel workers: the container's /dev/shm is small and migrations build indexes.
    let separator = if url.contains('?') { '&' } else { '?' };
    url.push(separator);
    url.push_str(
        "options=-c%20max_parallel_workers_per_gather%3D0%20-c%20max_parallel_maintenance_workers%3D0%20-c%20max_parallel_workers%3D0",
    );
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&url)
        .await
        .expect("connect the test database");
    TestDb {
        pool,
        url,
        name,
        server_base: server.base.clone(),
        guard,
    }
}

/// Drop the database this test created — the same defect as `apps/server/tests/common/mod.rs`:
/// with `TEST_DATABASE_URL` set every binary shares one server, and before this nothing dropped
/// what it created, so the gate's Postgres filled up mid-run.
struct DbGuard {
    server_base: String,
    name: String,
}

impl DbGuard {
    fn new(server_base: &str, name: &str) -> DbGuard {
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
