//! T13 — `tools.call` refuses an input field the tool's closed `input_schema` does not declare
//! (SPEC_V2 §11.3 step 3; issue #2092).
//!
//! @verify=TOOL.7
//!
//! The broker validates the tool's `input` document with [`validate_input`] against the pinned
//! version's schema and maps any error to `422 tool_input_invalid`, naming the offending field.
//! These tests prove the closed-schema half directly on that same function, so a schema change
//! that silently widens the input is caught here rather than at a destination.

use conveyor_actions::spec::validate_input;
use serde_json::json;

/// A published tool's closed input schema: one declared field and no others.
fn closed_tool_schema() -> serde_json::Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["query"],
        "properties": {"query": {"type": "string"}}
    })
}

#[test]
fn an_extra_input_field_is_refused() {
    let errors = validate_input(
        &closed_tool_schema(),
        &json!({"query": "select 1", "password": "hunter2"}),
    );

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].field, "password", "{errors:?}");
    assert_eq!(errors[0].code, "unknown_field", "{errors:?}");
    assert!(
        errors[0].detail.contains("not a member"),
        "the refusal must say the field is undeclared: {errors:?}"
    );
}

#[test]
fn the_declared_input_still_passes() {
    let errors = validate_input(&closed_tool_schema(), &json!({"query": "select 1"}));
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_closed_schema_with_no_properties_refuses_every_member() {
    // A closed object that declares no members accepts nothing. The refusal must not depend on a
    // `properties` map being present.
    let schema = json!({"type": "object", "additionalProperties": false});
    let errors = validate_input(&schema, &json!({"surprise": true}));

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].field, "surprise", "{errors:?}");
    assert_eq!(errors[0].code, "unknown_field", "{errors:?}");
}
