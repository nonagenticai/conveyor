//! #1257 (U8, D78): the portfolio schema — membership, the default placement and the scope.
//!
//! The fresh harness migrates before any fixture, so a tenant created here is a tenant created
//! after 0122/0123; that is exactly the case 0122's backfill does not cover and 0123's trigger
//! does. The backfill itself is the 0122 SQL.
//!
//! `cargo test -p conveyor-store --test portfolio_migration`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use sqlx::PgPool;
use uuid::Uuid;

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    match error {
        sqlx::Error::Database(database) => database.code().map(|code| code.into_owned()),
        _ => None,
    }
}

async fn bare_tenant(pool: &PgPool, slug: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $2) RETURNING id")
        .bind(slug)
        .bind(format!("Tenant {slug}"))
        .fetch_one(pool)
        .await
        .expect("insert the tenant")
}

#[tokio::test]
async fn the_trigger_places_unplaced_rows_in_the_default_portfolio() {
    let db = support::TestDb::fresh().await;
    let tenant = bare_tenant(&db.super_pool, "portfolio-trigger").await;

    let (programme, programme_portfolio): (Uuid, Uuid) = sqlx::query_as(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'P') RETURNING id, portfolio_id",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the programme");
    let default: Uuid =
        sqlx::query_scalar("SELECT id FROM portfolio WHERE tenant_id = $1 AND key = 'default'")
            .bind(tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("the trigger created the default portfolio");
    assert_eq!(programme_portfolio, default);

    let (_, project_portfolio): (Uuid, Uuid) = sqlx::query_as(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'TRIGGER', 'Project', $2) RETURNING id, portfolio_id",
    )
    .bind(tenant)
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the project");
    assert_eq!(
        project_portfolio, default,
        "a project under a programme follows the programme's portfolio"
    );
}

#[tokio::test]
async fn an_explicit_portfolio_is_preserved_and_a_bogus_one_is_refused() {
    let db = support::TestDb::fresh().await;
    let tenant = bare_tenant(&db.super_pool, "portfolio-explicit").await;
    let explicit: Uuid = sqlx::query_scalar(
        "INSERT INTO portfolio (tenant_id, key, name)
         VALUES ($1, 'explicit', 'Explicit') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the portfolio");

    let (_, returned): (Uuid, Uuid) = sqlx::query_as(
        "INSERT INTO programme (tenant_id, name, portfolio_id)
         VALUES ($1, 'E', $2) RETURNING id, portfolio_id",
    )
    .bind(tenant)
    .bind(explicit)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the placed programme");
    assert_eq!(
        returned, explicit,
        "the trigger leaves an explicit id alone"
    );

    let refused =
        sqlx::query("INSERT INTO programme (tenant_id, name, portfolio_id) VALUES ($1, 'B', $2)")
            .bind(tenant)
            .bind(Uuid::now_v7())
            .execute(&db.super_pool)
            .await;
    assert_eq!(
        refused.err().as_ref().and_then(sqlstate).as_deref(),
        Some("23503"),
        "a portfolio that does not exist is an FK refusal"
    );
}

#[tokio::test]
async fn the_membership_columns_are_not_null_without_the_trigger() {
    let db = support::TestDb::fresh().await;
    let tenant = bare_tenant(&db.super_pool, "portfolio-not-null").await;
    sqlx::query("ALTER TABLE programme DISABLE TRIGGER programme_default_portfolio")
        .execute(&db.super_pool)
        .await
        .expect("disable the trigger");

    let refused = sqlx::query("INSERT INTO programme (tenant_id, name) VALUES ($1, 'N')")
        .bind(tenant)
        .execute(&db.super_pool)
        .await;
    assert_eq!(
        refused.err().as_ref().and_then(sqlstate).as_deref(),
        Some("23502"),
        "portfolio_id is NOT NULL; the trigger is the only automatic placement"
    );
}

#[tokio::test]
async fn the_portfolio_scope_check_and_unique_index_are_rebuilt() {
    let db = support::TestDb::fresh().await;
    let tenant = bare_tenant(&db.super_pool, "portfolio-position").await;
    let first: Uuid = sqlx::query_scalar(
        "INSERT INTO portfolio (tenant_id, key, name) VALUES ($1, 'first', 'First') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("first portfolio");
    let second: Uuid = sqlx::query_scalar(
        "INSERT INTO portfolio (tenant_id, key, name) VALUES ($1, 'second', 'Second') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("second portfolio");

    for portfolio in [first, second] {
        sqlx::query(
            "INSERT INTO position (tenant_id, chain, scope_kind, portfolio_id, title)
             VALUES ($1, 'change', 'portfolio', $2, 'Portfolio seat')",
        )
        .bind(tenant)
        .bind(portfolio)
        .execute(&db.super_pool)
        .await
        .expect("two seats with the same title are distinct by portfolio");
    }

    let missing = sqlx::query(
        "INSERT INTO position (tenant_id, chain, scope_kind, title)
         VALUES ($1, 'change', 'portfolio', 'No row')",
    )
    .bind(tenant)
    .execute(&db.super_pool)
    .await;
    assert_eq!(
        missing.err().as_ref().and_then(sqlstate).as_deref(),
        Some("23514"),
        "a portfolio seat names its portfolio row and nothing else"
    );

    let wrong_row = sqlx::query(
        "INSERT INTO position (tenant_id, chain, scope_kind, programme_id, title)
         VALUES ($1, 'change', 'portfolio', $2, 'Wrong row')",
    )
    .bind(tenant)
    .bind(Uuid::now_v7())
    .execute(&db.super_pool)
    .await;
    assert_eq!(
        wrong_row.err().as_ref().and_then(sqlstate).as_deref(),
        Some("23514"),
        "a portfolio seat may not name a programme row"
    );
}

#[tokio::test]
async fn the_portfolio_table_is_tenant_isolated() {
    let db = support::TestDb::fresh().await;
    let mine = support::seed_tenant(&db.super_pool, "portfolio-rls-mine").await;
    let theirs = support::seed_tenant(&db.super_pool, "portfolio-rls-theirs").await;
    let tenant = TenantId::from_uuid(mine.tenant).expect("tenant");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let visible: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM portfolio")
        .fetch_all(&mut *tx)
        .await
        .expect("read the portfolio under RLS");
    tx.rollback().await.expect("roll back");
    assert_eq!(visible, vec![mine.portfolio]);
    assert!(
        !visible.contains(&theirs.portfolio),
        "another tenant's portfolio is invisible under FORCE RLS"
    );
}
