//! JSON Schema → the form fields the UI renders (F-UI4).
//!
//! This is the port of the JS client's `apps/walk/src/forms/schema.js`: the same field kinds,
//! the same null-union unwrapping and the same fallbacks, so a schema the server publishes
//! renders the same way in both clients. A schema the renderer cannot express falls back to a
//! labelled JSON field, exactly as the JS does — no action is unreachable.
//!
//! One deliberate deviation: `properties` are visited in name order, not declaration order.
//! `serde_json`'s map is a `BTreeMap` (this workspace enables no `preserve_order`), so the order
//! is deterministic; a caller that needs a different order passes an explicit `Vec<FieldSpec>`.

use serde_json::Value;

/// The kind of control a field renders as.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldKind {
    /// A single-line text field.
    Text,
    /// A multi-line text field (the JSON fallback).
    LongText,
    /// An integer field with optional bounds.
    Integer {
        minimum: Option<i64>,
        maximum: Option<i64>,
    },
    /// A decimal field with optional bounds.
    Number {
        minimum: Option<f64>,
        maximum: Option<f64>,
    },
    /// A checkbox.
    Boolean,
    /// A list box of the declared values (the JS `<select>`).
    Enum { options: Vec<String> },
    /// A labelled JSON editor.
    Json,
}

/// One field of a schema-driven form.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldSpec {
    /// The property name, the key of the submitted object.
    pub name: String,
    /// The visible label (`title`, else the humanised name).
    pub label: String,
    /// The hint line (`description`), or empty.
    pub hint: String,
    /// Whether the schema's `required` list names the property.
    pub required: bool,
    /// The control and its constraints.
    pub kind: FieldKind,
}

impl FieldSpec {
    /// A plain text field, for forms that are not schema-driven.
    pub fn text(name: &str, label: &str, required: bool) -> Self {
        Self {
            name: name.to_string(),
            label: label.to_string(),
            hint: String::new(),
            required,
            kind: FieldKind::Text,
        }
    }

    /// A text field with a hint.
    pub fn with_hint(mut self, hint: &str) -> Self {
        self.hint = hint.to_string();
        self
    }
}

/// `tenant_id` → `Tenant id`, `displayName` → `Display name` (the JS `humanise`).
pub fn humanise(name: &str) -> String {
    let mut spaced = String::with_capacity(name.len() + 4);
    let mut previous: Option<char> = None;
    for ch in name.chars() {
        if ch == '_' || ch == '-' {
            spaced.push(' ');
            previous = Some(ch);
            continue;
        }
        if previous.is_some_and(|prev| prev.is_ascii_lowercase() && ch.is_ascii_uppercase()) {
            spaced.push(' ');
        }
        spaced.push(ch);
        previous = Some(ch);
    }
    let joined = spaced.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = joined.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The fields an object schema asks for, in name order.
///
/// A non-object schema, or one without a `properties` object, yields no fields — the JS
/// behaviour, where the caller renders "this action takes no input".
pub fn fields_from_schema(schema: &Value) -> Vec<FieldSpec> {
    let Some(object) = schema.as_object() else {
        return Vec::new();
    };
    let Some(properties) = object.get("properties").and_then(Value::as_object) else {
        return Vec::new();
    };
    let required: Vec<&str> = object
        .get("required")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let mut fields: Vec<FieldSpec> = properties
        .iter()
        .map(|(name, raw)| field_for(name, raw, required.iter().any(|r| *r == name.as_str())))
        .collect();
    fields.sort_by(|a, b| a.name.cmp(&b.name));
    fields
}

fn field_for(name: &str, raw: &Value, required: bool) -> FieldSpec {
    let property = raw.as_object();
    let string_of = |key: &str| {
        property
            .and_then(|object| object.get(key))
            .and_then(Value::as_str)
            .map(str::to_string)
    };
    let label = string_of("title").unwrap_or_else(|| humanise(name));
    let hint = string_of("description").unwrap_or_default();

    // An optional Rust `Option<T>` arrives as `{"type": ["string", "null"]}`, and an optional
    // enum as a `oneOf`/`anyOf` of the value and null. Pick the single non-null shape; anything
    // still composite is the JSON fallback (the JS rule).
    let mut shape: &Value = raw;
    if let Some(variants) = property
        .and_then(|object| object.get("oneOf").or_else(|| object.get("anyOf")))
        .and_then(Value::as_array)
    {
        let non_null: Vec<&Value> = variants
            .iter()
            .filter(|variant| variant.get("type").and_then(Value::as_str) != Some("null"))
            .collect();
        if let Some(single) = non_null.first() {
            shape = single;
        }
    }

    let type_name = match shape.get("type") {
        Some(Value::String(name)) => Some(name.as_str()),
        Some(Value::Array(names)) => names
            .iter()
            .filter_map(Value::as_str)
            .find(|name| *name != "null"),
        _ => None,
    };

    let enum_values = shape
        .get("enum")
        .and_then(Value::as_array)
        .or_else(|| property.and_then(|object| object.get("enum"))?.as_array());
    let kind = if let Some(values) = enum_values.filter(|values| !values.is_empty()) {
        FieldKind::Enum {
            options: values
                .iter()
                .map(|value| match value {
                    Value::String(text) => text.clone(),
                    other => other.to_string(),
                })
                .collect(),
        }
    } else {
        match type_name {
            Some("string") => FieldKind::Text,
            Some("integer") => FieldKind::Integer {
                minimum: shape.get("minimum").and_then(Value::as_i64),
                maximum: shape.get("maximum").and_then(Value::as_i64),
            },
            Some("number") => FieldKind::Number {
                minimum: shape.get("minimum").and_then(Value::as_f64),
                maximum: shape.get("maximum").and_then(Value::as_f64),
            },
            Some("boolean") => FieldKind::Boolean,
            _ => FieldKind::Json,
        }
    };
    FieldSpec {
        name: name.to_string(),
        label,
        hint,
        required,
        kind,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn humanise_matches_the_js() {
        assert_eq!(humanise("tenant_id"), "Tenant id");
        // The JS capitalises only the first character: the camel hump stays a capital.
        assert_eq!(humanise("displayName"), "Display Name");
        assert_eq!(humanise("work-package"), "Work package");
        assert_eq!(humanise("name"), "Name");
        assert_eq!(humanise(""), "");
    }

    #[test]
    fn the_js_field_kinds_are_inferred() {
        let schema = json!({
            "type": "object",
            "properties": {
                "name": { "type": "string", "title": "The name" },
                "count": { "type": "integer", "minimum": 1, "maximum": 9 },
                "ratio": { "type": "number" },
                "active": { "type": "boolean" },
                "mode": { "type": "string", "enum": ["fast", "slow"] },
                "payload": { "type": "object" }
            },
            "required": ["name", "count"]
        });
        let fields = fields_from_schema(&schema);
        let names: Vec<&str> = fields.iter().map(|field| field.name.as_str()).collect();
        assert_eq!(
            names,
            ["active", "count", "mode", "name", "payload", "ratio"]
        );
        let by_name = |name: &str| fields.iter().find(|field| field.name == name).unwrap();
        assert_eq!(by_name("name").label, "The name");
        assert!(by_name("name").required);
        assert_eq!(
            by_name("count").kind,
            FieldKind::Integer {
                minimum: Some(1),
                maximum: Some(9)
            }
        );
        assert!(by_name("count").required);
        assert_eq!(
            by_name("mode").kind,
            FieldKind::Enum {
                options: vec!["fast".to_string(), "slow".to_string()]
            }
        );
        assert_eq!(by_name("active").kind, FieldKind::Boolean);
        assert_eq!(by_name("payload").kind, FieldKind::Json);
        assert_eq!(
            by_name("ratio").kind,
            FieldKind::Number {
                minimum: None,
                maximum: None
            }
        );
        assert!(!by_name("active").required);
    }

    #[test]
    fn null_unions_take_the_non_null_shape() {
        let schema = json!({
            "type": "object",
            "properties": {
                "note": { "type": ["string", "null"], "description": "Optional note" },
                "level": { "oneOf": [{ "type": "null" }, { "type": "string", "enum": ["a", "b"] }] }
            }
        });
        let fields = fields_from_schema(&schema);
        let note = fields.iter().find(|field| field.name == "note").unwrap();
        assert_eq!(note.kind, FieldKind::Text);
        assert_eq!(note.hint, "Optional note");
        let level = fields.iter().find(|field| field.name == "level").unwrap();
        assert_eq!(
            level.kind,
            FieldKind::Enum {
                options: vec!["a".to_string(), "b".to_string()]
            }
        );
    }

    #[test]
    fn a_schema_without_properties_yields_no_fields() {
        assert!(fields_from_schema(&json!({ "type": "object" })).is_empty());
        assert!(fields_from_schema(&json!("not a schema")).is_empty());
        assert!(fields_from_schema(&json!({ "properties": [] })).is_empty());
    }

    #[test]
    fn the_fallback_kind_is_json() {
        let schema = json!({ "type": "object", "properties": { "blob": {} } });
        let fields = fields_from_schema(&schema);
        assert_eq!(fields[0].kind, FieldKind::Json);
        assert_eq!(fields[0].label, "Blob");
    }
}
