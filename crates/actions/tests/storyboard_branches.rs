//! #1953 — storyboard branches: the hidden fork, the three-way diff and the merge.
//!
//! The properties the unit's scenarios name: a fork is independent of its root and lives in a
//! hidden project, a diff is positional (`scene.position`, `panel.position`) because a copy re-ids
//! every row, and a merge applies only the branch's delta — refusing, and naming, a panel edited
//! differently on both sides.

mod support;

use reqwest::Method;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn key(prefix: &str) -> String {
    format!("{prefix}-{}", Uuid::now_v7().simple())
}

/// One scene holding named panels, each with a distinct shot number.
fn scenes(panels: &[(&str, &str)]) -> Value {
    json!([{
        "title": "Rooftop",
        "synopsis": "Night, above the city.",
        "panels": panels.iter().map(|(shot, action)| json!({
            "action_description": action,
            "dialogue": "",
            "vo_text": "",
            "shot_number": shot,
            "shot_size": "CU",
            "angle": "low",
            "movement": "push_in",
            "transition_out": "cut",
            "duration_seconds": 2.0,
            "characters": [],
            "props": [],
            "location": Value::Null,
        })).collect::<Vec<_>>(),
    }])
}

async fn create_board(running: &support::Running, board_key: &str, scenes: Value) -> Value {
    let (status, body) = running
        .invoke(
            "storyboards.create",
            TOKEN,
            json!({
                "key": board_key,
                "title": "Night watch",
                "verbatim_items": [],
                "assets": [],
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

async fn update_board(running: &support::Running, id: &str, scenes: Value) -> Value {
    let board = get_board(running, id).await;
    let lock = board["lock_version"]
        .as_i64()
        .expect("the board's lock version");
    let (status, body) = running
        .invoke(
            "storyboards.update",
            TOKEN,
            json!({"id": id, "scenes": scenes}),
            Some(&format!("\"{lock}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    body["output"].clone()
}

async fn fork(running: &support::Running, root_id: &str, name: &str) -> Value {
    let (status, body) = running
        .invoke(
            "storyboards.fork",
            TOKEN,
            json!({"storyboard_id": root_id, "name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    body["output"].clone()
}

async fn diff(
    running: &support::Running,
    branch_id: &str,
    against: &str,
    sibling: Option<&str>,
) -> Value {
    let mut input = json!({"branch_id": branch_id, "against": against});
    if let Some(sibling) = sibling {
        input["sibling_branch_id"] = json!(sibling);
    }
    let (status, body) = running
        .invoke("storyboards.diff", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    body["output"].clone()
}

/// The action descriptions of a board's first scene, in order.
fn actions(board: &Value) -> Vec<String> {
    board["scenes"][0]["panels"]
        .as_array()
        .expect("the scene's panels")
        .iter()
        .map(|panel| {
            panel["action_description"]
                .as_str()
                .expect("an action description")
                .to_owned()
        })
        .collect()
}

#[tokio::test]
async fn fork_is_hidden_and_independent() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let root = create_board(&running, &key("root"), scenes(&[("1A", "first cut")])).await;
    let root_id = root["id"].as_str().unwrap().to_owned();

    let branch = fork(&running, &root_id, "alt cut").await;
    assert_eq!(branch["root_storyboard_id"], root_id, "{branch}");
    assert_eq!(branch["name"], "alt cut");
    assert_eq!(branch["hidden"], true);
    let child_project = branch["child_project_id"]
        .as_str()
        .expect("a child project");
    let head = branch["head_storyboard_id"]
        .as_str()
        .expect("a head")
        .to_owned();
    assert_ne!(head, root_id);

    // The child project is absent from the default project listing.
    let (status, page) = running
        .http(Method::GET, "/api/projects", Some(TOKEN), &[], None)
        .await;
    assert_eq!(status, 200, "{page}");
    let listed = page["items"]
        .as_array()
        .expect("the project page")
        .iter()
        .any(|project| project["id"] == child_project);
    assert!(
        !listed,
        "a branch's hidden project is not in the default listing: {page}"
    );

    // Editing the fork changes the fork only.
    update_board(&running, &head, scenes(&[("1A", "branch cut")])).await;
    assert_eq!(
        actions(&get_board(&running, &head).await),
        vec!["branch cut"]
    );
    assert_eq!(
        actions(&get_board(&running, &root_id).await),
        vec!["first cut"]
    );
}

#[tokio::test]
async fn three_way_diff() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let root = create_board(
        &running,
        &key("root"),
        scenes(&[("1A", "alpha"), ("1B", "beta")]),
    )
    .await;
    let root_id = root["id"].as_str().unwrap().to_owned();
    let branch = fork(&running, &root_id, "cut-a").await;
    let branch_id = branch["id"].as_str().unwrap().to_owned();
    let head = branch["head_storyboard_id"].as_str().unwrap().to_owned();

    // A branch with no edits reports a clean diff against its base.
    let clean = diff(&running, &branch_id, "base", None).await;
    assert_eq!(clean["clean"], true, "{clean}");
    assert_eq!(clean["added"].as_array().unwrap().len(), 0);
    assert_eq!(clean["changed"].as_array().unwrap().len(), 0);
    assert_eq!(clean["removed"].as_array().unwrap().len(), 0);

    // Change one panel, drop another, add a third.
    update_board(
        &running,
        &head,
        scenes(&[("1A", "alpha edited"), ("1C", "gamma")]),
    )
    .await;

    let against_root = diff(&running, &branch_id, "root", None).await;
    assert_eq!(against_root["clean"], false, "{against_root}");
    assert_eq!(
        against_root["added"].as_array().unwrap().len(),
        1,
        "{against_root}"
    );
    assert_eq!(
        against_root["changed"].as_array().unwrap().len(),
        1,
        "{against_root}"
    );
    assert_eq!(
        against_root["removed"].as_array().unwrap().len(),
        1,
        "{against_root}"
    );
    assert_eq!(against_root["added"][0]["scene_position"], 0);
    assert_eq!(against_root["added"][0]["shot_number"], "1C");
    assert_eq!(against_root["changed"][0]["shot_number"], "1A");
    assert_eq!(against_root["removed"][0]["shot_number"], "1B");

    // A sibling comparison names the sibling branch it read.
    let sibling = fork(&running, &root_id, "cut-b").await;
    let sibling_id = sibling["id"].as_str().unwrap().to_owned();
    let against_sibling = diff(&running, &branch_id, "sibling", Some(&sibling_id)).await;
    assert_eq!(against_sibling["sibling_branch_id"], sibling_id);
    assert_eq!(against_sibling["clean"], false);
}

#[tokio::test]
async fn merge_root_and_sibling() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let root = create_board(
        &running,
        &key("root"),
        scenes(&[("1A", "alpha"), ("1B", "beta")]),
    )
    .await;
    let root_id = root["id"].as_str().unwrap().to_owned();

    let branch_a = fork(&running, &root_id, "cut-a").await;
    let branch_a_id = branch_a["id"].as_str().unwrap().to_owned();
    let head_a = branch_a["head_storyboard_id"].as_str().unwrap().to_owned();
    update_board(
        &running,
        &head_a,
        scenes(&[("1A", "alpha from a"), ("1B", "beta")]),
    )
    .await;

    // A clean branch merges into the root's draft and the merge is recorded.
    let (status, body) = running
        .invoke(
            "storyboards.merge",
            TOKEN,
            json!({"branch_id": branch_a_id, "target_storyboard_id": root_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["output"]["merge"]["status"], "merged", "{body}");
    assert_eq!(body["output"]["target_storyboard_id"], root_id);
    let merged_root = get_board(&running, &root_id).await;
    assert_eq!(actions(&merged_root), vec!["alpha from a", "beta"]);

    // A sibling keeps its own edit and gains the branch's non-conflicting panel.
    // The sibling is forked from the same root version, so both branches share one base.
    let branch_b = fork(&running, &root_id, "cut-b").await;
    let branch_b_id = branch_b["id"].as_str().unwrap().to_owned();
    let head_b = branch_b["head_storyboard_id"].as_str().unwrap().to_owned();
    update_board(
        &running,
        &head_b,
        scenes(&[("1A", "alpha"), ("1B", "beta from b")]),
    )
    .await;

    // The branch's delta lands in the sibling; the sibling's own edit survives.
    let (status, body) = running
        .invoke(
            "storyboards.merge",
            TOKEN,
            json!({"branch_id": branch_a_id, "target_storyboard_id": head_b}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let merged_b = get_board(&running, &head_b).await;
    assert_eq!(actions(&merged_b), vec!["alpha from a", "beta from b"]);
    let (status, branches) = running
        .invoke(
            "storyboards.branches",
            TOKEN,
            json!({"storyboard_id": root_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{branches}");
    let listed = branches["output"].as_array().expect("the branches");
    let merged = listed
        .iter()
        .find(|branch| branch["id"] == branch_a_id)
        .expect("branch A is listed");
    assert_eq!(merged["merged_into_storyboard_id"], head_b);
    let _ = branch_b_id;
}

#[tokio::test]
async fn merge_conflict() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let root = create_board(&running, &key("root"), scenes(&[("1A", "alpha")])).await;
    let root_id = root["id"].as_str().unwrap().to_owned();
    let branch = fork(&running, &root_id, "cut-c").await;
    let branch_id = branch["id"].as_str().unwrap().to_owned();
    let head = branch["head_storyboard_id"].as_str().unwrap().to_owned();

    update_board(&running, &head, scenes(&[("1A", "fork edit")])).await;
    update_board(&running, &root_id, scenes(&[("1A", "root edit")])).await;

    let (status, body) = running
        .invoke(
            "storyboards.merge",
            TOKEN,
            json!({"branch_id": branch_id, "target_storyboard_id": root_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    let detail = body.to_string();
    assert!(detail.contains("merge_conflict"), "{body}");
    assert!(detail.contains("scene 0 panel 0"), "{body}");

    // The refused merge changed nothing and did not mark the branch merged.
    assert_eq!(
        actions(&get_board(&running, &root_id).await),
        vec!["root edit"]
    );
    let (status, branches) = running
        .invoke(
            "storyboards.branches",
            TOKEN,
            json!({"storyboard_id": root_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{branches}");
    assert_eq!(
        branches["output"][0]["merged_into_storyboard_id"],
        Value::Null
    );
}
