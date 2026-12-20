//! #2433 P4 — named snapshots that restore a board exactly, and the panel/scene event feeds.
//!
//! `cargo test -p conveyor-actions --test storyboard_snapshots`.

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
                "title": "Snapshots",
                "scenes": [{
                    "title": "Scene One",
                    "synopsis": "before",
                    "panels": [{"action_description": "original", "duration_seconds": 2.0}]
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

async fn get_board(running: &support::Running, id: &str) -> Value {
    let (status, body) = running
        .invoke(
            "storyboards.get",
            TOKEN,
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    body["output"].clone()
}

/// The authored content of a board, without the row ids and locks a restore re-mints.
fn content(scenes: &Value) -> Vec<Value> {
    scenes
        .as_array()
        .expect("the scenes")
        .iter()
        .map(|scene| {
            json!({
                "position": scene["position"],
                "title": scene["title"],
                "synopsis": scene["synopsis"],
                "panels": scene["panels"]
                    .as_array()
                    .expect("the panels")
                    .iter()
                    .map(|panel| json!({
                        "position": panel["position"],
                        "action_description": panel["action_description"],
                        "dialogue": panel["dialogue"],
                        "vo_text": panel["vo_text"],
                        "shot_number": panel["shot_number"],
                        "shot_size": panel["shot_size"],
                        "angle": panel["angle"],
                        "movement": panel["movement"],
                        "transition_out": panel["transition_out"],
                        "duration_seconds": panel["duration_seconds"],
                        "approved_by": panel["approved_by"],
                        "approved_at": panel["approved_at"],
                        "vo_lines": panel["vo_lines"],
                    }))
                    .collect::<Vec<_>>(),
            })
        })
        .collect()
}

/// The full-replacement edit payload for a board read, changing the first scene's title.
fn edit_payload(board: &Value, first_scene_title: &str) -> Value {
    let scenes = board["scenes"].as_array().expect("the scenes");
    json!({
        "id": board["id"],
        "scenes": scenes
            .iter()
            .enumerate()
            .map(|(index, scene)| {
                let title = if index == 0 {
                    first_scene_title
                } else {
                    scene["title"].as_str().expect("a scene title")
                };
                json!({
                    "id": scene["id"],
                    "title": title,
                    "synopsis": scene["synopsis"],
                    "panels": scene["panels"]
                        .as_array()
                        .expect("the panels")
                        .iter()
                        .map(|panel| json!({
                            "id": panel["id"],
                            "action_description": panel["action_description"],
                            "dialogue": panel["dialogue"],
                            "vo_text": panel["vo_text"],
                            "shot_number": panel["shot_number"],
                            "shot_size": panel["shot_size"],
                            "angle": panel["angle"],
                            "movement": panel["movement"],
                            "transition_out": panel["transition_out"],
                            "duration_seconds": panel["duration_seconds"],
                            "characters": [],
                            "props": [],
                            "location": null,
                        }))
                        .collect::<Vec<_>>(),
                })
            })
            .collect::<Vec<_>>(),
    })
}

async fn list_snapshots(running: &support::Running, id: &str) -> Vec<Value> {
    let (status, body) = running
        .invoke(
            "storyboards.snapshot_list",
            TOKEN,
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    body["output"]
        .as_array()
        .expect("the snapshot list")
        .clone()
}

/// A snapshot restores the board's scenes and panels exactly, and deleting a second snapshot
/// removes only that snapshot from the list.
// @verify=STB.P4.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn snapshot_restore_and_delete() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let board = create_board(&running, &key("snapshot")).await;
    let id = board["id"].as_str().expect("the board id").to_owned();
    let before_content = content(&board["scenes"]);

    let (status, body) = running
        .invoke(
            "storyboards.snapshot_create",
            TOKEN,
            json!({"id": id, "name": "before"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let before_id = body["output"]["id"]
        .as_str()
        .expect("snapshot before")
        .to_owned();
    assert_eq!(body["output"]["board_version"], json!(1));

    // Edit the scene and its panel.
    let (status, body) = running
        .invoke(
            "storyboards.update",
            TOKEN,
            edit_payload(&board, "Scene Two"),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let edited = body["output"].clone();
    assert_eq!(edited["scenes"][0]["title"], json!("Scene Two"));

    let (status, body) = running
        .invoke(
            "storyboards.snapshot_create",
            TOKEN,
            json!({"id": id, "name": "after"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(list_snapshots(&running, &id).await.len(), 2);

    // Restore the first snapshot over the edit.
    let lock = edited["lock_version"].as_i64().expect("the board lock");
    let (status, body) = running
        .invoke(
            "storyboards.snapshot_restore",
            TOKEN,
            json!({"id": id, "snapshot_id": before_id, "lock_version": lock}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let restored = body["output"].clone();
    assert_eq!(
        content(&restored["scenes"]),
        before_content,
        "the restored scenes and panels equal the snapshot exactly"
    );
    let read = get_board(&running, &id).await;
    assert_eq!(content(&read["scenes"]), before_content);

    // Deleting the second snapshot removes only that one.
    let snapshots = list_snapshots(&running, &id).await;
    let after_id = snapshots
        .iter()
        .find(|snapshot| snapshot["name"] == json!("after"))
        .expect("the second snapshot")["id"]
        .as_str()
        .expect("its id")
        .to_owned();
    let (status, body) = running
        .invoke(
            "storyboards.snapshot_delete",
            TOKEN,
            json!({"id": id, "snapshot_id": after_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 204, "{body}");
    let left = list_snapshots(&running, &id).await;
    assert_eq!(left.len(), 1, "only the deleted snapshot left: {left:?}");
    assert_eq!(left[0]["name"], json!("before"));

    running.shutdown().await;
}

/// The panel feed and the scene feed report their own events in order, each with the board
/// version that produced it; a panel's feed never shows another panel's events.
// @verify=STB.P4.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn panel_and_scene_event_feeds() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "storyboards.create",
            TOKEN,
            json!({
                "key": key("events"),
                "title": "Event board",
                "scenes": [{
                    "title": "One",
                    "panels": [
                        {"action_description": "first", "duration_seconds": 1.0},
                        {"action_description": "second", "duration_seconds": 1.0}
                    ]
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let board = body["output"].clone();
    let id = board["id"].as_str().expect("the board id").to_owned();
    let scene_id = board["scenes"][0]["id"]
        .as_str()
        .expect("the scene id")
        .to_owned();
    let panels = board["scenes"][0]["panels"].as_array().expect("the panels");
    let first = panels[0]["id"].as_str().expect("panel one").to_owned();
    let second = panels[1]["id"].as_str().expect("panel two").to_owned();

    // Edit the panel (rewrite) and the scene (a full-row-set update).
    let (status, body) = running
        .invoke(
            "storyboards.panel_rewrite",
            TOKEN,
            json!({"id": id, "panel_id": first, "instruction": "rewritten", "lock_version": 1}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let edited = body["output"].clone();
    let lock = edited["lock_version"].as_i64().expect("the board lock");
    let (status, body) = running
        .invoke(
            "storyboards.update",
            TOKEN,
            edit_payload(&edited, "One, retitled"),
            Some(&format!("\"{lock}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    async fn feed(
        running: &support::Running,
        id: &str,
        panel_id: Option<&str>,
        scene_id: Option<&str>,
    ) -> Vec<Value> {
        let mut input = json!({"id": id});
        if let Some(panel_id) = panel_id {
            input["panel_id"] = json!(panel_id);
        }
        if let Some(scene_id) = scene_id {
            input["scene_id"] = json!(scene_id);
        }
        let (status, body) = running
            .invoke("storyboards.events", TOKEN, input, None, None, None)
            .await;
        assert_eq!(status, 200, "{body}");
        body["output"].as_array().expect("the events").clone()
    }

    let panel_feed = feed(&running, &id, Some(&first), None).await;
    let types: Vec<&str> = panel_feed
        .iter()
        .map(|event| event["event_type"].as_str().expect("an event type"))
        .collect();
    assert_eq!(
        types,
        vec!["created", "rewritten", "updated"],
        "the panel's own edits in order: {panel_feed:?}"
    );
    for event in &panel_feed {
        assert_eq!(event["subject_kind"], json!("panel"));
        assert_eq!(event["subject_id"], json!(first));
        assert_eq!(
            event["board_version"],
            json!(1),
            "the version that produced it"
        );
        assert_eq!(event["storyboard_id"], json!(id));
    }

    let other_feed = feed(&running, &id, Some(&second), None).await;
    let other_types: Vec<&str> = other_feed
        .iter()
        .map(|event| event["event_type"].as_str().expect("an event type"))
        .collect();
    assert_eq!(other_types, vec!["created", "updated"]);
    assert!(
        other_feed
            .iter()
            .all(|event| event["subject_id"] == json!(second)),
        "a panel's feed excludes the other panel's events: {other_feed:?}"
    );

    let scene_feed = feed(&running, &id, None, Some(&scene_id)).await;
    let scene_types: Vec<&str> = scene_feed
        .iter()
        .map(|event| event["event_type"].as_str().expect("an event type"))
        .collect();
    assert_eq!(scene_types, vec!["created", "updated"]);
    assert!(
        scene_feed.iter().all(|event| {
            event["subject_kind"] == json!("scene") && event["subject_id"] == json!(scene_id)
        }),
        "the scene feed reports only its own subject: {scene_feed:?}"
    );

    running.shutdown().await;
}
