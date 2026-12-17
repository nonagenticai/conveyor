//! Demo-film U8 — `GET /version` is a public build and capability discovery read.
//!
//! The process is stamped with `CONVEYOR_GIT_SHA` / `CONVEYOR_BUILD_TIME` through the same
//! `Config` plumbing the binary uses, and the route answers without a bearer token, without a
//! licence and without reading Postgres.

#[path = "../../actions/tests/support/mod.rs"]
mod support;

use conveyor_actions::registry::registry;
use serde_json::Value;

/// DF-U8.1 — `/version` reports the stamped build identity and the registered actions,
/// unauthenticated.
// @verify=DF-U8.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn version_reports_build_identity_and_actions() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start_with_config(support::config_with_build(
        &pg,
        "abc123def4567890",
        "2026-12-15T08:12:00Z",
    ))
    .await;

    // No Authorization header: the route is public, like /health.
    let response = reqwest::get(format!("{}/version", running.base()))
        .await
        .expect("GET /version");
    assert_eq!(response.status(), 200, "/version answers without a token");
    let body: Value = response.json().await.expect("the version document is JSON");

    assert_eq!(
        body["git_sha"],
        serde_json::json!("abc123def4567890"),
        "the stamped git sha is reported verbatim: {body}"
    );
    assert_eq!(
        body["build_time"],
        serde_json::json!("2026-12-15T08:12:00Z"),
        "the stamped build time is reported verbatim: {body}"
    );

    let actions = body["actions"]
        .as_array()
        .expect("the version document lists registered actions");
    assert_eq!(
        actions.len(),
        registry().len(),
        "every compiled action is reported"
    );
    let names: Vec<String> = actions
        .iter()
        .map(|action| {
            action["name"]
                .as_str()
                .unwrap_or_else(|| panic!("an action entry carries its name: {action}"))
                .to_owned()
        })
        .collect();
    let expected: Vec<String> = registry()
        .iter()
        .map(|spec| spec.name.as_ref().to_owned())
        .collect();
    assert_eq!(names, expected, "the action list follows the registry");
    for action in actions {
        assert!(
            action["version"].is_u64(),
            "each action reports its integer version: {action}"
        );
        assert!(
            action["kind"].is_string(),
            "each action reports its kind: {action}"
        );
    }
    assert!(
        actions
            .iter()
            .any(|action| action["name"] == "produce.speech" && action["version"] == 1),
        "produce.speech is listed with its version"
    );
    assert!(
        actions
            .iter()
            .any(|action| action["name"] == "produce.walkthrough"),
        "produce.walkthrough is listed"
    );
}
