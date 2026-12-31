//! RLS on all fourteen S03 tables: runtime isolation, the FORCE proof, and a forged write.
//!
//! `cargo test -p conveyor-store --test rls_domain -- --nocapture`.
//!
//! The four assertions per table (S03 §7):
//! 1. as `conveyor_runtime` scoped to A, only A's row is visible and none of B's;
//! 2. a forged `tenant_id = B` INSERT made under A's scope fails the policy's WITH CHECK;
//! 3. the schema **owner**, with no scope set, sees 0 rows — that is what FORCE buys;
//! 4. the superuser sees both rows — the positive control that the rows exist.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use sqlx::{AssertSqlSafe, PgConnection, PgPool};
use support::DOMAIN_TABLES;
use uuid::Uuid;

async fn count(pool: &PgPool, sql: String) -> i64 {
    sqlx::query_scalar(AssertSqlSafe(sql))
        .fetch_one(pool)
        .await
        .expect("count")
}

async fn count_tx(conn: &mut PgConnection, sql: String) -> i64 {
    sqlx::query_scalar(AssertSqlSafe(sql))
        .fetch_one(&mut *conn)
        .await
        .expect("count")
}

#[tokio::test]
async fn the_fourteen_domain_tables_isolate_runtime_owner_and_superuser() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "rls-a").await;
    let b = support::seed_tenant(&db.super_pool, "rls-b").await;
    let tenant_a = TenantId::from_uuid(a.tenant).expect("non-nil");

    // ── 4. superuser: both rows exist in every table ─────────────────────────────────────
    for table in DOMAIN_TABLES {
        let n = count(&db.super_pool, format!("SELECT count(*) FROM {table}")).await;
        assert_eq!(n, 2, "superuser must see both {table} rows, saw {n}");
    }

    // ── 3. owner (schema owner) with no scope: FORCE RLS shows nothing ──────────────────
    for table in DOMAIN_TABLES {
        let n = count(&db.owner, format!("SELECT count(*) FROM {table}")).await;
        assert_eq!(
            n, 0,
            "the owner must see 0 rows of {table} without a scope (FORCE); saw {n}"
        );
    }

    // ── 1. runtime scoped to A: exactly A's row, never B's ──────────────────────────────
    let mut tx = begin_scoped(&db.runtime, tenant_a)
        .await
        .expect("scope a transaction to A");
    for table in DOMAIN_TABLES {
        let total = count_tx(&mut tx, format!("SELECT count(*) FROM {table}")).await;
        assert_eq!(
            total, 1,
            "runtime scoped to A must see exactly one {table} row"
        );
        let foreign: i64 = {
            let sql = format!("SELECT count(*) FROM {table} WHERE tenant_id = $1");
            sqlx::query_scalar(AssertSqlSafe(sql))
                .bind(b.tenant)
                .fetch_one(&mut *tx)
                .await
                .expect("count B")
        };
        assert_eq!(foreign, 0, "B's {table} rows must be invisible to A");
    }
    tx.rollback().await.expect("roll back the read scope");

    // ── 2. forged tenant_id = B under A's scope is refused by WITH CHECK ────────────────
    let forged: [(&str, String); 14] = [
        (
            "programme",
            "INSERT INTO programme (tenant_id, name) VALUES ($1, 'forged')".to_owned(),
        ),
        (
            "project",
            "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'forged-key', 'forged')"
                .to_owned(),
        ),
        (
            "board",
            format!(
                "INSERT INTO board (tenant_id, project_id, name, position)
                 VALUES ($1, '{}', 'forged', 0)",
                b.project
            ),
        ),
        (
            "list",
            format!(
                "INSERT INTO list (tenant_id, board_id, name, position, kind)
                 VALUES ($1, '{}', 'forged', 0, 'active')",
                b.board
            ),
        ),
        (
            "card_type",
            "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'forged', 'forged')"
                .to_owned(),
        ),
        (
            "card",
            format!(
                "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
                 VALUES ($1, '{}', '{}', '{}', 'forged', 0)",
                b.board, b.list, b.card_type
            ),
        ),
        (
            "run",
            format!(
                "INSERT INTO run (tenant_id, project_id, status)
                 VALUES ($1, '{}', 'queued')",
                b.project
            ),
        ),
        (
            "approval",
            "INSERT INTO approval (tenant_id, gate, kind, status)
             VALUES ($1, 'forged-gate', 'gate', 'pending')"
                .to_owned(),
        ),
        (
            "approval_decision",
            format!(
                "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision)
                 VALUES ($1, '{}', '{}', 'approve')",
                b.approval, a.user
            ),
        ),
        (
            "governed_asset",
            "INSERT INTO governed_asset (tenant_id, kind, key, title)
             VALUES ($1, 'requirement', 'forged', 'forged')"
                .to_owned(),
        ),
        (
            "trace_link",
            format!(
                "INSERT INTO trace_link (tenant_id, from_type, from_id, to_type, to_id)
                 VALUES ($1, 'card', '{}', 'card', '{}')",
                Uuid::now_v7(),
                Uuid::now_v7()
            ),
        ),
        (
            "catalogue_entry",
            "INSERT INTO catalogue_entry (tenant_id, kind, code, label)
             VALUES ($1, 'gate', 'forged', 'forged')"
                .to_owned(),
        ),
        (
            "revision",
            format!(
                "INSERT INTO revision (tenant_id, entity_type, entity_id, seq, content_hash)
                 VALUES ($1, 'forged', '{}', 1, 'forged')",
                Uuid::now_v7()
            ),
        ),
        (
            "andon_state",
            "INSERT INTO andon_state (tenant_id, engaged) VALUES ($1, true)".to_owned(),
        ),
    ];

    for (table, sql) in forged {
        // A failed statement aborts its transaction, so each forged write gets its own.
        let mut tx = begin_scoped(&db.runtime, tenant_a)
            .await
            .expect("scope a transaction to A");
        let error = sqlx::query(AssertSqlSafe(sql))
            .bind(b.tenant)
            .execute(&mut *tx)
            .await
            .expect_err("a forged tenant_id must be refused");
        let code = match &error {
            sqlx::Error::Database(db) => db.code().map(|code| code.into_owned()),
            other => panic!("{table}: expected a database error, got {other:?}"),
        };
        println!("{table}: forged insert refused with SQLSTATE {code:?}");
        assert_eq!(
            code.as_deref(),
            Some("42501"),
            "{table}: the WITH CHECK policy must refuse the forged tenant_id, not a \
             constraint; got {error:?}"
        );
        tx.rollback().await.expect("roll back the nested scope");
    }

    // The read scope still saw only A after all the refusals.
    let mut tx = begin_scoped(&db.runtime, tenant_a)
        .await
        .expect("re-scope to A");
    let n = count_tx(&mut tx, "SELECT count(*) FROM programme".to_owned()).await;
    assert_eq!(n, 1, "no forged row was written");
    tx.rollback().await.expect("roll back");
}

/// T11 — the C0–C5 threshold configuration is tenant-isolated by the same policy as the domain.
// @verify=T11-RQ10.2
#[tokio::test]
async fn metric_thresholds_are_tenant_isolated() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "metric-a").await;
    let b = support::seed_tenant(&db.super_pool, "metric-b").await;
    for (tenant, level) in [(a.tenant, "C0"), (b.tenant, "C1")] {
        sqlx::query(
            "INSERT INTO metric_threshold (tenant_id, level, version, metrics)
             VALUES ($1, $2, 1, '{\"runs.total\": 0}')",
        )
        .bind(tenant)
        .bind(level)
        .execute(&db.super_pool)
        .await
        .expect("threshold");
    }

    let tenant_a = TenantId::from_uuid(a.tenant).expect("non-nil");
    let mut tx = begin_scoped(&db.runtime, tenant_a).await.expect("scope A");
    let levels: Vec<String> =
        sqlx::query_scalar("SELECT level FROM metric_threshold ORDER BY level")
            .fetch_all(&mut *tx)
            .await
            .expect("read A");
    assert_eq!(levels, vec!["C0"], "A sees only its own threshold");

    // A forged write under A's scope fails the policy's WITH CHECK.
    let forged = sqlx::query(
        "INSERT INTO metric_threshold (tenant_id, level, version, metrics)
         VALUES ($1, 'C2', 1, '{}')",
    )
    .bind(b.tenant)
    .execute(&mut *tx)
    .await;
    assert!(forged.is_err(), "a forged tenant_id must be refused");
    tx.rollback().await.expect("roll back");

    let n = count(
        &db.owner,
        "SELECT count(*) FROM metric_threshold".to_owned(),
    )
    .await;
    assert_eq!(n, 0, "the owner without a scope sees nothing (FORCE RLS)");
    let n = count(
        &db.super_pool,
        "SELECT count(*) FROM metric_threshold".to_owned(),
    )
    .await;
    assert_eq!(n, 2, "the superuser sees both rows");
}

/// The tables with no forced row-level security. Each is platform data with its reason in
/// `tenancy_allowlist` (docs/design/architecture/data-entities.json). `signup_approvals` is the
/// one with a `tenant_id` column: the signup queue exists before its tenant does.
const UNSCOPED_TABLES: [&str; 14] = [
    "_sqlx_migrations",
    "app_user",
    "commercial_price",
    "data_classification_class",
    "data_retention_class",
    "dependency_registry",
    "gate_kind",
    "host_registry",
    "master_entity",
    "platform_admin",
    "signup_approvals",
    "source_of_truth_matrix",
    "tenant",
    "worker_heartbeat",
];

/// Every table in `public` that the database does not isolate by tenant, with the reason: RLS is
/// off, RLS is not forced on the owner, no policy scopes reads or writes to
/// `app_current_tenant()`, or a policy open to the runtime role is unconditional.
async fn tables_without_tenant_isolation(pool: &PgPool) -> Vec<(String, String)> {
    sqlx::query_as(
        "WITH policy AS (
             SELECT polrelid, polcmd,
                    coalesce(pg_get_expr(polqual, polrelid), '') AS reads,
                    coalesce(pg_get_expr(polwithcheck, polrelid), '') AS writes,
                    polpermissive
                      AND (polroles = '{0}'
                           OR 'conveyor_runtime'::regrole::oid = ANY (polroles)) AS for_runtime
               FROM pg_policy
         ), judged AS (
             SELECT c.relname::text AS name,
                    CASE
                      WHEN NOT c.relrowsecurity THEN 'row-level security is off'
                      WHEN NOT c.relforcerowsecurity THEN 'row-level security is not forced'
                      WHEN NOT EXISTS (
                             SELECT 1 FROM policy p
                              WHERE p.polrelid = c.oid AND p.for_runtime
                                AND p.polcmd IN ('*', 'r')
                                AND p.reads = '(tenant_id = app_current_tenant())')
                        THEN 'no policy scopes reads to the tenant'
                      WHEN NOT EXISTS (
                             SELECT 1 FROM policy p
                              WHERE p.polrelid = c.oid AND p.for_runtime
                                AND p.polcmd IN ('*', 'a')
                                AND p.writes = '(tenant_id = app_current_tenant())')
                        THEN 'no policy scopes writes to the tenant'
                      WHEN EXISTS (
                             SELECT 1 FROM policy p
                              WHERE p.polrelid = c.oid AND p.for_runtime
                                AND 'true' IN (p.reads, p.writes))
                        THEN 'a policy admits every row'
                    END AS reason
               FROM pg_class c
              WHERE c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r', 'p')
         )
         SELECT name, reason FROM judged WHERE reason IS NOT NULL ORDER BY name COLLATE \"C\"",
    )
    .fetch_all(pool)
    .await
    .expect("read the row-level security catalogue")
}

/// The whole schema, not a list of tables: a new table is isolated by tenant or this names it.
/// Four planted tables, each with one defect, prove that the catalogue query can see a gap.
// @verify=T11-RQ14.4
#[tokio::test]
async fn every_table_forces_tenant_row_level_security_or_is_listed_as_platform_data() {
    let db = support::TestDb::fresh().await;

    let unscoped: Vec<String> = tables_without_tenant_isolation(&db.super_pool)
        .await
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        unscoped, UNSCOPED_TABLES,
        "a table is missing forced tenant isolation, or a listed one no longer needs its entry"
    );

    // The control: the same query names each planted table and says what it lacks.
    sqlx::raw_sql(
        "CREATE TABLE planted_a_off (tenant_id uuid NOT NULL);
         CREATE TABLE planted_b_unforced (tenant_id uuid NOT NULL);
         ALTER TABLE planted_b_unforced ENABLE ROW LEVEL SECURITY;
         CREATE POLICY tenant_isolation ON planted_b_unforced
             USING (tenant_id = app_current_tenant())
             WITH CHECK (tenant_id = app_current_tenant());
         CREATE TABLE planted_c_no_policy (tenant_id uuid NOT NULL);
         ALTER TABLE planted_c_no_policy ENABLE ROW LEVEL SECURITY;
         ALTER TABLE planted_c_no_policy FORCE ROW LEVEL SECURITY;
         CREATE TABLE planted_d_open (tenant_id uuid NOT NULL);
         ALTER TABLE planted_d_open ENABLE ROW LEVEL SECURITY;
         ALTER TABLE planted_d_open FORCE ROW LEVEL SECURITY;
         CREATE POLICY tenant_isolation ON planted_d_open
             USING (tenant_id = app_current_tenant())
             WITH CHECK (tenant_id = app_current_tenant());
         CREATE POLICY everyone ON planted_d_open FOR SELECT USING (true);",
    )
    .execute(&db.super_pool)
    .await
    .expect("plant four tables without tenant isolation");
    let planted: Vec<(String, String)> = tables_without_tenant_isolation(&db.super_pool)
        .await
        .into_iter()
        .filter(|(name, _)| name.starts_with("planted_"))
        .collect();
    let expected = [
        ("planted_a_off", "row-level security is off"),
        ("planted_b_unforced", "row-level security is not forced"),
        (
            "planted_c_no_policy",
            "no policy scopes reads to the tenant",
        ),
        ("planted_d_open", "a policy admits every row"),
    ]
    .map(|(name, reason)| (name.to_owned(), reason.to_owned()));
    assert_eq!(planted, expected);
}
