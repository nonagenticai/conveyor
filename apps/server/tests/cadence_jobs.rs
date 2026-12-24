//! T10 (#82) P1.3 — the PI tick is idempotent.
//!
//! The first pass materialises the standing backlog into draft cards; the second sees no
//! planned cadence and creates none. The guard is the cadence's state, moved in the same
//! transaction as the drafts — not a timer and not a marker on the card. The fixture
//! approves the plan first: an unapproved cadence materialises nothing (#831 P2).
//!
//! `cargo test -p conveyor-server --test cadence_jobs`.

use crate::common;

use conveyor_domain::TenantId;
use conveyor_server::cadence;
use serde_json::{Value, json};
use uuid::Uuid;

struct Fixture {
    tenant: TenantId,
    cadence: Uuid,
    project: Uuid,
}

async fn fixture(db: &common::TestDb) -> Fixture {
    let slug = format!("cadence-{}", Uuid::now_v7().simple());
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, 'Cadence') RETURNING id")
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
    sqlx::query(
        "INSERT INTO app_licence (tenant_id, app_key, status, checked_at)
         VALUES ($1, 'conveyor', 'active', now())
         ON CONFLICT (tenant_id, app_key) DO UPDATE SET status = 'active'",
    )
    .bind(tenant_id)
    .execute(&db.super_pool)
    .await
    .expect("insert the licence");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Delivery', $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("PRJ-{}", Uuid::now_v7().simple()))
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
    sqlx::query(
        "INSERT INTO list (tenant_id, board_id, name, position, kind, wip_limit)
         VALUES ($1, $2, 'Active', 1, 'active', 4)",
    )
    .bind(tenant_id)
    .bind(board)
    .execute(&db.super_pool)
    .await
    .expect("insert the active lane");
    sqlx::query("INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'feature', 'Feature')")
        .bind(tenant_id)
        .execute(&db.super_pool)
        .await
        .expect("insert the card type");
    for index in 0..2 {
        sqlx::query(
            "INSERT INTO wbs_node (tenant_id, project_id, position, kind, title, status,
                                   business_value, time_criticality, risk_reduction, job_size)
             VALUES ($1, $2, $3, 'deliverable', $4, 'open', 3, 1, 1, 1)",
        )
        .bind(tenant_id)
        .bind(project)
        .bind(index)
        .bind(format!("backlog {index}"))
        .execute(&db.super_pool)
        .await
        .expect("insert a backlog row");
    }
    let cadence: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'pi', 'PI 1', $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(programme)
    .bind(json!({ "board_id": board, "card_type_code": "feature" }))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the cadence");
    let fixture = Fixture {
        tenant,
        cadence,
        project,
    };
    // The tick drafts nothing until a person approves the PI plan.
    approve_plan(db, &fixture).await;
    fixture
}

/// The approved human PI-plan gate the tick now requires.
async fn approve_plan(db: &common::TestDb, f: &Fixture) {
    let mut tx = conveyor_store::scope::begin_scoped(&db.super_pool, f.tenant)
        .await
        .expect("scope the plan gate");
    let mut new = conveyor_store::approval::NewApproval::new(
        conveyor_store::spine::PI_PLAN_APPROVAL_GATE,
        "plan",
    );
    new.meta = json!({ "target": f.cadence.to_string() });
    let approval = conveyor_store::approval::insert_approval_tx(&mut tx, f.tenant, &new)
        .await
        .expect("insert the plan gate");
    let approver: Uuid =
        sqlx::query_scalar("INSERT INTO app_user (display_name) VALUES ('Approver') RETURNING id")
            .fetch_one(&mut *tx)
            .await
            .expect("insert the approver");
    conveyor_store::approval::record_decision_tx(
        &mut tx,
        f.tenant,
        approval.id,
        &conveyor_domain::Decision::approve(approver),
        false,
    )
    .await
    .expect("approve the plan");
    tx.commit().await.expect("commit the plan gate");
}

#[tokio::test]
async fn pi_tick_is_idempotent() {
    let db = common::TestDb::fresh().await;
    let f = fixture(&db).await;

    let first = cadence::tick(&db.runtime, "conveyor", f.tenant)
        .await
        .expect("the first tick");
    assert_eq!(first.len(), 2, "one draft per backlog row");
    let drafted: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM wbs_node WHERE tenant_id = $1 AND project_id = $2 AND card_id IS NOT NULL",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("count drafted rows");
    assert_eq!(drafted, 2, "each draft names its backlog row");

    let second = cadence::tick(&db.runtime, "conveyor", f.tenant)
        .await
        .expect("the second tick");
    assert!(second.is_empty(), "a second tick creates none");

    let state: String = sqlx::query_scalar("SELECT state FROM programme_cadence WHERE id = $1")
        .bind(f.cadence)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the cadence");
    assert_eq!(state, "materialised", "the cadence records its pass");
}

/// @verify=cadence-demo-nonarray-evidence
#[tokio::test]
async fn demo_tick_ignores_non_array_evidence() {
    let db = common::TestDb::fresh().await;
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ($1, 'Demo evidence') RETURNING id",
    )
    .bind(format!("demo-evidence-{}", Uuid::now_v7().simple()))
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
    sqlx::query(
        "INSERT INTO app_licence (tenant_id, app_key, status, checked_at)
         VALUES ($1, 'conveyor', 'active', now())
         ON CONFLICT (tenant_id, app_key) DO UPDATE SET status = 'active'",
    )
    .bind(tenant_id)
    .execute(&db.super_pool)
    .await
    .expect("insert the licence");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Demo delivery', $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("PRJ-{}", Uuid::now_v7().simple()))
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the project");
    let cadence: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period)
         VALUES ($1, $2, 'demo', 'D1') RETURNING id",
    )
    .bind(tenant_id)
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the demo cadence");

    let array_evidence = json!(["acceptance/programme/demo.toml"]);
    let array_deliverable: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title, status, evidence)
         VALUES ($1, $2, 'deliverable', 'array evidence', 'accepted', $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(project)
    .bind(&array_evidence)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the array-evidence deliverable");
    for (title, evidence) in [
        (
            "object evidence",
            json!({
                "stage": "S4",
                "review_id": "01a227b6-2944-7dbd-9934-8b9cbf0b34f9",
                "acceptance": "the stage exit gate"
            }),
        ),
        ("string evidence", json!("docs/evidence/stage.json")),
    ] {
        sqlx::query(
            "INSERT INTO wbs_node (tenant_id, project_id, kind, title, status, evidence)
             VALUES ($1, $2, 'deliverable', $3, 'accepted', $4)",
        )
        .bind(tenant_id)
        .bind(project)
        .bind(title)
        .bind(evidence)
        .execute(&db.super_pool)
        .await
        .expect("insert a non-array-evidence deliverable");
    }

    // `tick` logs and rolls back a per-cadence error instead of returning it, so the demo
    // outcome is asserted through the cadence state and credits below, not this result.
    let created = cadence::tick(&db.runtime, "conveyor", tenant)
        .await
        .expect("the tick call itself completes; demo success is asserted below");
    assert!(created.is_empty(), "a demo tick drafts no cards");

    let state: String =
        sqlx::query_scalar("SELECT state FROM programme_cadence WHERE tenant_id = $1 AND id = $2")
            .bind(tenant_id)
            .bind(cadence)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the demo cadence");
    assert_eq!(state, "materialised", "the demo cadence advances");

    let credits: Vec<(Uuid, Value)> = sqlx::query_as(
        "SELECT (meta ->> 'deliverable_id')::uuid, meta -> 'evidence'
           FROM approval
          WHERE tenant_id = $1 AND gate = 'cadences.demo'
          ORDER BY 1",
    )
    .bind(tenant_id)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the demo credits");
    assert_eq!(
        credits,
        vec![(array_deliverable, array_evidence)],
        "only the array-evidence deliverable is credited"
    );
}
