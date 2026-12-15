//! The nine `coding_workspaces.*` externals: every action reaches the coding service's static
//! workspace path with the caller's tenant and the caller's body verbatim (issue #2588, CW-1.1).
//!
//! One binary, one env key (`CONVEYOR_EXTERNAL_CODING_URL`) and one runtime, for the same reason
//! as `coding_jobs.rs`.

mod support;

use std::sync::Arc;

use axum::http::Uri;
use serde_json::{Value, json};

/// @verify=CNB-P1.1
/// @verify=CW-1.1 — every workspace action POSTs to its coding route with the caller's tenant
/// and the body verbatim.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_workspace_action_dispatches_to_its_coding_route_with_the_tenant() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    type Seen = Arc<tokio::sync::Mutex<Vec<(String, String, Option<String>, Value)>>>;
    let seen: Seen = Arc::new(tokio::sync::Mutex::new(Vec::new()));
    let app = axum::Router::new().fallback({
        let seen = Arc::clone(&seen);
        move |uri: Uri, headers: axum::http::HeaderMap, axum::Json(body): axum::Json<Value>| {
            let seen = Arc::clone(&seen);
            async move {
                let tenant = headers
                    .get(conveyor_actions::invoke::TENANT_HEADER)
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned);
                seen.lock()
                    .await
                    .push((uri.path().to_owned(), "POST".to_owned(), tenant, body));
                axum::Json(json!({"id": "ws-1", "revision": 2}))
            }
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let addr = listener.local_addr().expect("stub addr");
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    support::set_env("CONVEYOR_EXTERNAL_CODING_URL", &format!("http://{addr}"));

    let running = support::Running::start(&pg).await;
    let cases = [
        (
            "coding_workspaces.create",
            "/api/workspaces",
            json!({"from": {"kind": "empty"}}),
        ),
        (
            "coding_workspaces.status",
            "/api/workspaces/status",
            json!({"id": "ws-1"}),
        ),
        (
            "coding_workspaces.tree",
            "/api/workspaces/tree",
            json!({"id": "ws-1", "prefix": "src"}),
        ),
        (
            "coding_workspaces.read",
            "/api/workspaces/read",
            json!({"id": "ws-1", "path": "README.md"}),
        ),
        (
            "coding_workspaces.search",
            "/api/workspaces/search",
            json!({"id": "ws-1", "pattern": "needle"}),
        ),
        (
            "coding_workspaces.apply",
            "/api/workspaces/apply",
            json!({
                "id": "ws-1",
                "ops": [{"op": "write", "path": "a.txt", "text": "x\n"}]
            }),
        ),
        (
            "coding_workspaces.import",
            "/api/workspaces/import",
            json!({
                "id": "ws-1",
                "from": {"kind": "upload", "id": "src-1"},
                "prefix": "sources/billing"
            }),
        ),
        (
            "coding_workspaces.diff",
            "/api/workspaces/diff",
            json!({"id": "ws-1"}),
        ),
        (
            "coding_workspaces.symbols",
            "/api/workspaces/symbols",
            json!({"id": "ws-1", "path": "src/lib.rs"}),
        ),
        (
            "coding_workspaces.list",
            "/api/workspaces/list",
            json!({"limit": 10}),
        ),
        (
            "coding_workspaces.delete",
            "/api/workspaces/delete",
            json!({"id": "ws-1"}),
        ),
        (
            "coding_workspaces.restore",
            "/api/workspaces/restore",
            json!({"id": "ws-1", "paths": ["a.txt"]}),
        ),
    ];
    for (action, path, body) in cases {
        let (status, response) = running
            .invoke(action, "dev:alice", body.clone(), None, None, None)
            .await;
        assert_eq!(status, 200, "{action}: {response}");
        let calls = seen.lock().await.clone();
        let (got_path, got_method, got_tenant, got_body) = calls
            .last()
            .unwrap_or_else(|| panic!("{action} never reached the stub"));
        assert_eq!(got_path, path, "{action}");
        assert_eq!(got_method, "POST", "{action}");
        assert_eq!(
            got_body, &body,
            "{action}: the body is passed through verbatim"
        );
        assert_eq!(
            got_tenant.as_deref(),
            Some(seeded.tenant.to_string().as_str()),
            "{action}: the coding service sees the caller's tenant"
        );
    }

    running.shutdown().await;
    task.abort();
}

/// @verify=CNB-P1.2 — the create schema mirrors the extended coding input fields.
#[test]
fn the_coding_create_schema_mirrors_the_extended_input() {
    let registry = conveyor_actions::registry::registry();
    let schema = registry
        .get("coding_jobs.create")
        .expect("declared")
        .input_schema()
        .to_string();
    for needle in [
        "\"root\"",
        "gzip+base64",
        "\"mark_ready\"",
        "\"target\"",
        "\"kind\"",
    ] {
        assert!(schema.contains(needle), "{needle} missing from {schema}");
    }
}
