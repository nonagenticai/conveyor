//! conveyor#1644: the programme-stage backfill applies under FORCE RLS.
//!
//! 0141's UPDATE ran without a tenant GUC, and `project` is FORCE ROW LEVEL SECURITY on
//! `app_current_tenant()`: as the non-bypass migrate role the policy matched zero rows
//! (measured live 2026-12-06 — ledger 141 applied, 52 of the nonagentic programme's 54 projects
//! still carried `meta.plateau`, and the Kata tenant's 53 projects carried a null stage).
//! 0142 repeats the same condition per tenant inside the migration's own transaction.
//!
//! The harness is the prior release's schema (`fresh_at(141)`, so 0142 is not yet applied), the
//! fixtures are superuser SQL (the positive control), and the migration SQL runs through
//! `db.owner` — `conveyor_migrate`, the schema owner, still subject to FORCE RLS.
//!
//! @verify=stage-backfill-per-tenant — the scenario below proves the fix under FORCE RLS.
//! @verify=stage-backfill-live — the live companion is deployment-gated:
//!   `sudo -u postgres psql -d conveyor -tAc "select count(*) from project where meta ? 'plateau'"`
//!   must return 0 after the image carrying 0142 deploys; the offline scenario below is its
//!   pre-deploy companion.
//!
//! `cargo test -p conveyor-store --test programme_stage_backfill`.

#[path = "support/mod.rs"]
mod support;

use sqlx::PgPool;
use uuid::Uuid;

const MIGRATION: &str = include_str!("../../../migrations/0142_project_stage_backfill_rls.sql");

/// Insert one extra project for a tenant, as the superuser.
async fn project(pool: &PgPool, seeded: &support::Seeded, key: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id, project_type_code, owner_user_id)
         VALUES ($1, $2, $3, $4, 'delivery', $5) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(key)
    .bind(format!("Project {key}"))
    .bind(seeded.programme)
    .bind(seeded.user)
    .fetch_one(pool)
    .await
    .expect("insert a project fixture")
}

/// Set a project's `meta.plateau` and `programme_stage` as the superuser.
async fn fit(pool: &PgPool, id: Uuid, plateau: Option<&str>, stage: Option<&str>) {
    sqlx::query(
        "UPDATE project
            SET meta = CASE WHEN $2::text IS NULL THEN '{\"track\":\"programme\"}'::jsonb
                            ELSE jsonb_build_object('track', 'programme', 'plateau', $2::text) END,
                programme_stage = $3
          WHERE id = $1",
    )
    .bind(id)
    .bind(plateau)
    .bind(stage)
    .execute(pool)
    .await
    .expect("fit the project fixture");
}

/// `(programme_stage, meta.plateau)` for one project.
async fn state(pool: &PgPool, id: Uuid) -> (Option<String>, Option<String>) {
    sqlx::query_as("SELECT programme_stage, meta->>'plateau' FROM project WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .expect("read the project")
}

#[tokio::test]
async fn programme_stage_backfill_applies_under_rls() {
    // The prior release's schema: 0141 applied, 0142 not yet.
    let db = support::TestDb::fresh_at(141).await;
    let a = support::seed_tenant(&db.super_pool, "stage-a").await;
    let b = support::seed_tenant(&db.super_pool, "stage-b").await;

    // Tenant a: the seeded project carries the known legacy value; a second project carries an
    // unknown value (reported, never mapped); a third carries no plateau at all.
    fit(&db.super_pool, a.project, Some("delivery"), None).await;
    let a_unknown = project(&db.super_pool, &a, "proj-a-unknown").await;
    fit(&db.super_pool, a_unknown, Some("legacy"), None).await;
    let a_plain = project(&db.super_pool, &a, "proj-a-plain").await;
    fit(&db.super_pool, a_plain, None, None).await;

    // Tenant b: the same defect, proving the loop covers every tenant, not just the first. One
    // row has the stage already set: the key is removed and the stage is not overwritten.
    fit(&db.super_pool, b.project, Some("capability"), None).await;
    let b_set = project(&db.super_pool, &b, "proj-b-set").await;
    fit(&db.super_pool, b_set, Some("definition"), Some("delivery")).await;

    // Negative control: the blind 0141 statement as the non-bypass owner matches zero rows.
    // It is filtered by the policy, never refused — the measured live failure mode.
    let bare = sqlx::query(
        "UPDATE project p
            SET programme_stage = p.meta->>'plateau'
          WHERE p.programme_stage IS NULL
            AND p.meta->>'plateau' IN ('definition', 'capability', 'delivery')",
    )
    .execute(&db.owner)
    .await
    .expect("the blind statement is filtered, not refused");
    assert_eq!(
        bare.rows_affected(),
        0,
        "without the tenant GUC the policy must match zero rows; it matched {}",
        bare.rows_affected()
    );

    // The fix: the migration's per-tenant DO block, executed as the non-bypass owner.
    sqlx::raw_sql(MIGRATION)
        .execute(&db.owner)
        .await
        .expect("apply the 0142 backfill under FORCE RLS");

    assert_eq!(
        state(&db.super_pool, a.project).await,
        (Some("delivery".to_owned()), None),
        "the first tenant's known value moves and the key is removed"
    );
    assert_eq!(
        state(&db.super_pool, b.project).await,
        (Some("capability".to_owned()), None),
        "the second tenant's known value moves (the loop, not the first tenant only)"
    );
    assert_eq!(
        state(&db.super_pool, b_set).await,
        (Some("delivery".to_owned()), None),
        "a stage already set is not overwritten, and its key is still removed"
    );
    assert_eq!(
        state(&db.super_pool, a_unknown).await,
        (None, Some("legacy".to_owned())),
        "an unknown value stays in meta and is never mapped"
    );
    assert_eq!(
        state(&db.super_pool, a_plain).await,
        (None, None),
        "a project with no plateau is untouched"
    );

    // Idempotence: a second apply changes nothing.
    sqlx::raw_sql(MIGRATION)
        .execute(&db.owner)
        .await
        .expect("re-apply the 0142 backfill");
    assert_eq!(
        state(&db.super_pool, a.project).await,
        (Some("delivery".to_owned()), None),
        "the second apply leaves the first tenant's state unchanged"
    );
    assert_eq!(
        state(&db.super_pool, b.project).await,
        (Some("capability".to_owned()), None),
        "the second apply leaves the second tenant's state unchanged"
    );
    assert_eq!(
        state(&db.super_pool, a_unknown).await,
        (None, Some("legacy".to_owned())),
        "a second apply leaves the unknown value in place"
    );
}
