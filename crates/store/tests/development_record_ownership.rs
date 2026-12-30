#![forbid(unsafe_code)]
//! T6's delivery record belongs to one service's database user (CON-07).
//!
//! Run as roles against a migrated Postgres, not read from source:
//!
//! * a login role that is not conveyor's is refused (`42501`) on every table T6 owns, for a read
//!   and for a write, and `conveyor_runtime` is the control that shows the same read works;
//! * `conveyor_runtime` scoped to one tenant sees that tenant's project and step and no other's.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use sqlx::{AssertSqlSafe, PgPool};
use support::{Seeded, TestDb, seed_tenant};
use uuid::Uuid;

/// Every table T6 creates (`migrations/0068_development_project.sql`, `0268_dev_gate_set.sql`).
const T6_TABLES: [&str; 4] = [
    "dev_gate_set",
    "development_closure",
    "development_project",
    "development_step",
];

/// The SQLSTATE of a refused statement, or `ran` when Postgres allowed it.
async fn sqlstate_as(pool: &PgPool, role: &str, statement: &str) -> String {
    let mut tx = pool.begin().await.expect("begin");
    sqlx::query(AssertSqlSafe(format!("SET LOCAL ROLE {role}")))
        .execute(&mut *tx)
        .await
        .expect("become the role");
    let outcome = sqlx::query(AssertSqlSafe(statement.to_owned()))
        .execute(&mut *tx)
        .await;
    tx.rollback().await.expect("roll back");
    match outcome {
        Ok(_) => "ran".to_owned(),
        Err(error) => error
            .as_database_error()
            .and_then(|refused| refused.code())
            .map_or_else(|| error.to_string(), |code| code.into_owned()),
    }
}

/// One development project with one step, as the superuser.
async fn seed_delivery(pool: &PgPool, seeded: &Seeded) {
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO development_project
             (tenant_id, project_id, repo, lane, implementer_id, acceptance_command)
         VALUES ($1, $2, 'nonagenticai/conveyor', 'issue/4121', $3, 'true') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(seeded.user)
    .fetch_one(pool)
    .await
    .expect("seed the development project");
    sqlx::query(
        "INSERT INTO development_step (tenant_id, development_project_id, step, evidence)
         VALUES ($1, $2, 'branch', '{}'::jsonb)",
    )
    .bind(seeded.tenant)
    .bind(project)
    .execute(pool)
    .await
    .expect("seed the step");
}

/// @verify=T6-WP1.4 — another service's role gets 42501 on every T6 table.
#[tokio::test]
async fn another_services_database_user_is_refused_on_every_t6_table() {
    let db = TestDb::fresh().await;
    // Roles are cluster-wide and tests share a server, so the name is unique and dropped below.
    let foreign = format!("other_service_{}", Uuid::now_v7().simple());
    sqlx::query(AssertSqlSafe(format!("CREATE ROLE {foreign} LOGIN")))
        .execute(&db.super_pool)
        .await
        .expect("create another service's user");

    let mut answers = Vec::new();
    for table in T6_TABLES {
        let read = format!("SELECT count(*) FROM {table}");
        let write = format!("DELETE FROM {table}");
        answers.push((
            table,
            sqlstate_as(&db.super_pool, "conveyor_runtime", &read).await,
            sqlstate_as(&db.super_pool, &foreign, &read).await,
            sqlstate_as(&db.super_pool, &foreign, &write).await,
        ));
    }
    sqlx::query(AssertSqlSafe(format!("DROP ROLE {foreign}")))
        .execute(&db.super_pool)
        .await
        .expect("drop the other service's user");

    for (table, own_read, foreign_read, foreign_write) in answers {
        assert_eq!(own_read, "ran", "control: conveyor_runtime reads {table}");
        assert_eq!(
            foreign_read, "42501",
            "another service must not read {table}"
        );
        assert_eq!(
            foreign_write, "42501",
            "another service must not write {table}"
        );
    }
}

/// @verify=T6-WP1.5 — the runtime user scoped to one tenant sees only its rows.
#[tokio::test]
async fn the_t6_delivery_record_is_tenant_isolated_for_the_runtime_user() {
    let db = TestDb::fresh().await;
    let a = seed_tenant(&db.super_pool, "t6-own-a").await;
    let b = seed_tenant(&db.super_pool, "t6-own-b").await;
    seed_delivery(&db.super_pool, &a).await;
    seed_delivery(&db.super_pool, &b).await;

    let scope = TenantId::from_uuid(a.tenant).expect("a tenant id");
    let mut tx = begin_scoped(&db.runtime, scope).await.expect("scope to A");
    for table in ["development_project", "development_step"] {
        let everyone: i64 =
            sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
                .fetch_one(&db.super_pool)
                .await
                .expect("the superuser control");
        assert_eq!(everyone, 2, "control: both tenants have a {table} row");
        let tenants: Vec<Uuid> =
            sqlx::query_scalar(AssertSqlSafe(format!("SELECT tenant_id FROM {table}")))
                .fetch_all(&mut *tx)
                .await
                .expect("read as the runtime user");
        assert_eq!(tenants, vec![a.tenant], "A sees only its own {table} row");
    }
    tx.rollback().await.expect("roll back the read scope");
}
