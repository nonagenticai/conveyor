//! T8 (#79) P1.3 — the database itself refuses a lesson with one independent reference.
//!
//! The action is not the only writer: a migration, a retro or a repair script can reach the
//! table directly. `0069_lesson_lifecycle.sql` carries `CHECK (independent_count <> 1)`, so the
//! same rule holds without the action layer. Zero (an execution/retro record awaiting its second
//! reference) and two or more (a reviewable proposal) are both accepted.
//!
//! `cargo test -p conveyor-store --test lesson`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use uuid::Uuid;

async fn tenant(db: &support::TestDb) -> TenantId {
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ($1, 'Organisational memory') RETURNING id",
    )
    .bind(format!("lesson-{}", Uuid::now_v7().simple()))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the tenant");
    TenantId::from_uuid(tenant_id).expect("tenant id")
}

#[tokio::test]
async fn the_database_refuses_a_lesson_with_one_independent_ref() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;

    // P1.3: a single independent reference is refused by the table, with no action involved.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let refused = sqlx::query(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, source, state)
         VALUES ($1, 'one bad run is not doctrine', $2, 1, 'propose', 'proposed')",
    )
    .bind(tenant.as_uuid())
    .bind(serde_json::json!([{"kind": "run", "id": Uuid::now_v7()}]))
    .execute(&mut *tx)
    .await;
    let error = refused.expect_err("a lesson with one independent reference must be refused");
    let database = error
        .as_database_error()
        .unwrap_or_else(|| panic!("expected a database refusal, got {error}"));
    assert_eq!(
        database.constraint(),
        Some("lesson_independent_count_not_one"),
        "the refusal is the independence CHECK, not something incidental: {database}"
    );
    tx.rollback().await.expect("roll back the refused insert");

    // No row was stored.
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count lessons");
    assert_eq!(count, 0, "the refused row is not stored");

    // Zero refs (execution/retro provenance) and two refs (a reviewable proposal) are accepted.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    sqlx::query(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, source, state)
         VALUES ($1, 'execution provenance', '[]'::jsonb, 0, 'execution', 'proposed')",
    )
    .bind(tenant.as_uuid())
    .execute(&mut *tx)
    .await
    .expect("zero independent refs are allowed");
    sqlx::query(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, source, state)
         VALUES ($1, 'two independent refs', $2, 2, 'propose', 'proposed')",
    )
    .bind(tenant.as_uuid())
    .bind(serde_json::json!([
        {"kind": "card", "id": Uuid::now_v7()},
        {"kind": "run", "id": Uuid::now_v7()},
    ]))
    .execute(&mut *tx)
    .await
    .expect("two independent refs are allowed");
    tx.commit().await.expect("commit");

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count lessons");
    assert_eq!(count, 2, "only the two legal rows exist");
}

/// MEM-8 — the finding-key uniqueness is partial: only a non-null cadence with a non-blank key
/// is unique. Blank keys in one cadence coexist; a duplicate non-blank key is refused by the
/// partial index `uq_lesson_cadence_finding_key`.
#[tokio::test]
async fn blank_finding_keys_do_not_collide_and_non_blank_keys_are_unique() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Retro lessons') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the programme");
    let cadence: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'retro', 'PI 1 retro', '{}'::jsonb) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the cadence");

    let old_constraint: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_constraint
          WHERE conname = 'lesson_cadence_finding_key'
            AND conrelid = 'lesson'::regclass",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("inspect the old constraint");
    assert_eq!(
        old_constraint, 0,
        "the unconditional 0056 constraint is gone"
    );
    let partial_index: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_indexes
          WHERE tablename = 'lesson' AND indexname = 'uq_lesson_cadence_finding_key'",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("inspect the partial index");
    assert_eq!(partial_index, 1, "the partial unique index exists");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    for finding_key in ["", "   "] {
        sqlx::query(
            "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement,
                                 evidence, independent_count, source)
             VALUES ($1, $2, $3, $4, $5, '[]'::jsonb, 0, 'retro')",
        )
        .bind(tenant.as_uuid())
        .bind(programme)
        .bind(cadence)
        .bind(finding_key)
        .bind(format!("blank key {finding_key:?}"))
        .execute(&mut *tx)
        .await
        .expect("a blank finding key does not collide");
    }
    sqlx::query(
        "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement,
                             evidence, independent_count, source)
         VALUES ($1, $2, $3, 'F-1', 'a keyed lesson', '[]'::jsonb, 0, 'retro')",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .bind(cadence)
    .execute(&mut *tx)
    .await
    .expect("the first keyed lesson");
    let duplicate = sqlx::query(
        "INSERT INTO lesson (tenant_id, programme_id, cadence_id, finding_key, statement,
                             evidence, independent_count, source)
         VALUES ($1, $2, $3, 'F-1', 'a duplicate keyed lesson', '[]'::jsonb, 0, 'retro')",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .bind(cadence)
    .execute(&mut *tx)
    .await
    .expect_err("a duplicate non-blank finding key is refused");
    let database = duplicate
        .as_database_error()
        .unwrap_or_else(|| panic!("expected a unique violation, got {duplicate}"));
    assert_eq!(
        database.constraint(),
        Some("uq_lesson_cadence_finding_key"),
        "the refusal comes from the partial unique index: {database}"
    );
    tx.rollback().await.expect("roll back");
}
