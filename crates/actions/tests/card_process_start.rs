//! C2 — a card moved into the Active lane starts the seeded development process its card type
//! selects (conveyor#4310).
//!
//! `crates/actions/src/board/delivery.rs:start_development_process_tx`, called from `cards.move`
//! in the move's own transaction, resolves the published `<card_type_code>.DOING` process for a
//! `development_*` card type and starts it through `process_runs_start`. A card type that names
//! no published development process moves exactly as today, and the existing `delivery`-card
//! binding refusal stays ahead of the move.

use crate::support;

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
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue vocabulary");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

/// A project type whose matrix lets a card of `card_type_code` move `intake → active → done`.
async fn seed_project_type(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project_type_code: &str,
    card_type_code: &str,
) {
    let matrix = json!({
        card_type_code: {
            "intake": ["active"],
            "active": ["done"],
            "done": ["archive"],
        }
    });
    sqlx::query(
        "INSERT INTO catalogue_entry (tenant_id, kind, code, label, meta, sort)
         VALUES ($1, 'project_type', $2, $2, $3, 0)
         ON CONFLICT (tenant_id, kind, code) DO UPDATE SET meta = excluded.meta",
    )
    .bind(seeded.tenant_id)
    .bind(project_type_code)
    .bind(json!({ "matrix": matrix }))
    .execute(&pg.super_pool)
    .await
    .expect("seed the project type");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
}

/// A project of `project_type_code`, its board, and its intake and active lanes.
async fn project_board_lanes(
    running: &support::Running,
    project_type_code: &str,
) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Process start {}", Uuid::now_v7().simple()),
                "project_type_code": project_type_code,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lists = output(&board)["lists"]
        .as_array()
        .expect("the board's lanes");
    let lane = |kind: &str| {
        lists
            .iter()
            .find(|row| row["list"]["kind"] == kind)
            .map(|row| text(&row["list"], "id"))
            .unwrap_or_else(|| panic!("no {kind} lane in {board}"))
    };
    (board_id, lane("intake"), lane("active"))
}

async fn create_card(
    running: &support::Running,
    board: &str,
    lane: &str,
    card_type_code: &str,
) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Card {}", Uuid::now_v7().simple()),
                "card_type_code": card_type_code,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    text(output(&created), "id")
}

async fn etag_of_card(running: &support::Running, card: &str) -> String {
    let (status, view) = running
        .invoke("cards.get", TOKEN, json!({"id": card}), None, None, None)
        .await;
    assert_eq!(status, 200, "{view}");
    let version = output(&view)["card"]["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("no version in {view}"));
    format!("\"{version}\"")
}

/// The card's runs as `(run_id, status, process_key)`.
async fn card_runs(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
) -> Vec<(Uuid, String, String)> {
    sqlx::query_as(
        "SELECT r.id, r.status, key
           FROM run r
           JOIN process p ON p.tenant_id = r.tenant_id AND p.id = r.process_id
          WHERE r.tenant_id = $1 AND r.card_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(card).expect("card id"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("the card's runs")
}

/// A `delivery` card type and the matrix row letting it move `intake → active`.
async fn seed_delivery_card_type(pg: &support::Pg, seeded: &support::Seeded) {
    sqlx::query(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'delivery', 'Delivery')
         ON CONFLICT (tenant_id, code) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the delivery card type");
    sqlx::query(
        "UPDATE catalogue_entry
            SET meta = jsonb_set(meta, '{matrix,delivery}',
                                 '{\"intake\": [\"active\"], \"active\": [\"done\"]}'::jsonb)
          WHERE tenant_id = $1 AND kind = 'project_type' AND code = 'delivery'",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the delivery matrix");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
}

/// @verify=CARDSTART.1 — a card of a seeded development type moved into Active starts its
/// published `development_feature_new.DOING` process on the card.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_card_moved_into_active_starts_its_seeded_development_process() {
    let (pg, running, seeded) = fixture().await;
    seed_project_type(
        &pg,
        &seeded,
        "development_process_start",
        "development_feature_new",
    )
    .await;
    conveyor_store::process_seed::apply_type(&pg.runtime, seeded.tenant, "development_feature_new")
        .await
        .expect("the development_feature_new processes publish");
    let (board, intake, active) = project_board_lanes(&running, "development_process_start").await;
    let card = create_card(&running, &board, &intake, "development_feature_new").await;
    let etag = etag_of_card(&running, &card).await;

    let (status, moved) = running
        .invoke(
            "cards.move",
            TOKEN,
            json!({"id": card, "list_id": active}),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{moved}");

    let (status, view) = running
        .invoke("cards.get", TOKEN, json!({"id": card}), None, None, None)
        .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(
        output(&view)["card"]["list_id"],
        json!(active),
        "the card is in the active lane: {view}"
    );

    let runs = card_runs(&pg, &seeded, &card).await;
    assert_eq!(runs.len(), 1, "the move started exactly one run: {runs:?}");
    assert_eq!(runs[0].1, "running", "{runs:?}");
    assert_eq!(runs[0].2, "development_feature_new.DOING", "{runs:?}");

    let steps: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run_step WHERE tenant_id = $1 AND run_id = $2")
            .bind(seeded.tenant_id)
            .bind(runs[0].0)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the run's materialised steps");
    assert_eq!(steps, 5, "the DOING process materialised its five steps");
}

/// @verify=CARDSTART.2 — a card whose type names no seeded development process moves exactly as
/// today and starts no run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_card_type_with_no_seeded_process_moves_unchanged() {
    let (pg, running, seeded) = fixture().await;
    seed_project_type(&pg, &seeded, "unmapped_process_start", "architecture_task").await;
    let (board, intake, active) = project_board_lanes(&running, "unmapped_process_start").await;
    let card = create_card(&running, &board, &intake, "architecture_task").await;
    let etag = etag_of_card(&running, &card).await;

    let (status, moved) = running
        .invoke(
            "cards.move",
            TOKEN,
            json!({"id": card, "list_id": active}),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{moved}");
    let (status, view) = running
        .invoke("cards.get", TOKEN, json!({"id": card}), None, None, None)
        .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(output(&view)["card"]["list_id"], json!(active), "{view}");
    assert!(
        card_runs(&pg, &seeded, &card).await.is_empty(),
        "no process is published for architecture_task, so the move starts no run"
    );
}

/// @verify=CARDSTART.3 — a `delivery` card with no job binding is still refused
/// `422 card_unassigned` ahead of the move, stays in intake and starts no run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_delivery_card_without_a_binding_is_refused_card_unassigned() {
    let (pg, running, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, intake, active) = project_board_lanes(&running, "delivery").await;
    let card = create_card(&running, &board, &intake, "delivery").await;
    let etag = etag_of_card(&running, &card).await;

    let (status, refused) = running
        .invoke(
            "cards.move",
            TOKEN,
            json!({"id": card, "list_id": active}),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["type"],
        json!("card_unassigned"),
        "the existing binding refusal is unchanged: {refused}"
    );
    let (status, view) = running
        .invoke("cards.get", TOKEN, json!({"id": card}), None, None, None)
        .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(output(&view)["card"]["list_id"], json!(intake), "{view}");
    assert!(
        card_runs(&pg, &seeded, &card).await.is_empty(),
        "a refused move starts no run"
    );
}
