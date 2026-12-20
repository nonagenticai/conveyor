//! #1804 — the storyboard panel board: the round-trip, the per-panel compare-and-swap and the
//! frozen approved version.
//!
//! The two properties the screen and the contract tests depend on: every w2v field survives a
//! create/read unchanged, and an approved version can never be edited in place — only restored
//! into a new draft.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn key(prefix: &str) -> String {
    format!("{prefix}-{}", Uuid::now_v7().simple())
}

/// One scene with one fully-populated panel, built from the twelve w2v fields.
fn scene_with_panel(duration_seconds: f64) -> Value {
    json!([{
        "title": "Rooftop",
        "synopsis": "Night, above the city.",
        "panels": [{
            "action_description": "Ada lifts the lantern",
            "dialogue": "We go now.",
            "vo_text": "The city hums below.",
            "shot_number": "12A",
            "shot_size": "CU",
            "angle": "low",
            "movement": "push_in",
            "transition_out": "dissolve",
            "duration_seconds": duration_seconds,
            "characters": ["Ada"],
            "props": ["Lantern"],
            "location": "Rooftop"
        }]
    }])
}

/// Create a board and return its `output` document.
async fn create_board(running: &support::Running, key: &str, scenes: Value) -> Value {
    let (status, body) = running
        .invoke(
            "storyboards.create",
            TOKEN,
            json!({
                "key": key,
                "title": "Night watch",
                "verbatim_items": [],
                "assets": [
                    {"kind": "character", "name": "Ada"},
                    {"kind": "prop", "name": "Lantern"},
                    {"kind": "location", "name": "Rooftop"}
                ],
                "scenes": scenes,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    body["output"].clone()
}

/// The panel ids of a board's first scene, in board order.
fn panel_ids(board: &Value) -> Vec<String> {
    board["scenes"][0]["panels"]
        .as_array()
        .expect("the scene's panels")
        .iter()
        .map(|panel| panel["id"].as_str().expect("a panel id").to_owned())
        .collect()
}

/// The panel positions of a board's first scene, in board order.
fn panel_positions(board: &Value) -> Vec<i64> {
    board["scenes"][0]["panels"]
        .as_array()
        .expect("the scene's panels")
        .iter()
        .map(|panel| panel["position"].as_i64().expect("a panel position"))
        .collect()
}

fn has_asset(board: &Value, name: &str) -> bool {
    board["assets"]
        .as_array()
        .expect("the assets")
        .iter()
        .any(|asset| asset["name"] == name)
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

/// Every w2v field round-trips; asset names resolve; two reads agree on order; an unknown field
/// and an out-of-vocabulary value are `422`; a panel approve stamps; a finalize approves; an edit
/// of the approved version is `409` and changes nothing; a restore lands version `n + 1`.
// @verify=t15-storyboard-panel-schema
// @verify=M5A-ST-1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn panel_board_round_trip() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let board_key = key("night-watch");
    let created = create_board(&running, &board_key, scene_with_panel(3.5)).await;
    let id = created["id"].as_str().expect("the board id").to_owned();
    assert_eq!(created["key"].as_str(), Some(board_key.as_str()));
    assert_eq!(created["version"], 1);
    assert_eq!(created["status"], "draft");

    let panel = &created["scenes"][0]["panels"][0];
    assert_eq!(panel["action_description"], "Ada lifts the lantern");
    assert_eq!(panel["dialogue"], "We go now.");
    assert_eq!(panel["vo_text"], "The city hums below.");
    assert_eq!(panel["shot_number"], "12A");
    assert_eq!(panel["shot_size"], "CU");
    assert_eq!(panel["angle"], "low");
    assert_eq!(panel["movement"], "push_in");
    assert_eq!(panel["transition_out"], "dissolve");
    assert_eq!(panel["duration_seconds"], 3.5);
    assert_eq!(panel["characters"].as_array().map(Vec::len), Some(1));
    assert_eq!(panel["props"].as_array().map(Vec::len), Some(1));
    assert!(panel["location_id"].is_string(), "{panel}");
    // The names resolved to tenant asset rows, returned alongside the board.
    assert!(has_asset(&created, "Ada"), "{created}");
    assert!(has_asset(&created, "Lantern"), "{created}");
    assert!(has_asset(&created, "Rooftop"), "{created}");
    // The panel references the RESOLVED asset's id, not merely a name that appears nearby.
    let asset = |name: &str| {
        created["assets"]
            .as_array()
            .expect("assets")
            .iter()
            .find(|asset| asset["name"] == name)
            .unwrap_or_else(|| panic!("asset {name} is returned: {created}"))
            .clone()
    };
    assert_eq!(panel["characters"][0], asset("Ada")["id"], "{panel}");
    assert_eq!(panel["props"][0], asset("Lantern")["id"], "{panel}");
    assert_eq!(panel["location_id"], asset("Rooftop")["id"], "{panel}");

    // Two independent reads return the same order.
    let first = get_board(&running, &id).await;
    let second = get_board(&running, &id).await;
    assert_eq!(panel_ids(&first), panel_ids(&second));
    assert_eq!(panel_ids(&first), panel_ids(&created));

    // An unknown field is refused by the input schema.
    let (status, body) = running
        .invoke(
            "storyboards.create",
            TOKEN,
            json!({"key": key("unknown"), "title": "x", "scenes": [], "bogus": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["code"], "unknown_field", "{body}");

    // A value outside the shot-size vocabulary is refused before the row is written, naming the
    // field (not a store/DB CHECK surfacing as a 500).
    let mut bad = scene_with_panel(1.0);
    bad[0]["panels"][0]["shot_size"] = json!("WIDE");
    let (status, body) = running
        .invoke(
            "storyboards.create",
            TOKEN,
            json!({"key": key("bad-vocab"), "title": "x", "scenes": bad}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["errors"][0]["field"], "shot_size", "{body}");
    assert_eq!(body["errors"][0]["code"], "invalid_value", "{body}");

    // Approving the panel stamps who and when.
    let panel_id = panel_ids(&created)[0].clone();
    let (status, body) = running
        .invoke(
            "storyboards.approve",
            TOKEN,
            json!({"id": id, "panel_id": panel_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let approved = &body["output"]["scenes"][0]["panels"][0];
    assert_eq!(
        approved["approved_by"],
        json!(seeded.user_id.to_string()),
        "{body}"
    );
    assert!(!approved["approved_at"].is_null(), "{body}");

    // Finalizing approves the version.
    let (status, body) = running
        .invoke(
            "storyboards.approve",
            TOKEN,
            json!({"id": id, "finalize": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["status"], "approved");
    assert_eq!(
        body["output"]["approved_by"],
        json!(seeded.user_id.to_string())
    );

    // A write to an approved version is `409`, and the row-set is unchanged.
    let (status, body) = running
        .invoke(
            "storyboards.update",
            TOKEN,
            json!({"id": id, "scenes": []}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    let unchanged = get_board(&running, &id).await;
    assert_eq!(unchanged["status"], "approved");
    assert_eq!(
        unchanged["scenes"][0]["panels"][0]["action_description"],
        "Ada lifts the lantern"
    );

    // Restoring the approved version copies it into a new draft at version + 1.
    let (status, body) = running
        .invoke(
            "storyboards.restore",
            TOKEN,
            json!({"source_version_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let restored = &body["output"];
    assert_eq!(restored["version"], 2);
    assert_eq!(restored["status"], "draft");
    assert_eq!(
        restored["scenes"][0]["panels"][0]["action_description"],
        "Ada lifts the lantern"
    );
    assert_ne!(restored["id"], id.as_str());

    running.shutdown().await;
}

/// A stale per-panel lock refuses the whole reorder and moves nothing; the current locks land; a
/// reorder of an approved version is `409` and leaves the order alone.
// @verify=t15-storyboard-version-immutable
// @verify=M5A-ST-1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stale_reorder_refused_and_version_is_immutable() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let mut scenes = scene_with_panel(1.0);
    scenes[0]["panels"] = json!([
        {"action_description": "first", "duration_seconds": 1.0},
        {"action_description": "second", "duration_seconds": 1.0}
    ]);
    let created = create_board(&running, &key("reorder"), scenes).await;
    let id = created["id"].as_str().expect("the board id").to_owned();
    let ids = panel_ids(&created);
    assert_eq!(ids.len(), 2);
    assert_eq!(panel_positions(&created), vec![0, 1]);

    // One stale lock refuses the whole reorder: the fresh panel does not move either.
    let (status, body) = running
        .invoke(
            "storyboards.reorder",
            TOKEN,
            json!({"id": id, "panels": [
                {"id": ids[0], "lock_version": 1},
                {"id": ids[1], "lock_version": 99}
            ]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(
        body["type"], "storyboard.version_mismatch",
        "the per-panel lock refusal is a 409 conflict: {body}"
    );
    assert_eq!(
        body["current"]["id"],
        id.as_str(),
        "the 409 carries the board the caller should re-read: {body}"
    );
    let after_stale = get_board(&running, &id).await;
    assert_eq!(panel_ids(&after_stale), ids, "no panel moved");
    assert_eq!(
        panel_positions(&after_stale),
        vec![0, 1],
        "no position moved"
    );

    // The current locks land, and the order reverses.
    let (status, body) = running
        .invoke(
            "storyboards.reorder",
            TOKEN,
            json!({"id": id, "panels": [
                {"id": ids[1], "lock_version": 1},
                {"id": ids[0], "lock_version": 1}
            ]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let reordered = body["output"].clone();
    assert_eq!(panel_ids(&reordered), vec![ids[1].clone(), ids[0].clone()]);
    assert_eq!(panel_positions(&reordered), vec![0, 1]);

    // Approve both panels and finalize; the version is now immutable.
    for panel_id in &ids {
        let (status, body) = running
            .invoke(
                "storyboards.approve",
                TOKEN,
                json!({"id": id, "panel_id": panel_id}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
    }
    let (status, body) = running
        .invoke(
            "storyboards.approve",
            TOKEN,
            json!({"id": id, "finalize": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["status"], "approved");
    assert_eq!(
        body["output"]["approved_by"],
        json!(seeded.user_id.to_string())
    );

    // A reorder of the approved version is refused and nothing moves.
    let (status, body) = running
        .invoke(
            "storyboards.reorder",
            TOKEN,
            json!({"id": id, "panels": [
                {"id": ids[0], "lock_version": 2},
                {"id": ids[1], "lock_version": 2}
            ]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    let after_frozen = get_board(&running, &id).await;
    assert_eq!(
        panel_ids(&after_frozen),
        vec![ids[1].clone(), ids[0].clone()]
    );

    // A new version supersedes the old without mutating it. Restore v1 into a draft, approve
    // its panels, finalise it: v2 becomes approved, and v1's rows are byte-identical to what
    // they were, with its status the only change (superseded, never content).
    let v1_before = get_board(&running, &id).await;
    let (status, body) = running
        .invoke(
            "storyboards.restore",
            TOKEN,
            json!({"source_version_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let v2 = &body["output"];
    assert_eq!(v2["version"], 2);
    assert_eq!(v2["status"], "draft");
    let v2_id = v2["id"].as_str().expect("v2 id").to_owned();
    let v2_panels: Vec<String> = v2["scenes"][0]["panels"]
        .as_array()
        .expect("v2 panels")
        .iter()
        .map(|panel| panel["id"].as_str().expect("panel id").to_owned())
        .collect();
    // The restored draft's panels start UNapproved: a restore must be approved again, or the
    // approve loop below would pass on a copy that silently carried the source's stamps.
    assert_eq!(
        v2_panels.len(),
        ids.len(),
        "a restore copies every source panel (an empty draft must not pass vacuously)"
    );
    assert!(
        v2["scenes"][0]["panels"]
            .as_array()
            .expect("v2 panels")
            .iter()
            .all(|panel| panel["approved_by"].is_null()),
        "a restored panel is unapproved: {v2}"
    );
    for panel in &v2_panels {
        let (status, body) = running
            .invoke(
                "storyboards.approve",
                TOKEN,
                json!({"id": v2_id, "panel_id": panel}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
    }
    let (status, body) = running
        .invoke(
            "storyboards.approve",
            TOKEN,
            json!({"id": v2_id, "finalize": true}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["status"], "approved");
    let v1_after = get_board(&running, &id).await;
    // The panel rows are unchanged; the header moves only its status (and the bookkeeping
    // columns a write always touches — lock_version/updated_at).
    assert_eq!(
        v1_after["scenes"], v1_before["scenes"],
        "superseding changes no v1 content row"
    );
    assert_eq!(
        v1_after["status"], "superseded",
        "v1 is superseded by the approved v2"
    );
    let v2_after = get_board(&running, &v2_id).await;
    assert_eq!(v2_after["status"], "approved");

    running.shutdown().await;
}
