//! conveyor#1622: the terminal-reason backfill applies under FORCE RLS.
//!
//! 0134's UPDATE ran without a tenant GUC, and `architecture_contract` is FORCE ROW LEVEL
//! SECURITY on `app_current_tenant()`: as the non-bypass migrate role the policy matched zero
//! rows (measured live 2026-12-05 — ledger 134 applied, 0 of 68 rows filled). 0139 repeats the
//! same condition per tenant inside the migration's own transaction.
//!
//! The harness is the prior release's schema (`fresh_at(137)`, so 0139 is not yet applied), the
//! fixtures are superuser SQL (the positive control), and the migration SQL runs through
//! `db.owner` — `conveyor_migrate`, the schema owner, still subject to FORCE RLS.
//!
//! @verify=arch-rls-backfill.1 — the scenario below proves the fix under FORCE RLS.
//! @verify=arch-rls-backfill.2 — the live companion is deployment-gated:
//!   `bash scripts/ci/tests/architecture_record_invariants.sh supersession <fresh pack>`.
//!
//! `cargo test -p conveyor-store --test terminal_reason_backfill`.

#[path = "support/mod.rs"]
mod support;

use sqlx::PgPool;
use uuid::Uuid;

const MIGRATION: &str =
    include_str!("../../../migrations/0139_architecture_terminal_reason_rls.sql");
const REASON: &str = "superseded without a successor before the terminal-reason requirement; \
                      recorded by the conveyor#1575 repair";

/// One `architecture_contract` fixture.
struct Fixture<'a> {
    title: &'a str,
    status: &'a str,
    supersedes: Option<Uuid>,
    superseded_by: Option<Uuid>,
    terminal_reason: Option<&'a str>,
}

impl<'a> Fixture<'a> {
    fn new(title: &'a str, status: &'a str) -> Self {
        Self {
            title,
            status,
            supersedes: None,
            superseded_by: None,
            terminal_reason: None,
        }
    }

    fn supersedes(mut self, id: Uuid) -> Self {
        self.supersedes = Some(id);
        self
    }

    fn superseded_by(mut self, id: Uuid) -> Self {
        self.superseded_by = Some(id);
        self
    }

    fn reason(mut self, reason: &'a str) -> Self {
        self.terminal_reason = Some(reason);
        self
    }
}

/// Insert a fixture as the superuser with an explicit tenant.
async fn contract(pool: &PgPool, tenant: Uuid, project: Uuid, fixture: Fixture<'_>) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO architecture_contract
             (tenant_id, project_id, kind, phase_code, title, status, supersedes_id,
              superseded_by_id, terminal_reason)
         VALUES ($1, $2, 'statement_of_architecture_work', 'a', $3, $4, $5, $6, $7)
         RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .bind(fixture.title)
    .bind(fixture.status)
    .bind(fixture.supersedes)
    .bind(fixture.superseded_by)
    .bind(fixture.terminal_reason)
    .fetch_one(pool)
    .await
    .expect("insert an architecture_contract fixture")
}

async fn reason_of(pool: &PgPool, id: Uuid) -> Option<String> {
    sqlx::query_scalar("SELECT terminal_reason FROM architecture_contract WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .expect("read the terminal reason")
}

#[tokio::test]
async fn terminal_reason_backfill_applies_under_rls() {
    // The prior release's schema: 0134 applied, 0139 not yet.
    let db = support::TestDb::fresh_at(137).await;
    let a = support::seed_tenant(&db.super_pool, "tr-a").await;
    let b = support::seed_tenant(&db.super_pool, "tr-b").await;

    // Tenant a: the eligible row, a live row, a successor named by the pointer, a successor
    // named only from the other side, and a reason already recorded.
    let a_next = contract(
        &db.super_pool,
        a.tenant,
        a.project,
        Fixture::new("a next", "draft"),
    )
    .await;
    let a_fill = contract(
        &db.super_pool,
        a.tenant,
        a.project,
        Fixture::new("a fill", "superseded"),
    )
    .await;
    let a_live = contract(
        &db.super_pool,
        a.tenant,
        a.project,
        Fixture::new("a live", "live"),
    )
    .await;
    let a_with_pointer = contract(
        &db.super_pool,
        a.tenant,
        a.project,
        Fixture::new("a with pointer", "superseded").superseded_by(a_next),
    )
    .await;
    let a_with_side_pointer = contract(
        &db.super_pool,
        a.tenant,
        a.project,
        Fixture::new("a with side pointer", "superseded"),
    )
    .await;
    // The successor that names a_with_side_pointer from its own `supersedes_id`.
    let _a_side_successor = contract(
        &db.super_pool,
        a.tenant,
        a.project,
        Fixture::new("a side successor", "draft").supersedes(a_with_side_pointer),
    )
    .await;
    let a_recorded = contract(
        &db.super_pool,
        a.tenant,
        a.project,
        Fixture::new("a recorded", "superseded").reason("recorded earlier"),
    )
    .await;

    // Tenant b: the same defect, proving the loop covers every tenant, not just the first.
    let b_fill = contract(
        &db.super_pool,
        b.tenant,
        b.project,
        Fixture::new("b fill", "superseded"),
    )
    .await;

    // Negative control: the blind 0134 statement as the non-bypass owner matches zero rows.
    // It is filtered by the policy, never refused — the measured live failure mode.
    let bare = sqlx::query(
        "UPDATE architecture_contract c
            SET terminal_reason = 'the blind 0134 statement'
          WHERE c.status = 'superseded'
            AND c.superseded_by_id IS NULL
            AND NOT EXISTS (
                SELECT 1 FROM architecture_contract s
                 WHERE s.tenant_id = c.tenant_id AND s.supersedes_id = c.id
            )
            AND c.terminal_reason IS NULL",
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
        .expect("apply the 0139 backfill under FORCE RLS");

    assert_eq!(
        reason_of(&db.super_pool, a_fill).await.as_deref(),
        Some(REASON),
        "the eligible row in the first tenant is filled"
    );
    assert_eq!(
        reason_of(&db.super_pool, b_fill).await.as_deref(),
        Some(REASON),
        "the eligible row in the second tenant is filled (the loop, not the first tenant only)"
    );
    assert_eq!(
        reason_of(&db.super_pool, a_live).await,
        None,
        "a live row is untouched"
    );
    assert_eq!(
        reason_of(&db.super_pool, a_with_pointer).await,
        None,
        "a superseded row whose superseded_by_id names its successor is untouched"
    );
    assert_eq!(
        reason_of(&db.super_pool, a_with_side_pointer).await,
        None,
        "a superseded row named by a successor's supersedes_id is untouched"
    );
    assert_eq!(
        reason_of(&db.super_pool, a_recorded).await.as_deref(),
        Some("recorded earlier"),
        "an existing terminal reason is never overwritten"
    );

    // Idempotent: a second apply writes the same bytes.
    let before: Vec<(Uuid, Option<String>)> =
        sqlx::query_as("SELECT id, terminal_reason FROM architecture_contract ORDER BY id")
            .fetch_all(&db.super_pool)
            .await
            .expect("read every reason");
    sqlx::raw_sql(MIGRATION)
        .execute(&db.owner)
        .await
        .expect("re-apply the 0139 backfill");
    let after: Vec<(Uuid, Option<String>)> =
        sqlx::query_as("SELECT id, terminal_reason FROM architecture_contract ORDER BY id")
            .fetch_all(&db.super_pool)
            .await
            .expect("re-read every reason");
    assert_eq!(after, before, "the backfill is idempotent");
}
