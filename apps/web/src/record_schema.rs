//! The Records inspector's pure selector derivation: what a `<kind>.list` or `<kind>.get`
//! action needs from its own `actions.describe` schema, how a list row fills that selector, and
//! which field the row's identity column shows.
//!
//! `records.rs` renders these plans; the derivation lives here (host-compiled) so every one of
//! the 70 record kinds is tested against the real schemars 1.2.3 schemas in
//! `tests/fixtures/action_inputs.json` without a browser or a server.
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use std::collections::HashMap;

use serde_json::{Map, Value, json};

use crate::schema::{FieldKind, field_kind, is_null_only, merge_all_of, property_map};

/// Fields of the shared page envelope: never a record selector.
const PAGE_FIELDS: [&str; 3] = ["limit", "cursor", "page"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectorMode {
    List,
    Get,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SelectorField {
    pub name: String,
    pub kind: FieldKind,
    pub description: String,
    /// Required in every alternative: the field the inspector marks with `*`.
    pub required: bool,
}

/// The selectors an action needs, derived from its input schema. `alternatives` is the
/// disjunction the schema accepts: a plain object has one alternative (its `required` list),
/// a top-level `oneOf`/`anyOf` has one alternative per branch, and an action with no selector
/// has one empty alternative.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectorPlan {
    pub fields: Vec<SelectorField>,
    pub alternatives: Vec<Vec<String>>,
}

impl Default for SelectorPlan {
    fn default() -> Self {
        Self {
            fields: Vec::new(),
            alternatives: vec![Vec::new()],
        }
    }
}

impl SelectorPlan {
    pub fn needs_selector(&self) -> bool {
        self.alternatives
            .iter()
            .any(|alternative| !alternative.is_empty())
    }

    pub fn satisfied(&self, values: &HashMap<String, String>) -> bool {
        self.chosen_alternative(values).is_some()
    }

    /// The first alternative whose fields all carry a non-empty value.
    pub fn chosen_alternative(&self, values: &HashMap<String, String>) -> Option<&Vec<String>> {
        self.alternatives.iter().find(|alternative| {
            alternative.iter().all(|name| {
                values
                    .get(name)
                    .is_some_and(|value| !value.trim().is_empty())
            })
        })
    }
}

fn is_id_like(name: &str) -> bool {
    name == "id" || name.ends_with("_id") || matches!(name, "key" | "code" | "service" | "action")
}

/// Derive the selector plan from an action's input schema.
pub fn selector_plan(mode: SelectorMode, input: &Value) -> SelectorPlan {
    let root = input;
    let properties = property_map(root, root);
    let merged = merge_all_of(root, root);
    let union = merged
        .get("oneOf")
        .or_else(|| merged.get("anyOf"))
        .and_then(Value::as_array);
    let mut alternatives: Vec<Vec<String>> = if let Some(branches) = union {
        branches
            .iter()
            .filter(|branch| !is_null_only(root, branch))
            .map(|branch| {
                let branch = merge_all_of(root, branch);
                let mut keys: Vec<String> = branch
                    .get("required")
                    .and_then(Value::as_array)
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                keys.retain(|name| !PAGE_FIELDS.contains(&name.as_str()));
                keys.sort();
                keys.dedup();
                keys
            })
            .collect()
    } else {
        let mut keys: Vec<String> = merged
            .get("required")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        keys.retain(|name| !PAGE_FIELDS.contains(&name.as_str()));
        keys.sort();
        keys.dedup();
        vec![keys]
    };
    // An alternative with no required field means the action is callable without a selector.
    if alternatives.iter().any(Vec::is_empty) {
        alternatives = vec![Vec::new()];
    }
    if mode == SelectorMode::Get && alternatives.iter().all(Vec::is_empty) {
        // A get whose selector members are all optional in the schema (workflows.get takes
        // workflow_id or key): the id-like properties are the selector alternatives.
        let mut derived: Vec<Vec<String>> = properties
            .keys()
            .filter(|name| !PAGE_FIELDS.contains(&name.as_str()))
            .filter(|name| is_id_like(name))
            .map(|name| vec![name.clone()])
            .collect();
        derived.sort();
        if !derived.is_empty() {
            alternatives = derived;
        }
    }
    let mut names: Vec<String> = alternatives.iter().flatten().cloned().collect();
    names.sort();
    names.dedup();
    let fields = names
        .into_iter()
        .map(|name| {
            let prop = properties.get(&name).cloned().unwrap_or(Value::Null);
            let kind = field_kind(root, &prop);
            let description = prop
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let required = alternatives
                .iter()
                .all(|alternative| alternative.contains(&name));
            SelectorField {
                name,
                kind,
                description,
                required,
            }
        })
        .collect();
    SelectorPlan {
        fields,
        alternatives,
    }
}

/// The human sentence the inspector shows when a selector is not filled yet.
pub fn needs_selector_message(plan: &SelectorPlan) -> String {
    let alternatives: Vec<String> = plan
        .alternatives
        .iter()
        .filter(|alternative| !alternative.is_empty())
        .map(|alternative| alternative.join(" + "))
        .collect();
    if alternatives.len() == 1 {
        format!("needs a selector: {}", alternatives[0])
    } else {
        format!("needs one of: {}", alternatives.join(" | "))
    }
}

/// Build the selector input object for a plan. The payload carries only the chosen
/// alternative's fields (a `oneOf` payload mixing two branches is refused by the server).
pub fn selector_input(
    plan: &SelectorPlan,
    values: &HashMap<String, String>,
) -> Result<Value, String> {
    if !plan.needs_selector() {
        return Ok(json!({}));
    }
    let Some(alternative) = plan.chosen_alternative(values) else {
        return Err(needs_selector_message(plan));
    };
    let mut out = Map::new();
    for name in alternative {
        let field = plan
            .fields
            .iter()
            .find(|field| &field.name == name)
            .ok_or_else(|| format!("unknown selector {name}"))?;
        let text = values.get(name).map(|value| value.trim()).unwrap_or("");
        if text.is_empty() {
            return Err(needs_selector_message(plan));
        }
        let value = match &field.kind {
            FieldKind::Number => {
                if let Ok(integer) = text.parse::<i64>() {
                    Value::from(integer)
                } else if let Ok(number) = text.parse::<f64>() {
                    Value::from(number)
                } else {
                    return Err(format!("{name} must be a number"));
                }
            }
            FieldKind::Bool => match text.to_ascii_lowercase().as_str() {
                "true" | "1" => Value::Bool(true),
                "false" | "0" => Value::Bool(false),
                _ => return Err(format!("{name} must be true or false")),
            },
            FieldKind::Json => serde_json::from_str(text)
                .map_err(|error| format!("{name}: invalid JSON ({error})"))?,
            _ => Value::String(text.to_owned()),
        };
        out.insert(name.clone(), value);
    }
    Ok(Value::Object(out))
}

/// A scalar row value as the selector input's text.
fn scalar_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) if !text.trim().is_empty() => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

/// Fill the get selector from a list row: an exact field match first, then the row's `id` where
/// the alternative names a single `*_id` selector (or the kind's own singular id), and the
/// `eval_results` alias (`run_id` is the row's `eval_run_id`). One alternative is kept so a
/// `oneOf` payload never mixes branches.
pub fn selector_values_from_row(
    kind: &str,
    plan: &SelectorPlan,
    row: &Value,
) -> HashMap<String, String> {
    let mut values = HashMap::new();
    for field in &plan.fields {
        if let Some(value) = row.get(&field.name).and_then(scalar_text) {
            values.insert(field.name.clone(), value);
        }
    }
    if let Some(id) = row
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.trim().is_empty())
    {
        for alternative in &plan.alternatives {
            if alternative.len() == 1 {
                let name = &alternative[0];
                if !values.contains_key(name) && (name == "id" || name.ends_with("_id")) {
                    values.insert(name.clone(), id.to_owned());
                }
            }
        }
        let singular_id = format!("{}_id", singular(kind));
        for alternative in &plan.alternatives {
            if alternative.len() > 1 {
                let missing: Vec<&String> = alternative
                    .iter()
                    .filter(|name| !values.contains_key(*name))
                    .collect();
                if missing.len() == 1 && *missing[0] == singular_id {
                    values.insert(singular_id.clone(), id.to_owned());
                }
            }
        }
    }
    if kind == "eval_results"
        && !values.contains_key("run_id")
        && let Some(run) = row.get("eval_run_id").and_then(Value::as_str)
    {
        values.insert("run_id".to_owned(), run.to_owned());
    }
    if let Some(alternative) = plan.chosen_alternative(&values) {
        let keep: std::collections::HashSet<&str> =
            alternative.iter().map(String::as_str).collect();
        values.retain(|name, _| keep.contains(name.as_str()));
    }
    values
}

/// The row's identity for the inspector table: `id` when the row carries one, else the kind's
/// own key (`key`, `workflow_id`, `service`, `action`, `toolkit/tool`), else the first selector
/// field the row has, else the first scalar value.
pub fn row_identity(kind: &str, plan: &SelectorPlan, row: &Value) -> String {
    if let Some(id) = row
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
    {
        return id.to_owned();
    }
    let singular_id = format!("{}_id", singular(kind));
    for key in [
        singular_id.as_str(),
        "key",
        "workflow_id",
        "service",
        "action",
        "code",
    ] {
        if let Some(value) = row
            .get(key)
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
        {
            return value.to_owned();
        }
    }
    if let (Some(toolkit), Some(tool)) = (
        row.get("toolkit").and_then(Value::as_str),
        row.get("tool").and_then(Value::as_str),
    ) && !toolkit.is_empty()
        && !tool.is_empty()
    {
        return format!("{toolkit}/{tool}");
    }
    for field in &plan.fields {
        if let Some(value) = row.get(&field.name).and_then(scalar_text) {
            return value;
        }
    }
    for value in row
        .as_object()
        .into_iter()
        .flat_map(|object| object.values())
    {
        if let Some(text) = scalar_text(value) {
            return text;
        }
    }
    String::new()
}

/// The kind's singular spelling: `capabilities` → `capability`, `policies` → `policy`,
/// `cards` → `card`.
pub fn singular(kind: &str) -> String {
    if let Some(stem) = kind.strip_suffix("ies") {
        format!("{stem}y")
    } else if let Some(stem) = kind.strip_suffix('s') {
        stem.to_owned()
    } else {
        kind.to_owned()
    }
}

/// Which selector field the "Open by id" box fills: `id`, else the kind's own `*_id`, else a
/// single-field alternative, else the first `*_id`, else the first field.
pub fn open_by_id_field(kind: &str, plan: &SelectorPlan) -> Option<String> {
    let names: Vec<&str> = plan
        .fields
        .iter()
        .map(|field| field.name.as_str())
        .collect();
    if names.is_empty() {
        return None;
    }
    if names.contains(&"id") {
        return Some("id".to_owned());
    }
    let singular_id = format!("{}_id", singular(kind));
    if names.contains(&singular_id.as_str()) {
        return Some(singular_id);
    }
    for alternative in &plan.alternatives {
        if alternative.len() == 1 && names.contains(&alternative[0].as_str()) {
            return Some(alternative[0].clone());
        }
    }
    if let Some(name) = names.iter().find(|name| name.ends_with("_id")) {
        return Some((*name).to_owned());
    }
    Some(names[0].to_owned())
}

/// Whether the list page envelope is the nested `page` object (cards.list) rather than the
/// flattened `limit`/`cursor` members.
pub fn page_is_nested(input: &Value) -> bool {
    let properties = property_map(input, input);
    properties.contains_key("page")
        && !properties.contains_key("limit")
        && !properties.contains_key("cursor")
}

/// The list body: the page envelope plus the selector the plan needs.
pub fn list_payload(input: &Value, values: &HashMap<String, String>) -> Result<Value, String> {
    let properties = property_map(input, input);
    let mut body = if properties.contains_key("page") {
        json!({ "page": { "limit": 50 } })
    } else if properties.contains_key("limit") || properties.contains_key("cursor") {
        json!({ "limit": 50 })
    } else {
        json!({})
    };
    let plan = selector_plan(SelectorMode::List, input);
    if plan.needs_selector() {
        let selector = selector_input(&plan, values)?;
        if let (Some(body), Some(selector)) = (body.as_object_mut(), selector.as_object()) {
            for (key, value) in selector {
                body.insert(key.clone(), value.clone());
            }
        }
    }
    Ok(body)
}

/// The get body: exactly the selector the get plan declares.
pub fn get_payload(input: &Value, values: &HashMap<String, String>) -> Result<Value, String> {
    let plan = selector_plan(SelectorMode::Get, input);
    selector_input(&plan, values)
}

/// A get output is either the record itself or a wrapper carrying the record under one object
/// member (cards.get → `{card: …}`, eval_results.get → `{result: …}`, sequence.get →
/// `{sequence, steps}`). Return the record object.
pub fn unwrap_record(kind: &str, value: Value) -> Value {
    if value.get("id").is_some() {
        return value;
    }
    let singular = singular(kind);
    if let Some(inner) = value.get(&singular).filter(|inner| inner.is_object()) {
        return inner.clone();
    }
    if let Some(object) = value.as_object() {
        for candidate in object.values() {
            if candidate.is_object() && candidate.get("id").is_some() {
                return candidate.clone();
            }
        }
    }
    value
}
