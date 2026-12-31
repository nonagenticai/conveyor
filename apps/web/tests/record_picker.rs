//! Host-side tests for the form plan: which control a person gets for each field of an action,
//! and the list each choice reads — no browser, no server (#4711).
//!
//! The first test fails when a form in the "start a project" journey asks a person to type an
//! id, a short code or JSON.

use conveyor_web::record_picker::{Control, Group, PlannedField, ReadFrom, SOURCES, form_plan};
use conveyor_web::schema::{FieldKind, required_keys};
use serde_json::{Value, json};

/// The actions the project list offers a person, and the fields the page already fills.
const JOURNEY: [(&str, &[&str]); 5] = [
    ("projects.create", &[]),
    ("projects.update", &["id"]),
    ("projects.activate", &["id"]),
    ("projects.pause", &["id"]),
    ("projects.archive", &["id"]),
];

/// Text fields that hold a machine value although their name has no `_id` or `_code` ending.
const MACHINE_NAMES: [&str; 4] = ["id", "key", "status", "programme_stage"];

fn fixture() -> Value {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/action_inputs.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    serde_json::from_str(&text).expect("the action schema fixture is JSON")
}

fn input<'a>(fixture: &'a Value, action: &str) -> &'a Value {
    fixture["actions"]
        .get(action)
        .unwrap_or_else(|| panic!("{action} is not a compiled action"))
}

fn plan(fixture: &Value, action: &str, bound: &[&str]) -> Vec<PlannedField> {
    let bound: Vec<String> = bound.iter().map(|name| (*name).to_owned()).collect();
    form_plan(action, input(fixture, action), &bound)
}

/// Whether a person would have to know a machine value to fill this field.
fn asks_for_a_machine_value(field: &PlannedField) -> bool {
    let property = field.property.as_str();
    match &field.control {
        Control::Schema(FieldKind::Json) => true,
        Control::Schema(FieldKind::Text) => {
            MACHINE_NAMES.contains(&property)
                || ["_id", "_ids", "_code"]
                    .iter()
                    .any(|ending| property.ends_with(ending))
        }
        _ => false,
    }
}

/// @verify=NAMEPICK.1
#[test]
fn no_project_start_form_asks_a_person_for_an_id() {
    let fixture = fixture();
    for (action, bound) in JOURNEY {
        let fields = plan(&fixture, action, bound);
        let asked: Vec<&str> = fields
            .iter()
            .filter(|field| field.group == Group::Main && asks_for_a_machine_value(field))
            .map(|field| field.property.as_str())
            .collect();
        assert!(asked.is_empty(), "{action} asks a person for {asked:?}");
        for field in &fields {
            assert!(
                !field.label.contains('_'),
                "{action} shows the machine name {:?} as a label",
                field.label
            );
        }
        // A field the form leaves out may never be one the server insists on.
        let schema = input(&fixture, action);
        for needed in required_keys(schema, schema) {
            let shown = fields
                .iter()
                .any(|field| field.property == needed && field.group == Group::Main);
            assert!(
                shown || bound.contains(&needed.as_str()),
                "{action} needs {needed} but the form does not show it"
            );
        }
    }

    // The control: the same check does find the ids an unplanned form still asks for.
    assert!(
        plan(&fixture, "cards.claim", &[])
            .iter()
            .any(asks_for_a_machine_value),
        "the check no longer recognises a raw id field"
    );
}

/// @verify=NAMEPICK.1
#[test]
fn the_new_project_form_offers_each_record_by_name() {
    let fixture = fixture();
    let fields = plan(&fixture, "projects.create", &[]);
    for property in [
        "project_type_code",
        "programme_id",
        "tranche_id",
        "parent_project_id",
        "portfolio_id",
    ] {
        let field = fields
            .iter()
            .find(|field| field.property == property)
            .unwrap_or_else(|| panic!("{property} is missing from the form"));
        assert!(
            matches!(field.control, Control::Record(_)),
            "{property} is not a choice of names"
        );
    }
    assert_eq!(
        fields[0].property, "title",
        "the form starts with the title"
    );
}

/// @verify=NAMEPICK.2
#[test]
fn every_record_source_reads_a_served_list() {
    let fixture = fixture();
    let mut proven = 0;
    for source in SOURCES {
        let ReadFrom::Action { name, input: sent } = source.read else {
            continue;
        };
        let schema = input(&fixture, name);
        let sent: Value = serde_json::from_str(sent).expect("the fixed list input is JSON");
        let sent = sent.as_object().expect("the fixed list input is an object");
        let declared = schema["properties"]
            .as_object()
            .unwrap_or_else(|| panic!("{name} declares no input"));
        for property in sent.keys() {
            assert!(
                declared.contains_key(property),
                "{name} does not accept {property}"
            );
        }
        for needed in required_keys(schema, schema) {
            assert!(
                sent.contains_key(&needed) || source.needs == Some(needed.as_str()),
                "{name} needs {needed}, which the form cannot supply"
            );
        }
        let kind = name
            .strip_suffix(".list")
            .expect("a source is a list action");
        if let Some(row) = fixture["list_row_fields"]
            .get(kind)
            .and_then(Value::as_array)
        {
            for field in [Some(source.value), Some(source.label), source.detail]
                .into_iter()
                .flatten()
            {
                assert!(
                    row.iter().any(|known| known.as_str() == Some(field)),
                    "{name} rows carry no {field}"
                );
            }
            proven += 1;
        }
    }
    assert!(
        proven >= 2,
        "only {proven} sources were checked against rows"
    );
}

/// @verify=NAMEPICK.2
#[test]
fn a_choice_that_needs_another_field_is_offered_only_beside_it() {
    let schema = json!({
        "type": "object",
        "properties": { "tranche_id": { "type": "string", "format": "uuid" } }
    });
    let alone = form_plan("e2e.action", &schema, &[]);
    assert_eq!(alone[0].control, Control::Schema(FieldKind::Text));
    let beside = form_plan("e2e.action", &schema, &["programme_id".to_owned()]);
    assert!(matches!(beside[0].control, Control::Record(_)));
}
