//! The embedded migrations must produce the Python service's schema, and `migrate --baseline`
//! must stamp an already-schema'd database without touching it.

mod common;

use conveyor_inference_router::db;

const TABLES: [&str; 11] = [
    "canary_monitor_lease",
    "inference_call",
    "inference_laya_shadow",
    "policy_epoch",
    "prompt_canary_routing",
    "replay_invocation_log",
    "tenant_inference_policy",
    "tenant_inference_policy_version",
    "tenant_policy_audit",
    "tenant_provider",
    "tenant_provider_audit",
];

async fn applied(pool: &sqlx::PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations WHERE success")
        .fetch_one(pool)
        .await
        .expect("read the migration ledger")
}

/// @verify=RIR.9
#[tokio::test]
async fn migrate_creates_the_python_schema() {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");

    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name FROM information_schema.tables
          WHERE table_schema = 'public' ORDER BY 1",
    )
    .fetch_all(&database.pool)
    .await
    .expect("read the table list");

    for table in TABLES {
        assert!(
            tables.iter().any(|found| found == table),
            "missing {table}: {tables:?}"
        );
    }
    assert_eq!(applied(&database.pool).await, 22);

    // 0021: the observability columns exist as nullable integers.
    let columns: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT column_name::text, data_type::text, is_nullable::text
           FROM information_schema.columns
          WHERE table_schema = 'public'
            AND table_name = 'inference_call'
            AND column_name IN ('prompt_tokens', 'tool_count')
          ORDER BY column_name",
    )
    .fetch_all(&database.pool)
    .await
    .expect("read the observability columns");
    assert_eq!(
        columns,
        vec![
            (
                "prompt_tokens".to_owned(),
                "integer".to_owned(),
                "YES".to_owned()
            ),
            (
                "tool_count".to_owned(),
                "integer".to_owned(),
                "YES".to_owned()
            ),
        ]
    );
}

#[tokio::test]
async fn migrate_is_idempotent() {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("first migrate");
    db::migrate(&database.pool).await.expect("second migrate");
    assert_eq!(applied(&database.pool).await, 22);
}

#[tokio::test]
async fn the_ledger_keeps_its_constraints() {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");

    // The stream-status check is NOT VALID but still binds new rows.
    let rejected = sqlx::query(
        "INSERT INTO inference_call (requested_model, request_sha256, latency_ms, status, stream_status)
         VALUES ('m', repeat('a', 64), 1, 'ok', 'bogus')",
    )
    .execute(&database.pool)
    .await;
    assert!(
        rejected.is_err(),
        "an unknown stream_status must be refused"
    );

    // The route-hint check is NOT VALID too, and the three tier names are the whole vocabulary.
    let bad_hint = sqlx::query(
        "INSERT INTO inference_call (requested_model, request_sha256, latency_ms, status, route_hint)
         VALUES ('m', repeat('c', 64), 1, 'ok', 'tier-huge')",
    )
    .execute(&database.pool)
    .await;
    assert!(bad_hint.is_err(), "an unknown route_hint must be refused");
    sqlx::query(
        "INSERT INTO inference_call (requested_model, request_sha256, latency_ms, status, route_hint, route_hint_reason)
         VALUES ('m', repeat('d', 64), 1, 'ok', 'tier-small', 'short_prompt')",
    )
    .execute(&database.pool)
    .await
    .expect("a declared tier is accepted");

    // The request-id index is unique where the id is present.
    let duplicate = async {
        for _ in 0..2 {
            sqlx::query(
                "INSERT INTO inference_call (requested_model, request_sha256, latency_ms, status, request_id)
                 VALUES ('m', repeat('b', 64), 1, 'ok', '018f3d5e-0000-7000-8000-000000000000')",
            )
            .execute(&database.pool)
            .await?;
        }
        Ok::<(), sqlx::Error>(())
    }
    .await;
    assert!(duplicate.is_err(), "request_id must be unique");

    // ── inference_laya_shadow (0018): an answer XOR an error, level 1..=3 ────────────────
    let answer = sqlx::query(
        "INSERT INTO inference_laya_shadow
            (request_sha256, laya_level, laya_probabilities, laya_confidence, laya_latency_ms, laya_model)
         VALUES (repeat('e', 64), 2, '{\"1\":0.1,\"2\":0.8,\"3\":0.1}'::jsonb, 0.8, 200, 'jev-latest')",
    )
    .execute(&database.pool)
    .await;
    assert!(
        answer.is_ok(),
        "a level answer must be accepted: {answer:?}"
    );

    let error_only = sqlx::query(
        "INSERT INTO inference_laya_shadow (request_sha256, laya_error, laya_latency_ms, laya_model)
         VALUES (repeat('f', 64), 'timeout', 3000, 'jev-latest')",
    )
    .execute(&database.pool)
    .await;
    assert!(
        error_only.is_ok(),
        "an error row must be accepted: {error_only:?}"
    );

    let both = sqlx::query(
        "INSERT INTO inference_laya_shadow
            (request_sha256, laya_level, laya_error, laya_latency_ms, laya_model)
         VALUES (repeat('a', 64), 1, 'timeout', 10, 'jev-latest')",
    )
    .execute(&database.pool)
    .await;
    assert!(both.is_err(), "a row cannot be both an answer and an error");

    let neither = sqlx::query(
        "INSERT INTO inference_laya_shadow (request_sha256, laya_latency_ms, laya_model)
         VALUES (repeat('b', 64), 10, 'jev-latest')",
    )
    .execute(&database.pool)
    .await;
    assert!(neither.is_err(), "a row must be an answer or an error");

    let out_of_range = sqlx::query(
        "INSERT INTO inference_laya_shadow (request_sha256, laya_level, laya_latency_ms, laya_model)
         VALUES (repeat('c', 64), 4, 10, 'jev-latest')",
    )
    .execute(&database.pool)
    .await;
    assert!(
        out_of_range.is_err(),
        "a level outside 1..=3 must be refused"
    );

    let bad_hint = sqlx::query(
        "INSERT INTO inference_laya_shadow
            (request_sha256, route_hint, laya_level, laya_latency_ms, laya_model)
         VALUES (repeat('d', 64), 'tier-huge', 1, 10, 'jev-latest')",
    )
    .execute(&database.pool)
    .await;
    assert!(bad_hint.is_err(), "an unknown route_hint must be refused");

    // The calibration view exists and is queryable (its join is exercised by the write-path
    // tests; here the schema itself is the subject).
    let view_rows: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_laya_calibration")
        .fetch_one(&database.pool)
        .await
        .expect("the calibration view queries");
    assert_eq!(view_rows, 2, "the view sees the two accepted rows");
}

/// @verify=LSR-1.2
#[tokio::test]
async fn the_shadow_table_is_unique_per_request_sha_and_carries_tool_columns() {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");

    let sha = "1".repeat(64);
    let tool_row = sqlx::query(
        "INSERT INTO inference_laya_shadow
            (request_sha256, laya_error, laya_latency_ms, laya_model, tool_count, tool_names)
         VALUES ($1, 'abstain_tools', 0, 'jev-latest', 2, '[\"lookup\",\"fetch\"]'::jsonb)",
    )
    .bind(&sha)
    .execute(&database.pool)
    .await;
    assert!(
        tool_row.is_ok(),
        "a structured tool abstain row must be accepted: {tool_row:?}"
    );

    // A second row with the same fingerprint is refused by the unique index (0022).
    let duplicate = sqlx::query(
        "INSERT INTO inference_laya_shadow (request_sha256, laya_error, laya_latency_ms, laya_model)
         VALUES ($1, 'timeout', 10, 'jev-latest')",
    )
    .bind(&sha)
    .execute(&database.pool)
    .await;
    assert!(
        duplicate.is_err(),
        "a duplicate request_sha256 must be refused by the unique index"
    );

    // The tool pair constraint: both columns are present together, and tool_names is an array.
    let half_pair = sqlx::query(
        "INSERT INTO inference_laya_shadow
            (request_sha256, laya_error, laya_latency_ms, laya_model, tool_count)
         VALUES (repeat('2', 64), 'abstain_tools', 0, 'jev-latest', 1)",
    )
    .execute(&database.pool)
    .await;
    assert!(
        half_pair.is_err(),
        "tool_count without tool_names must be refused"
    );

    let non_array = sqlx::query(
        "INSERT INTO inference_laya_shadow
            (request_sha256, laya_error, laya_latency_ms, laya_model, tool_count, tool_names)
         VALUES (repeat('3', 64), 'abstain_tools', 0, 'jev-latest', 1, '{\"name\":\"lookup\"}'::jsonb)",
    )
    .execute(&database.pool)
    .await;
    assert!(
        non_array.is_err(),
        "tool_names must be a JSON array, not an object"
    );

    // The calibration view exposes the tool columns after the 0022 recreate.
    let view_row: Option<(Option<i32>, Option<serde_json::Value>)> = sqlx::query_as(
        "SELECT tool_count, tool_names FROM inference_laya_calibration WHERE request_sha256 = $1",
    )
    .bind(&sha)
    .fetch_optional(&database.pool)
    .await
    .expect("the calibration view queries");
    let (tool_count, tool_names) = view_row.expect("the tool row is in the view");
    assert_eq!(tool_count, Some(2));
    assert_eq!(tool_names, Some(serde_json::json!(["lookup", "fetch"])));
}

#[tokio::test]
async fn baseline_refuses_a_database_without_alembic_version() {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");
    let error = db::baseline(&database.pool)
        .await
        .expect_err("a Rust-schema database is not a Python-schema database");
    assert!(
        matches!(error, db::BaselineError::NoAlembicVersion),
        "{error}"
    );
}

#[tokio::test]
async fn baseline_refuses_a_different_alembic_head() {
    let database = common::fresh().await;
    sqlx::query("CREATE TABLE alembic_version (version_num varchar(32) PRIMARY KEY)")
        .execute(&database.pool)
        .await
        .expect("alembic_version");
    sqlx::query("INSERT INTO alembic_version (version_num) VALUES ('0012_call_traffic_source')")
        .execute(&database.pool)
        .await
        .expect("insert the head");

    let error = db::baseline(&database.pool)
        .await
        .expect_err("a schema behind the translated head must be refused");
    assert!(
        matches!(error, db::BaselineError::NotAtHead { .. }),
        "{error}"
    );
}

#[tokio::test]
async fn baseline_stamps_the_live_schema_without_running_ddl() {
    let database = common::fresh().await;
    sqlx::query("CREATE TABLE alembic_version (version_num varchar(32) PRIMARY KEY)")
        .execute(&database.pool)
        .await
        .expect("alembic_version");
    sqlx::query("INSERT INTO alembic_version (version_num) VALUES ('0016_inference_call_policy')")
        .execute(&database.pool)
        .await
        .expect("insert the head");

    let stamped = db::baseline(&database.pool).await.expect("baseline");
    assert_eq!(stamped, 22);
    // NOTE: 0017+ are Rust-only (post the translated alembic head). baseline stamps them WITHOUT
    // running its DDL, so this synthetic database claims the columns exist when they do not --
    // the reason `migrate --baseline` must never be run on a pre-0017 copy of the Python schema.
    // The live database is migrated with plain `migrate`, which runs 0017's DDL.

    // The stamp is what makes the cutover safe: migrate must now be a no-op that neither
    // re-runs DDL nor fails on tables it did not create.
    db::migrate(&database.pool)
        .await
        .expect("a stamped database is already migrated");
    assert_eq!(applied(&database.pool).await, 22);

    // Baseline ran no DDL: the app tables are still absent (they belong to the live database).
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name FROM information_schema.tables
          WHERE table_schema = 'public' ORDER BY 1",
    )
    .fetch_all(&database.pool)
    .await
    .expect("read the table list");
    assert!(!tables.iter().any(|table| table == "inference_call"));
}
