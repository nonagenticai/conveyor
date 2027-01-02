//! The `/mcp` `outputSchema` invariant: `tools/call` puts the invocation envelope (or the
//! RFC 9457 problem document on `isError`) in `structuredContent`, so a tool's declared
//! `outputSchema` must accept exactly that document.
//!
//! Measured 2026-12-28 against the deployed `/mcp`: declaring the bare payload schema made
//! Claude Code reject every successful read with `data must have required property 'items'`.
//! The two tests below call the real transport and validate the real `structuredContent`
//! against the `outputSchema` the same `tools/list` advertises.

use crate::support;

use conveyor_actions::spec::validate_input;
use serde_json::{Value, json};
use uuid::Uuid;

/// The `outputSchema` `tools/list` advertises for one tool.
fn schema_of(tools: &Value, name: &str) -> Value {
    tools["tools"]
        .as_array()
        .expect("tools[]")
        .iter()
        .find(|tool| tool["name"] == name)
        .unwrap_or_else(|| panic!("{name} is listed in tools/list"))["outputSchema"]
        .clone()
}

/// A successful `tools/call` returns the `{output, request_id, duration_ms}` envelope, and the
/// envelope validates against the tool's declared `outputSchema`. The bare payload schema
/// rejecting that envelope is the regression guard: if it ever accepts it, this test stopped
/// proving the fix.
///
/// @verify=MCPSCH.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mcp_structured_content_conforms_to_declared_output_schema() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // `projects.create` builds its board from the catalogue's `board_template` row; without
    // the catalogue seed it refuses with `409 board-template-missing` (S5-D5).
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    let mut mcp = support::Mcp::connect(&running, "dev:alice").await;
    let tools = mcp.list_tools().await;

    // A list read whose payload requires `items`: the exact shape Claude Code rejected.
    let list = mcp.call("programmes_list", json!({}), None).await;
    assert_eq!(list["isError"], false, "{list}");
    let list_structured = list
        .get("structuredContent")
        .unwrap_or_else(|| panic!("programmes_list carries structuredContent: {list}"));
    let list_schema = schema_of(&tools, "programmes_list");
    let errors = validate_input(&list_schema, list_structured);
    assert!(
        errors.is_empty(),
        "programmes_list structuredContent must match its declared outputSchema: {errors:?}\n\
         {list_structured}"
    );
    let payload = conveyor_actions::registry::registry()
        .get("programmes.list")
        .expect("programmes.list is registered")
        .output_schema();
    assert!(
        !validate_input(&payload, list_structured).is_empty(),
        "the bare payload schema must not accept the envelope: {list_structured}"
    );

    // A create action: the success envelope carries the created project under `output`.
    let created = mcp
        .call(
            "projects_create",
            json!({"title": "MCP outputSchema probe"}),
            None,
        )
        .await;
    assert_eq!(created["isError"], false, "{created}");
    let created_structured = created
        .get("structuredContent")
        .unwrap_or_else(|| panic!("projects_create carries structuredContent: {created}"));
    let created_schema = schema_of(&tools, "projects_create");
    let errors = validate_input(&created_schema, created_structured);
    assert!(
        errors.is_empty(),
        "projects_create structuredContent must match its declared outputSchema: {errors:?}\n\
         {created_structured}"
    );
    assert!(
        created_structured["output"]["id"].is_string(),
        "the success envelope carries the created project under output: {created_structured}"
    );
}

/// An error `tools/call` carries the RFC 9457 problem document in `structuredContent` with
/// `isError: true`, and that document validates against the tool's declared `outputSchema`.
///
/// @verify=MCPSCH.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mcp_error_structured_content_conforms_to_declared_output_schema() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let mut mcp = support::Mcp::connect(&running, "dev:alice").await;
    let tools = mcp.list_tools().await;

    let missing = Uuid::now_v7().to_string();
    let failed = mcp.call("projects_get", json!({"id": missing}), None).await;
    assert_eq!(failed["isError"], true, "{failed}");
    let structured = failed
        .get("structuredContent")
        .unwrap_or_else(|| panic!("an error result carries its problem document: {failed}"));
    assert_eq!(structured["type"], "not_found", "{structured}");
    assert_eq!(structured["status"], 404, "{structured}");
    let schema = schema_of(&tools, "projects_get");
    let errors = validate_input(&schema, structured);
    assert!(
        errors.is_empty(),
        "the problem document must match the tool's declared outputSchema: {errors:?}\n{structured}"
    );
}
