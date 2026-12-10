//! T20 U3 (#1141): the RACI assignment surface and its three refusals.
//!
//! `cargo test -p conveyor-store --test raci_graph -- --nocapture`.
//!
//! P1.2 a second tenant reads none of another tenant's assignments; P2.1 a second accountable is
//! `accountable_exists`; P2.2 a responsible seat with no accountable is `responsible_required`;
//! P2.3 one holder as accountable and responsible is `dual_control_same_holder`; P3.1 the
//! project's implementer cannot be its accountable; plus the vacant-seat non-collision, the
//! revoke/version contract and the matrix's descendant expansion. The rules run as
//! `conveyor_runtime` in a scoped transaction; the seed rows are written as the superuser (the
//! positive control), following `position_graph.rs`.

#[path = "support/mod.rs"]
mod support;

use std::collections::BTreeSet;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::positions::{NewPosition, position_create_tx};
use conveyor_store::raci::{
    NewRaci, RaciStoreError, raci_assign_tx, raci_list_tx, raci_matrix_tx, raci_revoke_tx,
};
use serde_json::json;
use uuid::Uuid;

struct Fixture {
    db: support::TestDb,
    tenant: TenantId,
    user: Uuid,
    programme: Uuid,
    project: Uuid,
    work_package: Uuid,
    /// A programme-scoped seat held by `user`.
    programme_seat: Uuid,
    /// A work-package-scoped seat held by `other_user`.
    work_package_seat: Uuid,
    /// A project-scoped seat held by `user` (the implementer test's A seat).
    project_seat: Uuid,
    /// A tenant-scoped seat with no holder (vacant).
    tenant_seat: Uuid,
}

fn seat_input(
    chain: &str,
    scope_kind: &str,
    scope: Option<Uuid>,
    holder: Option<Uuid>,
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
        parent_position_id: None,
        holder_user_id: holder,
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

async fn fixture(slug: &str) -> Fixture {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, slug).await;
    for holder in [seeded.user, seeded.other_user] {
        sqlx::query("INSERT INTO membership (tenant_id, user_id) VALUES ($1, $2)")
            .bind(seeded.tenant)
            .bind(holder)
            .execute(&db.super_pool)
            .await
            .expect("seed membership");
    }
    // A work-package wbs_node carries the card it is (wbs_node_work_package_card_required).
    let work_package: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, card_id)
         VALUES ($1, $2, 'work_package', 'RACI work package', $3) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(seeded.card)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed work package");

    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil tenant");
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the RACI fixture");
    let tenant_seat = position_create_tx(
        &mut tx,
        tenant,
        &seat_input("line", "tenant", None, None, "Tenant seat"),
    )
    .await
    .expect("tenant seat")
    .id;
    let programme_seat = position_create_tx(
        &mut tx,
        tenant,
        &seat_input(
            "change",
            "programme",
            Some(seeded.programme),
            Some(seeded.user),
            "Programme seat",
        ),
    )
    .await
    .expect("programme seat")
    .id;
    let work_package_seat = position_create_tx(
        &mut tx,
        tenant,
        &seat_input(
            "change",
            "work_package",
            Some(work_package),
            Some(seeded.other_user),
            "Work-package seat",
        ),
    )
    .await
    .expect("work-package seat")
    .id;
    let project_seat = position_create_tx(
        &mut tx,
        tenant,
        &seat_input(
            "change",
            "project",
            Some(seeded.project),
            Some(seeded.user),
            "Project seat",
        ),
    )
    .await
    .expect("project seat")
    .id;
    tx.commit().await.expect("commit the RACI fixture");

    Fixture {
        db,
        tenant,
        user: seeded.user,
        programme: seeded.programme,
        project: seeded.project,
        work_package,
        programme_seat,
        work_package_seat,
        project_seat,
        tenant_seat,
    }
}

fn new(subject_kind: &str, subject_id: Uuid, letter: &str, position_id: Uuid) -> NewRaci {
    NewRaci {
        subject_kind: subject_kind.to_owned(),
        subject_id,
        letter: letter.to_owned(),
        position_id,
        meta: json!({}),
    }
}

#[tokio::test]
async fn a_second_accountable_is_refused() {
    let fx = fixture("raci-p21").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant).await.expect("tx");

    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "A", fx.programme_seat),
    )
    .await
    .expect("the first accountable");

    let refused = raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "A", fx.work_package_seat),
    )
    .await
    .expect_err("a second accountable is refused");
    assert!(
        matches!(refused, RaciStoreError::AccountableExists),
        "{refused:?}"
    );

    let rows = raci_list_tx(&mut tx, fx.tenant, Some("project"), Some(fx.project), None)
        .await
        .expect("list the subject");
    assert_eq!(rows.len(), 1, "a refused assign writes no row: {rows:?}");
}

#[tokio::test]
async fn a_responsible_seat_needs_an_accountable() {
    let fx = fixture("raci-p22").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant).await.expect("tx");

    let refused = raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "R", fx.work_package_seat),
    )
    .await
    .expect_err("an R with no A is refused");
    assert!(
        matches!(refused, RaciStoreError::ResponsibleRequired),
        "{refused:?}"
    );

    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "A", fx.programme_seat),
    )
    .await
    .expect("the accountable is declared first");
    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "R", fx.work_package_seat),
    )
    .await
    .expect("the responsible seat lands once its accountable exists");
}

#[tokio::test]
async fn one_holder_cannot_be_both() {
    let fx = fixture("raci-p23").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant).await.expect("tx");

    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "A", fx.programme_seat),
    )
    .await
    .expect("the accountable");

    // `project_seat` and `programme_seat` are different seats with the same holder.
    let refused = raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "R", fx.project_seat),
    )
    .await
    .expect_err("one holder as A and R is refused");
    assert!(
        matches!(refused, RaciStoreError::DualControl),
        "{refused:?}"
    );
}

#[tokio::test]
async fn a_vacant_accountable_never_collides() {
    let fx = fixture("raci-vacant").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant).await.expect("tx");

    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "A", fx.tenant_seat),
    )
    .await
    .expect("a vacant seat may carry the accountable letter");
    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "R", fx.work_package_seat),
    )
    .await
    .expect("a null holder never collides with a real one");

    let matrix = raci_matrix_tx(&mut tx, fx.tenant, Some("project"), Some(fx.project))
        .await
        .expect("matrix");
    assert_eq!(matrix.rows.len(), 1);
    assert!(
        matrix.rows[0].complete,
        "exactly one A and one R: {matrix:?}"
    );
}

#[tokio::test]
async fn the_implementer_cannot_be_the_accountable() {
    let fx = fixture("raci-p31").await;
    sqlx::query(
        "INSERT INTO development_project
            (tenant_id, project_id, repo, lane, implementer_id, acceptance_command)
         VALUES ($1, $2, 'nonagenticai/conveyor', 'issue/1141-raci', $3, 'cargo test')",
    )
    .bind(fx.tenant.as_uuid())
    .bind(fx.project)
    .bind(fx.user)
    .execute(&fx.db.super_pool)
    .await
    .expect("charter the project");

    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant).await.expect("tx");
    // `project_seat` is held by the implementer.
    let refused = raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "A", fx.project_seat),
    )
    .await
    .expect_err("the implementer cannot be the accountable");
    assert!(
        matches!(refused, RaciStoreError::DualControl),
        "{refused:?}"
    );
}

/// T20 U7 (#1194): narrow the fixture to exactly one active human member, the sole-holder mode.
async fn only_human(fx: &Fixture) {
    sqlx::query("DELETE FROM membership WHERE tenant_id = $1 AND user_id <> $2")
        .bind(fx.tenant.as_uuid())
        .bind(fx.user)
        .execute(&fx.db.super_pool)
        .await
        .expect("leave exactly one human member");
}

/// U7.1 — a one-human tenant completes a subject with two seats.
#[tokio::test]
async fn a_one_human_tenant_completes_a_subject_with_two_seats() {
    let fx = fixture("raci-u71").await;
    only_human(&fx).await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant).await.expect("tx");

    // Two distinct seats, both held by the tenant's sole member.
    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "A", fx.programme_seat),
    )
    .await
    .expect("the sole member may be accountable on one seat");
    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "R", fx.project_seat),
    )
    .await
    .expect("and responsible on another");

    let matrix = raci_matrix_tx(&mut tx, fx.tenant, Some("project"), Some(fx.project))
        .await
        .expect("matrix");
    assert!(
        matrix.sole_holder,
        "the tenant reports the sole-holder mode"
    );
    assert!(matrix.rows[0].complete, "two seats complete the pair");
}

/// U7.2 — a two-human tenant keeps the holder-level rule.
#[tokio::test]
async fn a_two_human_tenant_keeps_the_holder_level_rule() {
    let fx = fixture("raci-u72").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant).await.expect("tx");

    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "A", fx.programme_seat),
    )
    .await
    .expect("the accountable");
    // `programme_seat` and `project_seat` are different seats held by the same member.
    let refused = raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "R", fx.project_seat),
    )
    .await
    .expect_err("two humans keep the holder-level rule");
    assert!(
        matches!(refused, RaciStoreError::DualControl),
        "{refused:?}"
    );

    let matrix = raci_matrix_tx(&mut tx, fx.tenant, Some("project"), Some(fx.project))
        .await
        .expect("matrix");
    assert!(
        !matrix.sole_holder,
        "two humans are not the sole-holder mode"
    );
    assert!(
        !matrix.rows[0].complete,
        "the refused R leaves the pair incomplete"
    );
}

/// U7.3 — one seat is never both accountable and responsible, even in a one-human tenant.
#[tokio::test]
async fn one_seat_is_never_both_letters_in_a_one_human_tenant() {
    let fx = fixture("raci-u73").await;
    only_human(&fx).await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant).await.expect("tx");

    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "A", fx.programme_seat),
    )
    .await
    .expect("the accountable");
    let refused = raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "R", fx.programme_seat),
    )
    .await
    .expect_err("the same seat cannot wear both letters");
    assert!(
        matches!(refused, RaciStoreError::DualControl),
        "{refused:?}"
    );

    let matrix = raci_matrix_tx(&mut tx, fx.tenant, Some("project"), Some(fx.project))
        .await
        .expect("matrix");
    assert!(!matrix.rows[0].complete, "one seat is not a complete pair");
}

/// U7.4 — the sole member may be accountable for the project they implement.
#[tokio::test]
async fn the_sole_member_may_account_for_the_project_they_implement() {
    let fx = fixture("raci-u74").await;
    only_human(&fx).await;
    sqlx::query(
        "INSERT INTO development_project
            (tenant_id, project_id, repo, lane, implementer_id, acceptance_command)
         VALUES ($1, $2, 'nonagenticai/conveyor', 'issue/1194-accountable-seat', $3, 'cargo test')",
    )
    .bind(fx.tenant.as_uuid())
    .bind(fx.project)
    .bind(fx.user)
    .execute(&fx.db.super_pool)
    .await
    .expect("charter the project");

    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant).await.expect("tx");
    // `project_seat` is held by the implementer and the tenant has one human.
    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "A", fx.project_seat),
    )
    .await
    .expect("the sole member may be accountable for what they implement");
}

#[tokio::test]
async fn a_second_tenant_reads_no_assignment() {
    let fx = fixture("raci-iso-a").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant).await.expect("tx");
    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("programme", fx.programme, "A", fx.programme_seat),
    )
    .await
    .expect("tenant A's assignment");
    let own = raci_list_tx(&mut tx, fx.tenant, None, None, None)
        .await
        .expect("tenant A's list");
    assert_eq!(own.len(), 1);

    let other = support::seed_tenant(&fx.db.super_pool, "raci-iso-b").await;
    let other_tenant = TenantId::from_uuid(other.tenant).expect("non-nil tenant");
    let mut other_tx = begin_scoped(&fx.db.runtime, other_tenant)
        .await
        .expect("tenant B's tx");
    let theirs = raci_list_tx(&mut other_tx, other_tenant, None, None, None)
        .await
        .expect("tenant B's list");
    assert!(theirs.is_empty(), "tenant B reads none of it: {theirs:?}");
}

#[tokio::test]
async fn revoke_is_free_and_reports_completeness() {
    let fx = fixture("raci-revoke").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant).await.expect("tx");
    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "A", fx.programme_seat),
    )
    .await
    .expect("accountable");
    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "R", fx.work_package_seat),
    )
    .await
    .expect("responsible");

    let matrix = raci_matrix_tx(&mut tx, fx.tenant, Some("project"), Some(fx.project))
        .await
        .expect("matrix");
    assert!(matrix.rows[0].complete);

    let rows = raci_list_tx(&mut tx, fx.tenant, Some("project"), Some(fx.project), None)
        .await
        .expect("list");
    let responsible = rows
        .iter()
        .find(|row| row.letter == "R")
        .expect("the R row");
    raci_revoke_tx(&mut tx, fx.tenant, responsible.id, responsible.version)
        .await
        .expect("a revoke is free");
    let matrix = raci_matrix_tx(&mut tx, fx.tenant, Some("project"), Some(fx.project))
        .await
        .expect("matrix");
    assert!(!matrix.rows[0].complete, "an A alone is not complete");

    let replay = raci_revoke_tx(&mut tx, fx.tenant, responsible.id, responsible.version)
        .await
        .expect_err("a replayed revoke is not found");
    assert!(
        matches!(replay, RaciStoreError::NotFound("assignment")),
        "{replay:?}"
    );

    let accountable = rows
        .iter()
        .find(|row| row.letter == "A")
        .expect("the A row");
    let stale = raci_revoke_tx(&mut tx, fx.tenant, accountable.id, accountable.version + 1)
        .await
        .expect_err("a stale version is refused");
    assert!(
        matches!(stale, RaciStoreError::VersionMismatch),
        "{stale:?}"
    );
}

#[tokio::test]
async fn the_matrix_expands_a_programme_to_its_descendants() {
    let fx = fixture("raci-matrix").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant).await.expect("tx");
    for (subject_kind, subject_id) in [("project", fx.project), ("work_package", fx.work_package)] {
        raci_assign_tx(
            &mut tx,
            fx.tenant,
            &new(subject_kind, subject_id, "A", fx.programme_seat),
        )
        .await
        .expect("accountable");
        raci_assign_tx(
            &mut tx,
            fx.tenant,
            &new(subject_kind, subject_id, "R", fx.work_package_seat),
        )
        .await
        .expect("responsible");
    }

    let matrix = raci_matrix_tx(&mut tx, fx.tenant, Some("programme"), Some(fx.programme))
        .await
        .expect("matrix");
    let rows: Vec<(&str, bool)> = matrix
        .rows
        .iter()
        .map(|row| (row.subject_kind.as_str(), row.complete))
        .collect();
    assert_eq!(
        rows,
        vec![
            ("programme", false),
            ("project", true),
            ("work_package", true)
        ],
        "the named subject is a row, and the descendants carry theirs"
    );
    assert_eq!(matrix.positions.len(), 2, "the two seats are the columns");
}

#[tokio::test]
async fn a_scoped_matrix_names_only_its_subject_and_descendants() {
    let fx = fixture("raci-matrix-scope").await;
    // A project outside the programme, carrying its own letters through its own seats: neither
    // its row nor its columns may appear in the programme's matrix.
    let unrelated: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, project_type_code, owner_user_id)
         VALUES ($1, 'UNRELATED', 'Unrelated project', 'delivery', $2) RETURNING id",
    )
    .bind(fx.tenant.as_uuid())
    .bind(fx.user)
    .fetch_one(&fx.db.super_pool)
    .await
    .expect("seed the unrelated project");

    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant).await.expect("tx");
    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", unrelated, "A", fx.tenant_seat),
    )
    .await
    .expect("the unrelated accountable");
    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", unrelated, "R", fx.project_seat),
    )
    .await
    .expect("the unrelated responsible");
    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "A", fx.programme_seat),
    )
    .await
    .expect("the programme project's accountable");
    raci_assign_tx(
        &mut tx,
        fx.tenant,
        &new("project", fx.project, "R", fx.work_package_seat),
    )
    .await
    .expect("the programme project's responsible");

    let matrix = raci_matrix_tx(&mut tx, fx.tenant, Some("programme"), Some(fx.programme))
        .await
        .expect("matrix");
    assert_eq!(
        matrix.rows.len(),
        2,
        "the programme and its project only: {matrix:?}"
    );
    assert!(
        matrix.rows.iter().all(|row| row.subject_id != unrelated),
        "a subject outside the scope must not enter its matrix: {matrix:?}"
    );
    let columns: BTreeSet<Uuid> = matrix
        .positions
        .iter()
        .map(|seat| seat.position_id)
        .collect();
    assert_eq!(
        columns,
        BTreeSet::from([fx.programme_seat, fx.work_package_seat]),
        "the columns are the scoped rows' seats: {matrix:?}"
    );
}

#[tokio::test]
async fn the_raci_table_forces_rls_and_carries_its_tenant_policy() {
    let fx = fixture("raci-rls").await;
    // The store path filters `tenant_id` explicitly, so it would read correctly with the policy
    // or the FORCE flag deleted. Only the catalog proves the migration's guarantee: ENABLE and
    // FORCE RLS, and the `tenant_isolation` policy that makes a missing predicate default-deny.
    let flags: (bool, bool) = sqlx::query_as(
        "SELECT relrowsecurity, relforcerowsecurity FROM pg_class
          WHERE relname = 'raci_assignment'",
    )
    .fetch_one(&fx.db.super_pool)
    .await
    .expect("read pg_class row-security flags");
    assert!(
        flags.0,
        "raci_assignment: ENABLE ROW LEVEL SECURITY is missing"
    );
    assert!(
        flags.1,
        "raci_assignment: FORCE ROW LEVEL SECURITY is missing"
    );
    let policies: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_policies
          WHERE schemaname = 'public' AND policyname = 'tenant_isolation'
            AND tablename = 'raci_assignment'",
    )
    .fetch_one(&fx.db.super_pool)
    .await
    .expect("count the tenant policy");
    assert_eq!(
        policies, 1,
        "raci_assignment needs its tenant_isolation policy; a missing one default-denies and \
         would pass the store's tenant-filtered read"
    );
}
