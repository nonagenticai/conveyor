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

/// DI-5.6 — `/version` answers unauthenticated with a bounded input-schema reference for every
/// served action: a fixed-size SHA-256 over the canonical input schema plus at most the capped,
/// sorted top-level field names — never the full schema document.
// @verify=DI-5.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn version_exposes_action_schema_reference() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // No Authorization header: the route is public, like /health.
    let response = reqwest::get(format!("{}/version", running.base()))
        .await
        .expect("GET /version");
    assert_eq!(response.status(), 200, "/version answers without a token");
    let bytes = response
        .bytes()
        .await
        .expect("the version response body is readable");
    assert!(
        bytes.len() < 512 * 1024,
        "the /version document stays bounded ({} bytes)",
        bytes.len()
    );
    let body: Value = serde_json::from_slice(&bytes).expect("the version document is JSON");
    let actions = body["actions"]
        .as_array()
        .expect("the version document lists registered actions");
    assert_eq!(actions.len(), registry().len());

    let max_fields = conveyor_api::routes::version::MAX_INPUT_FIELDS;
    for action in actions {
        let name = action["name"].as_str().expect("an action name");
        let spec = registry().get(name).expect("the action is registered");
        let schema = spec.input_schema();
        let canonical = serde_json::to_vec(&schema).expect("the schema serialises");
        assert_eq!(
            action["input_schema_sha256"],
            serde_json::json!(conveyor_actions::spec::sha256_hex(&canonical)),
            "the input-schema reference for {name} is the schema's SHA-256"
        );
        let digest = action["input_schema_sha256"]
            .as_str()
            .expect("the schema reference is a string");
        assert_eq!(digest.len(), 64, "the reference is bounded to one sha256");
        let fields = action["input_fields"]
            .as_array()
            .expect("input_fields is a list");
        assert!(
            fields.len() <= max_fields,
            "{name}: input_fields is capped at {max_fields}: {fields:?}"
        );
        let names: Vec<&str> = fields
            .iter()
            .map(|field| {
                field
                    .as_str()
                    .unwrap_or_else(|| panic!("{name}: input_fields entries are strings"))
            })
            .collect();
        let mut sorted = names.clone();
        sorted.sort_unstable();
        assert_eq!(names, sorted, "{name}: input_fields is sorted");
        assert!(
            action.get("input_schema").is_none() && action.get("properties").is_none(),
            "{name}: the response carries a bounded reference, not the full schema: {action}"
        );
    }

    let animate = actions
        .iter()
        .find(|action| action["name"] == "decks.animate")
        .expect("decks.animate is listed");
    let fields: Vec<&str> = animate["input_fields"]
        .as_array()
        .expect("input_fields")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for expected in ["deck", "motion", "theme"] {
        assert!(
            fields.contains(&expected),
            "decks.animate exposes its `{expected}` input field: {animate}"
        );
    }
}
