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

const TRANCHES_MIGRATION: &str =
    include_str!("../../../migrations/0239_project_tranche_membership_backfill.sql");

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

async fn project_with_tranche(
    pool: &PgPool,
    tenant: Uuid,
    programme: Uuid,
    key: &str,
    tranche: Option<Uuid>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id, project_type_code, tranche_id)
         VALUES ($1, $2, $3, $4, 'delivery', $5) RETURNING id",
    )
    .bind(tenant)
    .bind(key)
    .bind(format!("Project {key}"))
    .bind(programme)
    .bind(tranche)
    .fetch_one(pool)
    .await
    .expect("insert the project fixture")
}

async fn active_tranches(pool: &PgPool, tenant: Uuid, project: Uuid) -> Vec<Uuid> {
    sqlx::query_scalar(
        "SELECT tranche_id FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NULL
          ORDER BY effective_from, id",
    )
    .bind(tenant)
    .bind(project)
    .fetch_all(pool)
    .await
    .expect("read active tranche memberships")
}

async fn membership_count(pool: &PgPool, tenant: Uuid, project: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(tenant)
    .bind(project)
    .fetch_one(pool)
    .await
    .expect("count tranche memberships")
}

/// 0239 backfills one active membership per project with a non-null `tranche_id`, for every
/// tenant, under FORCE RLS as the schema owner; it never overwrites an existing membership and
/// is idempotent.
#[tokio::test]
async fn the_tranche_membership_backfill_runs_under_rls_and_is_idempotent() {
    // The prior release's schema: 0238 applied, 0239 not yet.
    let db = support::TestDb::fresh_at(238).await;
    let a = support::seed_tenant(&db.super_pool, "tranche-backfill-a").await;
    let b = support::seed_tenant(&db.super_pool, "tranche-backfill-b").await;
    let tranche_one: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number)
         VALUES ($1, $2, 1) RETURNING id",
    )
    .bind(a.tenant)
    .bind(a.programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("tranche one");
    let tranche_two: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number)
         VALUES ($1, $2, 2) RETURNING id",
    )
    .bind(a.tenant)
    .bind(a.programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("tranche two");
    let b_tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number)
         VALUES ($1, $2, 1) RETURNING id",
    )
    .bind(b.tenant)
    .bind(b.programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("tenant b tranche");

    // The seeded project carries the tranche column but no membership.
    sqlx::query("UPDATE project SET tranche_id = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(a.tenant)
        .bind(a.project)
        .bind(tranche_one)
        .execute(&db.super_pool)
        .await
        .expect("bind the seeded project's tranche");
    // A project with no tranche is skipped.
    let untranched =
        project_with_tranche(&db.super_pool, a.tenant, a.programme, "NO-TRANCHE", None).await;
    // An existing active membership is never overwritten, even if the column disagrees.
    let existing_active = project_with_tranche(
        &db.super_pool,
        a.tenant,
        a.programme,
        "EXISTING-ACTIVE",
        Some(tranche_one),
    )
    .await;
    sqlx::query(
        "INSERT INTO project_tranche_membership
             (tenant_id, project_id, tranche_id, effective_from)
         VALUES ($1, $2, $3, current_date)",
    )
    .bind(a.tenant)
    .bind(existing_active)
    .bind(tranche_two)
    .execute(&db.super_pool)
    .await
    .expect("existing active membership");
    // A closed history row does not block a new active row.
    let with_history = project_with_tranche(
        &db.super_pool,
        a.tenant,
        a.programme,
        "WITH-HISTORY",
        Some(tranche_one),
    )
    .await;
    sqlx::query(
        "INSERT INTO project_tranche_membership
             (tenant_id, project_id, tranche_id, effective_from, effective_to)
         VALUES ($1, $2, $3, current_date - 2, current_date - 1)",
    )
    .bind(a.tenant)
    .bind(with_history)
    .bind(tranche_two)
    .execute(&db.super_pool)
    .await
    .expect("closed history row");
    // Tenant b's project, proving the backfill covers every tenant, not only the first.
    sqlx::query("UPDATE project SET tranche_id = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(b.tenant)
        .bind(b.project)
        .bind(b_tranche)
        .execute(&db.super_pool)
        .await
        .expect("bind tenant b's project tranche");

    // The backfill runs as the non-bypass schema owner, under FORCE RLS.
    sqlx::raw_sql(TRANCHES_MIGRATION)
        .execute(&db.owner)
        .await
        .expect("apply the 0239 backfill under FORCE RLS");

    assert_eq!(
        active_tranches(&db.super_pool, a.tenant, a.project).await,
        vec![tranche_one],
        "a project with a tranche_id and no active membership gets one"
    );
    let effective_today: bool = sqlx::query_scalar(
        "SELECT effective_from = current_date
           FROM project_tranche_membership
          WHERE tenant_id = $1 AND project_id = $2 AND effective_to IS NULL",
    )
    .bind(a.tenant)
    .bind(a.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("effective_from");
    assert!(effective_today, "the backfilled membership starts today");
    assert_eq!(
        membership_count(&db.super_pool, a.tenant, untranched).await,
        0,
        "a project without a tranche_id is untouched"
    );
    assert_eq!(
        active_tranches(&db.super_pool, a.tenant, existing_active).await,
        vec![tranche_two],
        "an existing active membership is not overwritten"
    );
    assert_eq!(
        membership_count(&db.super_pool, a.tenant, existing_active).await,
        1,
        "the existing membership is not duplicated"
    );
    assert_eq!(
        active_tranches(&db.super_pool, a.tenant, with_history).await,
        vec![tranche_one],
        "a project with only a closed membership gets the active row"
    );
    assert_eq!(
        membership_count(&db.super_pool, a.tenant, with_history).await,
        2,
        "the closed history row is preserved"
    );
    assert_eq!(
        active_tranches(&db.super_pool, b.tenant, b.project).await,
        vec![b_tranche],
        "every tenant is backfilled"
    );

    // Idempotence: a second run inserts nothing.
    sqlx::raw_sql(TRANCHES_MIGRATION)
        .execute(&db.owner)
        .await
        .expect("re-apply the 0239 backfill");
    assert_eq!(
        membership_count(&db.super_pool, a.tenant, a.project).await,
        1,
        "a second run does not duplicate the active membership"
    );
    assert_eq!(
        membership_count(&db.super_pool, a.tenant, with_history).await,
        2,
        "a second run leaves the history untouched"
    );
    assert_eq!(
        active_tranches(&db.super_pool, a.tenant, existing_active).await,
        vec![tranche_two],
        "a second run leaves the existing active membership unchanged"
    );

    // FORCE RLS is restored on both tables after the owner-run backfill.
    let forced: Vec<(String, bool)> = sqlx::query_as(
        "SELECT relname, relforcerowsecurity
           FROM pg_class
          WHERE relname IN ('project', 'project_tranche_membership')
          ORDER BY relname",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("read row-security flags");
    assert_eq!(
        forced,
        vec![
            ("project".to_owned(), true),
            ("project_tranche_membership".to_owned(), true),
        ],
        "the migration restores FORCE RLS on both tables"
    );
}
