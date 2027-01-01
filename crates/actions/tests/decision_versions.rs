//! CONTRACT §3 for the decision configuration: `decision_policies.update`,
//! `decision_options.update` and `decision_options.publish` compare the version the caller sent
//! with the stored row. An outdated version is a `412` and the row stays as it was.

use crate::support;

use serde_json::{Value, json};

const TOKEN: &str = "dev:alice";
const KIND: &str = "gate.version";

async fn fixture() -> (support::Pg, support::Running) {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    (pg, running)
}

/// Invoke one action and return its output (or its problem document) at the expected status.
async fn call(
    running: &support::Running,
    action: &str,
    input: Value,
    version: Option<&str>,
    expected: u16,
) -> Value {
    let (status, body) = running
        .invoke(action, TOKEN, input, version, None, None)
        .await;
    assert_eq!(status, expected, "{action}: {body}");
    body.get("output").unwrap_or(&body).clone()
}

fn options(keys: &[&str]) -> Value {
    keys.iter()
        .map(|key| json!({"key": key, "label": format!("Option {key}")}))
        .collect()
}

fn keys(set: &Value) -> Vec<String> {
    set["options"]
        .as_array()
        .expect("the options")
        .iter()
        .map(|option| option["key"].as_str().expect("a key").to_owned())
        .collect()
}

/// A draft option set at version 1; returns its id.
async fn draft_set(running: &support::Running) -> String {
    let created = call(
        running,
        "decision_options.create",
        json!({"kind": KIND, "options": options(&["accept", "refuse"])}),
        None,
        201,
    )
    .await;
    assert_eq!(created["version"], 1, "{created}");
    created["id"].as_str().expect("the set id").to_owned()
}

/// @verify=MCPVER.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn decision_policies_update_compares_the_sent_version() {
    let (_pg, running) = fixture().await;
    let created = call(
        &running,
        "decision_policies.create",
        json!({
            "kind": KIND,
            "gate": "version_gate",
            "threshold": 0.5,
            "fail_policy": "closed",
            "action": "handover",
        }),
        None,
        201,
    )
    .await;
    let change = |threshold: f64| json!({"id": created["id"], "threshold": threshold});

    let updated = call(
        &running,
        "decision_policies.update",
        change(0.7),
        Some("1"),
        200,
    )
    .await;
    assert_eq!(updated["version"], 2, "{updated}");
    call(
        &running,
        "decision_policies.update",
        change(0.9),
        Some("1"),
        412,
    )
    .await;

    let listed = call(
        &running,
        "decision_policies.list",
        json!({"kind": KIND}),
        None,
        200,
    )
    .await;
    assert_eq!(listed["items"], json!([updated]), "{listed}");

    let current = call(
        &running,
        "decision_policies.update",
        change(0.9),
        Some("2"),
        200,
    )
    .await;
    assert_eq!(current["version"], 3, "{current}");
}

/// @verify=MCPVER.11
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn decision_options_update_compares_the_sent_version() {
    let (_pg, running) = fixture().await;
    let id = draft_set(&running).await;
    let published = call(
        &running,
        "decision_options.publish",
        json!({"id": id}),
        Some("1"),
        200,
    )
    .await;
    assert_eq!(published["version"], 2, "{published}");

    call(
        &running,
        "decision_options.update",
        json!({"id": id, "options": options(&["first", "second", "third"])}),
        Some("1"),
        412,
    )
    .await;

    let stored = call(
        &running,
        "decision_options.get",
        json!({"kind": KIND}),
        None,
        200,
    )
    .await;
    assert_eq!(stored["version"], 2, "{stored}");
    assert_eq!(keys(&stored), ["accept", "refuse"], "{stored}");

    let current = call(
        &running,
        "decision_options.update",
        json!({"id": id, "options": options(&["first", "second", "third"])}),
        Some("2"),
        200,
    )
    .await;
    assert_eq!(current["version"], 3, "{current}");
}

/// @verify=MCPVER.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn decision_options_publish_compares_the_sent_version() {
    let (_pg, running) = fixture().await;
    let id = draft_set(&running).await;
    let updated = call(
        &running,
        "decision_options.update",
        json!({"id": id, "options": options(&["accept", "refuse", "question"])}),
        Some("1"),
        200,
    )
    .await;
    assert_eq!(updated["version"], 2, "{updated}");

    call(
        &running,
        "decision_options.publish",
        json!({"id": id}),
        Some("1"),
        412,
    )
    .await;
    // Still a draft: the case has no effective set.
    call(
        &running,
        "decision_options.get",
        json!({"kind": KIND}),
        None,
        404,
    )
    .await;

    // The current version publishes the set exactly as it was last written.
    let published = call(
        &running,
        "decision_options.publish",
        json!({"id": id}),
        Some("2"),
        200,
    )
    .await;
    assert_eq!(published["version"], 3, "{published}");
    assert_eq!(
        keys(&published),
        ["accept", "refuse", "question"],
        "{published}"
    );
}
