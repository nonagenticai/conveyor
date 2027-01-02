//! S06b property (a): every MCP tool names its operation.
//!
//! The `agent` imports an external MCP system's tool as `object.verb` from `_meta.operation`
//! when that key holds a valid name, and otherwise as `tool.<snake>` of the tool name
//! (`agent/crates/agent-api/src/connectors/routes/mcp_import.rs:199-211`). A tool without the
//! key therefore imports as `tool.projects_create`, and no operation in the agent's job design
//! ever matches this registry — so the key is the whole difference between a consumable
//! surface and a decorative one.
//!
//! This is asserted against **every** registered action, not a sample: an action added
//! without the key must fail here, the same way an action added without a parity sample fails
//! in `parity_http_mcp.rs`.

use conveyor_actions::mcp::{tool_json, tool_output_schema};
use conveyor_actions::registry::assert_registry_consistent;
use serde_json::json;

/// A name the agent's importer accepts as `object.verb`.
fn is_object_verb(raw: &str) -> bool {
    let mut parts = raw.split('.');
    let (Some(object), Some(verb), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    [object, verb].iter().all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    })
}

#[test]
fn every_tool_carries_its_operation() {
    let registry = assert_registry_consistent().expect("the compiled registry is consistent");
    let mut wrong = Vec::new();

    for spec in registry.iter() {
        let tool = tool_json(spec);
        let operation = tool["_meta"]["operation"].as_str().unwrap_or_default();
        let tool_name = tool["name"].as_str().unwrap_or_default();

        if operation != spec.name {
            wrong.push(format!(
                "{}: _meta.operation is {operation:?}, expected {:?}",
                spec.name, spec.name
            ));
            continue;
        }
        if !is_object_verb(operation) {
            wrong.push(format!(
                "{}: {operation:?} is not an object.verb the importer accepts",
                spec.name
            ));
        }
        // The importer's fallback is `tool.<snake>`; a name equal to the tool name would mean
        // the key was never read even though it is present.
        if operation == tool_name {
            wrong.push(format!(
                "{}: operation equals the tool name {tool_name:?}",
                spec.name
            ));
        }
        if tool["_meta"]["x-action-name"].as_str() != Some(spec.name.as_ref()) {
            wrong.push(format!("{}: x-action-name drifted", spec.name));
        }
    }

    assert!(
        wrong.is_empty(),
        "{} of {} tools do not name their operation:\n{}",
        wrong.len(),
        registry.len(),
        wrong.join("\n")
    );
    println!(
        "mcp meta: {} tools carry a valid _meta.operation",
        registry.len()
    );
}

/// The tool's `outputSchema` must describe the document `tools/call` puts in
/// `structuredContent`: the `{output, request_id, duration_ms}` success envelope, or the
/// RFC 9457 problem document an `isError` result carries. Declaring the bare payload schema
/// made every successful read fail client-side validation (measured 2026-12-28).
///
/// Asserted against **every** registered action: a new action is projected through the same
/// `tool_output_schema`, and a root that is not an object is dropped by rmcp for peers before
/// protocol version 2026-07-28.
///
/// @verify=MCPSCH.1
#[test]
fn every_tool_declares_the_envelope_output_schema() {
    let registry = assert_registry_consistent().expect("the compiled registry is consistent");
    let mut wrong = Vec::new();

    for spec in registry.iter() {
        let tool = tool_json(spec);
        let schema = tool["outputSchema"].clone();
        if schema["type"] != "object" {
            wrong.push(format!(
                "{}: outputSchema root is not an object: {schema}",
                spec.name
            ));
            continue;
        }
        let Some(branches) = schema["anyOf"].as_array() else {
            wrong.push(format!(
                "{}: outputSchema has no success/error branches: {schema}",
                spec.name
            ));
            continue;
        };
        let success = branches
            .iter()
            .find(|branch| branch.get("required") == Some(&json!(["output"])));
        let problem = branches.iter().find(|branch| {
            branch.get("required") == Some(&json!(["type", "title", "status", "detail"]))
        });
        if success.is_none() {
            wrong.push(format!(
                "{}: outputSchema has no success envelope branch: {schema}",
                spec.name
            ));
        }
        if problem.is_none() {
            wrong.push(format!(
                "{}: outputSchema has no problem-document branch: {schema}",
                spec.name
            ));
        }
        if schema != tool_output_schema(&spec.output_schema()) {
            wrong.push(format!(
                "{}: outputSchema is not the tool_output_schema projection",
                spec.name
            ));
        }
    }

    assert!(
        wrong.is_empty(),
        "{} of {} tools do not declare the envelope outputSchema:\n{}",
        wrong.len(),
        registry.len(),
        wrong.join("\n")
    );
    println!(
        "mcp meta: {} tools declare the success-envelope/problem outputSchema",
        registry.len()
    );
}
