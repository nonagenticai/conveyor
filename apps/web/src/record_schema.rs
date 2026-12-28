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
pub(crate) enum SelectorMode {
    List,
    Get,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SelectorField {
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
pub(crate) struct SelectorPlan {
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
    pub(crate) fn needs_selector(&self) -> bool {
        self.alternatives
            .iter()
            .any(|alternative| !alternative.is_empty())
    }

    pub(crate) fn satisfied(&self, values: &HashMap<String, String>) -> bool {
        self.chosen_alternative(values).is_some()
    }

    /// The first alternative whose fields all carry a non-empty value.
    pub(crate) fn chosen_alternative(
        &self,
        values: &HashMap<String, String>,
    ) -> Option<&Vec<String>> {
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
pub(crate) fn selector_plan(mode: SelectorMode, input: &Value) -> SelectorPlan {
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
pub(crate) fn needs_selector_message(plan: &SelectorPlan) -> String {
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
pub(crate) fn selector_input(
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
pub(crate) fn selector_values_from_row(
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
    if kind == "eval_results" && !values.contains_key("run_id") {
        if let Some(run) = row.get("eval_run_id").and_then(Value::as_str) {
            values.insert("run_id".to_owned(), run.to_owned());
        }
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
pub(crate) fn row_identity(kind: &str, plan: &SelectorPlan, row: &Value) -> String {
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
    ) {
        if !toolkit.is_empty() && !tool.is_empty() {
            return format!("{toolkit}/{tool}");
        }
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
pub(crate) fn singular(kind: &str) -> String {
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
pub(crate) fn open_by_id_field(kind: &str, plan: &SelectorPlan) -> Option<String> {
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
pub(crate) fn page_is_nested(input: &Value) -> bool {
    let properties = property_map(input, input);
    properties.contains_key("page")
        && !properties.contains_key("limit")
        && !properties.contains_key("cursor")
}

/// The list body: the page envelope plus the selector the plan needs.
pub(crate) fn list_payload(
    input: &Value,
    values: &HashMap<String, String>,
) -> Result<Value, String> {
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
pub(crate) fn get_payload(
    input: &Value,
    values: &HashMap<String, String>,
) -> Result<Value, String> {
    let plan = selector_plan(SelectorMode::Get, input);
    selector_input(&plan, values)
}

/// A get output is either the record itself or a wrapper carrying the record under one object
/// member (cards.get → `{card: …}`, eval_results.get → `{result: …}`, sequence.get →
/// `{sequence, steps}`). Return the record object.
pub(crate) fn unwrap_record(kind: &str, value: Value) -> Value {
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

/// The merged schema's properties, exposed for tests that validate a selector payload against
/// the schema's own required/branch rules.
#[cfg(test)]
fn payload_satisfies_schema(input: &Value, payload: &Value) -> bool {
    let root = input;
    let object = match payload.as_object() {
        Some(object) => object,
        None => return false,
    };
    let properties = property_map(root, root);
    if object.keys().any(|key| !properties.contains_key(key)) {
        return false;
    }
    let merged = merge_all_of(root, root);
    if let Some(branches) = merged
        .get("oneOf")
        .or_else(|| merged.get("anyOf"))
        .and_then(Value::as_array)
    {
        return branches
            .iter()
            .filter(|branch| !is_null_only(root, branch))
            .any(|branch| crate::schema::branch_accepts(root, branch, object));
    }
    merged
        .get("required")
        .and_then(Value::as_array)
        .map(|keys| {
            keys.iter()
                .filter_map(Value::as_str)
                .all(|key| object.contains_key(key))
        })
        .unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fixture() -> Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/action_inputs.json");
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        serde_json::from_str(&text).expect("the action schema fixture is JSON")
    }

    fn kinds(actions: &Map<String, Value>) -> Vec<String> {
        let mut kinds: Vec<String> = actions
            .keys()
            .filter_map(|name| name.strip_suffix(".list").map(str::to_owned))
            .filter(|kind| actions.contains_key(&format!("{kind}.get")))
            .collect();
        kinds.sort();
        kinds
    }

    fn sample_value(field: &SelectorField) -> String {
        match &field.kind {
            FieldKind::Number => "1".to_owned(),
            FieldKind::Bool => "true".to_owned(),
            FieldKind::Select(options) => options
                .first()
                .cloned()
                .unwrap_or_else(|| "sample".to_owned()),
            FieldKind::Json => "\"sample\"".to_owned(),
            FieldKind::Text | FieldKind::Date => format!("sample-{}", field.name),
        }
    }

    fn sample_selector(plan: &SelectorPlan) -> HashMap<String, String> {
        let mut values = HashMap::new();
        for field in &plan.fields {
            values.insert(field.name.clone(), sample_value(field));
        }
        values
    }

    #[test]
    fn records_selector_every_kind() {
        let fixture = fixture();
        let actions = fixture["actions"].as_object().expect("actions map");
        let kinds = kinds(actions);
        assert_eq!(kinds.len(), 70, "the 70 <kind>.list+<kind>.get kinds");

        let mut list_needs = Vec::new();
        let mut get_without_id = Vec::new();
        for kind in &kinds {
            let list_input = &actions[&format!("{kind}.list")];
            let get_input = &actions[&format!("{kind}.get")];
            let list_plan = selector_plan(SelectorMode::List, list_input);
            let get_plan = selector_plan(SelectorMode::Get, get_input);
            if list_plan.needs_selector() {
                list_needs.push(kind.clone());
            }
            let get_takes_id = get_plan
                .alternatives
                .iter()
                .any(|alternative| alternative == &vec!["id".to_owned()]);
            if !get_takes_id {
                get_without_id.push(kind.clone());
            }
            // Every kind's plan is satisfiable from its own schema, and the payload validates
            // against the schema's required/branch rules with no undeclared member.
            for (plan, input, label) in [
                (&list_plan, list_input, "list"),
                (&get_plan, get_input, "get"),
            ] {
                let values = sample_selector(plan);
                if plan.needs_selector() {
                    let payload = selector_input(plan, &values)
                        .unwrap_or_else(|error| panic!("{kind}.{label}: {error}"));
                    assert!(
                        payload_satisfies_schema(input, &payload),
                        "{kind}.{label}: {payload} does not satisfy its schema"
                    );
                } else {
                    assert_eq!(
                        selector_input(plan, &HashMap::new()).expect("empty selector"),
                        json!({})
                    );
                }
            }
            // The old hardcoded `{"id": …}` get body is refused for every kind whose get does
            // not declare `id`.
            if !get_takes_id {
                let mut stale = HashMap::new();
                stale.insert("id".to_owned(), "some-id".to_owned());
                assert!(
                    selector_input(&get_plan, &stale).is_err(),
                    "{kind}.get must not accept a bare {{id}} selector"
                );
            }
        }

        assert_eq!(
            list_needs,
            vec![
                "baselines",
                "benefits",
                "cards",
                "discovery",
                "eval_results",
                "eval_versions",
                "job_bindings",
                "model_views",
                "pi_objectives",
                "pi_risks",
                "proofs",
                "registers",
                "wbs"
            ],
            "13 list kinds need a parent selector (12 top-level required + registers oneOf)"
        );
        assert_eq!(get_without_id.len(), 25, "25 get actions do not take id");
        let mut union: Vec<String> = list_needs
            .iter()
            .chain(get_without_id.iter())
            .cloned()
            .collect();
        union.sort();
        union.dedup();
        assert_eq!(union.len(), 36, "36 of 70 kinds need a selector");

        // Exact list parent selectors.
        for (kind, expected) in [
            ("baselines", vec!["project_id"]),
            ("wbs", vec!["project_id"]),
            ("benefits", vec!["programme_id"]),
            ("cards", vec!["board_id"]),
            ("discovery", vec!["campaign_id"]),
            ("eval_results", vec!["run_id"]),
            ("eval_versions", vec!["eval_id"]),
            ("job_bindings", vec!["job_id"]),
            ("model_views", vec!["model_id"]),
            ("pi_objectives", vec!["cadence_id"]),
            ("pi_risks", vec!["cadence_id"]),
            ("proofs", vec!["subject_id", "subject_type"]),
        ] {
            let plan = selector_plan(SelectorMode::List, &actions[&format!("{kind}.list")]);
            assert_eq!(
                plan.alternatives,
                vec![
                    expected
                        .iter()
                        .map(|name| name.to_string())
                        .collect::<Vec<_>>()
                ],
                "{kind}.list alternatives"
            );
        }
        let registers = selector_plan(SelectorMode::List, &actions["registers.list"]);
        assert_eq!(
            registers.alternatives,
            vec![
                vec!["project_id".to_owned()],
                vec!["programme_id".to_owned()]
            ],
            "registers.list is oneOf project_id | programme_id"
        );

        // Exact get alternatives for the non-id kinds.
        let expected_gets: Vec<(&str, Vec<Vec<&str>>)> = vec![
            ("approval_policies", vec![vec!["action"]]),
            ("campaign", vec![vec!["campaign_id"]]),
            ("capabilities", vec![vec!["capability_id"], vec!["code"]]),
            ("capability_agents", vec![vec!["agent_id"]]),
            ("channels", vec![vec!["binding_id"]]),
            ("company", vec![vec!["company_id"]]),
            ("contact", vec![vec!["contact_id"]]),
            ("contract", vec![vec!["contract_id"]]),
            ("deal", vec![vec!["deal_id"]]),
            ("development_projects", vec![vec!["development_project_id"]]),
            ("discovery", vec![vec!["campaign_id", "discovery_id"]]),
            ("eval_results", vec![vec!["case_id", "rep", "run_id"]]),
            ("lessons", vec![vec!["lesson_id"]]),
            ("meetings", vec![vec!["meeting_id"]]),
            ("opportunity", vec![vec!["opportunity_id"]]),
            ("pipeline", vec![vec!["pipeline_id"]]),
            ("procedures", vec![vec!["procedure_id"], vec!["key"]]),
            (
                "process_maps",
                vec![vec!["map_id"], vec!["key", "project_type_id"]],
            ),
            ("processes", vec![vec!["process_id"], vec!["key"]]),
            ("prompt_recipes", vec![vec!["key"]]),
            ("proposal", vec![vec!["proposal_id"]]),
            ("sequence", vec![vec!["sequence_id"]]),
            ("service_endpoint", vec![vec!["service"]]),
            ("tools", vec![vec!["tool", "toolkit"]]),
            ("workflows", vec![vec!["key"], vec!["workflow_id"]]),
        ];
        let mut expected_names: Vec<&str> = expected_gets.iter().map(|(kind, _)| *kind).collect();
        expected_names.sort();
        let mut actual_names: Vec<&str> = get_without_id.iter().map(String::as_str).collect();
        actual_names.sort();
        assert_eq!(actual_names, expected_names);
        for (kind, alternatives) in expected_gets {
            let plan = selector_plan(SelectorMode::Get, &actions[&format!("{kind}.get")]);
            let expected: Vec<Vec<String>> = alternatives
                .iter()
                .map(|alt| alt.iter().map(|name| name.to_string()).collect())
                .collect();
            assert_eq!(plan.alternatives, expected, "{kind}.get alternatives");
        }

        // A kind whose get declares `id` still gets the plain id plan.
        for kind in ["programmes", "documents", "cards", "registers"] {
            let plan = selector_plan(SelectorMode::Get, &actions[&format!("{kind}.get")]);
            assert_eq!(plan.alternatives, vec![vec!["id".to_owned()]], "{kind}.get");
        }
    }

    fn sample_row(kind: &str, fields: &[String]) -> Value {
        let mut row = Map::new();
        // `coding_jobs.list` passes the upstream service's document through unchanged (the
        // output schema is an open object); its row carries the job id.
        let default_id = ["id".to_owned()];
        let fields: &[String] = if fields.is_empty() && kind == "coding_jobs" {
            &default_id
        } else {
            fields
        };
        for field in fields {
            let value = match field.as_str() {
                "id" => "row-id".to_owned(),
                "key" => "row-key".to_owned(),
                "action" => "cards.get".to_owned(),
                "service" => "llm_medium".to_owned(),
                "toolkit" => "tk".to_owned(),
                "tool" => "tool".to_owned(),
                "workflow_id" => "wf-id".to_owned(),
                "eval_run_id" => "run-1".to_owned(),
                "case_id" => "case-1".to_owned(),
                "rep" => "2".to_owned(),
                other => format!("{kind}-{other}"),
            };
            row.insert(field.clone(), Value::String(value));
        }
        Value::Object(row)
    }

    #[test]
    fn records_selector_row_identity_and_prefill() {
        let fixture = fixture();
        let actions = fixture["actions"].as_object().expect("actions map");
        let row_fields = fixture["list_row_fields"].as_object().expect("row fields");
        let kinds = kinds(actions);
        assert_eq!(row_fields.len(), 70);

        for kind in &kinds {
            let mut fields: Vec<String> = row_fields[kind]
                .as_array()
                .expect("row field list")
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            if fields.is_empty() && kind == "coding_jobs" {
                fields.push("id".to_owned());
            }
            let row = sample_row(kind, &fields);
            let get_input = &actions[&format!("{kind}.get")];
            let get_plan = selector_plan(SelectorMode::Get, get_input);

            // Row identity: id when the row has it; otherwise the kind's own key.
            let identity = row_identity(kind, &get_plan, &row);
            assert!(!identity.is_empty(), "{kind} row identity is empty");
            if fields.iter().any(|field| field == "id") {
                assert_eq!(identity, "row-id", "{kind} identity is its id");
            }
            match kind.as_str() {
                "approval_policies" => assert_eq!(identity, "cards.get"),
                "prompt_recipes" | "storyboards" => assert_eq!(identity, "row-key"),
                "service_endpoint" => assert_eq!(identity, "llm_medium"),
                "tools" => assert_eq!(identity, "tk/tool"),
                "workflows" => assert_eq!(identity, "wf-id"),
                _ if !fields.iter().any(|field| field == "id") => {
                    panic!("{kind}: unexpected kind without id and without an identity case")
                }
                _ => {}
            }

            // Prefill from the row satisfies the get selector for every kind whose get takes a
            // selector derivable from the row (storyboards.get takes a version id the list row
            // does not carry; it opens by id).
            let values = selector_values_from_row(kind, &get_plan, &row);
            if kind == "storyboards" {
                assert!(
                    !get_plan.satisfied(&values),
                    "storyboards opens by id, not by row"
                );
                continue;
            }
            assert!(
                get_plan.satisfied(&values),
                "{kind}: prefill {values:?} does not satisfy {:?}",
                get_plan.alternatives
            );
            let payload = selector_input(&get_plan, &values)
                .unwrap_or_else(|error| panic!("{kind}: {error}"));
            assert!(
                payload_satisfies_schema(get_input, &payload),
                "{kind}: prefilled {payload} does not satisfy the get schema"
            );
        }

        // The specific prefill rules.
        let campaign_row = sample_row(
            "campaign",
            &row_fields["campaign"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>(),
        );
        let campaign_plan = selector_plan(SelectorMode::Get, &actions["campaign.get"]);
        let campaign = selector_values_from_row("campaign", &campaign_plan, &campaign_row);
        assert_eq!(
            campaign.get("campaign_id").map(String::as_str),
            Some("row-id")
        );

        let discovery_row = sample_row(
            "discovery",
            &row_fields["discovery"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>(),
        );
        let discovery_plan = selector_plan(SelectorMode::Get, &actions["discovery.get"]);
        let discovery = selector_values_from_row("discovery", &discovery_plan, &discovery_row);
        assert_eq!(
            discovery.get("campaign_id").map(String::as_str),
            Some("discovery-campaign_id")
        );
        assert_eq!(
            discovery.get("discovery_id").map(String::as_str),
            Some("row-id")
        );

        let eval_row = sample_row(
            "eval_results",
            &row_fields["eval_results"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>(),
        );
        let eval_plan = selector_plan(SelectorMode::Get, &actions["eval_results.get"]);
        let eval = selector_values_from_row("eval_results", &eval_plan, &eval_row);
        assert_eq!(eval.get("run_id").map(String::as_str), Some("run-1"));
        assert_eq!(eval.get("case_id").map(String::as_str), Some("case-1"));
        assert_eq!(eval.get("rep").map(String::as_str), Some("2"));

        // A oneOf get keeps exactly one branch (never both capability_id and code).
        let caps_row = sample_row(
            "capabilities",
            &row_fields["capabilities"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>(),
        );
        let caps_plan = selector_plan(SelectorMode::Get, &actions["capabilities.get"]);
        let caps = selector_values_from_row("capabilities", &caps_plan, &caps_row);
        assert_eq!(caps.len(), 1, "one oneOf branch: {caps:?}");
        assert!(caps.contains_key("capability_id"), "{caps:?}");

        // "Open by id" targets the kind's own id-like field.
        assert_eq!(
            open_by_id_field("campaign", &campaign_plan).as_deref(),
            Some("campaign_id")
        );
        assert_eq!(
            open_by_id_field("discovery", &discovery_plan).as_deref(),
            Some("discovery_id")
        );
        assert_eq!(
            open_by_id_field(
                "process_maps",
                &selector_plan(SelectorMode::Get, &actions["process_maps.get"])
            )
            .as_deref(),
            Some("map_id")
        );
        assert_eq!(
            open_by_id_field(
                "tools",
                &selector_plan(SelectorMode::Get, &actions["tools.get"])
            )
            .as_deref(),
            Some("tool")
        );
        assert_eq!(
            open_by_id_field(
                "workflows",
                &selector_plan(SelectorMode::Get, &actions["workflows.get"])
            )
            .as_deref(),
            Some("workflow_id")
        );
        assert_eq!(
            open_by_id_field(
                "cards",
                &selector_plan(SelectorMode::Get, &actions["cards.get"])
            )
            .as_deref(),
            Some("id")
        );

        // Wrapped get outputs unwrap to the record object.
        let wrapped = json!({"result": {"id": "r-1", "status": "ok"}, "turns": []});
        assert_eq!(
            unwrap_record("eval_results", wrapped),
            json!({"id": "r-1", "status": "ok"})
        );
        let audit = json!({"audit": {"id": "a-1"}, "findings": []});
        assert_eq!(unwrap_record("eval_audits", audit), json!({"id": "a-1"}));
        let flat = json!({"id": "p-1"});
        assert_eq!(unwrap_record("programmes", flat.clone()), flat);
    }

    #[test]
    fn records_selector_list_payload_keeps_the_page_envelope() {
        let fixture = fixture();
        let actions = fixture["actions"].as_object().expect("actions map");
        // cards.list: top-level board_id + nested page envelope.
        let cards = &actions["cards.list"];
        assert!(page_is_nested(cards));
        let mut values = HashMap::new();
        values.insert("board_id".to_owned(), "board-1".to_owned());
        let payload = list_payload(cards, &values).expect("cards payload");
        assert_eq!(
            payload,
            json!({"page": {"limit": 50}, "board_id": "board-1"})
        );
        assert!(list_payload(cards, &HashMap::new()).is_err());

        // eval_results.list: flattened page + required run_id.
        let results = &actions["eval_results.list"];
        assert!(!page_is_nested(results));
        let mut values = HashMap::new();
        values.insert("run_id".to_owned(), "run-1".to_owned());
        let payload = list_payload(results, &values).expect("eval_results payload");
        assert_eq!(payload, json!({"limit": 50, "run_id": "run-1"}));

        // programmes.list: no selector, page envelope only.
        let programmes = &actions["programmes.list"];
        assert_eq!(
            list_payload(programmes, &HashMap::new()).expect("programmes payload"),
            json!({"limit": 50})
        );
    }
}
