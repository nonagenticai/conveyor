//! The schema half of the action sheet: what an `actions.describe` contract declares, which
//! control each declared field kind takes, and the payload a filled form sends.
//!
//! This module carries no DOM and no client: it compiles on the host target too, so the
//! field-kind mapping and the payload builder are unit-tested without a browser
//! (`cargo test -p conveyor-web --lib`). The components that render it live in `sheet.rs`.
//!
//! The server validates against the schema schemars 1.2.3 emits (crates/actions/src/spec.rs
//! `validate_input`): `$defs`/`$ref` for nested structs and enums, `anyOf: [T, {"type":"null"}]`
//! for `Option<T>`, a `oneOf` of `const` branches for a unit enum, a nullable `type` array and
//! `allOf` for a flattened member. The readers below mirror that subset — resolving local refs,
//! unwrapping the nullable union, flattening `allOf` and treating `const`/unit-enum as a closed
//! select — so a rendered control and the payload it sends agree with what the server accepts.
//!
//! On the host the components are absent, so the items below are reachable only from the tests;
//! `dead_code` is therefore off there by design, and stays on where `sheet.rs` consumes them.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use std::collections::{HashMap, HashSet};

use leptos::prelude::Signal;
use serde::Deserialize;
use serde_json::{Map, Value};

/// `actions.describe` — the full contract, including the request schema the sheet renders and
/// the effect/confirm a destructive control states at the point of use.
#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
pub struct ActionSpec {
    pub name: String,
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub scopes: Vec<String>,
    #[serde(default)]
    pub idempotent: bool,
    #[serde(default)]
    pub timeout_ms: u32,
    /// `read | write | destructive`.
    #[serde(default)]
    pub effect: String,
    /// `none | card | card-typed`.
    #[serde(default)]
    pub confirm: String,
    /// `self | tenant | project | platform`.
    #[serde(default)]
    pub tenancy: String,
    #[serde(default)]
    pub spec_hash: String,
    /// The request schema (JSON Schema as schemars 1.2.3 emits it).
    #[serde(default)]
    pub input: Value,
    #[serde(default)]
    pub output: Value,
}

/// A record an action is opened from: the schema properties its id answers to (a record's
/// actions do not all name the id the same way — `cards.claim` takes `card_id`, `cards.update`
/// takes `id`), and the version sent as `If-Match` for the records whose update requires the
/// precondition. Only properties the action's own schema declares are filled.
#[derive(Clone, Debug)]
pub struct RecordBinding {
    pub fields: Vec<(String, String)>,
    /// The record's version, read when the call is submitted — never captured at click time, so
    /// an action opened after a refetch sends the version the record holds now.
    pub version: Signal<Option<i64>>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum FieldKind {
    Text,
    Number,
    Bool,
    Select(Vec<String>),
    Date,
    Json,
}

/// Follow a local `$ref` (`#/$defs/X`, `#/definitions/X`) to the schema it names.
pub(crate) fn resolve_schema<'a>(root: &'a Value, schema: &'a Value) -> &'a Value {
    let mut current = schema;
    for _ in 0..32 {
        let Some(reference) = current.get("$ref").and_then(Value::as_str) else {
            return current;
        };
        let Some(path) = reference.strip_prefix("#/") else {
            return current;
        };
        let mut next = root;
        for segment in path.split('/') {
            let segment = segment.replace("~1", "/").replace("~0", "~");
            match next.get(&segment) {
                Some(value) => next = value,
                None => return current,
            }
        }
        current = next;
    }
    current
}

/// A schema that accepts only `null`: the null branch of a nullable `anyOf`/`oneOf`.
pub(crate) fn is_null_only(root: &Value, schema: &Value) -> bool {
    let schema = resolve_schema(root, schema);
    let Some(object) = schema.as_object() else {
        return false;
    };
    if object.get("const") == Some(&Value::Null) {
        return true;
    }
    match object.get("type") {
        Some(Value::String(name)) => name == "null",
        Some(Value::Array(names)) => {
            !names.is_empty() && names.iter().all(|name| name.as_str() == Some("null"))
        }
        _ => false,
    }
}

/// Resolve a `$ref` and merge `allOf` members into one object view (the flattened member case),
/// the same merge `crates/actions/src/spec.rs:merged` performs.
pub(crate) fn merge_all_of(root: &Value, schema: &Value) -> Value {
    let resolved = resolve_schema(root, schema);
    let Some(object) = resolved.as_object() else {
        return resolved.clone();
    };
    let Some(members) = object.get("allOf").and_then(Value::as_array) else {
        return resolved.clone();
    };
    let mut out = object.clone();
    out.remove("allOf");
    for member in members {
        let member = merge_all_of(root, member);
        let Some(member_object) = member.as_object() else {
            continue;
        };
        for (key, value) in member_object {
            match key.as_str() {
                "required" => {
                    let existing = out
                        .entry("required".to_owned())
                        .or_insert_with(|| Value::Array(Vec::new()));
                    if let (Some(items), Some(extra)) = (existing.as_array_mut(), value.as_array())
                    {
                        for item in extra {
                            if !items.contains(item) {
                                items.push(item.clone());
                            }
                        }
                    }
                }
                "properties" => {
                    let existing = out
                        .entry("properties".to_owned())
                        .or_insert_with(|| Value::Object(Map::new()));
                    if let (Some(map), Some(extra)) = (existing.as_object_mut(), value.as_object())
                    {
                        for (name, prop) in extra {
                            map.entry(name.clone()).or_insert_with(|| prop.clone());
                        }
                    }
                }
                _ => {
                    out.entry(key.clone()).or_insert_with(|| value.clone());
                }
            }
        }
    }
    Value::Object(out)
}

/// The schema with a nullable `anyOf`/`oneOf` (`Option<T>`) unwrapped to its one real branch.
pub(crate) fn normalized_field(root: &Value, prop: &Value) -> Value {
    let merged = merge_all_of(root, prop);
    for key in ["anyOf", "oneOf"] {
        if let Some(branches) = merged.get(key).and_then(Value::as_array) {
            let non_null: Vec<&Value> = branches
                .iter()
                .filter(|branch| !is_null_only(root, branch))
                .collect();
            if non_null.len() == 1 && non_null.len() < branches.len() {
                let mut inner = normalized_field(root, non_null[0]);
                if let (Some(inner_object), Some(outer)) =
                    (inner.as_object_mut(), merged.as_object())
                {
                    for (name, value) in outer {
                        if name == key || name == "anyOf" || name == "oneOf" {
                            continue;
                        }
                        inner_object
                            .entry(name.clone())
                            .or_insert_with(|| value.clone());
                    }
                }
                return inner;
            }
        }
    }
    merged
}

fn dedup(mut options: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    options.retain(|option| seen.insert(option.clone()));
    options
}

/// The closed string vocabulary a schema declares: `enum` (null stripped), `const`, or a
/// `oneOf`/`anyOf` whose branches are all `const`/`enum` (a schemars unit enum).
fn enum_options(root: &Value, schema: &Value) -> Option<Vec<String>> {
    let resolved = merge_all_of(root, schema);
    if let Some(values) = resolved.get("enum").and_then(Value::as_array) {
        let non_null: Vec<&Value> = values.iter().filter(|value| !value.is_null()).collect();
        let strings: Vec<String> = non_null
            .iter()
            .filter_map(|value| value.as_str().map(str::to_owned))
            .collect();
        if !non_null.is_empty() && strings.len() == non_null.len() {
            return Some(dedup(strings));
        }
    }
    if let Some(value) = resolved.get("const").and_then(Value::as_str) {
        return Some(vec![value.to_owned()]);
    }
    for key in ["oneOf", "anyOf"] {
        if let Some(branches) = resolved.get(key).and_then(Value::as_array) {
            let mut options = Vec::new();
            let mut closed = true;
            for branch in branches {
                if is_null_only(root, branch) {
                    continue;
                }
                let branch = merge_all_of(root, branch);
                if let Some(text) = branch.get("const").and_then(Value::as_str) {
                    options.push(text.to_owned());
                } else if let Some(values) = branch.get("enum").and_then(Value::as_array) {
                    let non_null: Vec<&Value> =
                        values.iter().filter(|value| !value.is_null()).collect();
                    let strings: Vec<String> = non_null
                        .iter()
                        .filter_map(|value| value.as_str().map(str::to_owned))
                        .collect();
                    if strings.len() != non_null.len() {
                        closed = false;
                        break;
                    }
                    options.extend(strings);
                } else {
                    closed = false;
                    break;
                }
            }
            if closed && !options.is_empty() {
                return Some(dedup(options));
            }
        }
    }
    None
}

/// The schema's field kind, read through `$ref`, `allOf` and a nullable `anyOf`/`oneOf` wrapper.
/// An `enum`/`const`/unit-enum wins because its closed vocabulary is its control; a nullable
/// `Option` keeps the inner control (null is never a select option — omitting the field is the
/// Option's absent state).
pub(crate) fn field_kind(root: &Value, prop: &Value) -> FieldKind {
    let normalized = normalized_field(root, prop);
    if let Some(options) = enum_options(root, &normalized) {
        return FieldKind::Select(options);
    }
    let resolved = merge_all_of(root, &normalized);
    for key in ["anyOf", "oneOf"] {
        if let Some(branches) = resolved.get(key).and_then(Value::as_array) {
            let non_null: Vec<&Value> = branches
                .iter()
                .filter(|branch| !is_null_only(root, branch))
                .collect();
            if !non_null.is_empty() {
                let kinds: Vec<FieldKind> = non_null
                    .iter()
                    .map(|branch| field_kind(root, branch))
                    .collect();
                if kinds.iter().all(|kind| kind == &kinds[0]) {
                    return kinds[0].clone();
                }
                // A mixed union (e.g. a `Value`-typed field admitting string, object or array)
                // has no single control; the JSON control is the honest one.
                return FieldKind::Json;
            }
        }
    }
    let type_name = match resolved.get("type") {
        Some(Value::String(name)) => Some(name.as_str()),
        Some(Value::Array(names)) => {
            let non_null: Vec<&str> = names
                .iter()
                .filter_map(Value::as_str)
                .filter(|name| *name != "null")
                .collect();
            if non_null.len() == 1 {
                Some(non_null[0])
            } else {
                None
            }
        }
        _ => None,
    };
    match type_name {
        Some("boolean") => FieldKind::Bool,
        Some("number") | Some("integer") => FieldKind::Number,
        Some("array") | Some("object") => FieldKind::Json,
        Some("string") if resolved.get("format").and_then(Value::as_str) == Some("date-time") => {
            FieldKind::Date
        }
        Some("string") => FieldKind::Text,
        // A free-form `Value` property carries no `type`; the JSON control is the only honest
        // one, and the typed form then sends a parsed value rather than a string.
        _ => FieldKind::Json,
    }
}

fn required_of(schema: &Value) -> Vec<String> {
    let mut keys: Vec<String> = schema
        .get("required")
        .and_then(Value::as_array)
        .map(|keys| {
            keys.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    keys.sort();
    keys.dedup();
    keys
}

/// The top-level selector branches a schema accepts, when it declares `oneOf`/`anyOf`; `None`
/// for a plain object schema.
pub(crate) fn union_branches(root: &Value, schema: &Value) -> Option<Vec<Value>> {
    let merged = merge_all_of(root, schema);
    for key in ["oneOf", "anyOf"] {
        if let Some(branches) = merged.get(key).and_then(Value::as_array) {
            let branches: Vec<Value> = branches
                .iter()
                .filter(|branch| !is_null_only(root, branch))
                .cloned()
                .collect();
            if !branches.is_empty() {
                return Some(branches);
            }
        }
    }
    None
}

/// The required-field alternatives a schema declares: one alternative per `oneOf`/`anyOf`
/// branch, or the single `required` list of a plain object (through `allOf`). A caller
/// satisfies the schema when it satisfies one alternative.
pub(crate) fn required_alternatives(root: &Value, schema: &Value) -> Vec<Vec<String>> {
    if let Some(branches) = union_branches(root, schema) {
        return branches
            .iter()
            .map(|branch| required_of(&merge_all_of(root, branch)))
            .collect();
    }
    vec![required_of(&merge_all_of(root, schema))]
}

/// The keys required in every alternative: the fields the sheet marks with `*`. A selector
/// `oneOf` has no common required key, so the branch check in `form_payload` names the choice.
pub(crate) fn required_keys(root: &Value, schema: &Value) -> HashSet<String> {
    let alternatives = required_alternatives(root, schema);
    let mut iter = alternatives.iter();
    let Some(first) = iter.next() else {
        return HashSet::new();
    };
    let mut keys: HashSet<String> = first.iter().cloned().collect();
    for alternative in iter {
        keys.retain(|key| alternative.contains(key));
    }
    keys
}

/// Whether a payload satisfies one `oneOf`/`anyOf` branch: every required member is present and
/// no member the branch types as null-only carries a value (capabilities.get and friends).
pub(crate) fn branch_accepts(root: &Value, branch: &Value, payload: &Map<String, Value>) -> bool {
    let merged = merge_all_of(root, branch);
    for key in required_of(&merged) {
        if !payload.contains_key(&key) {
            return false;
        }
    }
    if let Some(properties) = merged.get("properties").and_then(Value::as_object) {
        for (key, prop) in properties {
            if is_null_only(root, prop) && payload.get(key).is_some_and(|value| !value.is_null()) {
                return false;
            }
        }
    }
    true
}

/// The schema's declared properties, with `allOf` members and top-level selector branches
/// merged in (the flattened `PageIn` and the branch-only property cases).
pub(crate) fn property_map(root: &Value, schema: &Value) -> Map<String, Value> {
    let merged = merge_all_of(root, schema);
    let mut map = merged
        .get("properties")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for key in ["oneOf", "anyOf"] {
        if let Some(branches) = merged.get(key).and_then(Value::as_array) {
            for branch in branches {
                let branch = merge_all_of(root, branch);
                if let Some(properties) = branch.get("properties").and_then(Value::as_object) {
                    for (name, prop) in properties {
                        if is_null_only(root, prop) && !map.contains_key(name) {
                            continue;
                        }
                        map.entry(name.clone()).or_insert_with(|| prop.clone());
                    }
                }
            }
        }
    }
    map
}

/// Build the payload the form would send. The bound id fields are filled only where the action's
/// own schema declares them; a required or malformed field is named before any call is made, and
/// a top-level selector `oneOf`/`anyOf` must match exactly one accepted shape.
pub(crate) fn form_payload(
    spec: &ActionSpec,
    bound: &[(String, String)],
    texts: &HashMap<String, String>,
    bools: &HashMap<String, bool>,
    raw: &HashMap<String, String>,
) -> Result<Value, String> {
    let root = &spec.input;
    let properties = property_map(root, root);
    let required = required_keys(root, root);
    let branches = union_branches(root, root);
    let mut out = Map::new();
    for (field, id) in bound {
        if properties.contains_key(field) {
            out.insert(field.clone(), Value::String(id.clone()));
        }
    }
    for (key, prop) in &properties {
        // A bound record id is the sheet's, never the operator's: it is already in the payload
        // and is not subject to the required check.
        if out.contains_key(key) {
            continue;
        }
        let is_required = required.contains(key);
        match field_kind(root, prop) {
            FieldKind::Bool => {
                let checked = bools.get(key).copied().unwrap_or(false);
                if is_required || checked {
                    out.insert(key.clone(), Value::Bool(checked));
                }
            }
            FieldKind::Number => {
                let text = texts.get(key).map(String::as_str).unwrap_or("").trim();
                if text.is_empty() {
                    if is_required {
                        return Err(format!("{key} is required"));
                    }
                } else if let Ok(integer) = text.parse::<i64>() {
                    out.insert(key.clone(), Value::from(integer));
                } else if let Ok(number) = text.parse::<f64>() {
                    out.insert(key.clone(), Value::from(number));
                } else {
                    return Err(format!("{key} must be a number"));
                }
            }
            FieldKind::Date => {
                let text = texts.get(key).map(String::as_str).unwrap_or("").trim();
                if text.is_empty() {
                    if is_required {
                        return Err(format!("{key} is required"));
                    }
                } else {
                    let parsed = chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M:%S")
                        .or_else(|_| chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M"))
                        .map_err(|_| {
                            format!("{key} must be a date and time (YYYY-MM-DDTHH:MM:SS)")
                        })?;
                    out.insert(
                        key.clone(),
                        Value::String(
                            parsed
                                .and_utc()
                                .to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
                        ),
                    );
                }
            }
            FieldKind::Json => {
                let text = raw.get(key).map(String::as_str).unwrap_or("").trim();
                if text.is_empty() {
                    if is_required {
                        return Err(format!("{key} is required"));
                    }
                } else {
                    let parsed: Value = serde_json::from_str(text)
                        .map_err(|error| format!("{key}: invalid JSON ({error})"))?;
                    out.insert(key.clone(), parsed);
                }
            }
            FieldKind::Select(options) => {
                let text = texts.get(key).cloned().unwrap_or_default();
                if text.trim().is_empty() {
                    // A const / single-value enum has one legal value; sending it is the only
                    // valid choice and the select's empty state means "not touched".
                    if options.len() == 1 {
                        out.insert(key.clone(), Value::String(options[0].clone()));
                    } else if is_required {
                        return Err(format!("{key} is required"));
                    }
                } else {
                    out.insert(key.clone(), Value::String(text));
                }
            }
            FieldKind::Text => {
                let text = texts.get(key).cloned().unwrap_or_default();
                if text.trim().is_empty() {
                    if is_required {
                        return Err(format!("{key} is required"));
                    }
                } else {
                    out.insert(key.clone(), Value::String(text));
                }
            }
        }
    }
    if let Some(branches) = branches {
        if !branches
            .iter()
            .any(|branch| branch_accepts(root, branch, &out))
        {
            let named: Vec<String> = required_alternatives(root, root)
                .iter()
                .filter(|alternative| !alternative.is_empty())
                .map(|alternative| alternative.join(" + "))
                .collect();
            return Err(format!("needs one of: {}", named.join(" | ")));
        }
    } else {
        for alternative in required_alternatives(root, root) {
            for key in alternative {
                if !out.contains_key(&key) {
                    return Err(format!("{key} is required"));
                }
            }
        }
    }
    Ok(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn spec(input: Value) -> ActionSpec {
        serde_json::from_value(json!({
            "name": "e2e.action",
            "version": 1,
            "kind": "internal",
            "effect": "write",
            "confirm": "none",
            "tenancy": "tenant",
            "input": input,
            "output": {},
        }))
        .expect("the test schema is a valid ActionSpec")
    }

    /// The fixture: the input schema of every compiled action, captured from the served
    /// OpenAPI (`conveyor --print-openapi`), plus the list output row fields of the 70 record
    /// kinds. `crates/actions/tests/web_schema_fixture.rs` keeps it equal to the registry.
    fn fixture() -> Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/action_inputs.json");
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        serde_json::from_str(&text).expect("the action schema fixture is JSON")
    }

    #[test]
    fn every_schema_field_kind_has_its_control() {
        assert_eq!(
            field_kind(&Value::Null, &json!({"type": "string"})),
            FieldKind::Text
        );
        assert_eq!(
            field_kind(
                &Value::Null,
                &json!({"type": "string", "format": "date-time"})
            ),
            FieldKind::Date
        );
        assert_eq!(
            field_kind(&Value::Null, &json!({"type": "number"})),
            FieldKind::Number
        );
        assert_eq!(
            field_kind(&Value::Null, &json!({"type": "integer"})),
            FieldKind::Number
        );
        assert_eq!(
            field_kind(&Value::Null, &json!({"type": "boolean"})),
            FieldKind::Bool
        );
        assert_eq!(
            field_kind(&Value::Null, &json!({"type": "string", "enum": ["a", "b"]})),
            FieldKind::Select(vec!["a".to_owned(), "b".to_owned()])
        );
        assert_eq!(
            field_kind(
                &Value::Null,
                &json!({"type": "array", "items": {"type": "string"}})
            ),
            FieldKind::Json
        );
        assert_eq!(
            field_kind(&Value::Null, &json!({"type": "object"})),
            FieldKind::Json
        );
        // An Option: `type` is an array and `null` is dropped, never its own control.
        assert_eq!(
            field_kind(&Value::Null, &json!({"type": ["string", "null"]})),
            FieldKind::Text
        );
    }

    #[test]
    fn web_schema_normaliser_handles_schemars_shapes() {
        // A schemars unit enum: `oneOf` of `const` branches, referenced from `$defs`.
        let root = json!({
            "$defs": {
                "RefusalCode": {
                    "oneOf": [
                        {"const": "needs_split", "type": "string"},
                        {"const": "merge_disqualified", "type": "string"}
                    ]
                },
                "TimelineQuality": {"enum": ["final", "preview"], "type": "string"},
                "Settings": {
                    "type": "object",
                    "properties": {"width": {"type": ["integer", "null"]}}
                },
                "PageIn": {
                    "type": "object",
                    "properties": {
                        "limit": {"type": ["integer", "null"]},
                        "cursor": {"type": ["string", "null"]}
                    }
                }
            },
            "type": "object",
            "allOf": [
                {"$ref": "#/$defs/PageIn"},
                {"properties": {"board_id": {"type": "string"}}, "required": ["board_id"]}
            ],
            "properties": {
                "board_id": {"type": "string"},
                "code": {"anyOf": [{"$ref": "#/$defs/RefusalCode"}, {"type": "null"}]},
                "quality": {"anyOf": [{"$ref": "#/$defs/TimelineQuality"}, {"type": "null"}]},
                "settings": {"anyOf": [{"$ref": "#/$defs/Settings"}, {"type": "null"}]},
                "nullable_enum": {"type": ["string", "null"], "enum": ["a", "b", null]},
                "fixed": {"const": "fixed-value", "type": "string"},
                "when": {"type": ["string", "null"], "format": "date-time"}
            }
        });
        // Option<unit-enum> → Select of its consts, no "null" option.
        assert_eq!(
            field_kind(&root, &root["properties"]["code"]),
            FieldKind::Select(vec![
                "needs_split".to_owned(),
                "merge_disqualified".to_owned()
            ])
        );
        // Option<enum> → Select of the enum values.
        assert_eq!(
            field_kind(&root, &root["properties"]["quality"]),
            FieldKind::Select(vec!["final".to_owned(), "preview".to_owned()])
        );
        // Option<struct> → the JSON control, not Text.
        assert_eq!(
            field_kind(&root, &root["properties"]["settings"]),
            FieldKind::Json
        );
        // null inside `enum` is stripped; the field is still a Select.
        assert_eq!(
            field_kind(&root, &root["properties"]["nullable_enum"]),
            FieldKind::Select(vec!["a".to_owned(), "b".to_owned()])
        );
        // `const` is a single-value Select.
        assert_eq!(
            field_kind(&root, &root["properties"]["fixed"]),
            FieldKind::Select(vec!["fixed-value".to_owned()])
        );
        // Option<string> with a format keeps the inner Date control.
        assert_eq!(
            field_kind(&root, &root["properties"]["when"]),
            FieldKind::Date
        );
        // The flattened allOf members are merged into properties and required.
        let properties = property_map(&root, &root);
        assert!(properties.contains_key("limit"));
        assert!(properties.contains_key("cursor"));
        assert!(properties.contains_key("board_id"));
        assert!(required_keys(&root, &root).contains("board_id"));

        // Top-level selector oneOf: required alternatives are the branches, and the payload
        // must satisfy one branch with its null-constrained sibling absent.
        let selector = json!({
            "type": "object",
            "oneOf": [
                {"properties": {"code": {"type": "null"}}, "required": ["capability_id"]},
                {"properties": {"capability_id": {"type": "null"}}, "required": ["code"]}
            ],
            "properties": {
                "capability_id": {"type": ["string", "null"]},
                "code": {"type": ["string", "null"]}
            }
        });
        assert_eq!(
            required_alternatives(&selector, &selector),
            vec![vec!["capability_id".to_owned()], vec!["code".to_owned()]]
        );
        assert!(required_keys(&selector, &selector).is_empty());
        let selector_spec = spec(selector);
        let mut texts = HashMap::new();
        texts.insert("capability_id".to_owned(), "cap-1".to_owned());
        texts.insert("code".to_owned(), "CAP".to_owned());
        // Both branches filled is refused locally, before the server's 422.
        let error = form_payload(
            &selector_spec,
            &[],
            &texts,
            &HashMap::new(),
            &HashMap::new(),
        )
        .expect_err("both oneOf branches filled matches neither shape");
        assert!(error.starts_with("needs one of:"), "{error}");
        texts.remove("code");
        let payload = form_payload(
            &selector_spec,
            &[],
            &texts,
            &HashMap::new(),
            &HashMap::new(),
        )
        .expect("one branch is enough");
        assert_eq!(payload, json!({"capability_id": "cap-1"}));
        let error = form_payload(
            &selector_spec,
            &[],
            &HashMap::new(),
            &HashMap::new(),
            &HashMap::new(),
        )
        .expect_err("no branch is refused locally");
        assert!(error.starts_with("needs one of:"), "{error}");

        // A payload for the flattened schema carries allOf properties and the resolved ref.
        let flat_spec = spec(root.clone());
        let mut texts = HashMap::new();
        texts.insert("board_id".to_owned(), "board-1".to_owned());
        texts.insert("limit".to_owned(), "10".to_owned());
        texts.insert("quality".to_owned(), "final".to_owned());
        let payload = form_payload(&flat_spec, &[], &texts, &HashMap::new(), &HashMap::new())
            .expect("flattened form builds");
        assert_eq!(payload["board_id"], json!("board-1"));
        assert_eq!(payload["limit"], json!(10));
        assert_eq!(payload["quality"], json!("final"));
    }

    #[test]
    fn web_schema_no_scalar_field_falls_back_to_json() {
        let fixture = fixture();
        let actions = fixture["actions"].as_object().expect("actions map");
        assert_eq!(actions.len(), 1537);
        let mut json_scalars = Vec::new();
        let mut checked = 0_usize;
        for (name, input) in actions {
            let properties = property_map(input, input);
            for (field, prop) in &properties {
                // The independent classification: resolve refs/allOf/nullable union, then
                // decide whether the schema is a closed vocabulary or a scalar.
                let normalized = normalized_field(input, prop);
                let resolved = merge_all_of(input, &normalized);
                let closed = enum_options(input, &normalized).is_some();
                let type_name = match resolved.get("type") {
                    Some(Value::String(name)) => Some(name.clone()),
                    Some(Value::Array(names)) => {
                        let non_null: Vec<&str> = names
                            .iter()
                            .filter_map(Value::as_str)
                            .filter(|name| *name != "null")
                            .collect();
                        if non_null.len() == 1 {
                            Some(non_null[0].to_owned())
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                let scalar = closed
                    || matches!(
                        type_name.as_deref(),
                        Some("string") | Some("integer") | Some("number") | Some("boolean")
                    );
                let kind = field_kind(input, prop);
                if scalar && kind == FieldKind::Json {
                    json_scalars.push(format!("{name}.{field}"));
                }
                if scalar {
                    assert!(
                        matches!(
                            kind,
                            FieldKind::Text
                                | FieldKind::Number
                                | FieldKind::Bool
                                | FieldKind::Date
                                | FieldKind::Select(_)
                        ),
                        "{name}.{field} must not be Json"
                    );
                }
                if closed {
                    assert!(
                        matches!(kind, FieldKind::Select(_)),
                        "{name}.{field} is a closed vocabulary and must be a Select"
                    );
                }
                checked += 1;
            }
        }
        assert!(checked > 1000, "checked {checked} fields");
        assert!(
            json_scalars.is_empty(),
            "scalar/enum fields fell back to Json: {json_scalars:?}"
        );

        // The specific schemars 1.2.3 shapes the finding named.
        let code = &actions["blog.split_refuse"]["properties"]["code"];
        assert_eq!(
            field_kind(&actions["blog.split_refuse"], code),
            FieldKind::Select(vec![
                "needs_split".to_owned(),
                "merge_disqualified".to_owned(),
                "convergence_failed".to_owned(),
                "review_terminal".to_owned()
            ])
        );
        let quality = &actions["media.render_timeline"]["properties"]["quality"];
        assert_eq!(
            field_kind(&actions["media.render_timeline"], quality),
            FieldKind::Select(vec!["final".to_owned(), "preview".to_owned()])
        );
        let settings = &actions["media.render_segment"]["properties"]["settings"];
        assert_eq!(
            field_kind(&actions["media.render_segment"], settings),
            FieldKind::Json
        );
        let segment = &actions["media.render_segment"]["properties"]["segment"];
        assert_eq!(
            field_kind(&actions["media.render_segment"], segment),
            FieldKind::Json
        );
    }

    #[test]
    fn the_payload_binds_only_the_fields_the_action_declares() {
        let spec = spec(json!({
            "type": "object",
            "properties": {
                "id": {"type": "string"},
                "card_id": {"type": "string"},
                "name": {"type": "string"},
            },
            "required": ["id", "name"],
        }));
        let bound = vec![
            ("id".to_owned(), "c-1".to_owned()),
            ("run_id".to_owned(), "c-1".to_owned()),
            ("card_id".to_owned(), "c-1".to_owned()),
        ];
        let mut texts = HashMap::new();
        texts.insert("name".to_owned(), "renamed".to_owned());
        let payload = form_payload(&spec, &bound, &texts, &HashMap::new(), &HashMap::new())
            .expect("a complete form builds a payload");
        let object = payload.as_object().expect("the payload is an object");
        assert_eq!(object.get("id").and_then(Value::as_str), Some("c-1"));
        assert_eq!(object.get("card_id").and_then(Value::as_str), Some("c-1"));
        // The schema does not declare `run_id`; injecting it would be refused by the server.
        assert!(object.get("run_id").is_none());
        assert_eq!(object.get("name").and_then(Value::as_str), Some("renamed"));
    }

    #[test]
    fn typed_fields_build_typed_json() {
        let spec = spec(json!({
            "type": "object",
            "properties": {
                "count": {"type": "integer"},
                "flag": {"type": "boolean"},
                "when": {"type": "string", "format": "date-time"},
                "items": {"type": "array", "items": {"type": "string"}},
                "extra": {"type": "object"},
            },
        }));
        let mut texts = HashMap::new();
        texts.insert("count".to_owned(), "3".to_owned());
        texts.insert("when".to_owned(), "2026-12-04T10:30:00".to_owned());
        let mut bools = HashMap::new();
        bools.insert("flag".to_owned(), true);
        let mut raw = HashMap::new();
        raw.insert("items".to_owned(), r#"["a","b"]"#.to_owned());
        raw.insert("extra".to_owned(), r#"{"k":1}"#.to_owned());
        let payload = form_payload(&spec, &[], &texts, &bools, &raw).expect("typed payload");
        let object = payload.as_object().expect("object");
        assert_eq!(object.get("count").and_then(Value::as_i64), Some(3));
        assert_eq!(object.get("flag").and_then(Value::as_bool), Some(true));
        assert_eq!(
            object.get("when").and_then(Value::as_str),
            Some("2026-12-04T10:30:00Z")
        );
        assert_eq!(object.get("items"), Some(&json!(["a", "b"])));
        assert_eq!(object.get("extra"), Some(&json!({"k": 1})));
    }

    #[test]
    fn a_missing_required_field_is_named_before_any_call() {
        let spec = spec(json!({
            "type": "object",
            "properties": {"name": {"type": "string"}},
            "required": ["name"],
        }));
        let error = form_payload(
            &spec,
            &[],
            &HashMap::new(),
            &HashMap::new(),
            &HashMap::new(),
        )
        .expect_err("an empty required field is refused");
        assert_eq!(error, "name is required");
    }
}
