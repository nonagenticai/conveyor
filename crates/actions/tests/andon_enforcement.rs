//! Issue #1258 P3 — the events and the enforcement: a local cord stops only its scope.
//!
//! `cargo test -p conveyor-actions --test andon_enforcement`
//!
//! P3.1: an engaged programme cord refuses a run created for that programme and does not
//! refuse one created for another programme. The refusal is the tenant cord's vocabulary —
//! `409 andon-engaged` — and a refused creation writes no run and no job.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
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

async fn create_programme(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// A project inside a programme, its board and its active lane. The project is activated in an
/// authorised tranche so a run may legitimately start on it (#2604 gates `runs.create`).
async fn create_programme_project(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    programme: &str,
    title: &str,
) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": title,
                "project_type_code": "delivery",
                "programme_id": programme,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let programme_id = Uuid::parse_str(programme).expect("programme uuid");
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, name, state)
         VALUES ($1, $2, 1, 'Tranche 1', 'authorised') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the authorised tranche");
    let review: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche_review (tenant_id, tranche_id, decision, evidence,
                                               reviewed_by)
         VALUES ($1, $2, 'continue', '{\"acceptance\": \"fixture\"}'::jsonb, $3)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the authorising review");
    sqlx::query(
        "UPDATE programme_tranche SET authorisation_review_id = $2
          WHERE tenant_id = $1 AND id = $3",
    )
    .bind(seeded.tenant_id)
    .bind(review)
    .bind(tranche)
    .execute(&pg.super_pool)
    .await
    .expect("link the review");
    sqlx::query(
        "UPDATE project SET meta = meta || '{\"tranche\": 1}'::jsonb
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&project_id).expect("project uuid"))
    .execute(&pg.super_pool)
    .await
    .expect("name the project's tranche");
    let (status, activated) = running
        .invoke(
            "projects.activate",
            TOKEN,
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{activated}");
    let (_, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    let board_id = text(&output(&view)["boards"][0], "id");
    let (_, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({"id": &board_id}),
            None,
            None,
            None,
        )
        .await;
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    (project_id, board_id, text(&lane["list"], "id"))
}

async fn create_card(running: &support::Running, board: &str, lane: &str) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Run scope {}", Uuid::now_v7().simple()),
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    text(output(&created), "id")
}

/// The card's run rows, read as the superuser so the count is the row's, not a projection's.
async fn runs_for(pg: &support::Pg, tenant: Uuid, card: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND card_id = $2")
        .bind(tenant)
        .bind(Uuid::parse_str(card).expect("a card uuid"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the card's runs")
}

/// @verify=P3.1 — a programme cord stops its programme and not another.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_programme_cord_refuses_its_own_programme_and_not_another() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Stopped programme").await;
    let other = create_programme(&running, "Running programme").await;
    let (_, board, lane) =
        create_programme_project(&pg, &seeded, &running, &programme, "Stopped").await;
    let (_, other_board, other_lane) =
        create_programme_project(&pg, &seeded, &running, &other, "Running").await;
    let stopped_card = create_card(&running, &board, &lane).await;
    let running_card = create_card(&running, &other_board, &other_lane).await;

    // Engage ONE programme's cord; the tenant cord stays released.
    let (status, body) = running
        .invoke(
            "andon.engage",
            TOKEN,
            json!({
                "reason": "programme drill",
                "scope_kind": "programme",
                "scope_id": programme,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["engaged"], true, "{body}");
    assert_eq!(output(&body)["scope_kind"], "programme", "{body}");
    assert_eq!(output(&body)["scope_id"], programme, "{body}");

    // The stopped programme's run is refused with the tenant cord's own vocabulary.
    let (status, body) = running
        .invoke(
            "runs.create",
            TOKEN,
            json!({"card_id": stopped_card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "andon-engaged", "{body}");
    assert_eq!(
        runs_for(&pg, seeded.tenant_id, &stopped_card).await,
        0,
        "a refused creation writes no run"
    );

    // Another programme's run is not refused by this cord.
    let (status, body) = running
        .invoke(
            "runs.create",
            TOKEN,
            json!({"card_id": running_card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(
        runs_for(&pg, seeded.tenant_id, &running_card).await,
        1,
        "the other programme's run is written"
    );
}
