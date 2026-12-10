//! T20 U1 (#1130): the position graph, the chain of command and its refusals.
//!
//! `cargo test -p conveyor-store --test position_graph -- --nocapture`.
//!
//! P1.1 a seat and its child are created and read back with their scope and parent; P1.2 a
//! child at a wider scope than its parent is `position_scope_violation`; P1.3 a re-parent to a
//! descendant is `position_cycle`; the three tables are FORCE RLS and a tenant reads only its
//! own rows. The rules run as `conveyor_runtime` in a scoped transaction; the seed rows are
//! written as the superuser (the positive control), following `s07_schema.rs`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::positions::{
    NewAuthority, NewDelegation, NewPosition, PositionPatch, PositionStoreError,
    position_authority_set_tx, position_create_tx, position_delegation_create_tx, position_get_tx,
    position_update_tx, positions_list_tx,
};
use serde_json::json;
use uuid::Uuid;

struct Fixture {
    db: support::TestDb,
    tenant: TenantId,
    programme: Uuid,
    project: Uuid,
    work_package: Uuid,
    department: Uuid,
}

async fn fixture(slug: &str) -> Fixture {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, slug).await;
    // A work-package wbs_node carries the card it is (wbs_node_work_package_card_required).
    let work_package: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, card_id)
         VALUES ($1, $2, 'work_package', 'Positions work package', $3) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(seeded.card)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed work package");
    let department: Uuid = sqlx::query_scalar(
        "INSERT INTO department (tenant_id, name) VALUES ($1, 'Positions department') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed department");
    Fixture {
        db,
        tenant: TenantId::from_uuid(seeded.tenant).expect("non-nil tenant"),
        programme: seeded.programme,
        project: seeded.project,
        work_package,
        department,
    }
}

/// A seat input; `scope` lands on the typed column its kind names.
fn seat(
    chain: &str,
    scope_kind: &str,
    scope: Option<Uuid>,
    parent: Option<Uuid>,
    title: &str,
) -> NewPosition {
    let mut input = NewPosition {
        chain: chain.to_owned(),
        scope_kind: scope_kind.to_owned(),
        department_id: None,
        portfolio_id: None,
        value_stream_id: None,
        tranche_id: None,
        team_id: None,
        programme_id: None,
        project_id: None,
        work_package_id: None,
        capability_id: None,
        job_id: None,
        parent_position_id: parent,
        holder_user_id: None,
        binding_id: None,
        title: title.to_owned(),
        meta: json!({}),
    };
    match scope_kind {
        "department" => input.department_id = scope,
        "portfolio" => input.portfolio_id = scope,
        "programme" => input.programme_id = scope,
        "project" => input.project_id = scope,
        "work_package" => input.work_package_id = scope,
        "capability" => input.capability_id = scope,
        _ => {}
    }
    input
}

#[tokio::test]
async fn a_seat_and_its_child_are_created_and_read_back() {
    let fx = fixture("pos-p11").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant)
        .await
        .expect("scope the position fixture");

    let programme = position_create_tx(
        &mut tx,
        fx.tenant,
        &seat(
            "change",
            "programme",
            Some(fx.programme),
            None,
            "Programme seat",
        ),
    )
    .await
    .expect("programme seat");
    let work_package = position_create_tx(
        &mut tx,
        fx.tenant,
        &seat(
            "change",
            "work_package",
            Some(fx.work_package),
            Some(programme.id),
            "Work-package seat",
        ),
    )
    .await
    .expect("work-package seat");

    let read = position_get_tx(&mut tx, fx.tenant, work_package.id)
        .await
        .expect("read the child");
    assert_eq!(read.parent_position_id, Some(programme.id));
    assert_eq!(read.scope_id(), Some(fx.work_package));
    assert_eq!(read.chain, "change");
    assert_eq!(read.status, "open");

    let listed = positions_list_tx(
        &mut tx,
        fx.tenant,
        Some("change"),
        Some("programme"),
        Some(fx.programme),
        None,
    )
    .await
    .expect("list the programme seats");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, programme.id);
    assert_eq!(listed[0].parent_position_id, None);

    tx.commit().await.expect("commit");
}

#[tokio::test]
async fn a_child_cannot_widen_its_parents_scope() {
    let fx = fixture("pos-p12").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant)
        .await
        .expect("scope the position fixture");

    let programme = position_create_tx(
        &mut tx,
        fx.tenant,
        &seat(
            "change",
            "programme",
            Some(fx.programme),
            None,
            "Programme seat",
        ),
    )
    .await
    .expect("programme seat");
    // The allowed direction: a narrower child under a broader parent.
    let project = position_create_tx(
        &mut tx,
        fx.tenant,
        &seat(
            "change",
            "project",
            Some(fx.project),
            Some(programme.id),
            "Project seat",
        ),
    )
    .await
    .expect("a project seat under a programme seat is within the breadth rule");
    let work_package = position_create_tx(
        &mut tx,
        fx.tenant,
        &seat(
            "change",
            "work_package",
            Some(fx.work_package),
            Some(project.id),
            "Work-package seat",
        ),
    )
    .await
    .expect("a work-package seat under a project seat is within the breadth rule");

    // The refused direction: a project-scoped child (wider) under a work-package parent.
    let refused = position_create_tx(
        &mut tx,
        fx.tenant,
        &seat(
            "change",
            "project",
            Some(fx.project),
            Some(work_package.id),
            "Widening seat",
        ),
    )
    .await;
    assert!(
        matches!(refused, Err(PositionStoreError::ScopeViolation(_))),
        "a project seat under a work-package seat must be position_scope_violation, got {refused:?}"
    );

    // Another chain is refused too: a line department seat under a change programme seat.
    let across = position_create_tx(
        &mut tx,
        fx.tenant,
        &seat(
            "line",
            "department",
            Some(fx.department),
            Some(programme.id),
            "Cross-chain seat",
        ),
    )
    .await;
    assert!(
        matches!(across, Err(PositionStoreError::ScopeViolation(_))),
        "a parent in another chain must be position_scope_violation, got {across:?}"
    );

    tx.commit().await.expect("commit");
}

#[tokio::test]
async fn the_parentage_cannot_form_a_cycle() {
    let fx = fixture("pos-p13").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant)
        .await
        .expect("scope the position fixture");

    let programme = position_create_tx(
        &mut tx,
        fx.tenant,
        &seat(
            "change",
            "programme",
            Some(fx.programme),
            None,
            "Programme seat",
        ),
    )
    .await
    .expect("programme seat");
    let project = position_create_tx(
        &mut tx,
        fx.tenant,
        &seat(
            "change",
            "project",
            Some(fx.project),
            Some(programme.id),
            "Project seat",
        ),
    )
    .await
    .expect("project seat");
    let work_package = position_create_tx(
        &mut tx,
        fx.tenant,
        &seat(
            "change",
            "work_package",
            Some(fx.work_package),
            Some(project.id),
            "Work-package seat",
        ),
    )
    .await
    .expect("work-package seat");

    // Re-parent the project seat to its own descendant.
    let refused = position_update_tx(
        &mut tx,
        fx.tenant,
        project.id,
        project.version,
        &PositionPatch {
            parent_position_id: Some(work_package.id),
            ..Default::default()
        },
    )
    .await;
    assert!(
        matches!(refused, Err(PositionStoreError::Cycle)),
        "a re-parent to a descendant must be position_cycle, got {refused:?}"
    );

    // A seat cannot be its own parent either.
    let itself = position_update_tx(
        &mut tx,
        fx.tenant,
        project.id,
        project.version,
        &PositionPatch {
            parent_position_id: Some(project.id),
            ..Default::default()
        },
    )
    .await;
    assert!(
        matches!(itself, Err(PositionStoreError::Cycle)),
        "a seat cannot parent itself, got {itself:?}"
    );

    // The seat is unchanged: the refusals wrote nothing.
    let read = position_get_tx(&mut tx, fx.tenant, project.id)
        .await
        .expect("read the project seat");
    assert_eq!(read.parent_position_id, Some(programme.id));
    assert_eq!(read.version, project.version);

    tx.commit().await.expect("commit");
}

#[tokio::test]
async fn the_three_tables_are_force_rls_and_read_only_their_tenant() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "pos-rls-a").await;
    let b = support::seed_tenant(&db.super_pool, "pos-rls-b").await;
    let tenant_a = TenantId::from_uuid(a.tenant).expect("non-nil tenant");
    let tenant_b = TenantId::from_uuid(b.tenant).expect("non-nil tenant");
    // A user holds a seat, an authority row or a delegation through a membership.
    for (tenant_id, user_id) in [(a.tenant, a.user), (b.tenant, b.user)] {
        sqlx::query(
            "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
             ON CONFLICT (tenant_id, user_id) DO NOTHING",
        )
        .bind(tenant_id)
        .bind(user_id)
        .execute(&db.super_pool)
        .await
        .expect("seed membership");
    }

    let forced: Vec<(String, bool)> = sqlx::query_as(
        "SELECT relname, relforcerowsecurity FROM pg_class
          WHERE relname IN ('position', 'position_authority', 'position_delegation')
          ORDER BY relname",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("read pg_class");
    assert_eq!(forced.len(), 3, "the three tables exist: {forced:?}");
    assert!(
        forced.iter().all(|(_, forced)| *forced),
        "every position table is FORCE RLS: {forced:?}"
    );

    // One seat in each tenant, with authority and delegation rows under the second.
    let a_seat = {
        let mut tx = begin_scoped(&db.runtime, tenant_a)
            .await
            .expect("scope tenant A");
        let seat = position_create_tx(
            &mut tx,
            tenant_a,
            &seat("change", "programme", Some(a.programme), None, "A seat"),
        )
        .await
        .expect("tenant A seat");
        tx.commit().await.expect("commit A");
        seat.id
    };
    let b_seat = {
        let mut tx = begin_scoped(&db.runtime, tenant_b)
            .await
            .expect("scope tenant B");
        let seat = position_create_tx(
            &mut tx,
            tenant_b,
            &seat("change", "programme", Some(b.programme), None, "B seat"),
        )
        .await
        .expect("tenant B seat");
        position_authority_set_tx(
            &mut tx,
            tenant_b,
            &NewAuthority {
                position_id: seat.id,
                action: "projects.baseline".to_owned(),
                decision_class: "approve".to_owned(),
                allowed: true,
                max_effect: None,
            },
            b.user,
        )
        .await
        .expect("tenant B authority");
        position_delegation_create_tx(
            &mut tx,
            tenant_b,
            &NewDelegation {
                position_id: seat.id,
                from_user_id: b.user,
                to_user_id: b.user,
                authority_class: "approve".to_owned(),
                starts_at: chrono::Utc::now(),
                ends_at: chrono::Utc::now() + chrono::Duration::hours(1),
            },
        )
        .await
        .expect("tenant B delegation");
        tx.commit().await.expect("commit B");
        seat.id
    };

    // Tenant A sees only its own seat and none of B's child rows.
    let mut tx = begin_scoped(&db.runtime, tenant_a)
        .await
        .expect("scope tenant A");
    let listed = positions_list_tx(&mut tx, tenant_a, None, None, None, None)
        .await
        .expect("list A");
    assert_eq!(listed.len(), 1, "A sees only its own seat: {listed:?}");
    assert_eq!(listed[0].id, a_seat);
    assert!(
        matches!(
            position_get_tx(&mut tx, tenant_a, b_seat).await,
            Err(PositionStoreError::NotFound("position"))
        ),
        "B's seat is not visible in A"
    );
    let authorities: i64 = sqlx::query_scalar("SELECT count(*) FROM position_authority")
        .fetch_one(&mut *tx)
        .await
        .expect("count authorities");
    assert_eq!(authorities, 0, "B's authority row is invisible in A");
    let delegations: i64 = sqlx::query_scalar("SELECT count(*) FROM position_delegation")
        .fetch_one(&mut *tx)
        .await
        .expect("count delegations");
    assert_eq!(delegations, 0, "B's delegation row is invisible in A");
    tx.commit().await.expect("commit");
}
