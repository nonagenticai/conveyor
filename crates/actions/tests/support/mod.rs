#![allow(dead_code)]
//! Shared integration-test harness: an ephemeral Postgres 19, a real HTTP server and a real
//! external stub.
//!
//! CONTRACT §10: tests start their **own** `postgres:19` container on an OS-assigned port
//! and remove it at teardown; the compose database is never used, and a container that
//! cannot start FAILS the test. `TEST_DATABASE_URL` (a SUPERUSER URL) short-circuits the
//! container.
//!
//! Every test gets a fresh database CLONED (`CREATE DATABASE ... TEMPLATE`) from one shared,
//! already-migrated template database `conveyor_test_template`, instead of re-running the
//! embedded migrations per test: the template carries the estate's two roles
//! (`conveyor_migrate` owning the schema, `conveyor_runtime` NOSUPERUSER NOBYPASSRLS), the
//! per-database grants and extension (`scripts/db-roles.sql`) and every embedded migration.
//! Under nextest each test is its own process, so template creation is serialised across
//! processes by a session advisory lock on the shared admin database; the template is built
//! in a uniquely named temporary database and renamed to `conveyor_test_template` only once
//! its migrations finish, so a crashed creator never leaves a half-migrated database under the
//! template name. Every test still gets the dev principals `dev-a`/`alice` and `dev-b`/`bob`
//! **with active app_licence rows** — because the invocation route is licence-gated (S04
//! decision 9).

pub mod close;
pub mod kata;
pub mod lesson;
pub mod proof;
pub mod redis;
pub mod work_package;

use std::net::SocketAddr;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::Router;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use conveyor_api::{AppState, Config};
use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgPool};
use tokio::sync::OnceCell;
use uuid::Uuid;

const IMAGE: &str = "postgres:19";

const ROLES_SQL: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../scripts/db-roles.sql"
));

pub const RUNTIME_PASSWORD: &str = "conveyor_runtime_dev";
pub const OWNER_PASSWORD: &str = "conveyor_migrate_dev";

struct Server {
    base: String,
}

static SERVER: OnceCell<Server> = OnceCell::const_new();
static DB_SETUP: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

// @verify=TDB.1 shared migrated template database built once per Postgres server under an advisory lock; each test database is cloned from it
/// The shared, already-migrated template database every per-test database is cloned from.
const TEMPLATE_DB: &str = "conveyor_test_template";
/// Cross-process advisory-lock keys (classid, objid) that serialise template creation on the
/// shared admin database; advisory locks are database-local, so this lives in Postgres, not in
/// a process-local mutex (under nextest every test is its own process).
const TEMPLATE_LOCK: (i32, i32) = (76011, 1);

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
    let name = format!("conveyor-actions-test-{}", Uuid::now_v7().simple());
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
pub struct Pg {
    pub super_pool: PgPool,
    pub owner: PgPool,
    pub runtime: PgPool,
    pub runtime_url: String,
    pub owner_url: String,
    pub name: String,
    /// The shared server's admin URL, so `Drop` can remove the database it created.
    pub server_base: String,
    /// Armed at `CREATE DATABASE`, dropped with the handle (see [`DbGuard`]).
    guard: DbGuard,
}

impl Pg {
    pub async fn fresh() -> Pg {
        let _setup = DB_SETUP.lock().await;
        init_s09_env();
        let server = server().await;
        let admin = PgPool::connect(&server.base)
            .await
            .expect("connect to the shared test postgres server");
        let mut conn = admin.acquire().await.expect("acquire admin connection");
        sqlx::query("SELECT pg_advisory_lock($1::int, $2::int)")
            .bind(TEMPLATE_LOCK.0)
            .bind(TEMPLATE_LOCK.1)
            .execute(&mut *conn)
            .await
            .expect("take the template advisory lock");
        let template_exists: Option<i32> =
            sqlx::query_scalar("SELECT 1 FROM pg_database WHERE datname = $1")
                .bind(TEMPLATE_DB)
                .fetch_optional(&mut *conn)
                .await
                .expect("check the template database");
        if template_exists.is_none() {
            // Build in a uniquely named temporary database and rename to the template name
            // only after every migration finishes, so a crashed creator can never leave a
            // half-migrated database under the template name.
            let temp = format!("conveyor_tpl_{}", Uuid::now_v7().simple());
            sqlx::query(AssertSqlSafe(format!("CREATE DATABASE \"{temp}\"")))
                .execute(&mut *conn)
                .await
                .expect("create the template database");
            let tpl_super_url = with_credentials(&server.base, "postgres", "postgres", &temp);
            let tpl_super = PgPool::connect(&tpl_super_url)
                .await
                .expect("connect the template database as superuser");
            sqlx::raw_sql(ROLES_SQL)
                .execute(&tpl_super)
                .await
                .expect("scripts/db-roles.sql as superuser (template)");
            tpl_super.close().await;
            let tpl_owner_url =
                with_credentials(&server.base, "conveyor_migrate", OWNER_PASSWORD, &temp);
            let tpl_owner = PgPool::connect(&tpl_owner_url)
                .await
                .expect("connect the template database as conveyor_migrate");
            conveyor_store::migrate(&tpl_owner)
                .await
                .unwrap_or_else(|error| {
                    panic!("migrate the template as the schema owner ({temp}): {error:?}")
                });
            tpl_owner.close().await;
            sqlx::query(AssertSqlSafe(format!(
                "ALTER DATABASE \"{temp}\" RENAME TO \"{TEMPLATE_DB}\""
            )))
            .execute(&mut *conn)
            .await
            .expect("rename the template database");
        }
        sqlx::query("SELECT pg_advisory_unlock($1::int, $2::int)")
            .bind(TEMPLATE_LOCK.0)
            .bind(TEMPLATE_LOCK.1)
            .execute(&mut *conn)
            .await
            .expect("release the template advisory lock");
        drop(conn);

        let name = format!(
            "conveyor_a_{}_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos(),
            Uuid::now_v7().simple()
        );
        sqlx::query(AssertSqlSafe(format!(
            "CREATE DATABASE \"{name}\" TEMPLATE \"{TEMPLATE_DB}\""
        )))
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

        let owner_url = with_credentials(&server.base, "conveyor_migrate", OWNER_PASSWORD, &name);
        let owner = PgPool::connect(&owner_url)
            .await
            .expect("connect as conveyor_migrate");

        let runtime_url =
            with_credentials(&server.base, "conveyor_runtime", RUNTIME_PASSWORD, &name);
        let runtime = PgPool::connect(&runtime_url)
            .await
            .expect("connect as conveyor_runtime");

        Pg {
            super_pool,
            owner,
            runtime,
            runtime_url,
            owner_url,
            name,
            server_base: server.base.clone(),
            guard,
        }
    }
}

/// A database created on the shared server, dropped on drop.
///
/// Armed the instant `CREATE DATABASE` succeeds — not when the rest of setup finishes — so a panic
/// between the two (a failed `migrate` `expect`, say) unwinds through this guard and still removes
/// the database. The shared-server measurement that made this necessary: with `TEST_DATABASE_URL`
/// set (which `scripts/ci/gate.sh` does) every binary shares one server and nothing dropped its
/// databases, so the gate's Postgres filled up mid-run.
///
/// A failed drop is reported on stderr and is never a panic: this runs during unwinding too. The
/// thread is joined — a detached drop would race the process exiting, which is the leak this exists
/// to stop.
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
                        // `WITH (FORCE)` (PostgreSQL 13+) terminates the pools' backends, which
                        // are still open here: this guard drops before the fields it borrows.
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

/// A seeded dev principal.
pub struct Seeded {
    pub tenant: TenantId,
    pub tenant_id: Uuid,
    pub user_id: Uuid,
}

/// The four §8.3 evidence classes as real programme rows, for a tranche review in a test.
///
/// The review's evidence is citation, not prose: the store resolves every cited id. This
/// creates an approved management baseline, a benefit profile, a risk row (with its own fixture
/// project) and a live delivery contract for that project, and returns them as the review's
/// evidence — the four classes the process artefact names.
pub async fn tranche_review_evidence(pg: &Pg, seeded: &Seeded, tranche: Uuid) -> serde_json::Value {
    let programme: Uuid = sqlx::query_scalar(
        "SELECT programme_id FROM programme_tranche WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the tranche's programme");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id, meta)
         VALUES ($1, $2, 'Review evidence', $3, '{}'::jsonb) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("EVID-{}", Uuid::now_v7().simple()))
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the evidence project");
    let baseline: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_baseline
             (tenant_id, programme_id, kind, snapshot, taken_by, approved_by)
         VALUES ($1, $2, 'management', '{}'::jsonb, $3, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the approved baseline");
    let benefit: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference, description, status)
         VALUES ($1, $2, $3, 'Review evidence', 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .bind(format!("B-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the benefit profile");
    let risk: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item (tenant_id, project_id, kind, title, status)
         VALUES ($1, $2, 'risk', 'Review evidence risk', 'open') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the risk row");
    // Blueprint alignment cites the project's live delivery contract (the §8.3 fourth class).
    let contract: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_contract
             (tenant_id, project_id, kind, phase_code, title, status)
         VALUES ($1, $2, 'delivery_contract', 'g', 'Review evidence contract', 'live')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the delivery contract");
    finish_tranche(pg, seeded, tranche).await;
    json!({
        "baselines": [baseline],
        "benefit_status": [benefit],
        "risk_register": [risk],
        "blueprint_alignment": [contract],
    })
}

/// The commit the fixtures' tranche reviews are judged at.
pub const SNAPSHOT_SHA: &str = "0123456789abcdef0123456789abcdef01234567";

/// Give a tranche what its exit needs in the record (conveyor#4597): a member project that is
/// closed on a decided closure gate, and [`SNAPSHOT_SHA`] merged into the default branch.
///
/// A tranche that already has a member keeps its own members as they are.
pub async fn finish_tranche(pg: &Pg, seeded: &Seeded, tranche: Uuid) {
    let programme: Uuid = sqlx::query_scalar(
        "SELECT programme_id FROM programme_tranche WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the tranche's programme");
    let members: Vec<Uuid> = sqlx::query_scalar(
        "SELECT p.id FROM project p
           JOIN programme_tranche t ON t.tenant_id = p.tenant_id AND t.programme_id = p.programme_id
          WHERE t.tenant_id = $1 AND t.id = $2
            AND (p.tranche_id = t.id
                 OR (p.tranche_id IS NULL AND p.meta->>'tranche' = t.number::text))
          ORDER BY p.id",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the member projects");
    let member = match members.first() {
        Some(member) => *member,
        None => closed_member(pg, seeded, programme, tranche).await,
    };
    // Dated after everything a test writes, so its closures are on record at the commit.
    merge_commit(
        pg,
        seeded,
        member,
        SNAPSHOT_SHA,
        "main",
        "2100-01-01T00:00:00Z",
    )
    .await;
}

/// A member project of `tranche` that is closed on a decided closure gate.
pub async fn closed_member(pg: &Pg, seeded: &Seeded, programme: Uuid, tranche: Uuid) -> Uuid {
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status, programme_id, tranche_id)
         VALUES ($1, $2, 'Finished member', 'closed', $3, $4) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("DONE-{}", Uuid::now_v7().simple()))
    .bind(programme)
    .bind(tranche)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the closed member project");
    close::approve_closure_gate(pg, seeded, &project.to_string()).await;
    project
}

/// Record that `sha` was merged into `base` of the fixture repository, linked to `project`.
///
/// The same merge may be recorded again, for another project; a second one of that commit with
/// another base or time panics.
pub async fn merge_commit(
    pg: &Pg,
    seeded: &Seeded,
    project: Uuid,
    sha: &str,
    base: &str,
    merged_at: &str,
) {
    let repository: Uuid = sqlx::query_scalar(
        "INSERT INTO repository (tenant_id, url)
         VALUES ($1, 'https://github.invalid/conveyor/exit')
         ON CONFLICT (tenant_id, url) DO UPDATE SET updated_at = now()
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the repository");
    sqlx::query(
        "INSERT INTO project_repository (tenant_id, project_id, repository_id)
         VALUES ($1, $2, $3) ON CONFLICT (project_id, repository_id) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(repository)
    .execute(&pg.super_pool)
    .await
    .expect("link the repository");
    sqlx::query(
        "INSERT INTO github_merge_fact
             (tenant_id, repository_id, pull_number, merge_sha, head_sha, base_ref, merged_at)
         SELECT $1, $2, 1 + count(*), $3, $3, $4, $5::text::timestamptz
           FROM github_merge_fact WHERE tenant_id = $1 AND repository_id = $2
         ON CONFLICT (tenant_id, repository_id, merge_sha) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .bind(repository)
    .bind(sha)
    .bind(base)
    .bind(merged_at)
    .execute(&pg.super_pool)
    .await
    .expect("insert the merge fact");
    let as_asked: bool = sqlx::query_scalar(
        "SELECT base_ref = $4 AND merged_at = $5::text::timestamptz FROM github_merge_fact
          WHERE tenant_id = $1 AND repository_id = $2 AND merge_sha = $3",
    )
    .bind(seeded.tenant_id)
    .bind(repository)
    .bind(sha)
    .bind(base)
    .bind(merged_at)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the merge fact");
    assert!(
        as_asked,
        "{sha} is already recorded with another base or time than {base} at {merged_at}"
    );
}

/// Seed `dev-a`/`alice` (and optionally another tenant) exactly as `migrate --dev-seed`
/// does, including the active entitlement the licence gate requires.
/// The second human every fixture can rely on: a distinct reviewer in the same tenant, so a gate
/// that one principal requested can be decided by another (SPEC_V2 §5.4's requester exclusion).
pub const REVIEWER: &str = "dev:reviewer";

/// The second distinct human: the second approver a §6.5 dual-control gate needs.
pub const REVIEWER_TWO: &str = "dev:reviewer2";

pub async fn seed(pg: &Pg, slug: &str, login: &str, name: &str) -> Seeded {
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ($1, $2)
         ON CONFLICT (slug) DO UPDATE SET name = excluded.name
         RETURNING id",
    )
    .bind(slug)
    .bind(name)
    .fetch_one(&pg.owner)
    .await
    .expect("insert tenant");
    let subject = format!("dev:{login}");
    let user_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name) VALUES ($1, $2, $3)
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
    )
    .bind(&subject)
    .bind(format!("{login}@dev.invalid"))
    .bind(name)
    .fetch_one(&pg.owner)
    .await
    .expect("insert user");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(tenant_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await
    .expect("insert membership");
    // The requester/executor exclusion (T1) means a fixture cannot both request and decide a
    // gate. The PRIMARY tenant carries a second admin, `dev:reviewer`, for that role; a second
    // tenant must not, or the principal would hold two memberships and dev auth would demand
    // `X-Active-Tenant`.
    if slug == "dev-a" {
        let reviewer_id: Uuid = sqlx::query_scalar(
            "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ('dev:reviewer', 'reviewer@dev.invalid', 'Reviewer')
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
        )
        .fetch_one(&pg.owner)
        .await
        .expect("insert reviewer");
        sqlx::query(
            "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
        )
        .bind(tenant_id)
        .bind(reviewer_id)
        .execute(&mut *tx)
        .await
        .expect("insert reviewer membership");
        // T7 / v1-w1b-4: an ops destructive gate needs two DISTINCT approvers. The second one
        // is another admin, never a job participant (the rule is human dual control).
        let reviewer_two_id: Uuid = sqlx::query_scalar(
            "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ('dev:reviewer2', 'reviewer2@dev.invalid', 'Reviewer Two')
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
        )
        .fetch_one(&pg.owner)
        .await
        .expect("insert the second reviewer");
        sqlx::query(
            "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
        )
        .bind(tenant_id)
        .bind(reviewer_two_id)
        .execute(&mut *tx)
        .await
        .expect("insert the second reviewer membership");
    }
    sqlx::query(
        "INSERT INTO app_licence (tenant_id, app_key, status, checked_at)
         VALUES ($1, 'conveyor', 'active', now())
         ON CONFLICT (tenant_id, app_key) DO UPDATE
             SET status = 'active', checked_at = now()",
    )
    .bind(tenant_id)
    .execute(&mut *tx)
    .await
    .expect("insert licence");
    tx.commit().await.expect("commit seed");
    // SPEC D27: a resolved executor and the copilot read the tenant's prompt catalogue, so the
    // shared fixture seeds the built-ins exactly as `seed::dev` does.
    conveyor_store::seed::prompts_for_tenant(&pg.owner, tenant_id)
        .await
        .expect("seed the prompt catalogue");
    Seeded {
        tenant,
        tenant_id,
        user_id,
    }
}

/// Seed the `standard` `board_template` catalogue row for one tenant.
///
/// `projects.create` and `development_projects.charter` both build a new project's board and
/// lanes from this row (`409 board-template-missing` without it). `seed::catalogue` seeds it
/// only for the dev tenants; a test that hand-seeds another tenant calls this before charting
/// or creating a project.
pub async fn seed_board_template(pg: &Pg, tenant: TenantId) {
    sqlx::query(
        "INSERT INTO catalogue_entry (tenant_id, kind, code, label, meta, sort)
         VALUES ($1, 'board_template', 'standard', 'Standard board',
                 '{\"lists\": [\"intake\", \"active\", \"waiting\", \"done\", \"archive\"]}'::jsonb, 0)
         ON CONFLICT (tenant_id, kind, code) DO NOTHING",
    )
    .bind(tenant.as_uuid())
    .execute(&pg.super_pool)
    .await
    .expect("seed the standard board template");
}

/// The id of the reviewer principal [`seed`] provisions. A fixture that opens a gate directly
/// uses this as `requested_by` so the deciding user is not the requester (SPEC_V2 §5.4).
pub async fn reviewer_id(pg: &Pg) -> Uuid {
    sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = 'dev:reviewer'")
        .fetch_one(&pg.owner)
        .await
        .expect("the reviewer principal is seeded")
}

/// Open and approve the `benefit_profile` gate for one profile through the real actions:
/// `dev:alice` requests, the distinct `dev:reviewer` approves, and the gate's target is
/// `benefit/<id>`. Returns the approval id.
pub async fn approve_benefit_profile_gate(running: &Running, benefit_id: &str) -> Uuid {
    let (status, body) = running
        .invoke(
            "approvals.request",
            "dev:alice",
            json!({
                "gate": "benefit_profile",
                "kind": "benefit",
                "target": format!("benefit/{benefit_id}"),
                "description": format!("approve benefit profile {benefit_id}"),
            }),
            None,
            None,
            None,
        )
        .await;
    assert!(
        status == 200 || status == 201,
        "open the benefit_profile gate: {status} {body}"
    );
    let approval = body["output"]["id"]
        .as_str()
        .unwrap_or_else(|| {
            body["id"]
                .as_str()
                .unwrap_or_else(|| panic!("approval id: {body}"))
        })
        .to_owned();
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": approval, "decision": "approve", "note": "BCM/SRO approval"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approve the benefit_profile gate: {decided}");
    Uuid::parse_str(&approval).expect("approval id uuid")
}

/// The second distinct human [`seed`] provisions for the ops dual-control rule.
pub async fn reviewer_two_id(pg: &Pg) -> Uuid {
    sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = 'dev:reviewer2'")
        .fetch_one(&pg.owner)
        .await
        .expect("the second reviewer principal is seeded")
}

/// An APPROVED `documents.publish` gate for `document`, so a fixture may publish a draft (#2083).
///
/// `documents.publish` refuses a draft until an approval opened for exactly this document
/// (`meta.target = "document/<id>"`) resolved approved with an approving decision. This writes
/// the same two rows `crates/actions/tests/document_gate.rs` seeds — the approval through the
/// store, the decision by an approver distinct from every fixture author.
pub async fn publish_gate(pg: &Pg, tenant: TenantId, document: impl std::fmt::Display) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the publish gate");
    let new = conveyor_store::approval::NewApproval {
        run_id: None,
        card_id: None,
        project_id: None,
        eval_id: None,
        gate: "documents.publish".to_owned(),
        kind: "gate".to_owned(),
        required_decisions: 1,
        requested_by: None,
        expires_at: None,
        callback_url: None,
        correlation_id: None,
        meta: json!({"target": format!("document/{document}")}),
    };
    let approval = conveyor_store::approval::insert_approval_tx(&mut tx, tenant, &new)
        .await
        .expect("insert the publish gate");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(approval.id)
        .execute(&mut *tx)
        .await
        .expect("approve the publish gate");
    sqlx::query(
        "INSERT INTO approval_decision (approval_id, approver_id, decision, decided_by_kind)
         VALUES ($1, $2, 'approve', 'human')",
    )
    .bind(approval.id)
    .bind(publish_approver(pg).await)
    .execute(&mut *tx)
    .await
    .expect("insert the approving decision");
    tx.commit().await.expect("commit the publish gate");
    approval.id
}

/// The approver a publish gate's decision names.
///
/// `seed` only provisions `dev:reviewer` for the `dev-a` tenant, and several fixtures seed
/// another slug; a decision is a row, not a login, so it needs an `app_user` and no membership.
/// The upsert keeps the principal single and stable wherever it already exists.
async fn publish_approver(pg: &Pg) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ('dev:reviewer', 'reviewer@dev.invalid', 'Reviewer')
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("the publish gate's approver principal")
}

/// Approve one document's publication through the real approval actions (#2083).
///
/// The request names `document/<id>` and the distinct [`REVIEWER`] decides it, exactly as a
/// person does; the publish transition then reads that decision. A fixture that holds only the
/// running server — no pool and no tenant id — uses this; one that holds the pool may write the
/// row directly with [`publish_gate`]. The login must be a `dev-a` tenant principal: [`seed`]
/// provisions [`REVIEWER`]'s membership only there.
pub async fn approve_publish(running: &Running, login: &str, document: &str) -> Uuid {
    let (status, body) = running
        .invoke(
            "approvals.request",
            login,
            json!({
                "gate": "documents.publish",
                "kind": "gate",
                "description": "Publish this output under the authoring standard",
                "target": format!("document/{document}"),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "request the publish gate: {body}");
    let id = body["output"]["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("the publish gate id");
    let (status, body) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "decide the publish gate: {body}");
    id
}

/// The same input with `dry_run: true` — the body a dry run records.
fn with_dry_run(mut input: Value) -> Value {
    if let Some(map) = input.as_object_mut() {
        map.insert("dry_run".to_owned(), Value::Bool(true));
    }
    input
}

/// Record the dry run a later destructive ops call must follow (T7 / v1-w1b-4).
pub async fn record_dry_run(pg: &Pg, tenant: TenantId, action: &str, input: &Value) {
    let hash = conveyor_store::request_hash(&with_dry_run(input.clone()));
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the dry run");
    let record = conveyor_store::InvocationRecord {
        actor_id: None,
        action,
        action_version: 1,
        input_hash: &hash,
        idempotency_key: None,
        outcome: "ok",
        duration_ms: 0,
        trace_id: None,
    };
    conveyor_store::actions::record_invocation(&mut tx, tenant, &record)
        .await
        .expect("record the dry run");
    tx.commit().await.expect("commit the dry run");
}

/// Seed an in-force earned `auto` waiver for `action` in `tenant`.
///
/// For tests whose subject is not the approval-policy gate itself but an action that now
/// declares an `approval_target` and enforces the gate at its handler (for example
/// `decks.render` / `produce.deck` after WP-M6 D3). The waiver is the same earned shape the
/// gate suite proves: `waived` with an `Auto` approver, typed conditions and a future expiry.
pub async fn allow_action(pg: &Pg, tenant: TenantId, action: &str) {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the action waiver");
    conveyor_store::approval_policy::set(
        &mut tx,
        tenant,
        &conveyor_store::approval_policy::ApprovalPolicy {
            action: action.to_owned(),
            approval: conveyor_store::approval_policy::ApprovalRequirement::Waived,
            self_approval: conveyor_store::approval_policy::SelfApproval::Forbidden,
            approver_kind: conveyor_domain::development::ApproverKind::Auto,
            conditions: json!({"max_reverts": 0}),
            expires_at: Some(chrono::Utc::now() + chrono::Duration::days(1)),
            required_decisions: 1,
        },
        None,
    )
    .await
    .expect("seed the earned action waiver");
    tx.commit().await.expect("commit the earned action waiver");
}

/// An APPROVED gate for `action` with exactly this input, for a test that has to get past the
/// destructive gate (#282, #285).
///
/// The gate is **requested through the real action**, so `meta.target` is computed by the same
/// function the invoke boundary compares — a fixture cannot mistype it. It is then decided in
/// SQL, because the requester may not decide their own gate under the default policy and the
/// fixture has one principal per tenant.
pub async fn approved_gate(
    pg: &Pg,
    tenant: TenantId,
    running: &Running,
    login: &str,
    action: &str,
    input: &Value,
) -> Uuid {
    let (status, body) = running
        .invoke(
            "approvals.request",
            login,
            json!({
                "gate": action,
                "kind": "action",
                "action": action,
                "input": input,
                // T7 / v1-w1b-4: the §6.5 dual control. Two distinct human decisions are
                // inserted below; the request names the floor.
                "required_decisions": 2,
                // The fixture's subject is the target, not a document; a destructive gate now
                // requires evidence or an explicit waiver (v1-u5a-approvals-1).
                "evidence_waiver_reason": "test fixture: the gate's subject is the target",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "open a gate for {action}: {body}");
    let id = body["output"]["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("{action}: the gate id: {body}"));
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the approval update");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await
        .expect("approve the gate");
    for approver in [reviewer_id(pg).await, reviewer_two_id(pg).await] {
        sqlx::query(
            "INSERT INTO approval_decision (approval_id, approver_id, decision, decided_by_kind)
             VALUES ($1, $2, 'approve', 'human')
             ON CONFLICT (approval_id, approver_id) DO NOTHING",
        )
        .bind(id)
        .bind(approver)
        .execute(&mut *tx)
        .await
        .expect("insert the gate decision");
    }
    // T7 / v1-w1b-4: the real ops call must follow a recorded dry run of the same action and
    // target. The dry run itself needs no predecessor; a no-action mitigation performs no write
    // and needs none.
    if input.get("dry_run").and_then(Value::as_bool) != Some(true)
        && input.get("no_action_required").and_then(Value::as_bool) != Some(true)
    {
        let (dry_action, dry_input) = if action == "ops.mitigate" {
            let inner_action = input
                .get("action")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            (
                inner_action,
                with_dry_run(input.get("input").cloned().unwrap_or(Value::Null)),
            )
        } else {
            (action.to_owned(), with_dry_run(input.clone()))
        };
        let hash = conveyor_store::request_hash(&dry_input);
        let record = conveyor_store::InvocationRecord {
            actor_id: None,
            action: &dry_action,
            action_version: 1,
            input_hash: &hash,
            idempotency_key: None,
            outcome: "ok",
            duration_ms: 0,
            trace_id: None,
        };
        conveyor_store::actions::record_invocation(&mut tx, tenant, &record)
            .await
            .expect("record the dry run");
    }
    tx.commit().await.expect("commit the gate");
    id
}

/// A published `tranche-review` document attached to a project in `programme`.
///
/// The review's document is required (SPEC_V2 §8.3, conveyor#1460): the row must be
/// active, published and of the `tranche-review` category, and a project-scoped document must
/// belong to the reviewed tranche's programme. The fixture creates that project and publishes
/// the standard's template through the real document actions.
pub async fn tranche_review_document(running: &Running, login: &str, programme: &str) -> String {
    let body = conveyor_domain::output_standard::template("tranche-review")
        .expect("the output standard has a tranche-review template")
        .skeleton;
    let (status, created) = running
        .invoke(
            "projects.create",
            login,
            json!({
                "title": format!("Review pack {}", Uuid::now_v7().simple()),
                "programme_id": programme,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create the review project: {created}");
    let project = created["output"]["id"]
        .as_str()
        .expect("the review project id")
        .to_owned();
    let (status, composed) = running
        .invoke(
            "documents.compose",
            login,
            json!({
                "title": "Tranche review",
                "project_id": project,
                "body": body,
                "category": "tranche-review",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "compose the review document: {composed}");
    let id = composed["output"]["id"]
        .as_str()
        .expect("the review document id")
        .to_owned();
    let version = composed["output"]["version"]
        .as_i64()
        .expect("the review document version");
    // #2083: creation is never publication; the review publishes under its approving decision.
    approve_publish(running, login, &id).await;
    let (status, published) = running
        .invoke(
            "documents.publish",
            login,
            json!({"id": id, "publish": true}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "publish the review document: {published}");
    id
}

/// A published P0 decision document the delegated acts cite (U4).
///
/// The standing delegation is the owner's published decision output under the programme
/// definition project. The fixture creates P0 and publishes one through the real document
/// actions, so the reference is a real published row, never a test flag.
pub async fn delegation_ref(running: &Running, login: &str) -> String {
    let (status, body) = running
        .invoke(
            "projects.create",
            login,
            json!({"title": "Programme definition", "key": "P0"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create P0: {body}");
    let p0 = body["output"]["id"]
        .as_str()
        .expect("the P0 project id")
        .to_owned();
    let decision_body = conveyor_domain::output_standard::template("decision")
        .expect("the output standard has a decision template")
        .skeleton;
    let (status, body) = running
        .invoke(
            "documents.compose",
            login,
            json!({
                "title": "Standing delegation",
                "project_id": p0,
                "body": decision_body,
                "category": "decision",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "compose the delegation: {body}");
    let id = body["output"]["id"]
        .as_str()
        .expect("the delegation document id")
        .to_owned();
    let version = body["output"]["version"]
        .as_i64()
        .expect("the delegation document version");
    // #2083: creation is never publication; the delegation publishes under its own decision.
    approve_publish(running, login, &id).await;
    let (status, body) = running
        .invoke(
            "documents.publish",
            login,
            json!({"id": id, "publish": true}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "publish the delegation: {body}");
    id
}

/// Open a tranche-review gate as `login`, decide it as the distinct [`REVIEWER`], and return
/// the approved gate id. The requester is the executor; the approver is the delegate.
pub async fn review_gate(running: &Running, login: &str, input: &Value) -> Uuid {
    let (status, body) = running
        .invoke(
            "approvals.request",
            login,
            json!({
                "gate": "tranches.review",
                "kind": "action",
                "action": "tranches.review",
                "input": input,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "request the tranche review gate: {body}");
    let id = body["output"]["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("the tranche review gate id");
    let (status, body) = running
        .invoke(
            "approvals.decide",
            REVIEWER,
            json!({"approval_id": id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "decide the tranche review gate: {body}");
    id
}

/// Create and publish a checker-inspected SOP, returning its id (S13: every step names one).
///
/// `processes.publish` refuses a step with no `procedure_id`, so a process fixture must have a
/// published SOP in the same tenant to point its steps at. The `non_empty` rule accepts any
/// non-empty output, which keeps the SOP out of the way of whatever the test is actually asserting.
pub async fn publish_sop(running: &Running, key: &str) -> String {
    let (status, body) = running
        .invoke(
            "procedures.create",
            "dev:alice",
            json!({
                "key": key,
                "title": key,
                "definition_of_ready": {},
                "definition_of_done": {},
                "acceptance_criteria": ["the output is present"],
                "inspection": {"kind": "checker", "rule": "non_empty"},
                "outputs": [],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "procedures.create {key}: {body}");
    let id = body["output"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no procedure id in {body}"))
        .to_owned();
    let (status, body) = running
        .invoke(
            "procedures.publish",
            "dev:alice",
            json!({"procedure_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "procedures.publish {key}: {body}");
    id
}

/// Publish a ready `project_start_request_analysis.READY` process for `login`'s tenant (#2609).
///
/// One `cards.comment` step over a fresh published SOP, with no capability binding that could
/// make the start unready. The start process is tenant content, so each tenant that calls
/// `projects.execute` in a fixture needs this row.
pub async fn publish_start_process(running: &Running, login: &str) -> String {
    let sop_key = format!("start-sop-{}", Uuid::now_v7().simple());
    let (status, body) = running
        .invoke(
            "procedures.create",
            login,
            json!({
                "key": sop_key,
                "title": sop_key,
                "definition_of_ready": {},
                "definition_of_done": {},
                "acceptance_criteria": ["the output is present"],
                "inspection": {"kind": "checker", "rule": "non_empty"},
                "outputs": [],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "procedures.create {sop_key}: {body}");
    let sop = body["output"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no procedure id in {body}"))
        .to_owned();
    let (status, body) = running
        .invoke(
            "procedures.publish",
            login,
            json!({"procedure_id": sop}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "procedures.publish {sop_key}: {body}");
    let (status, body) = running
        .invoke(
            "processes.create",
            login,
            json!({
                "key": "project_start_request_analysis.READY",
                "title": "Project start request analysis",
                "card_type_code": "project_start_request_analysis",
                "steps": [{
                    "action": "cards.comment",
                    "procedure_id": sop,
                    "input_template": {"id": "{{card.id}}", "body": "start"},
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "processes.create start process: {body}");
    let id = body["output"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no process id in {body}"))
        .to_owned();
    let (status, body) = running
        .invoke(
            "processes.publish",
            login,
            json!({"process_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "processes.publish start process: {body}");
    id
}

/// Publish `procedure.author`, the SOP-conversion process, in the shape
/// `seed/processes/named.yaml` ships: one computed step invoking `procedures.convert_source`, the
/// intake job (`run.inputs.job`) as its input.
///
/// `procedures.ingest_sop` starts a run of this key, so every fixture that intakes needs it
/// published; a tenant missing it answers `404 no process`.
pub async fn publish_authoring_process(running: &Running) -> String {
    let sop = publish_sop(running, "procedure.author.system").await;
    let (status, body) = running
        .invoke(
            "processes.create",
            "dev:alice",
            json!({
                "key": conveyor_actions::procedure::ingest::AUTHORING_PROCESS_KEY,
                "title": "procedure.author — convert a recorded SOP source into its drafts",
                "steps": [{
                    "action": "procedures.convert_source",
                    "procedure_id": sop,
                    "input_template": {"job": "{{run.inputs.job}}"},
                    "on_result": "fail",
                    "max_attempts": 1,
                    "action_text": "convert the recorded source",
                    "pddl_preconditions": [],
                    "pddl_effects": {"add": [], "delete": []}
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "processes.create procedure.author: {body}");
    let process_id = body["output"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no process id in {body}"))
        .to_owned();
    let (status, body) = running
        .invoke(
            "processes.publish",
            "dev:alice",
            json!({"process_id": process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "processes.publish procedure.author: {body}");
    process_id
}

/// The config the served app is built from.
pub fn config(pg: &Pg) -> Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    Config::from_lookup(move |key| match key {
        "DATABASE_URL" => Some(runtime_url.clone()),
        "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        _ => None,
    })
    .expect("test config")
}

/// [`config`] with the GitHub sources pointed at a stub (#1480). The close path refuses without a
/// token, so the stub config supplies a fake one; the base is the stub's URL.
pub fn config_with_github(pg: &Pg, github_base: &str) -> Config {
    config_with_github_credential(pg, github_base, "test-github-read-token")
}

/// [`config_with_github`] with a chosen `GITHUB_READ_TOKEN` value.
pub fn config_with_github_credential(pg: &Pg, github_base: &str, credential: &str) -> Config {
    let credential = credential.to_owned();
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let base = github_base.to_owned();
    Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "GITHUB_READ_TOKEN" => Some(credential.clone()),
        "CONVEYOR_GITHUB_API_BASE" => Some(base.clone()),
        _ => None,
    })
    .expect("test config")
}

/// [`config`] with the public health route's deployment-injected digest (#2310 Design A).
pub fn config_with_deployed_digest(pg: &Pg, digest: &str) -> Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let digest = digest.to_owned();
    Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "CONVEYOR_DEPLOYED_DIGEST" => Some(digest.clone()),
        _ => None,
    })
    .expect("test config")
}

/// The project's recorded CI step: `Some((run_id, sha))`. A `GitHubStub` registers the run with
/// the same sha the evidence names, so the receipt resolution and the evidence cannot disagree
/// (#1480). `None` when the step is not recorded — the close refuses `steps_missing` before it
/// ever reaches the resolution, and registering nothing is then exactly right.
pub async fn ci_evidence(
    pg: &Pg,
    tenant: TenantId,
    development_project_id: &str,
) -> Option<(String, String)> {
    sqlx::query_as(
        "SELECT evidence->>'run_id', evidence->>'sha'
           FROM development_step
          WHERE tenant_id = $1 AND development_project_id = $2 AND step = 'ci'",
    )
    .bind(tenant.as_uuid())
    .bind(Uuid::parse_str(development_project_id).expect("a development project uuid"))
    .fetch_optional(&pg.super_pool)
    .await
    .expect("the project's CI step")
}

/// [`config`] with an image build stamp (#1317): the HTTP door hands `workers.leases` the
/// build `Config` carries, so a test pins the sha/time here rather than in the shared process
/// environment (which every test in the binary shares and `set_var` would race).
pub fn config_with_build(pg: &Pg, git_sha: &str, build_time: &str) -> Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let git_sha = git_sha.to_owned();
    let build_time = build_time.to_owned();
    Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "CONVEYOR_GIT_SHA" => Some(git_sha.clone()),
        "CONVEYOR_BUILD_TIME" => Some(build_time.clone()),
        _ => None,
    })
    .expect("test config")
}

/// [`config`] with the app pointed at a caller-supplied Redis.
///
/// The flush test needs this: `FLUSHALL` is server-wide, so a test that wipes Redis must own the
/// server the app under test is using, or it wipes every sibling test's streams mid-run.
pub fn config_with_redis(pg: &Pg, redis_url: &str) -> Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let redis_url = redis_url.to_owned();
    Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "REDIS_URL" => Some(redis_url.clone()),
        _ => None,
    })
    .expect("test config")
}

/// [`config`] with development auth OFF and a licences service configured, so a request is
/// authenticated by licence introspection (S06b) rather than by a `dev:` bearer.
///
/// The issuer is a placeholder that is never contacted: it exists to satisfy the production
/// configuration rule (`AuthConfig::validate` refuses dev-auth-off without an issuer), and a
/// verifier is built but only ever used for a JWT-shaped token, which these tests never send.
pub fn config_with_licences(pg: &Pg, licences_base_url: &str) -> Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let licences = licences_base_url.to_owned();
    Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("0".into()),
        "CONVEYOR_OIDC_ISSUER" => Some("https://issuer.invalid/realms/conveyor".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "LICENCES_BASE_URL" => Some(licences.clone()),
        _ => None,
    })
    .expect("test config")
}

// ── reading an answer ───────────────────────────────────────────────────────────────────

/// The first part of an answer, for a failure message.
fn answer_start(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).chars().take(200).collect()
}

/// The whole body of an answer. An answer that breaks off fails the test.
pub async fn read_answer(mut response: reqwest::Response, path: &str) -> Vec<u8> {
    let status = response.status().as_u16();
    let mut bytes = Vec::new();
    loop {
        match response.chunk().await {
            Ok(Some(chunk)) => bytes.extend_from_slice(&chunk),
            Ok(None) => return bytes,
            Err(error) => panic!(
                "HTTP {status} {path}: the answer could not be read: {error}; it starts with {:?}",
                answer_start(&bytes)
            ),
        }
    }
}

/// The JSON of an answer. An answer that is not JSON fails the test, and so does a success without
/// a body: only a `202` and a `204` carry none. An error without a body is `Value::Null`, so a test
/// that reads its code fails on it.
pub fn json_answer(status: u16, path: &str, bytes: &[u8]) -> Value {
    if bytes.is_empty() {
        assert!(
            !(200..300).contains(&status) || matches!(status, 202 | 204),
            "HTTP {status} {path}: the answer has no body"
        );
        return Value::Null;
    }
    serde_json::from_slice(bytes).unwrap_or_else(|error| {
        panic!(
            "HTTP {status} {path}: the answer is not JSON: {error}; it starts with {:?}",
            answer_start(bytes)
        )
    })
}

/// A served app.
pub struct Running {
    pub addr: SocketAddr,
    pub state: AppState,
    task: tokio::task::JoinHandle<()>,
}

impl Running {
    pub async fn start(pg: &Pg) -> Running {
        Self::start_with_config(config(pg)).await
    }

    /// [`Running::start`] from a caller-supplied config (the licence-bearer tests).
    pub async fn start_with_config(config: Config) -> Running {
        Self::start_with_state(AppState::connect(config).await.expect("AppState")).await
    }

    /// [`Running::start`] from a caller-supplied state (the request memory tests).
    pub async fn start_with_state(state: AppState) -> Running {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind ephemeral port");
        let addr = listener.local_addr().expect("local addr");
        let app = conveyor_api::app(state.clone());
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Running { addr, state, task }
    }

    pub fn base(&self) -> String {
        format!("http://{}", self.addr)
    }

    pub async fn http(
        &self,
        method: reqwest::Method,
        path: &str,
        token: Option<&str>,
        headers: &[(&str, &str)],
        body: Option<Value>,
    ) -> (u16, Value) {
        let (status, _headers, value) = self.http_full(method, path, token, headers, body).await;
        (status, value)
    }

    /// [`Running::http`] plus the response headers (lower-cased names), for `ETag`.
    pub async fn http_full(
        &self,
        method: reqwest::Method,
        path: &str,
        token: Option<&str>,
        headers: &[(&str, &str)],
        body: Option<Value>,
    ) -> (u16, std::collections::HashMap<String, String>, Value) {
        let client = reqwest::Client::new();
        let mut request = client
            .request(method, format!("{}{}", self.base(), path))
            .header("accept", "application/json");
        if let Some(token) = token {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await.expect("http request");
        let status = response.status().as_u16();
        let mut response_headers = std::collections::HashMap::new();
        for (name, value) in response.headers() {
            if let Ok(value) = value.to_str() {
                response_headers.insert(name.as_str().to_owned(), value.to_owned());
            }
        }
        let bytes = read_answer(response, path).await;
        if std::env::var("CONVEYOR_TEST_DEBUG").is_ok() {
            eprintln!("HTTP {status} {path}: {}", String::from_utf8_lossy(&bytes));
        }
        let value = json_answer(status, path, &bytes);
        (status, response_headers, value)
    }

    /// [`Running::invoke`] plus the response headers.
    pub async fn invoke_full(
        &self,
        action: &str,
        token: &str,
        input: Value,
        if_match: Option<&str>,
        idempotency: Option<&str>,
        request_id: Option<&str>,
    ) -> (u16, std::collections::HashMap<String, String>, Value) {
        let mut headers: Vec<(&str, &str)> = Vec::new();
        if let Some(version) = if_match {
            headers.push(("if-match", version));
        }
        if let Some(key) = idempotency {
            headers.push(("idempotency-key", key));
        }
        if let Some(id) = request_id {
            headers.push(("x-request-id", id));
        }
        let path = format!("/api/actions/{action}/invocations");
        self.http_full(
            reqwest::Method::POST,
            &path,
            Some(token),
            &headers,
            Some(json!({ "input": input })),
        )
        .await
    }

    pub async fn invoke(
        &self,
        action: &str,
        token: &str,
        input: Value,
        if_match: Option<&str>,
        idempotency: Option<&str>,
        request_id: Option<&str>,
    ) -> (u16, Value) {
        let mut headers: Vec<(&str, &str)> = Vec::new();
        if let Some(version) = if_match {
            headers.push(("if-match", version));
        }
        if let Some(key) = idempotency {
            headers.push(("idempotency-key", key));
        }
        if let Some(id) = request_id {
            headers.push(("x-request-id", id));
        }
        let path = format!("/api/actions/{action}/invocations");
        self.http(
            reqwest::Method::POST,
            &path,
            Some(token),
            &headers,
            Some(json!({ "input": input })),
        )
        .await
    }

    /// [`Running::invoke_approved`] naming an `Idempotency-Key` — what a `tools.call` needs.
    ///
    /// T7 (#958): the broker requires a key for a write tool, and the call also carries the
    /// approval the dispatch forwards to its destination's own gate.
    pub async fn invoke_approved_keyed(
        &self,
        action: &str,
        token: &str,
        input: Value,
        idempotency: &str,
        approval_id: uuid::Uuid,
    ) -> (u16, Value) {
        let path = format!("/api/actions/{action}/invocations");
        self.http(
            reqwest::Method::POST,
            &path,
            Some(token),
            &[("idempotency-key", idempotency)],
            Some(json!({ "input": input, "approval_id": approval_id })),
        )
        .await
    }

    /// [`Running::invoke`] naming an approved gate — what a destructive action needs (#282).
    pub async fn invoke_approved(
        &self,
        action: &str,
        token: &str,
        input: Value,
        if_match: Option<&str>,
        approval_id: uuid::Uuid,
    ) -> (u16, Value) {
        let (status, _headers, body) = self
            .invoke_approved_full(action, token, input, if_match, approval_id)
            .await;
        (status, body)
    }

    /// [`Running::invoke`] for a destructive action: opens an approved gate for exactly this
    /// call and passes its id (#283).
    ///
    /// A gate request emits no event, so a test that counts events around this call sees only
    /// the action's own.
    pub async fn invoke_gated(
        &self,
        pg: &Pg,
        tenant: TenantId,
        action: &str,
        token: &str,
        input: Value,
        if_match: Option<&str>,
    ) -> (u16, Value) {
        let gate = approved_gate(pg, tenant, self, token, action, &input).await;
        self.invoke_approved(action, token, input, if_match, gate)
            .await
    }

    /// [`Running::invoke_gated`] plus the response headers.
    pub async fn invoke_gated_full(
        &self,
        pg: &Pg,
        tenant: TenantId,
        action: &str,
        token: &str,
        input: Value,
        if_match: Option<&str>,
    ) -> (u16, std::collections::HashMap<String, String>, Value) {
        let gate = approved_gate(pg, tenant, self, token, action, &input).await;
        self.invoke_approved_full(action, token, input, if_match, gate)
            .await
    }

    /// [`Running::invoke_approved`] plus the response headers.
    pub async fn invoke_approved_full(
        &self,
        action: &str,
        token: &str,
        input: Value,
        if_match: Option<&str>,
        approval_id: uuid::Uuid,
    ) -> (u16, std::collections::HashMap<String, String>, Value) {
        let mut headers: Vec<(&str, &str)> = Vec::new();
        if let Some(version) = if_match {
            headers.push(("if-match", version));
        }
        let path = format!("/api/actions/{action}/invocations");
        self.http_full(
            reqwest::Method::POST,
            &path,
            Some(token),
            &headers,
            Some(json!({ "input": input, "approval_id": approval_id })),
        )
        .await
    }

    pub async fn shutdown(self) {
        self.task.abort();
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.task.abort();
    }
}

// ── the external stub ───────────────────────────────────────────────────────────────────

/// The stub's request counter (proving a breaker trip makes no upstream call).
#[derive(Clone, Default)]
pub struct StubHits(pub Arc<AtomicUsize>);

impl StubHits {
    pub fn get(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }

    /// Record one hit against the stub.
    pub fn record(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// A running external stub and its base URL.
pub struct Stub {
    pub base: String,
    pub hits: StubHits,
    task: tokio::task::JoinHandle<()>,
}

/// Every external action's declared `(service, method, path)` on the wire, committed as a
/// literal table independent of the registry (#2594). A declared path that changes or is added
/// must be added here deliberately; `crates/actions/tests/external_paths.rs` asserts both
/// directions against the registry, so a typo'd path inside a service's prefix cannot pass.
pub const EXTERNAL_ROUTES: &[(&str, &str, &str)] = &[
    ("fixtures", "POST", "/echo"),
    ("fixtures", "POST", "/slow"),
    ("fixtures", "POST", "/fail"),
    ("fixtures", "POST", "/timeout"),
    ("webscraper", "POST", "/api/scrape/url"),
    ("webscraper", "POST", "/api/scrape/bulk"),
    ("coding", "POST", "/api/jobs"),
    ("coding", "POST", "/api/jobs/status"),
    ("coding", "POST", "/api/workspaces"),
    ("coding", "POST", "/api/workspaces/status"),
    ("coding", "POST", "/api/workspaces/tree"),
    ("coding", "POST", "/api/workspaces/read"),
    ("coding", "POST", "/api/workspaces/search"),
    ("coding", "POST", "/api/workspaces/apply"),
    ("coding", "POST", "/api/workspaces/import"),
    ("coding", "POST", "/api/workspaces/diff"),
    ("coding", "POST", "/api/workspaces/symbols"),
    ("coding", "POST", "/api/workspaces/list"),
    ("coding", "POST", "/api/workspaces/delete"),
    ("coding", "POST", "/api/workspaces/restore"),
    ("coding", "POST", "/api/workspaces/revisions"),
    ("coding", "POST", "/api/workspaces/checkpoint"),
    ("coding", "POST", "/api/workspaces/blob"),
    ("coding", "POST", "/api/jobs/list"),
    ("coding", "POST", "/api/jobs/cancel"),
    ("coding", "POST", "/api/jobs/events"),
    ("coding", "POST", "/api/jobs/files"),
    ("coding", "POST", "/api/jobs/artifacts"),
    ("coding", "GET", "/api/capabilities"),
    ("coding", "POST", "/api/github"),
    ("coding", "POST", "/api/workspaces/graph"),
    ("coding", "POST", "/api/workspaces/architecture"),
    ("coding", "POST", "/api/workspaces/diagrams"),
    ("coding", "POST", "/api/workspaces/traceability"),
    ("coding", "POST", "/api/workspaces/impact"),
    ("strata_rag", "POST", "/api/query"),
    ("billing_shim", "POST", "/api/usage/rollup"),
    ("scientific", "POST", "/api/stats/meta-analysis"),
    ("scientific", "POST", "/api/stats/confidence-interval"),
    ("scientific", "POST", "/api/stats/trend"),
    ("scientific", "POST", "/api/formal/translate"),
    ("scientific", "POST", "/api/formal/verify"),
    ("lean4", "POST", "/api/check"),
    ("lean4", "POST", "/api/elaborate"),
    ("lean4", "POST", "/api/prove"),
    ("discovery", "GET", "/api/discovery/sources"),
    ("discovery", "POST", "/api/discovery/search"),
    ("discovery", "POST", "/api/discovery/papers/read"),
    ("discovery", "POST", "/api/discovery/papers/references"),
    ("discovery", "POST", "/api/discovery/papers/citations"),
    ("media_discovery", "GET", "/api/search/sources"),
    ("media_discovery", "POST", "/api/search"),
    ("media_discovery", "GET", "/api/collections"),
    ("media_discovery", "POST", "/api/collections"),
    ("media_discovery", "POST", "/api/score"),
    ("tts", "POST", "/api/tts/synthesize"),
    ("asr", "POST", "/v1/audio/transcriptions"),
    ("inference", "POST", "/api/chat/completions"),
    ("image_gen", "POST", "/v1/images/generations"),
    ("jeveration", "POST", "/v1/text-to-image"),
    ("unlimited_svg", "POST", "/api/svg"),
    ("laya", "POST", "/v1/systemone"),
    ("ocr", "POST", "/v1/ocr"),
    ("vlm", "POST", "/v1/chat/completions"),
];

impl Stub {
    pub async fn start() -> Stub {
        let hits = StubHits::default();
        let mut app: Router<StubHits> = Router::new()
            .route("/echo", post(echo))
            .route("/slow", post(slow))
            .route("/fail", post(fail))
            .route("/timeout", post(timeout))
            // S04 P3: echoes what an imported action's path/query/credential bindings sent.
            .route("/probe/{id}", get(probe))
            // `strata_ingest`'s accepted answer, so `documents.ingest`'s real path (202 with a job id) is
            // exercised rather than its refusal path.
            .route("/api/ingest/jobs", post(ingest_accepted))
            // M5T S10: the video provider accepts the job and answers a terminal succeeded document,
            // so a parity sample exercises the real transport and the stored clip rather than a refusal.
            .route("/v1/videos", post(video_submit));
        // One explicit route per declared external path (#2594): the catch-all is gone. A fixture
        // path keeps its dedicated handler above; every other declared path answers the small
        // document naming its path. An undeclared path is 404, so a path-plumbing typo fails the
        // test that makes the call instead of passing silently.
        let mut by_path: std::collections::BTreeMap<
            &'static str,
            std::collections::BTreeSet<&'static str>,
        > = std::collections::BTreeMap::new();
        for &(_, method, path) in EXTERNAL_ROUTES {
            if matches!(path, "/echo" | "/slow" | "/fail" | "/timeout") {
                continue;
            }
            by_path.entry(path).or_default().insert(method);
        }
        for (path, methods) in by_path {
            let has_get = methods.contains("GET");
            let has_post = methods.contains("POST");
            app = match (has_get, has_post) {
                (true, true) => app.route(path, get(external_answer).post(external_answer)),
                (true, false) => app.route(path, get(external_answer)),
                (false, true) => app.route(path, post(external_answer)),
                (false, false) => unreachable!("every declared external route names a method"),
            };
        }
        let app = app
            .fallback(|| async {
                (
                    StatusCode::NOT_FOUND,
                    axum::Json(json!({"error": "undeclared stub path"})),
                )
            })
            .with_state(hits.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind stub");
        let addr = listener.local_addr().expect("stub addr");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            hits,
            task,
        }
    }
}

// ── the GitHub stub (#1480) ───────────────────────────────────────────────────────────────

type StubRuns = Arc<std::sync::Mutex<std::collections::BTreeMap<String, (String, String)>>>;
type StubPulls = Arc<std::sync::Mutex<std::collections::BTreeMap<u64, (bool, Option<String>)>>>;

/// A GitHub API stub for the closure receipt (#1480, #3369).
///
/// A registered run id answers its conclusion and head; an unregistered one answers `404`, as
/// GitHub answers a fabricated run. Every compare range answers one fixed status, so a test
/// chooses `ahead` (an ancestor) or `diverged` (not one) per stub. A pull request defaults to
/// merged at the registered run's head (the fixtures record `merge_sha == head`); `add_pull`
/// overrides it for a test whose subject is the pull's merge commit.
pub struct GitHubStub {
    /// The API base to put in `CONVEYOR_GITHUB_API_BASE`.
    pub base: String,
    runs: StubRuns,
    pulls: StubPulls,
    /// Every `/pulls/{number}` the stub was asked for, in call order (#3369): a test can pin
    /// that the lookup used the recorded PR number rather than any default.
    requested_pulls: Arc<std::sync::Mutex<Vec<u64>>>,
    /// The path and `Authorization` value of every request, in call order (#4335).
    authorizations: Arc<std::sync::Mutex<Vec<(String, String)>>>,
    task: tokio::task::JoinHandle<()>,
}

impl GitHubStub {
    /// Start a stub whose every compare answers `compare_status`
    /// (`ahead | behind | diverged | identical`).
    pub async fn start(compare_status: &str) -> GitHubStub {
        let runs: StubRuns = Arc::default();
        let pulls: StubPulls = Arc::default();
        let requested_pulls: Arc<std::sync::Mutex<Vec<u64>>> = Arc::default();
        let compare = compare_status.to_owned();
        let app = Router::new()
            .route(
                "/repos/{owner}/{repo}/actions/runs/{run_id}",
                get({
                    let runs = runs.clone();
                    move |Path((_owner, _repo, run_id)): Path<(String, String, String)>| {
                        let runs = runs.clone();
                        async move {
                            let answer = runs.lock().expect("github runs").get(&run_id).cloned();
                            match answer {
                                Some((conclusion, head_sha)) => Ok(axum::Json(json!({
                                    "status": "completed",
                                    "conclusion": conclusion,
                                    "head_sha": head_sha,
                                }))),
                                None => Err((
                                    axum::http::StatusCode::NOT_FOUND,
                                    axum::Json(json!({"message": "Not Found"})),
                                )),
                            }
                        }
                    }
                }),
            )
            .route(
                "/repos/{owner}/{repo}/pulls/{number}",
                get({
                    let pulls = pulls.clone();
                    let runs = runs.clone();
                    let requested_pulls = requested_pulls.clone();
                    move |Path((owner, repo, number)): Path<(String, String, u64)>| {
                        let pulls = pulls.clone();
                        let runs = runs.clone();
                        let requested_pulls = requested_pulls.clone();
                        async move {
                            requested_pulls
                                .lock()
                                .expect("github pull requests")
                                .push(number);
                            let configured =
                                pulls.lock().expect("github pulls").get(&number).cloned();
                            let fallback_head = runs
                                .lock()
                                .expect("github runs")
                                .values()
                                .next()
                                .map(|(_, head_sha)| head_sha.clone());
                            let (merged, merge_commit_sha, head_sha) = match configured {
                                Some((merged, merge_commit_sha)) => {
                                    let head = merge_commit_sha
                                        .clone()
                                        .or_else(|| fallback_head.clone())
                                        .unwrap_or_default();
                                    (merged, merge_commit_sha, head)
                                }
                                None => {
                                    let head = fallback_head.clone();
                                    (true, fallback_head, head.unwrap_or_default())
                                }
                            };
                            axum::Json(json!({
                                "number": number,
                                "state": if merged { "closed" } else { "open" },
                                "merged": merged,
                                "merge_commit_sha": merge_commit_sha,
                                "mergeable": true,
                                "head": {"ref": "lane", "sha": head_sha},
                                "html_url": format!(
                                    "https://github.com/{owner}/{repo}/pull/{number}"
                                ),
                            }))
                        }
                    }
                }),
            )
            .route(
                "/repos/{owner}/{repo}/compare/{range}",
                get({
                    let compare = compare.clone();
                    move |Path((_owner, _repo, _range)): Path<(String, String, String)>| {
                        let compare = compare.clone();
                        async move { axum::Json(json!({"status": compare})) }
                    }
                }),
            )
            .route(
                "/app/installations/{id}/access_tokens",
                post(|| async { axum::Json(json!({"token": "ghs_installation_token"})) }),
            );
        let authorizations: Arc<std::sync::Mutex<Vec<(String, String)>>> = Arc::default();
        let app = app.layer(axum::middleware::from_fn({
            let authorizations = authorizations.clone();
            move |request: axum::extract::Request, next: axum::middleware::Next| {
                let authorizations = authorizations.clone();
                async move {
                    let value = request
                        .headers()
                        .get("authorization")
                        .map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned())
                        .unwrap_or_default();
                    authorizations
                        .lock()
                        .expect("github authorizations")
                        .push((request.uri().path().to_owned(), value));
                    next.run(request).await
                }
            }
        }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind github stub");
        let addr = listener.local_addr().expect("github stub addr");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        GitHubStub {
            base: format!("http://{addr}"),
            runs,
            pulls,
            requested_pulls,
            authorizations,
            task,
        }
    }

    /// The path and `Authorization` value of every request, in call order (#4335).
    pub fn authorizations(&self) -> Vec<(String, String)> {
        self.authorizations
            .lock()
            .expect("github authorizations")
            .clone()
    }

    /// Register a run id with its conclusion (`success | failure | …`) and head sha.
    pub fn add_run(&self, run_id: &str, conclusion: &str, head_sha: &str) {
        self.runs.lock().expect("github runs").insert(
            run_id.to_owned(),
            (conclusion.to_owned(), head_sha.to_owned()),
        );
    }

    /// The `/pulls/{number}` paths this stub was asked for, in call order (#3369).
    pub fn requested_pulls(&self) -> Vec<u64> {
        self.requested_pulls
            .lock()
            .expect("github pull requests")
            .clone()
    }

    /// Register a pull request answer for `number`: whether it is merged and its merge commit.
    pub fn add_pull(&self, number: u64, merged: bool, merge_commit_sha: Option<&str>) {
        self.pulls
            .lock()
            .expect("github pulls")
            .insert(number, (merged, merge_commit_sha.map(str::to_owned)));
    }

    /// The sources a direct `invoke_with_build` caller hands the action.
    pub fn sources(&self) -> conveyor_actions::sources::IntegrationSources {
        conveyor_actions::sources::IntegrationSources {
            github_read_token: Some("test-github-read-token".to_owned()),
            github_api_base: self.base.clone(),
            ..Default::default()
        }
    }
}

// ── the live-check probe stub (#1764, #2310 Design A) ──────────────────────────────────

/// A live-check probe stub for the closure receipt (#1764, #2310 Design A).
///
/// `GET /health` answers the configured status with the public digest route's JSON body
/// (`{"status":"ok","digest":"…"}`), omitted digest included.
pub struct ProbeStub {
    /// The base URL; [`Self::check_url`] is the URL the evidence records.
    pub base: String,
    /// How many live-check probes the stub answered.
    pub hits: StubHits,
    task: tokio::task::JoinHandle<()>,
}

impl ProbeStub {
    /// Start a stub answering `status` with `digest`.
    pub async fn start(status: u16, digest: &str) -> ProbeStub {
        Self::serve(
            status,
            json!({
                "status": if status == 200 { "ok" } else { "unavailable" },
                "digest": digest,
            })
            .to_string(),
            "application/json",
        )
        .await
    }

    /// Start a stub answering `status` with the public route's body and no `digest` field
    /// (the shape an unstamped deployment serves).
    pub async fn start_without_digest(status: u16) -> ProbeStub {
        Self::serve(
            status,
            json!({"status": "ok"}).to_string(),
            "application/json",
        )
        .await
    }

    /// Start a stub answering `status` with a raw `body` and no `Docker-Content-Digest` header.
    pub async fn start_with_body(status: u16, body: &str) -> ProbeStub {
        Self::serve(status, body.to_owned(), "text/plain; charset=utf-8").await
    }

    async fn serve(status: u16, body: String, content_type: &'static str) -> ProbeStub {
        // The live-check guard refuses loopback, and this stub binds `127.0.0.1:0`. Declare this
        // process a test: `probe_loopback_allowed` in `crates/actions/src/integrations/registry.rs`
        // reads it, and the refusal itself is proved by that file's `forbidden_hosts_are_refused`,
        // which runs in the library's own test binary without it. Link-local (metadata), multicast
        // and unspecified stay refused even here.
        set_env("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
        let hits = StubHits::default();
        let handler_hits = hits.clone();
        let app = Router::new().route(
            "/health",
            get(move || {
                let body = body.clone();
                let hits = handler_hits.clone();
                async move {
                    hits.record();
                    let status =
                        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
                    let mut headers = axum::http::HeaderMap::new();
                    headers.insert(
                        axum::http::header::CONTENT_TYPE,
                        axum::http::HeaderValue::from_static(content_type),
                    );
                    (status, headers, body).into_response()
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind probe stub");
        let addr = listener.local_addr().expect("probe stub addr");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        ProbeStub {
            base: format!("http://{addr}"),
            hits,
            task,
        }
    }

    /// The `check_url` the `live_verify` evidence records.
    pub fn check_url(&self) -> String {
        format!("{}/health", self.base)
    }
}

/// Give one development project a live-check probe serving its recorded deploy digest, and
/// record the probe's URL as the `live_verify` step's `check_url` (#2310 Design A).
///
/// This is the fixture for tests whose subject is elsewhere (the close path's other rules): the
/// public digest route exists and agrees, so it adds no refusal of its own.
pub async fn seed_live_check_probe(
    pg: &Pg,
    tenant: TenantId,
    development_project_id: &str,
) -> ProbeStub {
    let digest: String = sqlx::query_scalar(
        "SELECT coalesce(evidence->>'digest', '') FROM development_step
          WHERE tenant_id = $1 AND development_project_id = $2 AND step = 'deploy'",
    )
    .bind(tenant.as_uuid())
    .bind(Uuid::parse_str(development_project_id).expect("a development project uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the deploy step");
    let probe = ProbeStub::start(200, &digest).await;
    sqlx::query(
        "UPDATE development_step
            SET evidence = evidence || $3::jsonb
          WHERE tenant_id = $1 AND development_project_id = $2 AND step = 'live_verify'",
    )
    .bind(tenant.as_uuid())
    .bind(Uuid::parse_str(development_project_id).expect("a development project uuid"))
    .bind(json!({"check_url": probe.check_url()}))
    .execute(&pg.super_pool)
    .await
    .expect("record the live check's URL");
    probe
}

// ── the laya stub ────────────────────────────────────────────────────────────────────────

/// Serializes tests that point `CONVEYOR_EXTERNAL_LAYA_URL` at a stub.
///
/// The variable is process-global, so two tests that set it concurrently would each call the
/// other's server. Every laya test in a binary holds this for its stub's lifetime.
pub static LAYA_ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Serializes every test that flips `CONVEYOR_PROBE_ALLOW_LOOPBACK` (the test-only loopback
/// destination hatch). The variable is process-global across the whole integration binary, so
/// all probe/endpoint test modules share this one lock rather than each holding a private mutex.
pub static PROBE_ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Serializes every test that points `CONVEYOR_INTERNAL_INFERENCE_ROUTER_URL` (or checks the
/// attribution gating with it) at a stub. Process-global across the merged binary.
pub static ROUTER_ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A laya stub: one answer document (re-settable) at `/v1/systemone`, with a call counter.
///
/// The document is what `process::judge` reads — `{"answers": {"accept": {...}}}` — not the
/// invocation envelope. `calls()` is the "exactly one call per gate" witness.
pub struct LayaStub {
    /// The base URL to put in `CONVEYOR_EXTERNAL_LAYA_URL`.
    pub base: String,
    /// How many times `/v1/systemone` was asked.
    pub hits: StubHits,
    answer: Arc<std::sync::Mutex<Value>>,
}

impl LayaStub {
    /// Start a stub answering `answer` for every call.
    pub async fn start(answer: Value) -> LayaStub {
        let answer = Arc::new(std::sync::Mutex::new(answer));
        let hits = StubHits::default();
        let answer_state = answer.clone();
        let hit_state = hits.clone();
        let app = Router::new().route(
            "/v1/systemone",
            post(move || {
                let answer_state = answer_state.clone();
                let hit_state = hit_state.clone();
                async move {
                    hit_state.record();
                    axum::Json(answer_state.lock().expect("laya answer").clone())
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind laya stub");
        let base = format!("http://{}", listener.local_addr().expect("laya stub addr"));
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        LayaStub { base, hits, answer }
    }

    /// Replace the answer for the next calls.
    pub fn set(&self, answer: Value) {
        *self.answer.lock().expect("laya answer") = answer;
    }

    /// How many calls the stub has answered.
    pub fn calls(&self) -> usize {
        self.hits.get()
    }
}

/// The answer every external service's path gets from the stub.
///
/// A JSON object naming the path: an external action passes a service's document through unchanged, so the stub
/// answers the shape the conveyor expects (an object) and lets a test assert which route was called.
///
/// The compose actions are the callers that are not passthroughs: they read
/// `choices[0].message.content`, parse it as their own document and bind it to structure they derived. A
/// catch-all answer would send them down their 502 path, which proves nothing, so the stub recognises each ask
/// in the request:
///
/// * `produce.script` sends a prose user turn containing "shot list" — the stub answers a valid, empty
///   shot list. Empty on purpose: the ids belong to the caller, and a stub that invented them would be
///   testing the stub.
/// * `produce.brief` sends a JSON user turn with a `topic` — the stub answers a complete brief.
/// * `produce.storyboard` sends a JSON user turn with `shots` — the stub answers one frame per id it was
///   given, so the caller's binding and completeness check run over a real answer.
async fn external_answer(
    uri: axum::http::Uri,
    body: Option<axum::Json<Value>>,
) -> axum::Json<serde_json::Value> {
    let user_turn = body
        .as_ref()
        .and_then(|axum::Json(body)| body.get("messages"))
        .and_then(Value::as_array)
        .and_then(|messages| {
            messages
                .iter()
                .rev()
                .find(|message| message.get("role").and_then(Value::as_str) == Some("user"))
        })
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
        .unwrap_or_default();

    let asks_for_a_shot_list = user_turn.contains("shot list");
    if asks_for_a_shot_list {
        return openai_answer("{\"storyline\":\"the stub's through-line\",\"shots\":[]}");
    }

    // The compose actions send their user turn as JSON, so the stub reads the topic or the shot
    // ids out of it and answers only structure the caller already decided.
    if let Ok(request) = serde_json::from_str::<Value>(user_turn) {
        if request.get("topic").is_some() {
            return openai_answer(
                "{\"title\":\"the stub's title\",\"objective\":\"the stub's objective\",\
                 \"audience\":\"the stub's audience\",\"key_messages\":[\"the stub's first point\",\
                 \"the stub's second point\"],\"tone\":\"plain\",\
                 \"success_criteria\":[\"the stub's check\"]}",
            );
        }
        if let Some(shots) = request.get("shots").and_then(Value::as_array) {
            let frames: Vec<Value> = shots
                .iter()
                .filter_map(|shot| shot.get("id").and_then(Value::as_str))
                .map(|id| {
                    serde_json::json!({
                        "id": id,
                        "visual": format!("the stub's visual for {id}"),
                        "on_screen_text": "",
                    })
                })
                .collect();
            let content = serde_json::json!({"frames": frames}).to_string();
            return openai_answer(&content);
        }
        // `produce.redesign` (S11) sends a JSON user turn with the captured document and the
        // brief — the stub answers two changes the caller's floor can bind.
        if request.get("document").is_some() && request.get("brief").is_some() {
            return openai_answer(
                "{\"title\":\"the stub's redesign\",\"summary\":\"the stub simplifies the hero\",\
                 \"changes\":[{\"id\":\"c1\",\"section\":\"hero\",\"instruction\":\"shorten it\",\
                 \"rationale\":\"reads faster\"},{\"id\":\"c2\",\"section\":\"form\",\
                 \"instruction\":\"remove one field\",\"rationale\":\"fewer decisions\"}]}",
            );
        }
    }

    // A model call without one of the compose prompts above: the gateway requires a chat
    // completion document (`choices`), so answer one rather than the path echo.
    if uri.path() == "/api/chat/completions" && !user_turn.is_empty() {
        return openai_answer("the stub's chat answer");
    }

    axum::Json(serde_json::json!({
        "stub": true,
        "path": uri.path(),
    }))
}

/// The router's OpenAI-shaped envelope around one content document.
fn openai_answer(content: &str) -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "choices": [{
            "finish_reason": "stop",
            "message": {"role": "assistant", "content": content}
        }]
    }))
}

/// S04 P3.1: what the upstream actually received — the substituted path, the query and the
/// bearer the engine opened from the tenant's sealed secret.
async fn probe(
    axum::extract::Path(id): axum::extract::Path<String>,
    axum::extract::Query(query): axum::extract::Query<std::collections::BTreeMap<String, String>>,
    headers: axum::http::HeaderMap,
) -> axum::Json<Value> {
    axum::Json(json!({
        "id": id,
        "query": query,
        "authorization": headers
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .unwrap_or(""),
    }))
}

/// The job id `documents.ingest`'s samples record.
pub const INGEST_JOB: &str = "0197a0c0-7000-7000-8000-00000000cafe";

/// `strata_ingest`'s accepted answer: `202` with one queued job (S09 §5.6).
///
/// The real body is `{"jobs":[{"job_id":…,"status":"queued"}]}` — deliberately **no** top-level `job_id`, which
/// the upstream only adds for a single JSON `source` body. A stub that answered the easier shape would hide a
/// client bug.
/// M5T S10: the video provider's submit answer — a terminal job carrying a 16-byte ISO-BMFF clip
/// (the `ftyp` box at bytes 4..8 is what a stored `video/mp4` is verified by).
async fn video_submit() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "id": "parity-video-job",
        "status": "succeeded",
        "content_type": "video/mp4",
        "result_base64": "AAAAGGZ0eXBpc29tAAACAA==",
    }))
}

async fn ingest_accepted() -> (axum::http::StatusCode, axum::Json<serde_json::Value>) {
    (
        axum::http::StatusCode::ACCEPTED,
        axum::Json(serde_json::json!({
            "jobs": [{"job_id": INGEST_JOB, "status": "queued"}]
        })),
    )
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn echo(
    State(_hits): State<StubHits>,
    axum::Json(body): axum::Json<Value>,
) -> axum::Json<Value> {
    axum::Json(json!({
        "message": body.get("message").and_then(Value::as_str).unwrap_or(""),
        "service": "fixtures"
    }))
}

async fn slow(
    State(hits): State<StubHits>,
    axum::Json(body): axum::Json<Value>,
) -> axum::Json<Value> {
    hits.0.fetch_add(1, Ordering::SeqCst);
    let delay = body
        .get("delay_ms")
        .and_then(Value::as_u64)
        .unwrap_or(600)
        .min(5_000);
    tokio::time::sleep(Duration::from_millis(delay)).await;
    axum::Json(json!({ "waited_ms": delay }))
}

async fn fail(
    State(hits): State<StubHits>,
    axum::Json(body): axum::Json<Value>,
) -> axum::response::Response<axum::body::Body> {
    hits.0.fetch_add(1, Ordering::SeqCst);
    let status = body
        .get("status")
        .and_then(Value::as_u64)
        .and_then(|status| u16::try_from(status).ok())
        .filter(|status| (400..500).contains(status))
        .unwrap_or(422);
    axum::response::Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(
            json!({"error": "refused"}).to_string(),
        ))
        .expect("stub response")
}

async fn timeout(State(hits): State<StubHits>) -> axum::response::Response<axum::body::Body> {
    hits.0.fetch_add(1, Ordering::SeqCst);
    axum::response::Response::builder()
        .status(504)
        .header("content-type", "application/json")
        .body(axum::body::Body::from(json!({"status": 504}).to_string()))
        .expect("stub response")
}

// ── a minimal MCP client ───────────────────────────────────────────────────────────────

/// A JSON-RPC client for `/mcp`.
pub struct Mcp {
    client: reqwest::Client,
    base: String,
    token: String,
    session: String,
    next_id: u64,
    /// The `initialize` result, kept so a protocol test can assert what the server advertised.
    pub initialize: Value,
}

impl Mcp {
    /// `initialize` (which mints the session) and `notifications/initialized`.
    pub async fn connect(running: &Running, token: &str) -> Mcp {
        Self::connect_with_capabilities(running, token, json!({})).await
    }

    /// [`Self::connect`] with the client capabilities a protocol test declares — S06c's task
    /// tests must declare `io.modelcontextprotocol/tasks` at `initialize`, not per request:
    /// rmcp refuses a task result to a client that did not declare the extension.
    pub async fn connect_with_capabilities(
        running: &Running,
        token: &str,
        capabilities: Value,
    ) -> Mcp {
        let client = reqwest::Client::new();
        let base = running.base();
        let response = client
            .post(format!("{base}/mcp"))
            .header("authorization", format!("Bearer {token}"))
            .header("accept", "application/json, text/event-stream")
            .header("content-type", "application/json")
            .json(&json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "protocolVersion": "2025-06-18",
                    "capabilities": capabilities,
                    "clientInfo": {"name": "conveyor-test", "version": "1"}
                }
            }))
            .send()
            .await
            .expect("mcp initialize");
        assert!(
            response.status().is_success(),
            "initialize failed: {}",
            response.status()
        );
        let session = response
            .headers()
            .get("mcp-session-id")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned)
            .expect("the server mints a session id");
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_owned();
        let status = response.status().as_u16();
        let bytes = read_answer(response, "/mcp").await;
        // `json_response = true` on this service, but the transport may still answer the
        // handshake as one SSE frame; accept either rather than deciding from the status.
        let initialize: Value = if content_type.starts_with("text/event-stream") {
            String::from_utf8_lossy(&bytes)
                .lines()
                .filter_map(|line| line.strip_prefix("data:"))
                .filter_map(|data| serde_json::from_str::<Value>(data.trim()).ok())
                .find(|value| value.get("id").is_some())
                .unwrap_or_else(|| {
                    panic!(
                        "HTTP {status} /mcp: the stream holds no JSON-RPC answer; it starts with \
                         {:?}",
                        answer_start(&bytes)
                    )
                })
        } else {
            json_answer(status, "/mcp", &bytes)
        };
        let client_request = client
            .post(format!("{base}/mcp"))
            .header("authorization", format!("Bearer {token}"))
            .header("accept", "application/json, text/event-stream")
            .header("content-type", "application/json")
            .header("mcp-session-id", &session)
            .json(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
            .send()
            .await
            .expect("initialized notification");
        assert!(client_request.status().is_success());
        Mcp {
            client,
            base,
            token: token.to_owned(),
            session,
            next_id: 2,
            initialize,
        }
    }

    async fn request(&mut self, method: &str, params: Value) -> Value {
        self.request_with_key(method, params, None).await
    }

    /// The `Idempotency-Key` rides the HTTP request, exactly as it does over
    /// `POST /api/actions/...`; rmcp drops a client `_meta` member.
    async fn request_with_key(
        &mut self,
        method: &str,
        params: Value,
        idempotency: Option<&str>,
    ) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        let mut request = self
            .client
            .post(format!("{}/mcp", self.base))
            .header("authorization", format!("Bearer {}", self.token))
            .header("accept", "application/json, text/event-stream")
            .header("content-type", "application/json")
            .header("mcp-session-id", &self.session);
        if let Some(key) = idempotency {
            request = request.header("idempotency-key", key);
        }
        let response = request
            .json(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
            .send()
            .await
            .unwrap_or_else(|error| panic!("mcp {method}: {error}"));
        let status = response.status();
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_owned();
        let bytes = read_answer(response, "/mcp").await;
        assert!(
            status.is_success(),
            "mcp {method} HTTP {status}: {}",
            String::from_utf8_lossy(&bytes)
        );
        if content_type.starts_with("text/event-stream") {
            let text = String::from_utf8_lossy(&bytes);
            for line in text.lines() {
                if let Some(data) = line.strip_prefix("data:")
                    && let Ok(value) = serde_json::from_str::<Value>(data.trim())
                    && value.get("id").is_some()
                {
                    return value;
                }
            }
            panic!("no JSON-RPC response in the SSE stream: {text}");
        }
        // A request is always answered, whatever its status.
        assert!(
            !bytes.is_empty(),
            "mcp {method} HTTP {status}: the answer has no body"
        );
        json_answer(status.as_u16(), "/mcp", &bytes)
    }

    /// The whole JSON-RPC envelope (a protocol error has `error`, not `result`).
    pub async fn raw(&mut self, method: &str, params: Value) -> Value {
        self.request(method, params).await
    }

    pub async fn list_tools(&mut self) -> Value {
        let response = self.request("tools/list", json!({})).await;
        response
            .get("result")
            .cloned()
            .unwrap_or_else(|| panic!("tools/list failed: {response}"))
    }

    pub async fn call(&mut self, tool: &str, arguments: Value, idempotency: Option<&str>) -> Value {
        let params = json!({"name": tool, "arguments": arguments});
        let response = self
            .request_with_key("tools/call", params, idempotency)
            .await;
        response
            .get("result")
            .cloned()
            .unwrap_or_else(|| panic!("tools/call {tool} failed: {response}"))
    }
}

/// The fields the parity gate strips: the transport's own, never the action's.
pub fn strip_transport(mut body: Value) -> Value {
    if let Some(object) = body.as_object_mut() {
        object.remove("request_id");
        object.remove("duration_ms");
    }
    body
}

/// The environment variable the fixtures service reads.
pub const STUB_ENV: &str = "CONVEYOR_EXTERNAL_FIXTURES_URL";

/// The test KEK: 32 zero bytes, base64. Not a secret — it exists so the sealing path runs in tests.
pub const TEST_KEK: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";

/// Configure the two S09 services a test process needs: a KEK for sealing and the in-memory object backend.
///
/// Called from [`Pg::fresh`], i.e. before any action runs, because `conveyor_store::secret::sealer` caches the
/// first key it reads for the life of the process (a key that changed mid-test would make one request unable
/// to open what another sealed). The object backend is `object_store`'s in-memory one — the same trait and the
/// same key scheme as S3, without requiring a MinIO image this box cannot pull.
pub fn init_s09_env() {
    set_env("CONVEYOR_SECRET_KEK", TEST_KEK);
    // Every integration test's Postgres stub is loopback, and the service, webhook, media-ingest
    // and blog-verify policies all share this destination-guard hatch, compiled only into
    // test/local (debug) builds. Tests that prove the strict refusal unset it after `Pg::fresh`.
    set_env("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
    if std::env::var("CONVEYOR_S3_ENDPOINT").is_err() {
        set_env("CONVEYOR_S3_BACKEND", "memory");
    }
}

/// Register a tenant service destination row pointing at a test stub.
///
/// The registry table's CHECK requires an `https` destination for writes made through the API,
/// while a local stub speaks plain HTTP on loopback; the disposable test database drops the
/// shape constraint for these fixture rows only. The property under test is that the tenant row
/// is the destination the engine dials.
pub async fn register_service_endpoint(
    pg: &Pg,
    tenant: TenantId,
    service: &str,
    destination: &str,
    settings: Option<Value>,
) {
    // Model calls go through the destination guard (`probe::guarded_client`); a loopback stub
    // row is reachable only under the test-only hatch. The refusal tests that assert the guard
    // unset it explicitly.
    set_env("CONVEYOR_PROBE_ALLOW_LOOPBACK", "1");
    sqlx::query(
        "ALTER TABLE tenant_service_endpoint
         DROP CONSTRAINT IF EXISTS tenant_service_endpoint_url_shape",
    )
    .execute(&pg.super_pool)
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
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url, settings, api_format)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (tenant_id, service) DO UPDATE
            SET destination_url = excluded.destination_url,
                settings = COALESCE(excluded.settings, tenant_service_endpoint.settings),
                api_format = COALESCE(tenant_service_endpoint.api_format, excluded.api_format)",
    )
    .bind(tenant.as_uuid())
    .bind(service)
    .bind(destination)
    .bind(settings)
    .bind(api_format)
    .execute(&pg.super_pool)
    .await
    .expect("register the tenant service endpoint");
}

/// Seal one tenant secret directly, the way `service_endpoint.set` or the admin mint writes it.
pub async fn seal_tenant_secret(pg: &Pg, tenant: TenantId, name: &str, value: &str) {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the secret write");
    conveyor_store::secret::create_secret_tx(&mut tx, tenant, name, value.as_bytes(), "tenant")
        .await
        .expect("seal the tenant credential");
    tx.commit().await.expect("commit the secret write");
}

/// The sealed MinIO credential profile JSON a test tenant stores under `minio.profile`.
///
/// The wire proof (`scripts/prove-s3.sh` / the CI S3 step) exports `CONVEYOR_S3_ENDPOINT`,
/// `CONVEYOR_S3_ACCESS_KEY`, `CONVEYOR_S3_SECRET_KEY` and `CONVEYOR_S3_BUCKET`; every other test
/// process asks for the isolated in-memory backend. The profile is a TEST FIXTURE: the job
/// storage adapter itself never reads process environment credentials.
pub fn minio_profile_json() -> Value {
    if std::env::var("CONVEYOR_S3_BACKEND").ok().as_deref() == Some("memory") {
        return json!({"backend": "memory"});
    }
    match std::env::var("CONVEYOR_S3_ENDPOINT") {
        Ok(endpoint) if !endpoint.trim().is_empty() => json!({
            "endpoint": endpoint,
            "access_key": std::env::var("CONVEYOR_S3_ACCESS_KEY").unwrap_or_default(),
            "secret_key": std::env::var("CONVEYOR_S3_SECRET_KEY").unwrap_or_default(),
            "bucket": std::env::var("CONVEYOR_S3_BUCKET")
                .unwrap_or_else(|_| "conveyor-documents".to_owned()),
        }),
        _ => json!({"backend": "memory"}),
    }
}

/// Seal the tenant's `minio.profile` secret through the platform's sealing path.
pub async fn seal_minio_profile(pg: &Pg, tenant: TenantId) {
    // The name matches `conveyor_actions::integrations::objects::MINIO_PROFILE_SECRET`.
    seal_tenant_secret(
        pg,
        tenant,
        "minio.profile",
        &minio_profile_json().to_string(),
    )
    .await;
}

/// Serialises process-global environment mutation in the merged integration-test binary.
///
/// `cargo test` runs test functions as threads in one process (preflight uses
/// `--test-threads=4`), and nextest runs one process per test. A test that mutates `TMPDIR`
/// across an action invocation must hold this lock for the whole window so sibling tests using
/// [`set_env`], [`unset_env`] or [`EnvGuard`] cannot interleave (DFHARDEN-2.1).
pub static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Retrieve the process-global environment lock, recovering from a poisoned mutex (a panicking
/// test that held it must not wedge every later env user).
pub fn env_lock() -> std::sync::MutexGuard<'static, ()> {
    ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Set an environment variable for THIS test process.
///
/// Edition 2024 made `set_var` unsafe (other threads may read the environment). The test
/// binary is single-threaded until the runtime starts, and every test file sets this before
/// any invocation; the wrapper keeps the `unsafe` out of the library, which forbids it. It holds
/// [`ENV_LOCK`] for the mutation so it cannot race a test holding an [`EnvGuard`].
pub fn set_env(key: &str, value: &str) {
    let _guard = env_lock();
    // SAFETY: serialised through ENV_LOCK; the value is process-wide by design: the engine
    // reads the same key for every action of the `fixtures` service.
    unsafe { std::env::set_var(key, value) };
}

/// Remove an environment variable for THIS test process.
///
/// Needed by a test that must see a machine WITHOUT a mounted Kubernetes service account, and
/// nextest runs each test in its own process, so the removal cannot reach another test.
pub fn unset_env(key: &str) {
    let _guard = env_lock();
    // SAFETY: serialised through ENV_LOCK, as `set_env`.
    unsafe { std::env::remove_var(key) };
}

/// A panic-safe, serialised environment override for one test scope.
///
/// While alive it holds [`ENV_LOCK`], so sibling tests calling [`set_env`], [`unset_env`] or
/// [`EnvGuard`] wait instead of racing the mutation. `Drop` restores every touched variable to
/// its previous value (or removes it) even when the test panics (DFHARDEN-2.1).
pub struct EnvGuard {
    saved: Vec<(String, Option<std::ffi::OsString>)>,
    _lock: std::sync::MutexGuard<'static, ()>,
}

impl EnvGuard {
    pub fn new() -> Self {
        Self {
            saved: Vec::new(),
            _lock: env_lock(),
        }
    }

    fn remember(&mut self, key: &str) {
        if !self.saved.iter().any(|(name, _)| name == key) {
            self.saved.push((key.to_owned(), std::env::var_os(key)));
        }
    }

    pub fn set(&mut self, key: &str, value: &str) -> &mut Self {
        self.remember(key);
        // SAFETY: ENV_LOCK is held for the whole guard lifetime.
        unsafe { std::env::set_var(key, value) };
        self
    }

    pub fn unset(&mut self, key: &str) -> &mut Self {
        self.remember(key);
        // SAFETY: ENV_LOCK is held for the whole guard lifetime.
        unsafe { std::env::remove_var(key) };
        self
    }
}

impl Default for EnvGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        for (key, previous) in self.saved.drain(..).rev() {
            match previous {
                // SAFETY: ENV_LOCK is still held until this guard is dropped.
                Some(value) => unsafe { std::env::set_var(&key, value) },
                None => unsafe { std::env::remove_var(&key) },
            }
        }
    }
}

/// A stub Kubernetes API for the `ops.k8s_rollback` path: one Deployment at `current_revision`
/// whose previous ReplicaSet carries `previous_revision`, accepting the merge-patch that
/// restores its pod template. Returns the base URL and the PATCH counter.
pub async fn ops_rollback_stub(
    namespace: &str,
    deployment: &str,
    current_revision: u32,
    previous_revision: u32,
) -> (String, Arc<AtomicUsize>) {
    let namespace = namespace.to_owned();
    let deployment = deployment.to_owned();
    let document = Arc::new(std::sync::Mutex::new(json!({
        "kind": "Deployment",
        "apiVersion": "apps/v1",
        "metadata": {
            "name": deployment,
            "namespace": namespace,
            "annotations": { "deployment.kubernetes.io/revision": current_revision.to_string() },
        },
        "spec": {
            "replicas": 1,
            "template": {
                "metadata": { "labels": { "app": deployment } },
                "spec": { "containers": [{ "name": deployment, "image": "conveyor:failed" }] },
            },
        },
    })));
    let previous_template = json!({
        "metadata": { "labels": { "app": deployment } },
        "spec": { "containers": [{ "name": deployment, "image": "conveyor:previous" }] },
    });
    let replica_sets = json!({
        "items": [{
            "metadata": {
                "name": format!("{deployment}-previous"),
                "annotations": { "deployment.kubernetes.io/revision": previous_revision.to_string() },
                "ownerReferences": [{ "kind": "Deployment", "name": deployment }],
            },
            "spec": { "template": previous_template },
        }],
    });
    let patches = Arc::new(AtomicUsize::new(0));
    let counter = patches.clone();
    let doc_for_get = document.clone();
    let doc_for_patch = document.clone();
    let app = Router::new()
        .route(
            "/apis/apps/v1/namespaces/{namespace}/deployments/{deployment}",
            get({
                let doc = doc_for_get.clone();
                move || {
                    let doc = doc.clone();
                    async move {
                        let value = doc.lock().expect("deployment doc").clone();
                        axum::Json(value)
                    }
                }
            })
            .patch({
                let doc = doc_for_patch.clone();
                let counter = counter.clone();
                move |axum::Json(body): axum::Json<Value>| {
                    let doc = doc.clone();
                    let counter = counter.clone();
                    async move {
                        counter.fetch_add(1, Ordering::SeqCst);
                        let mut value = doc.lock().expect("deployment doc");
                        if let Some(template) = body.pointer("/spec/template")
                            && let Some(slot) = value.pointer_mut("/spec/template")
                        {
                            *slot = template.clone();
                        }
                        axum::Json(value.clone())
                    }
                }
            }),
        )
        .route(
            "/apis/apps/v1/namespaces/{namespace}/replicasets",
            get(move || {
                let replica_sets = replica_sets.clone();
                async move { axum::Json(replica_sets) }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind ops stub");
    let base = format!("http://{}", listener.local_addr().expect("ops stub addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, patches)
}
