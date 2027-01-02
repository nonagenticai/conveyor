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
    if expected == 412 {
        assert_eq!(body["type"], "version_mismatch", "{action}: {body}");
    }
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
async fn draft_set(running: &support::Running, kind: &str) -> String {
    let created = call(
        running,
        "decision_options.create",
        json!({"kind": kind, "options": options(&["accept", "refuse"])}),
        None,
        201,
    )
    .await;
    assert_eq!(created["version"], 1, "{created}");
    created["id"].as_str().expect("the set id").to_owned()
}

/// @verify=MCPVER.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn decision_policies_update_refuses_an_outdated_version() {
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
async fn decision_options_update_refuses_an_outdated_version() {
    let (_pg, running) = fixture().await;
    let id = draft_set(&running, KIND).await;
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
async fn decision_options_publish_refuses_an_outdated_version() {
    let (_pg, running) = fixture().await;
    let id = draft_set(&running, KIND).await;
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

/// Send the same call twice with version 1 while this test holds the row, and let go only when
/// both calls wait for a lock. Both have then read the row before either of them writes.
/// Returns the two statuses, lowest first.
async fn twice_at_version_one(
    pg: &support::Pg,
    running: &support::Running,
    lock_row: &'static str,
    action: &str,
    input: Value,
) -> [u16; 2] {
    let mut holder = pg.super_pool.begin().await.expect("begin the holder");
    let id: uuid::Uuid = input["id"]
        .as_str()
        .and_then(|id| id.parse().ok())
        .expect("the row id");
    sqlx::query(lock_row)
        .bind(id)
        .execute(&mut *holder)
        .await
        .expect("lock the row");
    let release = async {
        for _ in 0..1000 {
            let waiting: i64 = sqlx::query_scalar(
                "SELECT count(*)::bigint
                   FROM pg_stat_activity
                  WHERE datname = current_database()
                    AND pid <> pg_backend_pid()
                    AND wait_event_type = 'Lock'",
            )
            .fetch_one(&pg.super_pool)
            .await
            .expect("read pg_stat_activity");
            if waiting >= 2 {
                holder.rollback().await.expect("release the row");
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        panic!("{action}: the two calls never waited for the row together");
    };
    let call = || running.invoke(action, TOKEN, input.clone(), Some("1"), None, None);
    let ((first, _), (second, _), ()) = tokio::join!(call(), call(), release);
    [first.min(second), first.max(second)]
}

/// Two calls at the same moment with the same version: one change is applied, the other call is
/// outdated by then and is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_simultaneous_calls_apply_one_change() {
    const LOCK_POLICY: &str = "SELECT id FROM decision_policy WHERE id = $1 FOR UPDATE";
    const LOCK_SET: &str = "SELECT id FROM decision_option_set WHERE id = $1 FOR UPDATE";
    let (pg, running) = fixture().await;

    let policy = call(
        &running,
        "decision_policies.create",
        json!({"kind": KIND, "gate": "version_gate", "threshold": 0.5}),
        None,
        201,
    )
    .await;
    let statuses = twice_at_version_one(
        &pg,
        &running,
        LOCK_POLICY,
        "decision_policies.update",
        json!({"id": policy["id"], "threshold": 0.7}),
    )
    .await;
    assert_eq!(statuses, [200, 412]);
    let listed = call(
        &running,
        "decision_policies.list",
        json!({"kind": KIND}),
        None,
        200,
    )
    .await;
    assert_eq!(listed["items"][0]["version"], 2, "{listed}");

    for (kind, action, input) in [
        (
            "gate.version.update",
            "decision_options.update",
            json!({"options": options(&["first", "second"])}),
        ),
        (
            "gate.version.publish",
            "decision_options.publish",
            json!({}),
        ),
    ] {
        let mut input = input;
        input["id"] = json!(draft_set(&running, kind).await);
        let statuses = twice_at_version_one(&pg, &running, LOCK_SET, action, input.clone()).await;
        assert_eq!(statuses, [200, 412], "{action}");
        let id: uuid::Uuid = input["id"]
            .as_str()
            .and_then(|id| id.parse().ok())
            .expect("the set id");
        let version: i64 =
            sqlx::query_scalar("SELECT version FROM decision_option_set WHERE id = $1")
                .bind(id)
                .fetch_one(&pg.super_pool)
                .await
                .expect("read the set version");
        assert_eq!(version, 2, "{action}");
    }
}
