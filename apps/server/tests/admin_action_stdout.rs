//! P1 (#3009): one-shot CLI commands log to stderr so stdout is exactly one JSON document.
//!
//! `cargo test -p conveyor-server --test admin_action_stdout`.

mod common;

use std::time::Duration;

use conveyor_store as store;
use uuid::Uuid;

/// @verify=CLIJSON.1 — a WARN log line emitted during `admin action invoke` lands on stderr and
/// stdout parses as exactly one JSON document.
#[tokio::test]
async fn action_invoke_stdout_is_one_json_document() {
    let db = common::TestDb::fresh().await;

    // The minimal dev-a fixture `projects.create` needs (the same one the other CLI/action
    // tests use): tenant, one active member, and the catalogue rows.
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
    store::seed::catalogue(&db.owner)
        .await
        .expect("the catalogue seed");

    let input_path = std::env::temp_dir().join(format!(
        "conveyor-admin-action-stdout-{}.json",
        Uuid::now_v7().simple()
    ));
    std::fs::write(&input_path, r#"{"title":"stdout purity"}"#).expect("write the action input");

    // A database condition that makes sqlx emit its slow-statement WARN: hold ACCESS EXCLUSIVE
    // on `tenant` so the CLI's first query (`SELECT id FROM tenant WHERE slug = $1`) blocks past
    // the 1 s slow-statement threshold.
    let mut lock = db.super_pool.acquire().await.expect("lock connection");
    sqlx::query("BEGIN")
        .execute(&mut *lock)
        .await
        .expect("begin the lock transaction");
    sqlx::query("LOCK TABLE tenant IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *lock)
        .await
        .expect("lock the tenant table");

    let child_url = db.runtime_url.clone();
    let child_input = input_path.clone();
    let child = tokio::task::spawn_blocking(move || {
        std::process::Command::new(env!("CARGO_BIN_EXE_conveyor"))
            .args([
                "admin",
                "action",
                "invoke",
                "--tenant",
                "dev-a",
                "--name",
                "projects.create",
                "--input",
            ])
            .arg(&child_input)
            .env("APP_ENV", "test")
            .env("APP_KEY", "conveyor")
            .env("DATABASE_URL", &child_url)
            .env("DATABASE_MIGRATE_URL", &child_url)
            .env("DATABASE_LISTEN_URL", &child_url)
            .env("RUST_LOG", "info")
            .output()
            .expect("run conveyor admin action invoke")
    });

    // Wait until the child is actually blocked on the lock, then hold it past the slow-statement
    // threshold before releasing it. This makes the WARN deterministic, not timing-luck.
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity \
             WHERE datname = current_database() \
               AND pid <> pg_backend_pid() \
               AND wait_event_type = 'Lock'",
        )
        .fetch_one(&db.super_pool)
        .await
        .expect("read pg_stat_activity");
        if waiting > 0 {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the CLI child never blocked on the tenant lock"
        );
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    tokio::time::sleep(Duration::from_millis(1_200)).await;
    sqlx::query("ROLLBACK")
        .execute(&mut *lock)
        .await
        .expect("release the lock");
    drop(lock);

    let output = child.await.expect("the CLI child task");
    let _ = std::fs::remove_file(&input_path);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "admin action invoke failed: status={} stdout={stdout:?} stderr={stderr:?}",
        output.status
    );

    let parsed: serde_json::Value =
        serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
            panic!("stdout is not one JSON document: {error}; stdout={stdout:?}; stderr={stderr:?}")
        });
    assert!(
        parsed.is_object(),
        "stdout carries the action's result document: {parsed}"
    );
    assert!(
        !stdout.contains("\"level\":\"WARN\"") && !stdout.contains("slow statement"),
        "no log line is written to stdout: {stdout:?}"
    );

    let warn_on_stderr = stderr
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .any(|line| {
            line.get("level").and_then(|level| level.as_str()) == Some("WARN")
                && line
                    .get("fields")
                    .and_then(|fields| fields.get("message"))
                    .and_then(|message| message.as_str())
                    .is_some_and(|message| message.contains("slow statement"))
        });
    assert!(
        warn_on_stderr,
        "the sqlx slow-statement WARN is written to stderr as JSON: {stderr:?}"
    );
}

/// @verify=CLIJSON.2 — the server and worker commands keep their JSON log subscriber on stdout;
/// the one-shot CLI commands write logs to stderr.
#[test]
fn serve_and_worker_keep_stdout_logs() {
    use conveyor_server::telemetry::{CommandKind, LogStream, log_stream_for};

    for command in [
        CommandKind::Serve,
        CommandKind::Worker,
        CommandKind::RecordWorker,
    ] {
        assert_eq!(
            log_stream_for(command),
            LogStream::Stdout,
            "{command:?} keeps the estate's JSON log pipeline on stdout"
        );
    }
    for command in [
        CommandKind::Migrate,
        CommandKind::Snapshot,
        CommandKind::Admin,
        CommandKind::Auth,
        CommandKind::Programme,
    ] {
        assert_eq!(
            log_stream_for(command),
            LogStream::Stderr,
            "{command:?} is a one-shot command and logs to stderr"
        );
    }
}

/// #3009: the record worker opens its pool with the bounded cap (`REFRESH.3` is tagged in
/// `crates/store/tests/pool.rs`, which proves the shared helper keeps the acquire timeout and
/// leaves the shared defaults untouched).
#[tokio::test]
async fn record_worker_pool_is_bounded() {
    let db = common::TestDb::fresh().await;
    let pool = conveyor_server::record_worker::connect_pool(&db.runtime_url)
        .await
        .expect("connect the record worker pool");
    assert_eq!(
        pool.options().get_max_connections(),
        conveyor_server::record_worker::POOL_CONNECTIONS,
        "the record worker uses the bounded pool cap"
    );
    assert!(
        conveyor_server::record_worker::POOL_CONNECTIONS < store::MAX_CONNECTIONS,
        "the bounded cap stays below the shared default"
    );
    pool.close().await;
}
