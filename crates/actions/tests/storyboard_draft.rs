//! #2433 P1 — `storyboards.draft`: one brief becomes a draft board, and an unusable brief is
//! refused without a row.
//!
//! `cargo test -p conveyor-actions --test storyboard_draft`.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn key(prefix: &str) -> String {
    format!("{prefix}-{}", Uuid::now_v7().simple())
}

async fn board_rows(pg: &support::Pg, board_key: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM storyboard WHERE key = $1")
        .bind(board_key)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the board rows")
}

/// A brief produces a draft whose ordered scenes and panels satisfy the panel schema, and a
/// second read returns the same row-set.
// @verify=STB.P1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn draft_from_brief_creates_draft_board() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let board_key = key("brief");
    let (status, body) = running
        .invoke(
            "storyboards.draft",
            TOKEN,
            json!({
                "key": board_key,
                "title": "Harbour at dawn",
                "subject": "the harbour waking up",
                "target_duration_seconds": 30.0,
                "scene_budget": 3,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let board = body["output"].clone();
    assert_eq!(board["key"], json!(board_key));
    assert_eq!(board["status"], json!("draft"));
    assert_eq!(board["version"], json!(1));
    let scenes = board["scenes"].as_array().expect("the scenes");
    assert_eq!(scenes.len(), 3, "one scene per requested beat: {board}");
    let mut total = 0.0;
    for (index, scene) in scenes.iter().enumerate() {
        assert_eq!(scene["position"], json!(index as i64));
        let panels = scene["panels"].as_array().expect("the scene's panels");
        assert_eq!(panels.len(), 1, "the brief drafts one panel per scene");
        let panel = &panels[0];
        assert!(
            panel["action_description"]
                .as_str()
                .is_some_and(|description| description.contains("the harbour waking up")),
            "the panel carries the brief's subject: {panel}"
        );
        // The panel satisfies the existing schema: the store defaulted the vocabularies and
        // accepted the duration, and the read is a resolved panel row with an id.
        assert!(panel["id"].is_string(), "{panel}");
        assert_eq!(panel["shot_size"], json!("MS"));
        assert_eq!(panel["angle"], json!("eye_level"));
        assert_eq!(panel["movement"], json!("static"));
        assert_eq!(panel["transition_out"], json!("cut"));
        assert_eq!(panel["lock_version"], json!(1));
        total += panel["duration_seconds"]
            .as_f64()
            .expect("a numeric duration");
    }
    assert!(
        (total - 30.0).abs() < 0.01,
        "the scene durations sum to the brief's target: {total}"
    );

    let id = board["id"].as_str().expect("the board id");
    let (status, read) = running
        .invoke(
            "storyboards.get",
            TOKEN,
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(
        read["output"]["scenes"], board["scenes"],
        "a second read returns the same scenes and panels"
    );
    assert_eq!(board_rows(&pg, &board_key).await, 1);

    running.shutdown().await;
}

/// A blank brief, a scene count outside the bound or a non-positive duration is refused with a
/// validation error naming the field, and no board row is written.
// @verify=STB.P1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn draft_refuses_unusable_brief() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let cases: Vec<(&str, Value, &str, &str)> = vec![
        (
            "blank subject",
            json!({
                "key": key("blank-subject"), "title": "x", "subject": "   ",
                "target_duration_seconds": 10.0, "scene_budget": 2,
            }),
            "subject",
            "required",
        ),
        (
            "too many scenes",
            json!({
                "key": key("too-many"), "title": "x", "subject": "the sea",
                "target_duration_seconds": 10.0, "scene_budget": 51,
            }),
            "scene_budget",
            "out_of_bounds",
        ),
        (
            "no scenes",
            json!({
                "key": key("no-scenes"), "title": "x", "subject": "the sea",
                "target_duration_seconds": 10.0, "scene_budget": 0,
            }),
            "scene_budget",
            "out_of_bounds",
        ),
        (
            "zero duration",
            json!({
                "key": key("bad-duration"), "title": "x", "subject": "the sea",
                "target_duration_seconds": 0.0, "scene_budget": 2,
            }),
            "target_duration_seconds",
            "out_of_bounds",
        ),
    ];
    for (label, input, field, code) in cases {
        let board_key = input["key"].as_str().expect("the key").to_owned();
        let (status, body) = running
            .invoke("storyboards.draft", TOKEN, input, None, None, None)
            .await;
        assert_eq!(status, 422, "{label}: {body}");
        assert_eq!(body["errors"][0]["field"], json!(field), "{label}: {body}");
        assert_eq!(body["errors"][0]["code"], json!(code), "{label}: {body}");
        assert_eq!(
            board_rows(&pg, &board_key).await,
            0,
            "{label}: no board row may be created"
        );
    }

    running.shutdown().await;
}
