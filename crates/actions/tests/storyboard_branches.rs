//! #1953 — storyboard branches: the hidden fork, the three-way diff and the merge.
//!
//! The properties the unit's scenarios name: a fork is independent of its root and lives in a
//! hidden project, a diff is positional (`scene.position`, `panel.position`) because a copy re-ids
//! every row, and a merge applies only the branch's delta — refusing, and naming, a panel edited
//! differently on both sides.

#[path = "support/mod.rs"]
mod support;

use reqwest::Method;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn key(prefix: &str) -> String {
    format!("{prefix}-{}", Uuid::now_v7().simple())
}

/// One scene holding named panels, each with the shot number the tuple carries.
fn scene(title: &str, panels: &[(&str, &str)]) -> Value {
    prose_scene(title, "", panels)
}

/// One scene with an explicit synopsis and named panels.
fn prose_scene(title: &str, synopsis: &str, panels: &[(&str, &str)]) -> Value {
    json!({
        "title": title,
        "synopsis": synopsis,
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
    })
}

/// A one-scene board payload from `(shot, action)` pairs.
fn scenes(panels: &[(&str, &str)]) -> Value {
    json!([scene("Rooftop", panels)])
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

/// The action descriptions of one scene, in order.
fn scene_actions(board: &Value, scene: usize) -> Vec<String> {
    board["scenes"][scene]["panels"]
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

/// The action descriptions of a board's first scene, in order.
fn actions(board: &Value) -> Vec<String> {
    scene_actions(board, 0)
}

/// One scene's synopsis.
fn scene_synopsis(board: &Value, scene: usize) -> &str {
    board["scenes"][scene]["synopsis"]
        .as_str()
        .expect("the scene's synopsis")
}

/// Approve every panel, then finalize the version.
async fn approve_board(running: &support::Running, id: &str) {
    let board = get_board(running, id).await;
    let scenes = board["scenes"].as_array().expect("the board's scenes");
    for scene in scenes {
        for panel in scene["panels"].as_array().expect("the scene's panels") {
            let panel_id = panel["id"].as_str().expect("a panel id");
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
    assert_eq!(body["output"]["status"], "approved", "{body}");
}

/// Copy a version into a new draft.
async fn restore(running: &support::Running, source_id: &str) -> Value {
    let (status, body) = running
        .invoke(
            "storyboards.restore",
            TOKEN,
            json!({"source_version_id": source_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    body["output"].clone()
}

/// Merge a branch into a target, returning the raw status and body.
async fn merge(running: &support::Running, branch_id: &str, target_id: &str) -> (u16, Value) {
    running
        .invoke(
            "storyboards.merge",
            TOKEN,
            json!({"branch_id": branch_id, "target_storyboard_id": target_id}),
            None,
            None,
            None,
        )
        .await
}

/// @verify=SBB.1.1 — a fork creates a hidden child branch linked to its parent.
/// @verify=SBB.1.2 — editing the fork does not change the root.
// @verify=M5A-ST-2.1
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

/// @verify=SBB.2.1 — the diff names added, changed and removed panels, and the differing sibling.
/// @verify=SBB.2.2 — a branch with no edits reports a clean diff.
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

/// @verify=SBB.3.1 — a clean branch merges into the root and the merge is recorded.
/// @verify=SBB.3.2 — a sibling merge applies only the branch delta.
// @verify=M5A-ST-2.2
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

/// @verify=SBB.3.3 — a panel edited differently on both sides refuses the merge and is named.
#[tokio::test]
async fn merge_conflict() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let root = create_board(&running, &key("root"), scenes(&[("1A", "alpha")])).await;
    let root_id = root["id"].as_str().unwrap().to_owned();
    let branch = fork(&running, &root_id, "cut-c").await;
    let branch_id = branch["id"].as_str().unwrap().to_owned();
    let head = branch["head_storyboard_id"].as_str().unwrap().to_owned();

    update_board(&running, &head, scenes(&[("1A", "fork edit")])).await;
    update_board(&running, &root_id, scenes(&[("1A", "root edit")])).await;

    let (status, body) = merge(&running, &branch_id, &root_id).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["output"]["merge"]["status"], "conflicted", "{body}");
    let conflicts = body["output"]["merge"]["conflicting_panels"]
        .as_array()
        .expect("the conflict list");
    assert!(
        conflicts.iter().any(|panel| panel
            .as_str()
            .is_some_and(|panel| panel.contains("scene 0 panel 0"))),
        "{body}"
    );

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

    // The conflicted merge is committed, not rolled back: it is auditable and names the panel.
    let rows: Vec<(String, Value)> = sqlx::query_as(
        "SELECT status, conflicting_panels FROM storyboard_merge
          WHERE tenant_id = $1 AND branch_id = $2 ORDER BY created_at, id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&branch_id).expect("a branch uuid"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("the recorded merges");
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].0, "conflicted", "{rows:?}");
    let panels = rows[0].1.as_array().expect("the conflict list");
    assert!(
        panels.iter().any(|panel| panel
            .as_str()
            .is_some_and(|panel| panel.contains("scene 0 panel 0"))),
        "{rows:?}"
    );

    // A subsequent merge into the same target still works once the sides agree.
    update_board(&running, &head, scenes(&[("1A", "root edit")])).await;
    let (status, body) = merge(&running, &branch_id, &root_id).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["output"]["merge"]["status"], "merged", "{body}");
    assert_eq!(
        actions(&get_board(&running, &root_id).await),
        vec!["root edit"]
    );
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT status FROM storyboard_merge
          WHERE tenant_id = $1 AND branch_id = $2 ORDER BY created_at, id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&branch_id).expect("a branch uuid"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("the recorded merges");
    assert_eq!(rows, vec!["conflicted", "merged"], "{rows:?}");
}

#[tokio::test]
async fn insertion_and_target_edit_merge_without_conflict() {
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
    let branch = fork(&running, &root_id, "insert-first").await;
    let branch_id = branch["id"].as_str().unwrap().to_owned();
    let head = branch["head_storyboard_id"].as_str().unwrap().to_owned();

    // The branch inserts a panel first, so every existing stored position shifts by one. The
    // content of the untouched panels did not change and must not read as changed.
    update_board(
        &running,
        &head,
        scenes(&[("0Z", "intro"), ("1A", "alpha"), ("1B", "beta")]),
    )
    .await;
    // The target edits the last panel's text in place.
    update_board(
        &running,
        &root_id,
        scenes(&[("1A", "alpha"), ("1B", "beta target edit")]),
    )
    .await;

    let (status, body) = merge(&running, &branch_id, &root_id).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["output"]["merge"]["status"], "merged", "{body}");
    assert_eq!(
        actions(&get_board(&running, &root_id).await),
        vec!["intro", "alpha", "beta target edit"]
    );
}

#[tokio::test]
async fn duplicate_shots_across_scenes_are_positional() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // The shot "2A" appears once in each scene, so it is duplicated board-wide and keyed by
    // position; the unique shot is keyed by its shot number.
    let root = create_board(
        &running,
        &key("root"),
        json!([
            scene("Rooftop", &[("2A", "first a"), ("1A", "unique a")]),
            scene("Alley", &[("2A", "first b")]),
        ]),
    )
    .await;
    let root_id = root["id"].as_str().unwrap().to_owned();
    let branch = fork(&running, &root_id, "cut-dup").await;
    let branch_id = branch["id"].as_str().unwrap().to_owned();
    let head = branch["head_storyboard_id"].as_str().unwrap().to_owned();

    // Edit only the second scene's duplicate.
    update_board(
        &running,
        &head,
        json!([
            scene("Rooftop", &[("2A", "first a"), ("1A", "unique a")]),
            scene("Alley", &[("2A", "second b")]),
        ]),
    )
    .await;

    let against_base = diff(&running, &branch_id, "base", None).await;
    assert_eq!(against_base["clean"], false, "{against_base}");
    assert_eq!(against_base["added"].as_array().unwrap().len(), 0);
    assert_eq!(against_base["removed"].as_array().unwrap().len(), 0);
    let changed = against_base["changed"].as_array().expect("changed panels");
    assert_eq!(changed.len(), 1, "{against_base}");
    assert_eq!(changed[0]["scene_position"], 1, "{against_base}");
    assert_eq!(changed[0]["shot_number"], "2A", "{against_base}");
    assert_eq!(
        changed[0]["head"]["action_description"], "second b",
        "{against_base}"
    );

    let (status, body) = merge(&running, &branch_id, &root_id).await;
    assert_eq!(status, 201, "{body}");
    let merged = get_board(&running, &root_id).await;
    assert_eq!(scene_actions(&merged, 0), vec!["first a", "unique a"]);
    assert_eq!(scene_actions(&merged, 1), vec!["second b"]);
}

#[tokio::test]
async fn approved_head_and_approved_target_merge_into_live_drafts() {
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
    approve_board(&running, &root_id).await;

    let branch = fork(&running, &root_id, "stale-head").await;
    let branch_id = branch["id"].as_str().unwrap().to_owned();
    let stored_head = branch["head_storyboard_id"].as_str().unwrap().to_owned();

    update_board(
        &running,
        &stored_head,
        scenes(&[("1A", "branch alpha"), ("1B", "beta")]),
    )
    .await;
    approve_board(&running, &stored_head).await;
    // Approving the head freezes `storyboard_branch.head_storyboard_id` at the approved row;
    // restoring creates the branch's real live draft.
    let current_head = restore(&running, &stored_head).await;
    let current_head_id = current_head["id"].as_str().unwrap().to_owned();
    assert_eq!(current_head["status"], "draft");
    update_board(
        &running,
        &current_head_id,
        scenes(&[("1A", "branch restored"), ("1B", "beta")]),
    )
    .await;

    // The diff and merge resolve the branch's current head, not the stored approved one.
    let against_base = diff(&running, &branch_id, "base", None).await;
    let changed = against_base["changed"].as_array().expect("changed panels");
    assert_eq!(changed.len(), 1, "{against_base}");
    assert_eq!(
        changed[0]["head"]["action_description"], "branch restored",
        "{against_base}"
    );

    // Give the approved root target a live draft; the merge must use it rather than restore a
    // second draft (which the one-draft invariant would refuse with a 409).
    let root_draft = restore(&running, &root_id).await;
    let root_draft_id = root_draft["id"].as_str().unwrap().to_owned();

    let (status, body) = merge(&running, &branch_id, &root_id).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["output"]["merge"]["status"], "merged", "{body}");
    assert_eq!(
        body["output"]["target_storyboard_id"], root_draft_id,
        "{body}"
    );
    let merged = get_board(&running, &root_draft_id).await;
    assert_eq!(actions(&merged), vec!["branch restored", "beta"]);
}

#[tokio::test]
async fn slug_collision_is_a_branch_conflict() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let root = create_board(&running, &key("root"), scenes(&[("1A", "alpha")])).await;
    let root_id = root["id"].as_str().unwrap().to_owned();
    let first = fork(&running, &root_id, "alt cut").await;
    assert_eq!(first["name"], "alt cut");

    // `alt cut` and `alt-cut` derive the same project key; that is a duplicate branch, not a
    // server fault.
    let (status, body) = running
        .invoke(
            "storyboards.fork",
            TOKEN,
            json!({"storyboard_id": root_id, "name": "alt-cut"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert!(body.to_string().contains("branch_exists"), "{body}");
}

#[tokio::test]
async fn cross_root_merge_target_is_refused() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let root_a = create_board(&running, &key("root-a"), scenes(&[("1A", "alpha")])).await;
    let root_a_id = root_a["id"].as_str().unwrap().to_owned();
    let branch = fork(&running, &root_a_id, "cut-a").await;
    let branch_id = branch["id"].as_str().unwrap().to_owned();

    let root_b = create_board(&running, &key("root-b"), scenes(&[("1A", "alpha")])).await;
    let root_b_id = root_b["id"].as_str().unwrap().to_owned();

    let (status, body) = merge(&running, &branch_id, &root_b_id).await;
    assert_eq!(status, 422, "{body}");
    let detail = body.to_string();
    assert!(detail.contains("target_storyboard_id"), "{body}");
    assert!(detail.contains("not_a_branch_target"), "{body}");
    // The refused target is untouched.
    assert_eq!(
        actions(&get_board(&running, &root_b_id).await),
        vec!["alpha"]
    );
}

#[tokio::test]
async fn scene_prose_edit_is_diffed_and_merged() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let root = create_board(
        &running,
        &key("root"),
        json!([prose_scene(
            "Rooftop",
            "the root synopsis",
            &[("1A", "alpha")]
        )]),
    )
    .await;
    let root_id = root["id"].as_str().unwrap().to_owned();
    let branch = fork(&running, &root_id, "prose").await;
    let branch_id = branch["id"].as_str().unwrap().to_owned();
    let head = branch["head_storyboard_id"].as_str().unwrap().to_owned();

    // Edit only the scene's synopsis; the panel is untouched.
    update_board(
        &running,
        &head,
        json!([prose_scene(
            "Rooftop",
            "the branch synopsis",
            &[("1A", "alpha")]
        )]),
    )
    .await;

    let against_base = diff(&running, &branch_id, "base", None).await;
    assert_eq!(against_base["clean"], false, "{against_base}");
    let changed = against_base["changed"]
        .as_array()
        .expect("the changed entries");
    let prose = changed
        .iter()
        .find(|entry| entry["panel_position"] == -1)
        .expect("a scene-prose entry");
    assert_eq!(prose["scene_position"], 0, "{against_base}");
    assert_eq!(
        prose["reference"]["synopsis"], "the root synopsis",
        "{against_base}"
    );
    assert_eq!(
        prose["head"]["synopsis"], "the branch synopsis",
        "{against_base}"
    );

    // The branch's prose edit lands in the root draft.
    let (status, body) = merge(&running, &branch_id, &root_id).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["output"]["merge"]["status"], "merged", "{body}");
    let merged = get_board(&running, &root_id).await;
    assert_eq!(scene_synopsis(&merged, 0), "the branch synopsis");
    assert_eq!(actions(&merged), vec!["alpha"]);
}

#[tokio::test]
async fn scene_emptied_by_branch_survives_merge() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let root = create_board(
        &running,
        &key("root"),
        json!([prose_scene(
            "Rooftop",
            "keep this synopsis",
            &[("1A", "alpha"), ("1B", "beta")]
        )]),
    )
    .await;
    let root_id = root["id"].as_str().unwrap().to_owned();
    let branch = fork(&running, &root_id, "empty-scene").await;
    let branch_id = branch["id"].as_str().unwrap().to_owned();
    let head = branch["head_storyboard_id"].as_str().unwrap().to_owned();

    // The branch removes every panel but keeps the scene and its prose.
    update_board(
        &running,
        &head,
        json!([prose_scene("Rooftop", "keep this synopsis", &[])]),
    )
    .await;

    let (status, body) = merge(&running, &branch_id, &root_id).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["output"]["merge"]["status"], "merged", "{body}");
    let merged = get_board(&running, &root_id).await;
    assert_eq!(
        merged["scenes"].as_array().expect("the scenes").len(),
        1,
        "the emptied scene survives: {merged}"
    );
    assert!(scene_actions(&merged, 0).is_empty(), "{merged}");
    assert_eq!(scene_synopsis(&merged, 0), "keep this synopsis");
}

#[tokio::test]
async fn branch_head_is_not_an_ordinary_board() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let root_key = key("root");
    let root = create_board(&running, &root_key, scenes(&[("1A", "alpha")])).await;
    let root_id = root["id"].as_str().unwrap().to_owned();
    let branch = fork(&running, &root_id, "hidden-head").await;
    let head = branch["head_storyboard_id"].as_str().unwrap().to_owned();
    let head_key = get_board(&running, &head).await["key"]
        .as_str()
        .expect("the branch head's key")
        .to_owned();

    let (status, body) = running
        .invoke("storyboards.list", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let items = body["output"]["items"].as_array().expect("the board page");
    assert!(
        items.iter().any(|board| board["key"] == root_key.as_str()),
        "the root is still listed: {body}"
    );
    assert!(
        items.iter().all(|board| board["key"] != head_key.as_str()),
        "the branch head key is hidden: {body}"
    );
}
