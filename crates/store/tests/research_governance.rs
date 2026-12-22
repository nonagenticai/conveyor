//! R11 of the research capability (conveyor#3423): the research governance board, its standing
//! forum type, the RACI accountable seat and its enforcement on protocol acceptance.
//!
//! `cargo test -p conveyor-store --test integration research_governance`.
//!
//! @verify=R11.1 seeding the research industry template installs the research governance board
//! (draft), its standing meeting type and the RACI `A` over the research governance department,
//! idempotently; the legal-governance seat stays vacant.
//! @verify=R11.2 the RACI accountable lookup: an unanchored protocol is `NotAnchored`, a project
//! without an `A` is `Missing`, a closed or vacant `A` seat is `Vacant`, a seated `A` is `Held`.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::positions::{NewPosition, position_create_tx, position_get_tx};
use conveyor_store::research_protocol::{ProtocolAccountable, accountable_holder_tx};
use conveyor_store::seed_organisation::{
    RESEARCH_GOVERNANCE_BOARD_KEY, RESEARCH_GOVERNANCE_MEETING_TYPE_KEY, seed_research_organisation,
};
use serde_json::json;
use uuid::Uuid;

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

/// One active membership for a user — the actor a seeded authority row records and the member
/// a seated position requires.
async fn member(db: &support::TestDb, tenant: Uuid, user: Uuid) {
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(tenant)
    .bind(user)
    .execute(&db.super_pool)
    .await
    .expect("seed membership");
}

/// A vacant department-scoped line seat in the seeded research governance department.
async fn seat_in_research_governance(db: &support::TestDb, tenant: TenantId, title: &str) -> Uuid {
    let tenant_id = tenant.as_uuid();
    let department_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM department
          WHERE tenant_id = $1 AND name = 'research governance'",
    )
    .bind(tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("the research governance department is seeded");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = position_create_tx(
        &mut tx,
        tenant,
        &NewPosition {
            chain: "line".to_owned(),
            scope_kind: "department".to_owned(),
            department_id: Some(department_id),
            portfolio_id: None,
            value_stream_id: None,
            programme_id: None,
            tranche_id: None,
            project_id: None,
            team_id: None,
            work_package_id: None,
            capability_id: None,
            job_id: None,
            parent_position_id: None,
            holder_user_id: None,
            binding_id: None,
            title: title.to_owned(),
            meta: json!({"source": "research_governance test"}),
        },
    )
    .await
    .expect("create the accountable seat");
    tx.commit().await.expect("commit the seat");
    row.id
}

/// R11.1 — the research template seed installs the board, its forum type and the RACI `A`
/// over the research governance department once; a second run creates nothing.
#[tokio::test]
async fn the_research_governance_board_seeds_once_and_idempotently() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-governance-seed").await;
    member(&db, seeded.tenant, seeded.user).await;

    let first = seed_research_organisation(&db.super_pool, "research-governance-seed")
        .await
        .expect("install the research organisation");
    assert!(
        first.created > 0,
        "the first seed creates the template rows"
    );
    let second = seed_research_organisation(&db.super_pool, "research-governance-seed")
        .await
        .expect("re-install the research organisation");
    assert_eq!(second.created, 0, "the second seed creates nothing");
    assert_eq!(second.authority_created, 0, "no authority row is rewritten");

    // The standing forum type: active, decided by the chair.
    let (status, decision_rule, quorum): (String, String, i32) = sqlx::query_as(
        "SELECT status, decision_rule, quorum FROM meeting_type
          WHERE tenant_id = $1 AND key = $2",
    )
    .bind(seeded.tenant)
    .bind(RESEARCH_GOVERNANCE_MEETING_TYPE_KEY)
    .fetch_one(&db.super_pool)
    .await
    .expect("one standing research governance meeting type");
    assert_eq!(status, "active");
    assert_eq!(decision_rule, "chair");
    assert_eq!(quorum, 1);

    // The board: one row, draft (the seed never activates a board), bound to the forum type.
    let bodies: Vec<(String, Option<String>, String)> = sqlx::query_as(
        "SELECT status, meeting_type_key, kind FROM governance_body
          WHERE tenant_id = $1 AND key = $2",
    )
    .bind(seeded.tenant)
    .bind(RESEARCH_GOVERNANCE_BOARD_KEY)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the research governance board");
    assert_eq!(bodies.len(), 1, "one board row");
    assert_eq!(bodies[0].2, "other");
    assert_eq!(bodies[0].0, "draft", "a seed never activates a board");
    assert_eq!(
        bodies[0].1.as_deref(),
        Some(RESEARCH_GOVERNANCE_MEETING_TYPE_KEY)
    );

    // The RACI `A` over the research governance department names the research lead seat.
    let (letter, job_key): (String, String) = sqlx::query_as(
        "SELECT r.letter, j.job_key
           FROM raci_assignment r
           JOIN department d ON d.id = r.subject_id AND d.tenant_id = r.tenant_id
           JOIN position p ON p.id = r.position_id AND p.tenant_id = r.tenant_id
           JOIN job_catalogue j ON j.id = p.job_id AND j.tenant_id = p.tenant_id
          WHERE r.tenant_id = $1 AND r.subject_kind = 'department'
            AND d.name = 'research governance' AND r.letter = 'A'",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the research governance department has one accountable");
    assert_eq!(letter, "A");
    assert_eq!(job_key, "research_lead");

    // The research lead seat carries the protocol-lock authority; the legal-governance seat
    // stays vacant (the interpretation ceiling's mechanical default).
    let lead_authority: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM position_authority a
               JOIN position p ON p.id = a.position_id AND p.tenant_id = a.tenant_id
               JOIN job_catalogue j ON j.id = p.job_id AND j.tenant_id = p.tenant_id
              WHERE a.tenant_id = $1 AND j.job_key = 'research_lead'
                AND a.action = 'research.protocol.lock'
                AND a.decision_class = 'approve' AND a.allowed)",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the research lead authority");
    assert!(
        lead_authority,
        "the research lead holds research.protocol.lock"
    );
    let legal_seat: (Option<Uuid>, String) = sqlx::query_as(
        "SELECT p.holder_user_id, p.status FROM position p
           JOIN job_catalogue j ON j.id = p.job_id AND j.tenant_id = p.tenant_id
          WHERE p.tenant_id = $1 AND j.job_key = 'legal_governance_owner'
          ORDER BY p.created_at LIMIT 1",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("the legal-governance seat is seeded");
    assert!(
        legal_seat.0.is_none(),
        "the legal-governance seat stays vacant"
    );
    assert_ne!(legal_seat.1, "closed");
}

/// One RACI `A` row on the project for `position_id`, written straight to the table (the
/// writer path `raci.assign` is another suite's subject).
async fn assign_accountable(db: &support::TestDb, tenant: Uuid, project: Uuid, position: Uuid) {
    sqlx::query(
        "INSERT INTO raci_assignment (tenant_id, subject_kind, subject_id, letter, position_id)
         VALUES ($1, 'project', $2, 'A', $3)",
    )
    .bind(tenant)
    .bind(project)
    .bind(position)
    .execute(&db.super_pool)
    .await
    .expect("assign the project's accountable");
}

/// R11.2 — the accountable lookup distinguishes unanchored, missing, vacant and held.
#[tokio::test]
async fn the_protocol_accountable_lookup_reports_missing_vacant_and_held() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-governance-lookup").await;
    member(&db, seeded.tenant, seeded.user).await;
    member(&db, seeded.tenant, seeded.other_user).await;
    seed_research_organisation(&db.super_pool, "research-governance-lookup")
        .await
        .expect("install the research organisation");
    let tenant = tenant_of(&seeded);

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert_eq!(
        accountable_holder_tx(&mut tx, tenant, None)
            .await
            .expect("unanchored lookup"),
        ProtocolAccountable::NotAnchored
    );
    assert_eq!(
        accountable_holder_tx(&mut tx, tenant, Some(seeded.project))
            .await
            .expect("unanchored project lookup"),
        ProtocolAccountable::Missing
    );
    tx.commit().await.expect("commit");

    // A vacant accountable seat: the pair is `Vacant`.
    let vacant = seat_in_research_governance(&db, tenant, "Vacant accountable").await;
    assign_accountable(&db, seeded.tenant, seeded.project, vacant).await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert_eq!(
        accountable_holder_tx(&mut tx, tenant, Some(seeded.project))
            .await
            .expect("vacant lookup"),
        ProtocolAccountable::Vacant
    );
    tx.commit().await.expect("commit");

    // Seat the same seat: the pair is `Held(other_user)`.
    sqlx::query("UPDATE position SET holder_user_id = $3, status = 'active' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant)
        .bind(vacant)
        .bind(seeded.other_user)
        .execute(&db.super_pool)
        .await
        .expect("seat the accountable");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert_eq!(
        accountable_holder_tx(&mut tx, tenant, Some(seeded.project))
            .await
            .expect("held lookup"),
        ProtocolAccountable::Held(seeded.other_user)
    );
    tx.commit().await.expect("commit");

    // A closed seat holds no authority: `Vacant` again, even with the holder still named.
    sqlx::query("UPDATE position SET status = 'closed' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant)
        .bind(vacant)
        .execute(&db.super_pool)
        .await
        .expect("close the accountable seat");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert_eq!(
        accountable_holder_tx(&mut tx, tenant, Some(seeded.project))
            .await
            .expect("closed lookup"),
        ProtocolAccountable::Vacant
    );
    tx.commit().await.expect("commit");

    // The seated row is readable back with its holder.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = position_get_tx(&mut tx, tenant, vacant)
        .await
        .expect("read the seat");
    tx.commit().await.expect("commit");
    assert_eq!(row.holder_user_id, Some(seeded.other_user));
}
