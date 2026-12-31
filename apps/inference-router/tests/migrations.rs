//! The embedded migrations must produce the Python service's schema, and `migrate --baseline`
//! must stamp an already-schema'd database without touching it.

use crate::common;

use conveyor_inference_router::db;

const TABLES: [&str; 18] = [
    "canary_monitor_lease",
    "inference_call",
    "inference_laya_decision",
    "inference_laya_lease",
    "inference_laya_policy",
    "inference_laya_policy_default",
    "inference_laya_policy_default_history",
    "inference_laya_policy_history",
    "inference_laya_shadow",
    "inference_quality_sample",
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

async fn insert_test_shadow_row(
    pool: &sqlx::PgPool,
    tenant: &str,
    sha: &str,
    rubric_version: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO inference_laya_shadow
            (tenant_id, request_sha256, traffic_class, rubric_version, prompt_version,
             laya_model, laya_answer, laya_latency_ms)
         VALUES ($1::text::uuid, $2, 'tool_free_short', $3, 'laya_state_v2', 'jev-latest',
                 '{}'::jsonb, 1)",
    )
    .bind(tenant)
    .bind(sha)
    .bind(rubric_version)
    .execute(pool)
    .await
    .map(|_| ())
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
    assert_eq!(applied(&database.pool).await, 28);

    // 0021 + 0023: the observability columns exist as nullable integers.
    let columns: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT column_name::text, data_type::text, is_nullable::text
           FROM information_schema.columns
          WHERE table_schema = 'public'
            AND table_name = 'inference_call'
            AND column_name IN ('prompt_tokens', 'tool_count', 'completion_tokens', 'ttft_ms', 'finish_reason')
          ORDER BY column_name",
    )
    .fetch_all(&database.pool)
    .await
    .expect("read the observability columns");
    assert_eq!(
        columns,
        vec![
            (
                "completion_tokens".to_owned(),
                "integer".to_owned(),
                "YES".to_owned()
            ),
            (
                "finish_reason".to_owned(),
                "text".to_owned(),
                "YES".to_owned()
            ),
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
            ("ttft_ms".to_owned(), "integer".to_owned(), "YES".to_owned()),
        ]
    );
}

#[tokio::test]
async fn migrate_is_idempotent() {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("first migrate");
    db::migrate(&database.pool).await.expect("second migrate");
    assert_eq!(applied(&database.pool).await, 28);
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

    // ── inference_laya_shadow (0023): tenant-scoped, versioned, answer/error/skip required ─────
    let answer = sqlx::query(
        "INSERT INTO inference_laya_shadow
            (tenant_id, request_sha256, traffic_class, rubric_version, prompt_version, laya_model,
             laya_answer, laya_latency_ms)
         VALUES ('018f3d5e-0000-7000-8000-000000000001', repeat('e', 64), 'tool_free_short',
                 'small_safe_corroborated_v1', 'laya_state_v2', 'jev-latest', '{}'::jsonb, 200)",
    )
    .execute(&database.pool)
    .await;
    assert!(answer.is_ok(), "an answer row must be accepted: {answer:?}");

    let error_only = sqlx::query(
        "INSERT INTO inference_laya_shadow
            (tenant_id, request_sha256, traffic_class, rubric_version, prompt_version, laya_model,
             laya_error, laya_latency_ms)
         VALUES ('018f3d5e-0000-7000-8000-000000000001', repeat('f', 64), 'tool_free_long',
                 'small_safe_corroborated_v1', 'laya_state_v2', 'jev-latest', 'timeout', 3000)",
    )
    .execute(&database.pool)
    .await;
    assert!(
        error_only.is_ok(),
        "an error row must be accepted: {error_only:?}"
    );

    let neither = sqlx::query(
        "INSERT INTO inference_laya_shadow
            (tenant_id, request_sha256, traffic_class, rubric_version, prompt_version, laya_model,
             laya_latency_ms)
         VALUES ('018f3d5e-0000-7000-8000-000000000001', repeat('a', 64), 'tool_free_short',
                 'small_safe_corroborated_v1', 'laya_state_v2', 'jev-latest', 10)",
    )
    .execute(&database.pool)
    .await;
    assert!(
        neither.is_err(),
        "a row must carry an answer, an error or a skip reason"
    );

    let bad_class = sqlx::query(
        "INSERT INTO inference_laya_shadow
            (tenant_id, request_sha256, traffic_class, rubric_version, prompt_version, laya_model,
             laya_error, laya_latency_ms)
         VALUES ('018f3d5e-0000-7000-8000-000000000001', repeat('b', 64), 'tool_heavy',
                 'small_safe_corroborated_v1', 'laya_state_v2', 'jev-latest', 'timeout', 10)",
    )
    .execute(&database.pool)
    .await;
    assert!(
        bad_class.is_err(),
        "an unknown traffic class must be refused"
    );

    let bad_hint = sqlx::query(
        "INSERT INTO inference_laya_shadow
            (tenant_id, request_sha256, traffic_class, route_hint, rubric_version, prompt_version,
             laya_model, laya_error, laya_latency_ms)
         VALUES ('018f3d5e-0000-7000-8000-000000000001', repeat('d', 64), 'tool_free_short',
                 'tier-huge', 'small_safe_corroborated_v1', 'laya_state_v2', 'jev-latest', 'timeout', 10)",
    )
    .execute(&database.pool)
    .await;
    assert!(bad_hint.is_err(), "an unknown route_hint must be refused");

    let view_rows: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_laya_calibration")
        .fetch_one(&database.pool)
        .await
        .expect("the calibration view queries");
    assert_eq!(view_rows, 2, "the view sees the two accepted rows");
}

/// @verify=LAYAF-1.2
#[tokio::test]
async fn the_laya_enabler_schema_drops_legacy_rows_and_is_tenant_scoped_indexed() {
    let database = common::fresh().await;
    let migrations_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    let mut files: Vec<(u32, std::path::PathBuf)> = std::fs::read_dir(&migrations_dir)
        .expect("read migrations dir")
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            if !name.ends_with(".sql") {
                return None;
            }
            let version: u32 = name.split('_').next()?.parse().ok()?;
            Some((version, entry.path()))
        })
        .collect();
    files.sort_by_key(|(version, _)| *version);
    for (version, path) in &files {
        if *version > 22 {
            continue;
        }
        let sql = std::fs::read_to_string(path).expect("read migration");
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql.as_str()))
            .execute(&database.pool)
            .await
            .unwrap_or_else(|error| panic!("migration {:?} failed: {error}", path));
    }
    let legacy = sqlx::query(
        "INSERT INTO inference_laya_shadow
            (request_sha256, laya_level, laya_probabilities, laya_confidence, laya_latency_ms, laya_model)
         VALUES (repeat('e', 64), 2, '{\"1\":0.1,\"2\":0.8,\"3\":0.1}'::jsonb, 0.8, 200, 'jev-latest')",
    )
    .execute(&database.pool)
    .await;
    assert!(legacy.is_ok(), "legacy 0022 row inserts: {legacy:?}");

    let path_23 = migrations_dir.join("0023_laya_enablers.sql");
    let sql_23 = std::fs::read_to_string(&path_23).expect("read 0023");
    sqlx::raw_sql(sqlx::AssertSqlSafe(sql_23.as_str()))
        .execute(&database.pool)
        .await
        .expect("0023 applies");

    let legacy_rows: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_laya_shadow")
        .fetch_one(&database.pool)
        .await
        .expect("count shadow rows");
    assert_eq!(legacy_rows, 0, "0023 drops the legacy shadow rows");

    let old_column: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM information_schema.columns
          WHERE table_name = 'inference_laya_shadow' AND column_name = 'laya_level'",
    )
    .fetch_one(&database.pool)
    .await
    .expect("read columns");
    assert_eq!(old_column, 0, "the legacy laila_level column is gone");

    let tenant_a = "018f3d5e-0000-7000-8000-000000000001";
    let tenant_b = "018f3d5e-0000-7000-8000-000000000002";
    let sha = "1".repeat(64);
    insert_test_shadow_row(&database.pool, tenant_a, &sha, "small_safe_corroborated_v1")
        .await
        .expect("tenant A row");
    insert_test_shadow_row(&database.pool, tenant_b, &sha, "small_safe_corroborated_v1")
        .await
        .expect("tenant B row with the same fingerprint");
    let duplicate =
        insert_test_shadow_row(&database.pool, tenant_a, &sha, "small_safe_corroborated_v1").await;
    assert!(duplicate.is_err(), "same tenant + version must collide");
    insert_test_shadow_row(&database.pool, tenant_a, &sha, "small_safe_corroborated_v2")
        .await
        .expect("a new rubric version appends history");

    let index_exists: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_indexes
          WHERE tablename = 'inference_call' AND indexname = 'ix_inference_call_request_lookup'",
    )
    .fetch_one(&database.pool)
    .await
    .expect("read indexes");
    assert_eq!(index_exists, 1, "the ledger join index exists");

    let mut tx = database.pool.begin().await.expect("begin explain tx");
    sqlx::query("SET LOCAL enable_seqscan = off")
        .execute(&mut *tx)
        .await
        .expect("disable seqscan");
    let plan: Vec<String> = sqlx::query_scalar(
        "EXPLAIN SELECT id FROM inference_call
          WHERE request_sha256 = repeat('a', 64)::char(64)
            AND tenant_id = '018f3d5e-0000-7000-8000-000000000001'::uuid
            AND created_at BETWEEN now() - interval '30 minutes' AND now() + interval '6 hours'",
    )
    .fetch_all(&mut *tx)
    .await
    .expect("explain");
    tx.rollback().await.expect("rollback explain tx");
    let plan_text = plan.join("\n");
    assert!(
        plan_text.contains("ix_inference_call_request_lookup"),
        "the calibration join must use the new index:\n{plan_text}"
    );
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
    assert_eq!(stamped, 28);
    // NOTE: 0017+ are Rust-only (post the translated alembic head). baseline stamps them WITHOUT
    // running its DDL, so this synthetic database claims the columns exist when they do not --
    // the reason `migrate --baseline` must never be run on a pre-0017 copy of the Python schema.
    // The live database is migrated with plain `migrate`, which runs 0017's DDL.

    // The stamp is what makes the cutover safe: migrate must now be a no-op that neither
    // re-runs DDL nor fails on tables it did not create.
    db::migrate(&database.pool)
        .await
        .expect("a stamped database is already migrated");
    assert_eq!(applied(&database.pool).await, 28);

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

/// @verify=layagolive.calibration
#[tokio::test]
async fn migration_0026_and_calibration_report() {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");

    let columns: Vec<(String, String, String, Option<String>)> = sqlx::query_as(
        "SELECT table_name::text, column_name::text, data_type::text, column_default
           FROM information_schema.columns
          WHERE table_schema = 'public'
            AND ((table_name = 'inference_quality_sample'
                  AND column_name IN ('request_excerpt', 'judge_attempts'))
              OR (table_name = 'inference_laya_shadow'
                  AND column_name = 'state_tokens_router_dropped'))
          ORDER BY table_name, column_name",
    )
    .fetch_all(&database.pool)
    .await
    .expect("read new columns");
    assert_eq!(columns.len(), 3, "{columns:?}");
    assert!(columns.iter().any(|(table, column, kind, _)| {
        table == "inference_quality_sample" && column == "request_excerpt" && kind == "text"
    }));
    assert!(columns.iter().any(|(table, column, kind, default)| {
        table == "inference_quality_sample"
            && column == "judge_attempts"
            && kind == "integer"
            && default.as_deref().is_some_and(|value| value.contains('0'))
    }));
    assert!(columns.iter().any(|(table, column, kind, _)| {
        table == "inference_laya_shadow"
            && column == "state_tokens_router_dropped"
            && kind == "integer"
    }));

    // Bounded judge attempts and non-negative router drops are enforced.
    let bad_attempts = sqlx::query(
        "INSERT INTO inference_quality_sample
            (tenant_id, traffic_class, request_sha256, arm, judge_attempts)
         VALUES ('018f3d5e-0000-7000-8000-000000000001', 'tool_free_short',
                 repeat('a', 64), 'candidate', 4)",
    )
    .execute(&database.pool)
    .await;
    assert!(bad_attempts.is_err(), "judge_attempts > 3 must be refused");
    let bad_drops = sqlx::query(
        "INSERT INTO inference_laya_shadow
            (tenant_id, request_sha256, traffic_class, rubric_version, prompt_version,
             laya_model, laya_answer, laya_latency_ms, state_tokens_router_dropped)
         VALUES ('018f3d5e-0000-7000-8000-000000000001', repeat('b', 64), 'tool_free_short',
                 'small_safe_corroborated_v1', 'laya_state_v3', 'jev-latest', '{}'::jsonb, 1, -1)",
    )
    .execute(&database.pool)
    .await;
    assert!(bad_drops.is_err(), "negative router drops must be refused");

    // Insert representative rows and run the full calibration report against the new schema.
    sqlx::query(
        "INSERT INTO inference_laya_shadow
            (tenant_id, request_sha256, traffic_class, rubric_version, prompt_version,
             laya_model, laya_answer, laya_latency_ms, state_tokens, state_tokens_dropped,
             state_tokens_router_dropped, truncated, tool_count)
         VALUES ('018f3d5e-0000-7000-8000-000000000001', repeat('c', 64), 'tool_bearing',
                 'small_safe_corroborated_tools_v1', 'laya_state_v3', 'jev-latest', '{}'::jsonb,
                 100, 17, 0, 9, true, 2)",
    )
    .execute(&database.pool)
    .await
    .expect("insert shadow row");
    sqlx::query(
        "INSERT INTO inference_quality_sample
            (tenant_id, traffic_class, request_sha256, arm, request_excerpt, response_text,
             judge_score, judge_attempts, judge_rubric_version, judge_model)
         VALUES ('018f3d5e-0000-7000-8000-000000000001', 'tool_bearing',
                 repeat('d', 64), 'candidate', 'QUESTION: hi', 'answer', 0.75, 1,
                 'laya_response_v2', 'local-llm')",
    )
    .execute(&database.pool)
    .await
    .expect("insert quality sample");
    let script = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/laya-calibration-report.sql"),
    )
    .expect("read calibration script");
    sqlx::raw_sql(sqlx::AssertSqlSafe(script.as_str()))
        .execute(&database.pool)
        .await
        .expect("calibration report runs on the 0026 schema");
}

/// @verify=layagolive.lock
#[test]
fn default_policy_routes_match_the_openapi_lock() {
    let served = serde_json::to_value(conveyor_inference_router::router::openapi())
        .expect("OpenAPI document serialises");
    conveyor_inference_router::contract::check(&served, conveyor_inference_router::router::ROUTES)
        .expect("served OpenAPI matches the embedded lock");
    let locked = conveyor_inference_router::contract::lock().expect("lock parses");
    let operations = conveyor_inference_router::contract::operations(&locked);
    for operation in [
        "GET /api/admin/laya-policies/default",
        "PUT /api/admin/laya-policies/default",
        "GET /api/admin/laya-policies/default/{traffic_class}",
        "PUT /api/admin/laya-policies/default/{traffic_class}",
        "GET /api/admin/laya-policies/default/{traffic_class}/history",
    ] {
        assert!(
            operations.contains(operation),
            "missing lock operation {operation}"
        );
    }
}
