//! Issue #1258 P1 — the andon scope model and its migration.
//!
//! `cargo test -p conveyor-store --test andon_scope`
//!
//! P1.1: a tenant cord and a programme cord are distinct rows, each naming its scope.
//! P1.2: applying 0125 to a database holding the pre-0125 row backfills it to the tenant
//! scope (`scope_kind = 'tenant'`, `scope_id = NULL`).
//!
//! The harness's `fresh_at` applies only the migrations through the prior schema generation;
//! `seed_tenant` then writes the fixture (including its `andon_state` row) as the superuser,
//! and the test applies the real embedded migration over it.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::andon::{AndonScope, engage_scoped_tx, get_state_tx, release_scoped_tx};
use conveyor_store::begin_scoped;
use uuid::Uuid;

fn tenant_of(seed: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seed.tenant).expect("a seeded tenant id is non-nil")
}

/// @verify=P1.1 — a tenant and a local scope are distinct rows.
#[tokio::test]
async fn a_tenant_and_a_programme_scope_are_distinct_rows() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "andon-scope").await;
    let tenant = tenant_of(&seed);

    // ── engage the tenant-global cord: the fixture's row is updated, not duplicated ─────
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the tenant engage");
    let tenant_state = engage_scoped_tx(
        &mut tx,
        tenant,
        &AndonScope::tenant(),
        Some(seed.user),
        "tenant drill",
    )
    .await
    .expect("engage the tenant cord");
    tx.commit().await.expect("commit the tenant engage");
    assert!(tenant_state.engaged, "the tenant cord is engaged");
    assert_eq!(
        (tenant_state.scope_kind.as_str(), tenant_state.scope_id),
        ("tenant", None),
        "the tenant cord names the tenant scope and no scope row"
    );

    // ── engage a programme cord: a second row on the same tenant ────────────────────────
    let programme = AndonScope::scoped("programme", seed.programme);
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the programme engage");
    let programme_state = engage_scoped_tx(
        &mut tx,
        tenant,
        &programme,
        Some(seed.user),
        "programme drill",
    )
    .await
    .expect("engage the programme cord");
    tx.commit().await.expect("commit the programme engage");
    assert!(programme_state.engaged, "the programme cord is engaged");
    assert_eq!(
        (
            programme_state.scope_kind.as_str(),
            programme_state.scope_id
        ),
        ("programme", Some(seed.programme)),
        "the programme cord names its kind and its row"
    );

    // ── each reads back with its own scope columns ──────────────────────────────────────
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the reads");
    let tenant_read = get_state_tx(&mut tx, tenant, &AndonScope::tenant())
        .await
        .expect("read the tenant cord")
        .expect("the tenant row exists");
    let programme_read = get_state_tx(&mut tx, tenant, &programme)
        .await
        .expect("read the programme cord")
        .expect("the programme row exists");
    let never_engaged = get_state_tx(
        &mut tx,
        tenant,
        &AndonScope::scoped("project", seed.project),
    )
    .await
    .expect("read an unengaged scope");
    tx.rollback().await.expect("roll back the reads");
    assert_eq!(tenant_read.scope_id, None);
    assert_eq!(programme_read.scope_id, Some(seed.programme));
    assert!(
        tenant_read.engaged && programme_read.engaged,
        "both cords are engaged at once"
    );
    assert!(
        never_engaged.is_none(),
        "a scope that never engaged has no row"
    );

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM andon_state WHERE tenant_id = $1")
        .bind(seed.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("count the tenant's andon rows");
    assert_eq!(
        rows, 2,
        "the tenant cord and the programme cord are distinct rows, not one updated row"
    );

    // ── releasing the programme cord leaves the tenant cord engaged ─────────────────────
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the programme release");
    let released = release_scoped_tx(&mut tx, tenant, &programme)
        .await
        .expect("release the programme cord")
        .expect("the programme cord was engaged");
    tx.commit().await.expect("commit the programme release");
    assert!(!released.engaged, "the programme cord is released");

    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the tenant read");
    let tenant_read = get_state_tx(&mut tx, tenant, &AndonScope::tenant())
        .await
        .expect("read the tenant cord")
        .expect("the tenant row exists");
    tx.rollback().await.expect("roll back the read");
    assert!(
        tenant_read.engaged,
        "releasing a local cord does not stop the tenant cord"
    );
}

/// @verify=P1.2 — the existing row backfills to the tenant scope.
#[tokio::test]
async fn the_migration_backfills_an_existing_tenant_row() {
    // The schema generation before 0125: the andon row exists, the scope columns do not.
    // 124 (not 122) because the shared seed now creates the tenant's default portfolio, which
    // #1257 added at 0123/0124; stopping earlier would seed a table the schema does not have.
    let db = support::TestDb::fresh_at(124).await;
    let seed = support::seed_tenant(&db.super_pool, "andon-backfill").await;

    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name
           FROM information_schema.columns
          WHERE table_name = 'andon_state'
            AND column_name IN ('scope_kind', 'scope_id')",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("read andon_state's columns");
    assert!(
        columns.is_empty(),
        "0125 must not be applied yet, found {columns:?}"
    );
    let pre_row: i64 = sqlx::query_scalar("SELECT count(*) FROM andon_state WHERE tenant_id = $1")
        .bind(seed.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("count the pre-migration row");
    assert_eq!(pre_row, 1, "the fixture row exists before the migration");

    // Apply the real embedded set over that row — the migration under test.
    conveyor_store::migrate(&db.owner)
        .await
        .expect("apply the pending migrations");

    let (scope_kind, scope_id): (String, Option<Uuid>) =
        sqlx::query_as("SELECT scope_kind, scope_id FROM andon_state WHERE tenant_id = $1")
            .bind(seed.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the backfilled row");
    assert_eq!(scope_kind, "tenant", "the existing row is the tenant cord");
    assert_eq!(scope_id, None, "the tenant cord has no scope row");

    // The backfilled row is the one the store reads as today's cord.
    let tenant = tenant_of(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the read");
    let state = get_state_tx(&mut tx, tenant, &AndonScope::tenant())
        .await
        .expect("read the tenant cord")
        .expect("the backfilled row is readable as the tenant cord");
    tx.rollback().await.expect("roll back the read");
    assert_eq!(state.scope_kind, "tenant");
    assert_eq!(state.scope_id, None);
}
