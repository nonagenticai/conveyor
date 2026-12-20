//! conveyor#1453 P2 — `cards.get` carries the version an edit is preconditioned on
//! (`docs/design/GEMBA-WALK-SPEC.md` §5 Writes).
//!
//! The read emits the card's version as an `ETag`; `cards.update` accepts that `ETag` through
//! `If-Match` and refuses a stale one with `412` plus the current representation, so a client
//! sends the version it actually read instead of a guess.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

/// A project with its template board, and that board's `active` lane.
async fn board_and_lane(running: &support::Running) -> (String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": format!("Record etag {}", Uuid::now_v7().simple()),
                   "project_type_code": "delivery"}),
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
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    (board_id, text(&lane["list"], "id"))
}

async fn create_card(running: &support::Running, board: &str, lane: &str) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Card {}", Uuid::now_v7().simple()),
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

/// P2 / live-record-contract.3 — reading a card emits its version as an `ETag`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reading_a_card_emits_its_version_as_an_etag() {
    let (_pg, running, _seeded) = fixture().await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;

    let (status, headers, body) = running
        .invoke_full("cards.get", TOKEN, json!({"id": card}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        headers.get("etag").map(String::as_str),
        Some("\"1\""),
        "a fresh card reads at version 1"
    );
    assert_eq!(output(&body)["card"]["id"], json!(card));

    running.shutdown().await;
}

/// P2 / live-record-contract.4 — the `ETag` is accepted by an edit, and a stale one is refused
/// with `412` carrying the current representation (both versions visible).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_etag_is_accepted_and_a_stale_one_is_refused_with_the_current_card() {
    let (_pg, running, _seeded) = fixture().await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;

    let (status, headers, read) = running
        .invoke_full("cards.get", TOKEN, json!({"id": card}), None, None, None)
        .await;
    assert_eq!(status, 200, "{read}");
    let etag = headers
        .get("etag")
        .cloned()
        .expect("cards.get emits the card's ETag");
    assert_eq!(etag, "\"1\"");

    // The version the read carried is the precondition the edit succeeds with, and the edit
    // returns the new version.
    let (status, headers, updated) = running
        .invoke_full(
            "cards.update",
            TOKEN,
            json!({"id": card, "name": "Renamed by the sheet"}),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{updated}");
    assert_eq!(headers.get("etag").map(String::as_str), Some("\"2\""));
    assert_eq!(output(&updated)["name"], "Renamed by the sheet");

    // A client still holding the first version is refused, and the 412 names the current card.
    let (status, stale) = running
        .invoke(
            "cards.update",
            TOKEN,
            json!({"id": card, "name": "Stale write"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "{stale}");
    assert_eq!(
        stale["current"]["version"], 2,
        "the current representation is carried so the sent and current versions are both visible: {stale}"
    );
    assert_eq!(stale["current"]["name"], "Renamed by the sheet", "{stale}");

    running.shutdown().await;
}
