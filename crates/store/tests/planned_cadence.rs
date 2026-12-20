//! T10 (#82) P3 — a planned item records the cadence that planned it, so a later PI does not
//! re-select it (SPEC_V2 §8.3; v1-p82-5; conveyor#2090 LIFE.12).
//!
//! `cargo test -p conveyor-store --test planned_cadence`.
//!
//! This target lives beside, not inside, `programme_cadence.rs`: the PI-planning fixture is that
//! suite's and the lane this slice runs on reserves that file. Both name the store's one
//! `materialise_pi_tx` path, so the column and the predicate stay one subject.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::spine;
use serde_json::json;
use uuid::Uuid;

struct Fixture {
    tenant: TenantId,
    cadence: Uuid,
    programme: Uuid,
    project: Uuid,
    board: Uuid,
}

/// One tenant, programme, project, board (intake + active lanes) and a PI cadence naming it.
async fn fixture(db: &support::TestDb) -> Fixture {
    let slug = format!("planned-{}", Uuid::now_v7().simple());
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, 'Planned') RETURNING id")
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
    .bind(format!("PLN-{}", Uuid::now_v7().simple()))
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
    sqlx::query(
        "INSERT INTO list (tenant_id, board_id, name, position, kind, wip_limit)
         VALUES ($1, $2, 'Intake', 0, 'intake', NULL)",
    )
    .bind(tenant_id)
    .bind(board)
    .execute(&db.super_pool)
    .await
    .expect("insert the intake lane");
    let _active_list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind, wip_limit)
         VALUES ($1, $2, 'Active', 1, 'active', 10) RETURNING id",
    )
    .bind(tenant_id)
    .bind(board)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the active lane");
    let _card_type: Uuid = sqlx::query_scalar(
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
        cadence,
        programme,
        project,
        board,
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
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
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

/// One open backlog row with the four typed WSJF inputs.
async fn backlog(
    db: &support::TestDb,
    tenant: TenantId,
    project: Uuid,
    title: &str,
    inputs: (i32, i32, i32, i32),
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, position, kind, title, status,
                               business_value, time_criticality, risk_reduction, job_size)
         VALUES ($1, $2, 0, 'deliverable', $3, 'open', $4, $5, $6, $7) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .bind(title)
    .bind(inputs.0)
    .bind(inputs.1)
    .bind(inputs.2)
    .bind(inputs.3)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a backlog row")
}

async fn materialise(db: &support::TestDb, tenant: TenantId, cadence: Uuid) -> Vec<Uuid> {
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let outcome = spine::materialise_pi_tx(&mut tx, tenant, cadence)
        .await
        .expect("materialise the cadence");
    tx.commit().await.expect("commit");
    outcome.cards
}

/// @verify=LIFE.12
#[tokio::test]
async fn a_planned_item_records_its_cadence() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    approve_plan(&db, f.tenant, f.cadence).await;
    let planned = backlog(&db, f.tenant, f.project, "planned", (3, 1, 1, 1)).await;

    let cards = materialise(&db, f.tenant, f.cadence).await;
    assert_eq!(cards.len(), 1, "the one backlog row drafts");
    let recorded: Option<Uuid> = sqlx::query_scalar(
        "SELECT planned_cadence_id FROM wbs_node WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.tenant.as_uuid())
    .bind(planned)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the planned cadence");
    assert_eq!(
        recorded,
        Some(f.cadence),
        "the planned item names the cadence that planned it"
    );

    // Drop the card link: the planning record — not the card — is what a later PI must honour.
    sqlx::query("UPDATE wbs_node SET card_id = NULL WHERE tenant_id = $1 AND id = $2")
        .bind(f.tenant.as_uuid())
        .bind(planned)
        .execute(&db.super_pool)
        .await
        .expect("clear the card link");

    let next = cadence(&db, f.tenant, f.programme, f.board, "PI 2").await;
    approve_plan(&db, f.tenant, next).await;
    let fresh = backlog(&db, f.tenant, f.project, "fresh", (1, 0, 0, 1)).await;

    let second = materialise(&db, f.tenant, next).await;
    assert_eq!(
        second.len(),
        1,
        "the later PI drafts only the unplanned row"
    );
    let planned_again: Option<Uuid> =
        sqlx::query_scalar("SELECT card_id FROM wbs_node WHERE tenant_id = $1 AND id = $2")
            .bind(f.tenant.as_uuid())
            .bind(planned)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the planned item after the later PI");
    assert_eq!(
        planned_again, None,
        "a planned item is not re-selected by a later PI period"
    );
    let fresh_cadence: Option<Uuid> = sqlx::query_scalar(
        "SELECT planned_cadence_id FROM wbs_node WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.tenant.as_uuid())
    .bind(fresh)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the fresh item's cadence");
    assert_eq!(
        fresh_cadence,
        Some(next),
        "the later PI records itself on the item it planned"
    );
}
