//! Host-side tests for the action-sheet schema normaliser, the Records inspector selector
//! derivation and the manifest action index — no browser, no server.
//!
//! The action schema fixture (`tests/fixtures/action_inputs.json`) carries every compiled
//! action's `actions.describe` input schema (schemars 1.2.3) and the list output row fields of
//! the 70 record kinds. `crates/actions/tests/web_schema_fixture.rs` keeps it equal to the
//! compiled registry.

use std::collections::HashMap;

use conveyor_web::action_index::{action_index, has_action};
use conveyor_web::record_schema::{
    SelectorField, SelectorMode, SelectorPlan, get_payload, list_payload, needs_selector_message,
    open_by_id_field, page_is_nested, row_identity, selector_input, selector_plan,
    selector_values_from_row, unwrap_record,
};
use conveyor_web::schema::{
    ActionSpec, FieldKind, branch_accepts, enum_options, field_kind, form_payload, is_null_only,
    merge_all_of, normalized_field, property_map, required_alternatives, required_keys,
};
use serde_json::{Map, Value, json};

/// The fixture: the input schema of every compiled action, captured from the served OpenAPI
/// (`conveyor --print-openapi`), plus the list output row fields of the 70 record kinds.
fn fixture() -> Value {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/action_inputs.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&text).expect("the action schema fixture is JSON")
}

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

// ── schema normaliser (WEBSCHEMA.1, WEBSCHEMA.2) ────────────────────────────────────────────

/// @verify=WEBSCHEMA.1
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

/// @verify=WEBSCHEMA.2
#[test]
fn web_schema_no_scalar_field_falls_back_to_json() {
    let fixture = fixture();
    let actions = fixture["actions"].as_object().expect("actions map");
    assert_eq!(actions.len(), 1551);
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

// ── Records inspector selector derivation (WEBREC.1, WEBREC.2) ──────────────────────────────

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

/// Whether a selector payload satisfies the schema's own required/branch rules with no
/// undeclared member.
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
            .any(|branch| branch_accepts(root, branch, object));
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

/// @verify=WEBREC.1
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
            .any(|alternative| alternative.len() == 1 && alternative[0] == "id");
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

fn row_field_list(fixture: &Value, kind: &str) -> Vec<String> {
    let mut fields: Vec<String> = fixture["list_row_fields"][kind]
        .as_array()
        .expect("row field list")
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    // `coding_jobs.list` passes the upstream service's document through unchanged (an open
    // object schema); its row carries the job id.
    if fields.is_empty() && kind == "coding_jobs" {
        fields.push("id".to_owned());
    }
    fields
}

/// @verify=WEBREC.2
#[test]
fn records_selector_row_identity_and_prefill() {
    let fixture = fixture();
    let actions = fixture["actions"].as_object().expect("actions map");
    let row_fields = fixture["list_row_fields"].as_object().expect("row fields");
    let kinds = kinds(actions);
    assert_eq!(row_fields.len(), 70);

    for kind in &kinds {
        let fields = row_field_list(&fixture, kind);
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
        let payload =
            selector_input(&get_plan, &values).unwrap_or_else(|error| panic!("{kind}: {error}"));
        assert!(
            payload_satisfies_schema(get_input, &payload),
            "{kind}: prefilled {payload} does not satisfy the get schema"
        );
    }

    // The specific prefill rules.
    let campaign_row = sample_row("campaign", &row_field_list(&fixture, "campaign"));
    let campaign_plan = selector_plan(SelectorMode::Get, &actions["campaign.get"]);
    let campaign = selector_values_from_row("campaign", &campaign_plan, &campaign_row);
    assert_eq!(
        campaign.get("campaign_id").map(String::as_str),
        Some("row-id")
    );

    let discovery_row = sample_row("discovery", &row_field_list(&fixture, "discovery"));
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

    let eval_row = sample_row("eval_results", &row_field_list(&fixture, "eval_results"));
    let eval_plan = selector_plan(SelectorMode::Get, &actions["eval_results.get"]);
    let eval = selector_values_from_row("eval_results", &eval_plan, &eval_row);
    assert_eq!(eval.get("run_id").map(String::as_str), Some("run-1"));
    assert_eq!(eval.get("case_id").map(String::as_str), Some("case-1"));
    assert_eq!(eval.get("rep").map(String::as_str), Some("2"));

    // A oneOf get keeps exactly one branch (never both capability_id and code).
    let caps_row = sample_row("capabilities", &row_field_list(&fixture, "capabilities"));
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

    // get_payload builds exactly the declared selector.
    let mut get_values = HashMap::new();
    get_values.insert("campaign_id".to_owned(), "c-1".to_owned());
    let get = get_payload(&actions["campaign.get"], &get_values).expect("campaign get payload");
    assert_eq!(get, json!({"campaign_id": "c-1"}));
    assert!(get_payload(&actions["campaign.get"], &HashMap::new()).is_err());
}

// ── manifest action index (WEBSTATE.1) ──────────────────────────────────────────────────────

/// @verify=WEBSTATE.1
#[test]
fn web_state_action_index_matches_manifest_names() {
    let fixture = fixture();
    let names: Vec<String> = fixture["actions"]
        .as_object()
        .expect("actions map")
        .keys()
        .cloned()
        .collect();
    let index = action_index(names.clone());
    assert_eq!(index.len(), names.len());
    assert_eq!(index.len(), 1551);
    for name in &names {
        assert!(has_action(&index, name), "{name} is in the index");
    }
    assert!(!has_action(&index, "not.an_action"));
    // The selector message names the alternatives for the inspector.
    let plan = selector_plan(SelectorMode::Get, &fixture["actions"]["capabilities.get"]);
    assert_eq!(
        needs_selector_message(&plan),
        "needs one of: capability_id | code"
    );
}
