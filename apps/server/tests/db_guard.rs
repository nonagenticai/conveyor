//! The per-test database drop guard.
//!
//! The guard is armed the instant `CREATE DATABASE` succeeds, so a panic during setup — after the
//! CREATE, before the `TestDb` handle exists — unwinds through the guard and still drops the
//! database. Before this the guard only existed once the handle was built, so a setup panic
//! orphaned the database, and a `let _ =` on the drop hid a failed `DROP DATABASE`.

#[path = "common/mod.rs"]
mod common;

use sqlx::{AssertSqlSafe, PgPool};

/// Whether `name` still exists on the server at `base`.
///
/// A transient connection refusal is NOT "the database is absent". Under nextest every test is its
/// own process sharing one server (`max_connections=300`, see the ci workflow), so a momentary
/// refusal while another test creates or `DROP ... FORCE`s its database must not be read as a drop:
/// that false negative made `db-guard.2` fail once in 1643 tests (run 48145676912) even though
/// `TestDb::fresh` had just connected three pools and migrated the database microseconds earlier.
/// Retry the connect, then raise: once the server truly cannot be reached the failure is real and
/// is never reported as `false`.
async fn database_exists(base: &str, name: &str) -> bool {
    let admin = connect_with_retry(base).await;
    let present: i64 = sqlx::query_scalar("SELECT count(*) FROM pg_database WHERE datname = $1")
        .bind(name)
        .fetch_one(&admin)
        .await
        .expect("read pg_database");
    admin.close().await;
    present > 0
}

/// Connect to `base` for a catalog probe, riding over a momentary refusal.
async fn connect_with_retry(base: &str) -> PgPool {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        match PgPool::connect(base).await {
            Ok(admin) => return admin,
            Err(error) => {
                if std::time::Instant::now() > deadline {
                    panic!("could not connect to the test server to check a database: {error}");
                }
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            }
        }
    }
}

// @verify=db-guard.1
#[tokio::test]
async fn a_setup_panic_after_create_leaves_no_database() {
    // A live server (the one `fresh` uses), then a probe database created by hand.
    let db = common::TestDb::fresh().await;
    let base = db.server_base.clone();
    drop(db);

    let name = format!("conveyor_guard_probe_{}", uuid::Uuid::now_v7().simple());
    let admin = PgPool::connect(&base).await.expect("admin connection");
    sqlx::query(AssertSqlSafe(format!("CREATE DATABASE \"{name}\"")))
        .execute(&admin)
        .await
        .expect("create the probe database");
    admin.close().await;

    // A spawned task panicking is how a setup panic looks to the harness: its locals — the guard —
    // are dropped during unwinding, exactly as they are when `fresh` itself panics mid-setup.
    let probe_base = base.clone();
    let probe = name.clone();
    let outcome = tokio::spawn(async move {
        let _guard = common::DbGuard::new(&probe_base, &probe);
        panic!("simulated setup panic after CREATE DATABASE");
    })
    .await;
    assert!(outcome.is_err(), "the setup task must panic");

    assert!(
        !database_exists(&base, &name).await,
        "the guard must drop {name} after a setup panic"
    );
}

// @verify=db-guard.2
#[tokio::test]
async fn a_normal_test_still_drops_its_database() {
    let db = common::TestDb::fresh().await;
    let base = db.server_base.clone();
    let name = db.name.clone();
    let alive: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&db.super_pool)
        .await
        .expect("the handle's database answers");
    assert_eq!(
        alive, name,
        "the handle's connection names its own database"
    );
    drop(db);
    assert!(
        !database_exists(&base, &name).await,
        "dropping the handle drops {name}"
    );
}
