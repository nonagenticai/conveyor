//! The server starts the public design view itself (#4729).

use crate::common;

use std::process::{Child, Command, Stdio};
use std::time::Duration;

/// A child `conveyor serve` that is killed on drop.
struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// @verify=DFRESH.22 — `conveyor serve` starts the first build of the view without any request. The
/// build is seen where it waits for a table that the test holds.
#[tokio::test(flavor = "multi_thread")]
async fn the_server_starts_the_public_view_without_a_visitor() {
    let db = common::TestDb::fresh().await;
    sqlx::query("INSERT INTO tenant (slug, name) VALUES ('public', 'Public')")
        .execute(&db.super_pool)
        .await
        .expect("the public tenant");
    let mut lock = db.super_pool.begin().await.expect("begin");
    sqlx::query("LOCK TABLE procedure IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *lock)
        .await
        .expect("the lock");
    let mut server = Server(
        Command::new(env!("CARGO_BIN_EXE_conveyor"))
            .arg("serve")
            .env("APP_ENV", "test")
            .env("APP_KEY", "conveyor")
            .env("BIND_ADDR", "127.0.0.1:0")
            .env("CONVEYOR_DEV_AUTH", "1")
            .env("CONVEYOR_PUBLIC_TENANT", "public")
            .env("DATABASE_URL", &db.runtime_url)
            .env("DATABASE_LISTEN_URL", &db.runtime_url)
            .env("DATABASE_MIGRATE_URL", &db.runtime_url)
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("spawn the conveyor server binary"),
    );
    let mut waiting = 0_i64;
    for _ in 0..300 {
        let exited = server.0.try_wait().expect("the server process");
        assert!(exited.is_none(), "the server stopped: {exited:?}");
        waiting = sqlx::query_scalar(
            "SELECT count(*) FROM pg_locks
              WHERE NOT granted AND relation = 'procedure'::regclass
                AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
        )
        .fetch_one(&db.super_pool)
        .await
        .expect("the waiting builds");
        if waiting > 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    assert_eq!(waiting, 1, "one build, and nobody asked for it");
    lock.rollback().await.expect("release");
}
