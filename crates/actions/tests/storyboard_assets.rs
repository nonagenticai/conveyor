//! #2433 P3 — storyboard asset CRUD, scoped to the owning board.
//!
//! `cargo test -p conveyor-actions --test storyboard_assets`.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn key(prefix: &str) -> String {
    format!("{prefix}-{}", Uuid::now_v7().simple())
}

async fn create_board(running: &support::Running, board_key: &str) -> Value {
    let (status, body) = running
        .invoke(
            "storyboards.create",
            TOKEN,
            json!({
                "key": board_key,
                "title": "Assets",
                "scenes": [{
                    "title": "One",
                    "panels": [{"action_description": "a quiet room", "duration_seconds": 1.0}]
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    body["output"].clone()
}

async fn list_assets(running: &support::Running, board_id: &str) -> Vec<Value> {
    let (status, body) = running
        .invoke(
            "storyboards.asset_list",
            TOKEN,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    body["output"].as_array().expect("the asset list").clone()
}

async fn get_board(running: &support::Running, board_id: &str) -> Value {
    let (status, body) = running
        .invoke(
            "storyboards.get",
            TOKEN,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    body["output"].clone()
}

/// An asset round-trips through create, list, update and delete; each call observes the last
/// step's state, and the board's scenes and panels never change.
// @verify=STB.P3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn asset_crud_round_trip() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let board = create_board(&running, &key("asset-crud")).await;
    let id = board["id"].as_str().expect("the board id").to_owned();
    assert!(
        list_assets(&running, &id).await.is_empty(),
        "a fresh board has no assets"
    );

    let (status, body) = running
        .invoke(
            "storyboards.asset_create",
            TOKEN,
            json!({"id": id, "kind": "character", "name": "Ada", "description": "the lead"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let created = body["output"].clone();
    assert_eq!(created["kind"], json!("character"));
    assert_eq!(created["name"], json!("Ada"));
    assert_eq!(
        created["key"],
        json!("Ada"),
        "a blank key falls back to the name"
    );
    let asset_id = created["id"].as_str().expect("the asset id").to_owned();

    let listed = list_assets(&running, &id).await;
    assert_eq!(listed.len(), 1, "create is observed by list: {listed:?}");
    assert_eq!(listed[0], created);

    let (status, body) = running
        .invoke(
            "storyboards.asset_update",
            TOKEN,
            json!({
                "id": id,
                "asset_id": asset_id,
                "name": "Ada Lovelace",
                "description": "engineer",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["name"], json!("Ada Lovelace"));
    let listed = list_assets(&running, &id).await;
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0]["name"], json!("Ada Lovelace"));
    assert_eq!(listed[0]["description"], json!("engineer"));

    // The asset calls leave the scene/panel row-set exactly as it was.
    assert_eq!(
        get_board(&running, &id).await["scenes"],
        board["scenes"],
        "asset CRUD never touches scenes or panels"
    );

    let (status, body) = running
        .invoke(
            "storyboards.asset_delete",
            TOKEN,
            json!({"id": id, "asset_id": asset_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 204, "{body}");
    assert!(
        list_assets(&running, &id).await.is_empty(),
        "the deleted asset is absent from the list"
    );

    running.shutdown().await;
}

/// An asset owned by board A is refused under board B's id, and neither board's assets change.
// @verify=STB.P3.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cross_board_asset_access_is_refused() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let board_a = create_board(&running, &key("board-a")).await;
    let board_b = create_board(&running, &key("board-b")).await;
    let id_a = board_a["id"].as_str().expect("board A").to_owned();
    let id_b = board_b["id"].as_str().expect("board B").to_owned();

    let (status, body) = running
        .invoke(
            "storyboards.asset_create",
            TOKEN,
            json!({"id": id_a, "kind": "prop", "name": "Lantern"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let asset_id = body["output"]["id"]
        .as_str()
        .expect("the asset id")
        .to_owned();
    let a_before = list_assets(&running, &id_a).await;
    let b_before = list_assets(&running, &id_b).await;
    assert_eq!(a_before.len(), 1);
    assert!(b_before.is_empty());

    // Updating A's asset under B's board is refused.
    let (status, body) = running
        .invoke(
            "storyboards.asset_update",
            TOKEN,
            json!({"id": id_b, "asset_id": asset_id, "name": "Stolen"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], json!("storyboard.asset_not_found"), "{body}");

    // Deleting it under B's board is refused too.
    let (status, body) = running
        .invoke(
            "storyboards.asset_delete",
            TOKEN,
            json!({"id": id_b, "asset_id": asset_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], json!("storyboard.asset_not_found"), "{body}");

    // Neither board's assets changed, and neither board's scenes changed.
    assert_eq!(list_assets(&running, &id_a).await, a_before);
    assert_eq!(list_assets(&running, &id_b).await, b_before);
    assert_eq!(
        get_board(&running, &id_a).await["scenes"],
        board_a["scenes"]
    );
    assert_eq!(
        get_board(&running, &id_b).await["scenes"],
        board_b["scenes"]
    );

    running.shutdown().await;
}
