//! The RQ-1 rework reading on `metrics.programme`: the terms, the null-safe rate and the
//! defect-class rows, derived at read time from the ledgers (D37, SPEC_V2 §7.5).
//!
//! `cargo test -p conveyor-actions --test rework_reading`.

#[path = "support/mod.rs"]
mod support;

use chrono::{Duration, Utc};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn programme(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
        .bind(seeded.tenant_id)
        .bind(format!("Rework {}", Uuid::now_v7().simple()))
        .fetch_one(&pg.super_pool)
        .await
        .expect("programme")
}

async fn project(pg: &support::Pg, seeded: &support::Seeded, programme: Uuid, key: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, status, programme_id)
         VALUES ($1, $2, $3, 'active', $4) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(key)
    .bind(format!("Project {key}"))
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("project")
}

struct Board {
    id: Uuid,
    card_type: Uuid,
    intake: Uuid,
    done: Uuid,
}

async fn board(pg: &support::Pg, seeded: &support::Seeded, project: Uuid) -> Board {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name) VALUES ($1, $2, 'Board') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("board");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, $2, 'Unit') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("unit-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("card type");
    let intake = list(pg, seeded, id, "Intake", 1, "intake").await;
    let done = list(pg, seeded, id, "Done", 2, "done").await;
    Board {
        id,
        card_type,
        intake,
        done,
    }
}

async fn list(
    pg: &support::Pg,
    seeded: &support::Seeded,
    board: Uuid,
    name: &str,
    position: i32,
    kind: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .bind(name)
    .bind(position)
    .bind(kind)
    .fetch_one(&pg.super_pool)
    .await
    .expect("list")
}

async fn card(pg: &support::Pg, seeded: &support::Seeded, board: &Board, name: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO card
             (tenant_id, board_id, list_id, card_type_id, name, position)
         VALUES ($1, $2, $3, $4, $5, 1024) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board.id)
    .bind(board.intake)
    .bind(board.card_type)
    .bind(name)
    .fetch_one(&pg.super_pool)
    .await
    .expect("card")
}

async fn moved_done(
    pg: &support::Pg,
    seeded: &support::Seeded,
    board: &Board,
    card_id: Uuid,
    at: chrono::DateTime<Utc>,
) {
    sqlx::query(
        "INSERT INTO event
             (tenant_id, topic, type, aggregate_type, aggregate_id, payload, created_at)
         VALUES ($1, $2, 'card.moved', 'card', $3, $4, $5)",
    )
    .bind(seeded.tenant_id)
    .bind(format!("board:{}", board.id))
    .bind(card_id)
    .bind(json!({"to_list_id": board.done.to_string(), "from_list_id": board.intake.to_string()}))
    .bind(at)
    .execute(&pg.super_pool)
    .await
    .expect("card.moved");
}

async fn run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: Uuid,
    card_id: Uuid,
    attempt: i32,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, attempt, status)
         VALUES ($1, $2, $3, $4, 'failed') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(card_id)
    .bind(project)
    .bind(attempt)
    .fetch_one(&pg.super_pool)
    .await
    .expect("run")
}

#[allow(clippy::too_many_arguments)]
async fn rejected(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: Uuid,
    card_id: Option<Uuid>,
    run_id: Option<Uuid>,
    meta: Value,
    at: chrono::DateTime<Utc>,
) {
    sqlx::query(
        "INSERT INTO approval
             (tenant_id, card_id, run_id, project_id, gate, kind, status, meta, created_at, updated_at)
         VALUES ($1, $2, $3, $4, 'review', 'gate', 'rejected', $5, $6, $6)",
    )
    .bind(seeded.tenant_id)
    .bind(card_id)
    .bind(run_id)
    .bind(project)
    .bind(meta)
    .bind(at)
    .execute(&pg.super_pool)
    .await
    .expect("approval");
}

async fn reading(running: &support::Running, programme: Uuid) -> Value {
    let (status, body) = running
        .invoke(
            "metrics.programme",
            TOKEN,
            json!({"programme_id": programme}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    output(&body)["rework"].clone()
}

/// @verify=P1.1 — the reading returns its terms and the rate in one response.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn programme_reading_reports_terms_and_rate() {
    let (pg, running, seeded) = fixture().await;
    let programme = programme(&pg, &seeded).await;
    let project = project(&pg, &seeded, programme, "REWORK").await;
    let board = board(&pg, &seeded, project).await;
    let now = Utc::now();

    // Four units reach done in the window — the denominator.
    let unit_a = card(&pg, &seeded, &board, "A").await;
    let unit_b = card(&pg, &seeded, &board, "B").await;
    let unit_c = card(&pg, &seeded, &board, "C").await;
    let unit_d = card(&pg, &seeded, &board, "D").await;
    for (unit, minutes) in [(unit_a, 40), (unit_b, 39), (unit_c, 38), (unit_d, 37)] {
        moved_done(&pg, &seeded, &board, unit, now - Duration::minutes(minutes)).await;
    }
    let run_a1 = run(&pg, &seeded, project, unit_a, 1).await;
    let _run_a2 = run(&pg, &seeded, project, unit_a, 2).await;
    let run_b1 = run(&pg, &seeded, project, unit_b, 1).await;
    let _run_c1 = run(&pg, &seeded, project, unit_c, 1).await;

    // A is rejected twice under C3 (once on the card, once on its run); B once under C7 through
    // its run; one rejection has no unit link and no class.
    rejected(
        &pg,
        &seeded,
        project,
        Some(unit_a),
        None,
        json!({"checklist_row": "C3"}),
        now - Duration::minutes(30),
    )
    .await;
    rejected(
        &pg,
        &seeded,
        project,
        None,
        Some(run_a1),
        json!({"checklist_row": "C3"}),
        now - Duration::minutes(29),
    )
    .await;
    rejected(
        &pg,
        &seeded,
        project,
        None,
        Some(run_b1),
        json!({"checklist_row": "C7"}),
        now - Duration::minutes(28),
    )
    .await;
    rejected(
        &pg,
        &seeded,
        project,
        None,
        None,
        json!({"description": "no unit link"}),
        now - Duration::minutes(27),
    )
    .await;

    let rework = reading(&running, programme).await;
    assert_eq!(rework["completed_units"], 4, "{rework}");
    assert_eq!(rework["returned_units"], 2, "{rework}");
    assert_eq!(rework["returned_approvals"], 4, "{rework}");
    assert_eq!(rework["unlinked_rejections"], 1, "{rework}");
    assert_eq!(rework["retried_units"], 1, "only unit A has an attempt > 1");
    assert_eq!(rework["total_runs"], 4, "{rework}");
    assert_eq!(
        rework["rework_runs"], 3,
        "run_a1 and run_b1 returned, run_a2 retried"
    );
    let rate = rework["rework_per_100_completed_units"]
        .as_f64()
        .expect("the rate is numeric when the window completed a unit");
    assert!(
        (rate - 50.0).abs() < 1e-9,
        "2 returned / 4 completed = 50, got {rate}"
    );
    let classes = rework["by_defect_class"].as_array().expect("classes");
    assert_eq!(classes.len(), 2, "{rework}");
    assert_eq!(classes[0]["checklist_row"], "C3");
    assert_eq!(classes[0]["units"], 1);
    assert_eq!(classes[0]["approvals"], 2);
    assert_eq!(classes[1]["checklist_row"], "C7");
    assert_eq!(classes[1]["units"], 1);
    assert_eq!(classes[1]["approvals"], 1);
}

/// @verify=P1.2 — the rate is null when nothing completed in the window.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rate_is_null_without_completed_units() {
    let (pg, running, seeded) = fixture().await;
    let programme = programme(&pg, &seeded).await;
    let project = project(&pg, &seeded, programme, "NOCOMPLETE").await;
    let board = board(&pg, &seeded, project).await;
    let now = Utc::now();
    let unit = card(&pg, &seeded, &board, "still in intake").await;
    rejected(
        &pg,
        &seeded,
        project,
        Some(unit),
        None,
        json!({"checklist_row": "C3"}),
        now - Duration::minutes(1),
    )
    .await;

    let rework = reading(&running, programme).await;
    assert_eq!(rework["completed_units"], 0, "{rework}");
    assert_eq!(rework["returned_units"], 1, "{rework}");
    assert!(
        rework["rework_per_100_completed_units"].is_null(),
        "no completed unit means no rate (never NaN or zero): {rework}"
    );
    assert_eq!(rework["by_defect_class"][0]["checklist_row"], "C3");
}
