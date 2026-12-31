//! The record worker's `conveyor snapshot` child gets its connection settings through the
//! environment (#4732). The real binary runs against a real Postgres.

use crate::common;

use std::path::{Path, PathBuf};

use conveyor_server::record_worker::{run_snapshot, snapshot_command};

const TENANT: &str = "child-env";

fn conveyor() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_conveyor"))
}

/// A private directory, removed when the test ends.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Self {
        let path =
            std::env::temp_dir().join(format!("child-env-{}", uuid::Uuid::now_v7().simple()));
        std::fs::create_dir_all(&path).expect("create the work dir");
        Self(path)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

async fn database() -> common::TestDb {
    let db = common::TestDb::fresh().await;
    sqlx::query("INSERT INTO tenant (slug, name) VALUES ($1, 'Child environment')")
        .bind(TENANT)
        .execute(&db.super_pool)
        .await
        .expect("seed a tenant");
    db
}

fn assert_pack_written(work: &Dir) {
    let manifest = work.0.join("data/manifest.json");
    assert!(manifest.is_file(), "the child wrote its data pack");
}

/// CHILDENV.2: the child connects with the configured address and writes the pack.
#[tokio::test]
async fn the_child_writes_its_snapshot() {
    let db = database().await;
    let work = Dir::new();
    run_snapshot(conveyor(), &work.0, Some(&db.runtime_url), TENANT, &work.0)
        .expect("the snapshot child succeeds");
    assert_pack_written(&work);
}

/// CHILDENV.3: without a configured address the child reads the one it inherits. The variable is
/// set on this command only, because a test must not change the environment of its own process.
#[tokio::test]
async fn a_child_without_a_configured_address_uses_the_inherited_one() {
    let db = database().await;
    let work = Dir::new();
    let mut command = snapshot_command(conveyor(), &work.0, None, TENANT, &work.0);
    assert_eq!(
        command.get_envs().count(),
        0,
        "no address is set or removed"
    );
    let output = command
        .env("DATABASE_URL", &db.runtime_url)
        .output()
        .expect("start the child");
    assert!(output.status.success(), "the snapshot child succeeds");
    assert_pack_written(&work);
}

/// CHILDENV.4: whatever is wrong with the address, the worker's error does not repeat it.
#[tokio::test]
async fn a_failed_child_does_not_name_the_address() {
    const PASSWORD: &str = "made-up-pass";
    let db = database().await;
    let server = db
        .runtime_url
        .rsplit_once('@')
        .expect("the test address has credentials")
        .1;
    for (case, address) in [
        (
            "refused password",
            format!("postgres://conveyor_runtime:{PASSWORD}@{server}"),
        ),
        (
            "unreachable server",
            format!("postgres://someone:{PASSWORD}@127.0.0.1:1/records"),
        ),
        (
            "malformed port",
            format!("postgres://someone:{PASSWORD}@db.example:port/records"),
        ),
        (
            "unknown setting",
            format!("postgres://someone:{PASSWORD}@127.0.0.1:1/records?sslmode=wrong"),
        ),
        (
            "no scheme",
            format!("someone:{PASSWORD}@db.example/records"),
        ),
    ] {
        let work = Dir::new();
        let error = run_snapshot(conveyor(), &work.0, Some(&address), TENANT, &work.0)
            .expect_err("the snapshot child fails");
        assert!(
            error.starts_with("conveyor snapshot exited"),
            "{case}: the child ran and failed"
        );
        assert!(
            !error.contains(PASSWORD),
            "{case}: the error holds the password"
        );
        assert!(
            !error.contains(&address),
            "{case}: the error holds the address"
        );
    }
}
