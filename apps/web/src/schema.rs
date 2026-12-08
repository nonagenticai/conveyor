//! The schema half of the action sheet: what an `actions.describe` contract declares, which
//! control each declared field kind takes, and the payload a filled form sends.
//!
//! This module carries no DOM and no client: it compiles on the host target too, so the
//! field-kind mapping and the payload builder are unit-tested without a browser
//! (`cargo test -p conveyor-web --lib`). The components that render it live in `sheet.rs`.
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
    /// The request schema (JSON Schema: `type`, `properties`, `required`, `enum`, `format`).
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

/// The schema's field kind. `type` may be a string or an array including `null` (an `Option`);
/// an `enum` wins because its closed vocabulary is its control.
pub(crate) fn field_kind(prop: &Value) -> FieldKind {
    if let Some(values) = prop.get("enum").and_then(Value::as_array) {
        return FieldKind::Select(
            values
                .iter()
                .map(|value| {
                    value
                        .as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| value.to_string())
                })
                .collect(),
        );
    }
    let type_name = match prop.get("type") {
        Some(Value::String(name)) => Some(name.as_str()),
        Some(Value::Array(names)) => names
            .iter()
            .filter_map(Value::as_str)
            .find(|name| *name != "null"),
        _ => None,
    };
    match type_name {
        Some("boolean") => FieldKind::Bool,
        Some("number") | Some("integer") => FieldKind::Number,
        Some("array") | Some("object") => FieldKind::Json,
        Some("string") if prop.get("format").and_then(Value::as_str) == Some("date-time") => {
            FieldKind::Date
        }
        Some(_) => FieldKind::Text,
        // A free-form `Value` property carries no `type`; the JSON control is the only honest
        // one, and the typed form then sends a parsed value rather than a string.
        None => FieldKind::Json,
    }
}

pub(crate) fn required_keys(schema: &Value) -> HashSet<String> {
    schema
        .get("required")
        .and_then(Value::as_array)
        .map(|keys| {
            keys.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn property_map(schema: &Value) -> Map<String, Value> {
    schema
        .get("properties")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

/// Build the payload the form would send. The bound id fields are filled only where the action's
/// own schema declares them; a required or malformed field is named before any call is made.
pub(crate) fn form_payload(
    spec: &ActionSpec,
    bound: &[(String, String)],
    texts: &HashMap<String, String>,
    bools: &HashMap<String, bool>,
    raw: &HashMap<String, String>,
) -> Result<Value, String> {
    let properties = property_map(&spec.input);
    let required = required_keys(&spec.input);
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
        match field_kind(prop) {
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
            FieldKind::Select(_) | FieldKind::Text => {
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

    #[test]
    fn every_schema_field_kind_has_its_control() {
        assert_eq!(field_kind(&json!({"type": "string"})), FieldKind::Text);
        assert_eq!(
            field_kind(&json!({"type": "string", "format": "date-time"})),
            FieldKind::Date
        );
        assert_eq!(field_kind(&json!({"type": "number"})), FieldKind::Number);
        assert_eq!(field_kind(&json!({"type": "integer"})), FieldKind::Number);
        assert_eq!(field_kind(&json!({"type": "boolean"})), FieldKind::Bool);
        assert_eq!(
            field_kind(&json!({"type": "string", "enum": ["a", "b"]})),
            FieldKind::Select(vec!["a".to_owned(), "b".to_owned()])
        );
        assert_eq!(
            field_kind(&json!({"type": "array", "items": {"type": "string"}})),
            FieldKind::Json
        );
        assert_eq!(field_kind(&json!({"type": "object"})), FieldKind::Json);
        // An Option: `type` is an array and `null` is dropped, never its own control.
        assert_eq!(
            field_kind(&json!({"type": ["string", "null"]})),
            FieldKind::Text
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
