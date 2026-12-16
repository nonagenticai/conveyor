//! The RQ-1 rework reading (`metrics.programme.rework`): terms derived at read time from the
//! approval, run, card and event ledgers, with no stored roll-up (D37, SPEC_V2 §7.5).
//!
//! `cargo test -p conveyor-store --test rework_reading`.

#[path = "support/mod.rs"]
mod support;

use chrono::{Duration, Utc};
use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::metrics;
use serde_json::json;
use uuid::Uuid;

/// The tables a read must not touch. A metric that writes is an opinion, not a read.
const LEDGERS: &[&str] = &[
    "approval",
    "approval_decision",
    "gate_refusal",
    "programme_tranche",
    "programme_tranche_review",
    "run",
    "event",
    "inference_call",
    "tool_call",
    "card",
    "metric_threshold",
    "metric_reconciliation",
];

async fn row_counts(db: &support::TestDb) -> Vec<(String, i64)> {
    let mut out = Vec::with_capacity(LEDGERS.len());
    for table in LEDGERS {
        let count: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
                .fetch_one(&db.super_pool)
                .await
                .unwrap_or_else(|error| panic!("count {table}: {error}"));
        out.push(((*table).to_owned(), count));
    }
    out
}

async fn seeded(db: &support::TestDb, slug: &str) -> (TenantId, support::Seeded) {
    let seed = support::seed_tenant(&db.super_pool, slug).await;
    let tenant = TenantId::from_uuid(seed.tenant).expect("the seed tenant id");
    (tenant, seed)
}

async fn list(
    db: &support::TestDb,
    tenant: Uuid,
    board: Uuid,
    name: &str,
    position: i32,
    kind: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(tenant)
    .bind(board)
    .bind(name)
    .bind(position)
    .bind(kind)
    .fetch_one(&db.super_pool)
    .await
    .unwrap_or_else(|error| panic!("seed list {name}: {error}"))
}

async fn card(
    db: &support::TestDb,
    seed: &support::Seeded,
    list_id: Uuid,
    created_at: chrono::DateTime<Utc>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO card
             (tenant_id, board_id, list_id, card_type_id, name, position, created_at)
         VALUES ($1, $2, $3, $4, 'rework unit', 1024, $5) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.board)
    .bind(list_id)
    .bind(seed.card_type)
    .bind(created_at)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed card")
}

async fn moved(
    db: &support::TestDb,
    seed: &support::Seeded,
    card_id: Uuid,
    from: Uuid,
    to: Uuid,
    at: chrono::DateTime<Utc>,
) {
    sqlx::query(
        "INSERT INTO event
             (tenant_id, topic, type, aggregate_type, aggregate_id, payload, created_at)
         VALUES ($1, $2, 'card.moved', 'card', $3, $4, $5)",
    )
    .bind(seed.tenant)
    .bind(format!("board:{}", seed.board))
    .bind(card_id)
    .bind(json!({"to_list_id": to.to_string(), "from_list_id": from.to_string()}))
    .bind(at)
    .execute(&db.super_pool)
    .await
    .expect("seed card.moved");
}

async fn run_for(
    db: &support::TestDb,
    seed: &support::Seeded,
    card_id: Uuid,
    attempt: i32,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, attempt)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(card_id)
    .bind(seed.project)
    .bind(attempt)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed run")
}

#[allow(clippy::too_many_arguments)]
async fn rejected(
    db: &support::TestDb,
    seed: &support::Seeded,
    card_id: Option<Uuid>,
    run_id: Option<Uuid>,
    meta: serde_json::Value,
    at: chrono::DateTime<Utc>,
) {
    sqlx::query(
        "INSERT INTO approval
             (tenant_id, card_id, run_id, project_id, gate, kind, status, meta, created_at, updated_at)
         VALUES ($1, $2, $3, $4, 'review', 'gate', 'rejected', $5, $6, $6)",
    )
    .bind(seed.tenant)
    .bind(card_id)
    .bind(run_id)
    .bind(seed.project)
    .bind(meta)
    .bind(at)
    .execute(&db.super_pool)
    .await
    .expect("seed rejected approval");
}

/// @verify=P1.3 — defect classes group distinct units and ignore free text.
#[tokio::test]
async fn classes_group_distinct_units_and_ignore_free_text() {
    let db = support::TestDb::fresh().await;
    let (tenant, seed) = seeded(&db, "rework-classes").await;
    let now = Utc::now();
    let intake = list(&db, seed.tenant, seed.board, "Intake", 1, "intake").await;
    let unit_a = card(&db, &seed, intake, now - Duration::minutes(120)).await;
    let unit_b = card(&db, &seed, intake, now - Duration::minutes(110)).await;
    let run_a = run_for(&db, &seed, unit_a, 1).await;
    let run_b = run_for(&db, &seed, unit_b, 1).await;

    // Unit A is rejected twice under C3 (once directly on the card, once through its run), once
    // under C7, and once with no recorded class. Unit B is rejected under free text and an
    // out-of-range row that is not a checklist row.
    rejected(
        &db,
        &seed,
        Some(unit_a),
        None,
        json!({"checklist_row": "C3"}),
        now - Duration::minutes(30),
    )
    .await;
    rejected(
        &db,
        &seed,
        None,
        Some(run_a),
        json!({"checklist_row": "C3"}),
        now - Duration::minutes(29),
    )
    .await;
    rejected(
        &db,
        &seed,
        Some(unit_a),
        None,
        json!({"checklist_row": "C7"}),
        now - Duration::minutes(28),
    )
    .await;
    rejected(
        &db,
        &seed,
        Some(unit_a),
        None,
        json!({"description": "free text"}),
        now - Duration::minutes(27),
    )
    .await;
    rejected(
        &db,
        &seed,
        Some(unit_b),
        None,
        json!({"checklist_row": "C20"}),
        now - Duration::minutes(26),
    )
    .await;
    rejected(
        &db,
        &seed,
        None,
        Some(run_b),
        json!({"description": "no class"}),
        now - Duration::minutes(25),
    )
    .await;
    // Outside the window: neither a return nor a class row.
    rejected(
        &db,
        &seed,
        Some(unit_b),
        None,
        json!({"checklist_row": "C3"}),
        now - Duration::hours(5),
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let reading = metrics::rework_reading_tx(
        &mut tx,
        tenant,
        now - Duration::hours(1),
        now + Duration::hours(1),
    )
    .await
    .expect("read the rework terms");
    tx.commit().await.expect("commit");

    assert_eq!(
        reading.completed_units, 0,
        "no card reached done in the window"
    );
    assert_eq!(
        reading.returned_units, 2,
        "units A and B returned once each"
    );
    assert_eq!(
        reading.returned_approvals, 6,
        "six rejections in the window"
    );
    assert_eq!(
        reading.unlinked_rejections, 0,
        "every rejection links a unit or run"
    );
    let classes: Vec<(&str, i64, i64)> = reading
        .by_defect_class
        .iter()
        .map(|row| (row.checklist_row.as_str(), row.units, row.approvals))
        .collect();
    assert_eq!(
        classes,
        vec![("C3", 1, 2), ("C7", 1, 1)],
        "C3 counts its two rejections as one distinct unit; C7 is one each; free text and C20 add no class"
    );
    assert_eq!(reading.retried_units, 0, "no run attempt > 1 in the window");
    assert_eq!(
        reading.total_runs, 3,
        "two runs created by the test plus the fixture's seeded run"
    );
    assert_eq!(
        reading.rework_runs, 2,
        "both runs returned by their rejected approvals"
    );
}

/// @verify=P1.4 — the read writes no ledger row.
#[tokio::test]
async fn reading_writes_no_ledger_row() {
    let db = support::TestDb::fresh().await;
    let (tenant, seed) = seeded(&db, "rework-no-write").await;
    let now = Utc::now();
    let intake = list(&db, seed.tenant, seed.board, "Intake", 1, "intake").await;
    let active = list(&db, seed.tenant, seed.board, "Active", 2, "active").await;
    let done = list(&db, seed.tenant, seed.board, "Done", 3, "done").await;
    let unit = card(&db, &seed, intake, now - Duration::minutes(120)).await;
    moved(
        &db,
        &seed,
        unit,
        intake,
        active,
        now - Duration::minutes(90),
    )
    .await;
    moved(&db, &seed, unit, active, done, now - Duration::minutes(60)).await;
    let run = run_for(&db, &seed, unit, 1).await;
    rejected(
        &db,
        &seed,
        None,
        Some(run),
        json!({"checklist_row": "C5"}),
        now - Duration::minutes(55),
    )
    .await;

    let before = row_counts(&db).await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let reading = metrics::rework_reading_tx(
        &mut tx,
        tenant,
        now - Duration::hours(2),
        now + Duration::hours(1),
    )
    .await
    .expect("read the rework terms");
    tx.commit().await.expect("commit");
    let after = row_counts(&db).await;

    assert_eq!(before, after, "the rework reading wrote a ledger row");
    assert_eq!(reading.completed_units, 1, "one card reached done");
    assert_eq!(reading.returned_units, 1, "that unit was returned once");
    assert_eq!(reading.rework_runs, 1, "its run was returned");
    assert_eq!(
        reading.total_runs, 2,
        "the test's run plus the fixture's seeded run"
    );
    assert_eq!(reading.by_defect_class.len(), 1);
    assert_eq!(reading.by_defect_class[0].checklist_row, "C5");
    assert_eq!(reading.by_defect_class[0].units, 1);
}
