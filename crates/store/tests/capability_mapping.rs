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

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::capability::{self, NewCapability};
use serde_json::json;
use uuid::Uuid;

/// @verify=capability-run-fk-preserved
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
            action_patterns: Vec::new(),
            code: "fk_probe".to_owned(),
            label: "FK probe".to_owned(),
            description: String::new(),
            status: "draft".to_owned(),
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
    let published =
        capability::publish_capability_tx(&mut tx, tenant, capability.id, capability.version)
            .await
            .expect("publish the capability");
    let retired =
        capability::retire_capability_tx(&mut tx, tenant, capability.id, published.version)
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

/// @verify=capability-sequence-specificity
#[tokio::test]
async fn capability_specificity() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "capability-specificity").await;
    let tenant = TenantId::from_uuid(seed.tenant).expect("non-nil");

    // 1. Two active capabilities that both cover `blog.*`: the exact one and the family wildcard.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let specific = capability::create_capability_tx(
        &mut tx,
        tenant,
        &NewCapability {
            portfolio_id: None,
            parent_id: None,
            domain_id: None,
            code: "blog_specific".to_owned(),
            label: "Blog publish".to_owned(),
            description: String::new(),
            status: "draft".to_owned(),
            meta: json!({}),
            action_patterns: vec!["blog.publish".to_owned()],
        },
    )
    .await
    .expect("create blog_specific");
    let broad = capability::create_capability_tx(
        &mut tx,
        tenant,
        &NewCapability {
            portfolio_id: None,
            parent_id: None,
            domain_id: None,
            code: "blog_broad".to_owned(),
            label: "Blog family".to_owned(),
            description: String::new(),
            status: "draft".to_owned(),
            meta: json!({}),
            action_patterns: vec!["blog.*".to_owned()],
        },
    )
    .await
    .expect("create blog_broad");
    for row in [&specific, &broad] {
        capability::publish_capability_tx(&mut tx, tenant, row.id, row.version)
            .await
            .expect("publish the capability");
    }
    tx.commit().await.expect("commit");

    // 2. Resolution runs in a scoped transaction. The exact pattern outranks the wildcard on the
    //    same action, the wildcard still covers the rest of the family, and an unrelated action
    //    resolves to nothing.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");

    let exact = capability::resolve_action_tx(&mut tx, tenant, "blog.publish")
        .await
        .expect("resolve blog.publish");
    let (exact_id, exact_code, exact_pattern) = exact.expect("blog.publish resolves");
    assert_eq!(exact_id, specific.id, "the exact capability wins");
    assert_eq!(exact_code, "blog_specific");
    assert_eq!(exact_pattern, "blog.publish");

    let wildcard = capability::resolve_action_tx(&mut tx, tenant, "blog.anything")
        .await
        .expect("resolve blog.anything");
    let (broad_id, broad_code, broad_pattern) = wildcard.expect("blog.anything resolves");
    assert_eq!(broad_id, broad.id, "the wildcard capability wins");
    assert_eq!(broad_code, "blog_broad");
    assert_eq!(broad_pattern, "blog.*");

    let unrelated = capability::resolve_action_tx(&mut tx, tenant, "cards.create")
        .await
        .expect("resolve cards.create");
    assert!(unrelated.is_none(), "cards.create has no capability");
    tx.commit().await.expect("commit");

    // 3. The pure ranking: the longest literal prefix wins, `*` covers everything, `prefix.*`
    //    needs a dotted non-empty remainder, and an equal-length tie keeps the first pattern.
    let ranked = ["blog.*".to_owned(), "blog.publish".to_owned()];
    assert_eq!(
        capability::best_pattern(&ranked, "blog.publish"),
        Some("blog.publish"),
        "the exact pattern wins regardless of slice order"
    );

    let universal = ["*".to_owned()];
    assert_eq!(
        capability::best_pattern(&universal, "anything.at.all"),
        Some("*"),
        "`*` covers every action"
    );

    let cards_only = ["cards.*".to_owned()];
    assert_eq!(
        capability::best_pattern(&cards_only, "cards"),
        None,
        "`prefix.*` does not cover the bare prefix"
    );

    // `.*` and `*` both match `.x` with a literal prefix of 0 — an equal-length tie, so the first
    // pattern in the slice wins.
    let tie = [".*".to_owned(), "*".to_owned()];
    assert_eq!(
        capability::best_pattern(&tie, ".x"),
        Some(".*"),
        "an equal-length tie keeps the first pattern in the slice"
    );
}
