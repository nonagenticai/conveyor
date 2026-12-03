//! Schema-form validation (F-UI4).
//!
//! The JS client's `renderSchemaForm` collects an object only when every field parses; a parse
//! error is shown beside the field and nothing is submitted. This module is that rule as data:
//! the widgets read the typed values out of their entities, call [`validate`], and render the
//! returned errors verbatim. The server is still the final judge — these messages are the
//! client's own, and a refusal from the server is displayed verbatim instead.
//!
//! Deliberate improvements over the JS: numeric bounds are enforced (the JS sets `min`/`max` on
//! a `novalidate` form, so the browser never checks them), and non-finite numbers are rejected
//! rather than serialised as `null`.

use std::collections::BTreeMap;

use serde_json::{Map, Value};

use super::schema::{FieldKind, FieldSpec};

/// What the user has put into one control.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldValue {
    /// A text, number, integer or JSON field's raw text.
    Text(String),
    /// A checkbox.
    Bool(bool),
    /// The selected option of an enum field (an index into its options).
    Choice(Option<usize>),
}

impl FieldValue {
    /// The raw text, or empty for the non-text kinds.
    pub fn text(&self) -> &str {
        match self {
            Self::Text(text) => text,
            Self::Bool(_) | Self::Choice(_) => "",
        }
    }
}

/// One field's refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldError {
    /// The property name.
    pub name: String,
    /// The message shown beside the field, verbatim.
    pub message: &'static str,
}

/// Validates the typed values against the field specs.
///
/// Returns the object to submit, in field order, with optional empty fields omitted (the JS
/// behaviour) and booleans always present. On failure returns one error per offending field.
pub fn validate(
    specs: &[FieldSpec],
    values: &BTreeMap<String, FieldValue>,
) -> Result<Value, Vec<FieldError>> {
    let mut output = Map::new();
    let mut errors = Vec::new();
    let empty = FieldValue::Text(String::new());
    for spec in specs {
        let value = values.get(&spec.name).unwrap_or(&empty);
        match &spec.kind {
            FieldKind::Boolean => {
                let checked = matches!(value, FieldValue::Bool(true));
                output.insert(spec.name.clone(), Value::Bool(checked));
            }
            FieldKind::Enum { options } => {
                let choice = match value {
                    FieldValue::Choice(Some(index)) => Some(*index),
                    _ => None,
                };
                match choice {
                    Some(index) if index < options.len() => {
                        output.insert(spec.name.clone(), Value::String(options[index].clone()));
                    }
                    Some(_) => errors.push(error(spec, "choose one of the options")),
                    None => {
                        if spec.required {
                            errors.push(error(spec, "required"));
                        }
                    }
                }
            }
            FieldKind::Text | FieldKind::LongText => {
                let text = value.text();
                if text.is_empty() {
                    if spec.required {
                        errors.push(error(spec, "required"));
                    }
                } else {
                    output.insert(spec.name.clone(), Value::String(text.to_string()));
                }
            }
            FieldKind::Integer { minimum, maximum } => {
                let text = value.text().trim();
                if text.is_empty() {
                    if spec.required {
                        errors.push(error(spec, "required"));
                    }
                    continue;
                }
                match text.parse::<i64>() {
                    Ok(number) => {
                        if minimum.is_some_and(|floor| number < floor) {
                            errors.push(error(spec, "below the minimum"));
                        } else if maximum.is_some_and(|ceiling| number > ceiling) {
                            errors.push(error(spec, "above the maximum"));
                        } else {
                            output.insert(spec.name.clone(), Value::from(number));
                        }
                    }
                    Err(_) => errors.push(error(spec, "not an integer")),
                }
            }
            FieldKind::Number { minimum, maximum } => {
                let text = value.text().trim();
                if text.is_empty() {
                    if spec.required {
                        errors.push(error(spec, "required"));
                    }
                    continue;
                }
                match text.parse::<f64>() {
                    Ok(number) if number.is_finite() => {
                        if minimum.is_some_and(|floor| number < floor) {
                            errors.push(error(spec, "below the minimum"));
                        } else if maximum.is_some_and(|ceiling| number > ceiling) {
                            errors.push(error(spec, "above the maximum"));
                        } else {
                            match serde_json::Number::from_f64(number) {
                                Some(json) => {
                                    output.insert(spec.name.clone(), Value::Number(json));
                                }
                                None => errors.push(error(spec, "not a number")),
                            }
                        }
                    }
                    _ => errors.push(error(spec, "not a number")),
                }
            }
            FieldKind::Json => {
                let text = value.text().trim();
                if text.is_empty() {
                    if spec.required {
                        errors.push(error(spec, "required"));
                    }
                    continue;
                }
                match serde_json::from_str::<Value>(text) {
                    Ok(json) => {
                        output.insert(spec.name.clone(), json);
                    }
                    Err(_) => errors.push(error(spec, "not valid JSON")),
                }
            }
        }
    }
    if errors.is_empty() {
        Ok(Value::Object(output))
    } else {
        Err(errors)
    }
}

fn error(spec: &FieldSpec, message: &'static str) -> FieldError {
    FieldError {
        name: spec.name.clone(),
        message,
    }
}

/// The refusal line a submission shows: every field error, in field order, one per line.
pub fn refusal_text(errors: &[FieldError]) -> String {
    errors
        .iter()
        .map(|error| format!("{}: {}", error.name, error.message))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::schema::FieldKind;

    fn field(name: &str, kind: FieldKind, required: bool) -> FieldSpec {
        FieldSpec {
            name: name.to_string(),
            label: name.to_string(),
            hint: String::new(),
            required,
            kind,
        }
    }

    fn values(pairs: &[(&str, FieldValue)]) -> BTreeMap<String, FieldValue> {
        pairs
            .iter()
            .map(|(name, value)| (name.to_string(), value.clone()))
            .collect()
    }

    #[test]
    fn a_required_empty_field_is_refused() {
        let specs = [field("name", FieldKind::Text, true)];
        let errors = validate(&specs, &BTreeMap::new()).unwrap_err();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].name, "name");
        assert_eq!(errors[0].message, "required");
        assert_eq!(refusal_text(&errors), "name: required");
    }

    #[test]
    fn a_valid_form_yields_the_object_in_field_order() {
        let specs = [
            field("name", FieldKind::Text, true),
            field(
                "count",
                FieldKind::Integer {
                    minimum: Some(1),
                    maximum: Some(9),
                },
                true,
            ),
            field("active", FieldKind::Boolean, false),
            field(
                "mode",
                FieldKind::Enum {
                    options: vec!["fast".to_string(), "slow".to_string()],
                },
                true,
            ),
        ];
        let values = values(&[
            ("name", FieldValue::Text("Ada".into())),
            ("count", FieldValue::Text("3".into())),
            ("active", FieldValue::Bool(true)),
            ("mode", FieldValue::Choice(Some(1))),
        ]);
        let object = validate(&specs, &values).unwrap();
        assert_eq!(
            object,
            serde_json::json!({ "name": "Ada", "count": 3, "active": true, "mode": "slow" })
        );
    }

    #[test]
    fn optional_empty_fields_are_omitted_but_booleans_are_kept() {
        let specs = [
            field("note", FieldKind::Text, false),
            field("active", FieldKind::Boolean, false),
        ];
        let object = validate(&specs, &BTreeMap::new()).unwrap();
        assert_eq!(object, serde_json::json!({ "active": false }));
    }

    #[test]
    fn a_non_integer_text_is_refused() {
        let specs = [field(
            "count",
            FieldKind::Integer {
                minimum: None,
                maximum: None,
            },
            true,
        )];
        let values = values(&[("count", FieldValue::Text("3.5".into()))]);
        let errors = validate(&specs, &values).unwrap_err();
        assert_eq!(errors[0].message, "not an integer");
    }

    #[test]
    fn numeric_bounds_are_enforced() {
        let specs = [field(
            "count",
            FieldKind::Integer {
                minimum: Some(1),
                maximum: Some(9),
            },
            true,
        )];
        let below = values(&[("count", FieldValue::Text("0".into()))]);
        assert_eq!(
            validate(&specs, &below).unwrap_err()[0].message,
            "below the minimum"
        );
        let above = values(&[("count", FieldValue::Text("10".into()))]);
        assert_eq!(
            validate(&specs, &above).unwrap_err()[0].message,
            "above the maximum"
        );
        let decimal = [field(
            "ratio",
            FieldKind::Number {
                minimum: Some(0.0),
                maximum: None,
            },
            true,
        )];
        let not_a_number = values(&[("ratio", FieldValue::Text("NaN".into()))]);
        assert_eq!(
            validate(&decimal, &not_a_number).unwrap_err()[0].message,
            "not a number"
        );
        let ok = values(&[("ratio", FieldValue::Text("0.5".into()))]);
        assert_eq!(
            validate(&decimal, &ok).unwrap(),
            serde_json::json!({ "ratio": 0.5 })
        );
    }

    #[test]
    fn json_fields_parse_or_say_why() {
        let specs = [field("payload", FieldKind::Json, true)];
        let bad = values(&[("payload", FieldValue::Text("{oops".into()))]);
        assert_eq!(
            validate(&specs, &bad).unwrap_err()[0].message,
            "not valid JSON"
        );
        let good = values(&[("payload", FieldValue::Text("{\"a\":1}".into()))]);
        assert_eq!(
            validate(&specs, &good).unwrap(),
            serde_json::json!({ "payload": { "a": 1 } })
        );
    }

    #[test]
    fn every_offending_field_is_reported() {
        let specs = [
            field("name", FieldKind::Text, true),
            field(
                "count",
                FieldKind::Integer {
                    minimum: None,
                    maximum: None,
                },
                true,
            ),
        ];
        let values = values(&[("count", FieldValue::Text("x".into()))]);
        let errors = validate(&specs, &values).unwrap_err();
        assert_eq!(errors.len(), 2);
        assert_eq!(
            refusal_text(&errors),
            "name: required\ncount: not an integer"
        );
    }

    #[test]
    fn an_enum_out_of_range_is_refused() {
        let specs = [field(
            "mode",
            FieldKind::Enum {
                options: vec!["a".to_string()],
            },
            true,
        )];
        let values = values(&[("mode", FieldValue::Choice(Some(3)))]);
        assert_eq!(
            validate(&specs, &values).unwrap_err()[0].message,
            "choose one of the options"
        );
    }
}
