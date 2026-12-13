//! `run.capability_id`'s foreign key is intact end to end.
//!
//! Migration `0027_run_capability_fks.sql` pins `run.capability_id` to `capability(id)`. The
//! property, and the way it could rot silently: a run must be able to name a capability, the
//! database must refuse an id that names nothing, and retiring a capability must leave the
//! already-recorded run readable (retirement flips `status`, it never deletes the row the FK
//! points at). A status-based refusal of a NEW run is a separate card and is not asserted here.
//!
//! The run rows are inserted with `card_id IS NULL` on a chosen project: that is the
//! project-scoped shape `uq_run_project_live` governs, so neither insert contends for the seed
//! card's live slot (`uq_run_live`). The valid run and the refused insert use different projects,
//! so the unique index cannot fire first — the foreign key is what the database reports.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::capability::{self, NewCapability};
use serde_json::json;
use uuid::Uuid;

#[tokio::test]
async fn run_capability_fk_intact() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capability-fk").await;
    let tenant = TenantId::from_uuid(seed.tenant).expect("non-nil");

    // 1. A capability for a run to name.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let capability = capability::create_capability_tx(
        &mut tx,
        tenant,
        &NewCapability {
            portfolio_id: None,
            parent_id: None,
            domain_id: None,
            code: "fk_probe".to_owned(),
            label: "FK probe".to_owned(),
            description: String::new(),
            status: "active".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("create the capability");

    // 2. A run that names it. Minimal columns: the seed proves `run (tenant_id, card_id,
    //    project_id)` is the required set; `capability_id` is the nullable link under test.
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, capability_id)
         VALUES ($1, NULL, $2, $3) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .bind(capability.id)
    .fetch_one(&mut *tx)
    .await
    .expect("a run may name the capability");
    tx.commit().await.expect("commit");

    // 3. The run reads back with the capability it recorded.
    let read_back: Option<Uuid> = sqlx::query_scalar("SELECT capability_id FROM run WHERE id = $1")
        .bind(run_id)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the run back");
    assert_eq!(
        read_back,
        Some(capability.id),
        "the run keeps the capability it was created with"
    );

    // 4. An id that names nothing is refused by the foreign key, reported as `run_capability_fk`.
    //    Its own project, so `uq_run_project_live` cannot fire ahead of the FK.
    let other_project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id, project_type_code, owner_user_id)
         VALUES ($1, 'fk-probe-secondary', 'FK probe secondary', $2, 'delivery', $3) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.programme)
    .bind(seed.user)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a second project for the refused insert");

    let refused = sqlx::query(
        "INSERT INTO run (tenant_id, card_id, project_id, capability_id)
         VALUES ($1, NULL, $2, $3)",
    )
    .bind(seed.tenant)
    .bind(other_project)
    .bind(Uuid::now_v7())
    .execute(&db.super_pool)
    .await
    .expect_err("a run naming an unknown capability must be refused");

    match refused {
        sqlx::Error::Database(database) => {
            assert_eq!(
                database.code().as_deref(),
                Some("23503"),
                "the foreign key violation is SQLSTATE 23503: {database:?}"
            );
            assert_eq!(
                database.constraint(),
                Some("run_capability_fk"),
                "the `run_capability_fk` is the constraint that fires: {database:?}"
            );
        }
        other => panic!("expected a foreign-key database error, got {other:?}"),
    }

    // 5. Retiring the capability keeps the row (and so the run's reference) readable.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let retired =
        capability::retire_capability_tx(&mut tx, tenant, capability.id, capability.version)
            .await
            .expect("retire the capability");
    assert_eq!(retired.status, "retired");
    tx.commit().await.expect("commit");

    let still_linked: Option<Uuid> =
        sqlx::query_scalar("SELECT capability_id FROM run WHERE id = $1")
            .bind(run_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("the run still reads after retirement");
    assert_eq!(
        still_linked,
        Some(capability.id),
        "retiring the capability leaves the run's foreign key intact"
    );
}
