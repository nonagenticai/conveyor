//! conveyor#2689 — concurrent PI materialisation drafts one card per deliverable.
//!
//! `materialise_pi_tx` locks the cadence and the selected backlog rows, re-checks the WBS
//! predicates before claiming a deliverable, and writes the card's typed `wbs_node_id` link so
//! the partial unique index backs the one-card-per-deliverable contract.
//!
//! `cargo test -p conveyor-store --test materialise_race`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::spine;
use serde_json::json;
use uuid::Uuid;

struct Fixture {
    tenant: TenantId,
    programme: Uuid,
    project: Uuid,
    board: Uuid,
    intake: Uuid,
    card_type: Uuid,
    cadence: Uuid,
}

/// One tenant, programme, project, board (intake + active lane), card type and PI cadence.
async fn fixture(db: &support::TestDb) -> Fixture {
    let slug = format!("race-{}", Uuid::now_v7().simple());
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, 'Race') RETURNING id")
            .bind(&slug)
            .fetch_one(&db.super_pool)
            .await
            .expect("insert the tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("tenant id");
    let programme: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, 'P') RETURNING id")
            .bind(tenant_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("insert the programme");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Delivery', $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("RACE-{}", Uuid::now_v7().simple()))
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Board', 0) RETURNING id",
    )
    .bind(tenant_id)
    .bind(project)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the board");
    let intake: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind, wip_limit)
         VALUES ($1, $2, 'Intake', 0, 'intake', NULL) RETURNING id",
    )
    .bind(tenant_id)
    .bind(board)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the intake lane");
    sqlx::query(
        "INSERT INTO list (tenant_id, board_id, name, position, kind, wip_limit)
         VALUES ($1, $2, 'Active', 1, 'active', 10)",
    )
    .bind(tenant_id)
    .bind(board)
    .execute(&db.super_pool)
    .await
    .expect("insert the active lane");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'feature', 'Feature')
         RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the card type");
    let cadence = cadence(db, tenant, programme, board, "PI 1").await;
    Fixture {
        tenant,
        programme,
        project,
        board,
        intake,
        card_type,
        cadence,
    }
}

/// One PI cadence naming the board its drafts land in.
async fn cadence(
    db: &support::TestDb,
    tenant: TenantId,
    programme: Uuid,
    board: Uuid,
    period: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'pi', $3, $4) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .bind(period)
    .bind(json!({ "board_id": board, "card_type_code": "feature" }))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the cadence")
}

/// The approved human PI-plan gate `materialise_pi_tx` requires.
async fn approve_plan(db: &support::TestDb, tenant: TenantId, cadence: Uuid) {
    let mut tx = begin_scoped(&db.owner, tenant)
        .await
        .expect("scope the plan gate");
    let mut new = conveyor_store::approval::NewApproval::new(
        conveyor_store::spine::PI_PLAN_APPROVAL_GATE,
        "plan",
    );
    new.meta = json!({ "target": cadence.to_string() });
    let approval = conveyor_store::approval::insert_approval_tx(&mut tx, tenant, &new)
        .await
        .expect("insert the plan gate");
    let approver: Uuid =
        sqlx::query_scalar("INSERT INTO app_user (display_name) VALUES ('Approver') RETURNING id")
            .fetch_one(&mut *tx)
            .await
            .expect("insert the approver");
    conveyor_store::approval::record_decision_tx(
        &mut tx,
        tenant,
        approval.id,
        &conveyor_domain::Decision::approve(approver),
        false,
    )
    .await
    .expect("approve the plan");
    tx.commit().await.expect("commit the plan gate");
}

/// One open backlog deliverable in the fixture's project.
async fn backlog(db: &support::TestDb, tenant: TenantId, project: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, position, kind, title, status,
                               business_value, time_criticality, risk_reduction, job_size)
         VALUES ($1, $2, 0, 'deliverable', 'Deliverable', 'open', 3, 1, 1, 1) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a backlog row")
}

/// Wait until another connection to this test database is blocked on a lock.
async fn wait_for_blocked_lock(db: &support::TestDb) {
    for _ in 0..600 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*)
               FROM pg_locks l
               JOIN pg_stat_activity a ON a.pid = l.pid
              WHERE NOT l.granted
                AND a.datname = current_database()",
        )
        .fetch_one(&db.super_pool)
        .await
        .expect("read pg_locks");
        if waiting > 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    panic!("the second materialisation never waited on a database lock");
}

/// @verify=MATRACE.1
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_materialisation_of_a_pi_drafts_one_card() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    approve_plan(&db, f.tenant, f.cadence).await;
    let node = backlog(&db, f.tenant, f.project).await;

    let mut first = begin_scoped(&db.owner, f.tenant)
        .await
        .expect("scope the first materialisation");
    let first_outcome = spine::materialise_pi_tx(&mut first, f.tenant, f.cadence)
        .await
        .expect("materialise the cadence");
    assert_eq!(
        first_outcome.cards.len(),
        1,
        "the first materialisation drafts the deliverable"
    );
    let card = first_outcome.cards[0];

    let pool = db.owner.clone();
    let tenant = f.tenant;
    let cadence = f.cadence;
    let second = tokio::spawn(async move {
        let mut tx = begin_scoped(&pool, tenant)
            .await
            .expect("scope the second materialisation");
        let outcome = spine::materialise_pi_tx(&mut tx, tenant, cadence)
            .await
            .expect("the second materialisation");
        tx.commit()
            .await
            .expect("commit the second materialisation");
        outcome.cards
    });

    wait_for_blocked_lock(&db).await;
    first
        .commit()
        .await
        .expect("commit the first materialisation");
    let second_cards = second.await.expect("the second task must not panic");
    assert!(
        second_cards.is_empty(),
        "the serialised second call drafts nothing: {second_cards:?}"
    );

    let cards: i64 = sqlx::query_scalar("SELECT count(*) FROM card WHERE tenant_id = $1")
        .bind(f.tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count cards");
    assert_eq!(cards, 1, "one deliverable yields exactly one card");
    let (linked_card, planned_cadence): (Option<Uuid>, Option<Uuid>) = sqlx::query_as(
        "SELECT card_id, planned_cadence_id FROM wbs_node WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.tenant.as_uuid())
    .bind(node)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the WBS link");
    assert_eq!(
        linked_card,
        Some(card),
        "the WBS link points to the drafted card"
    );
    assert_eq!(
        planned_cadence,
        Some(f.cadence),
        "the deliverable records its planning cadence"
    );
    let typed_link: Option<Uuid> =
        sqlx::query_scalar("SELECT wbs_node_id FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(f.tenant.as_uuid())
            .bind(card)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the card's WBS link");
    assert_eq!(
        typed_link,
        Some(node),
        "the card carries the typed deliverable link"
    );
    let state: String = sqlx::query_scalar("SELECT state FROM programme_cadence WHERE id = $1")
        .bind(f.cadence)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the cadence state");
    assert_eq!(state, "materialised");
}

/// @verify=MATRACE.2
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_concurrent_pi_cadences_draft_one_deliverable_once() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let second_cadence = cadence(&db, f.tenant, f.programme, f.board, "PI 2").await;
    approve_plan(&db, f.tenant, f.cadence).await;
    approve_plan(&db, f.tenant, second_cadence).await;
    let node = backlog(&db, f.tenant, f.project).await;

    let mut first = begin_scoped(&db.owner, f.tenant)
        .await
        .expect("scope the first cadence");
    let first_outcome = spine::materialise_pi_tx(&mut first, f.tenant, f.cadence)
        .await
        .expect("materialise the first cadence");
    assert_eq!(
        first_outcome.cards.len(),
        1,
        "the first cadence drafts the deliverable"
    );
    let card = first_outcome.cards[0];

    let pool = db.owner.clone();
    let tenant = f.tenant;
    let second = tokio::spawn(async move {
        let mut tx = begin_scoped(&pool, tenant)
            .await
            .expect("scope the second cadence");
        let outcome = spine::materialise_pi_tx(&mut tx, tenant, second_cadence)
            .await
            .expect("the second cadence materialises");
        tx.commit().await.expect("commit the second cadence");
        outcome.cards
    });

    wait_for_blocked_lock(&db).await;
    first.commit().await.expect("commit the first cadence");
    let second_cards = second.await.expect("the second task must not panic");
    assert!(
        second_cards.is_empty(),
        "the second cadence cannot re-draft the deliverable: {second_cards:?}"
    );

    let cards: i64 = sqlx::query_scalar("SELECT count(*) FROM card WHERE tenant_id = $1")
        .bind(f.tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count cards");
    assert_eq!(
        cards, 1,
        "one deliverable yields one card across concurrent cadences"
    );
    let (linked_card, planned_cadence): (Option<Uuid>, Option<Uuid>) = sqlx::query_as(
        "SELECT card_id, planned_cadence_id FROM wbs_node WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.tenant.as_uuid())
    .bind(node)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the WBS link");
    assert_eq!(
        linked_card,
        Some(card),
        "the WBS link points to the committed card"
    );
    assert_eq!(
        planned_cadence,
        Some(f.cadence),
        "only the first cadence is recorded as planner"
    );

    let duplicate = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, description,
                           position, meta, wbs_node_id)
         VALUES ($1, $2, $3, $4, 'duplicate', '', 99, '{}'::jsonb, $5)
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.board)
    .bind(f.intake)
    .bind(f.card_type)
    .bind(node)
    .fetch_one(&db.super_pool)
    .await
    .expect_err("the database refuses a second card for the same wbs_node_id");
    let database = duplicate
        .as_database_error()
        .unwrap_or_else(|| panic!("expected a database refusal, got {duplicate}"));
    assert_eq!(
        database.code().as_deref(),
        Some("23505"),
        "the refusal must be a unique violation, not another error class: {duplicate}"
    );
    assert_eq!(
        database.constraint(),
        Some("card_tenant_wbs_node_unique_idx"),
        "the refusal must name the one-card-per-WBS-node index: {duplicate}"
    );
}
