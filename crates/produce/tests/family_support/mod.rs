//! Shared fixture for the video-family proofs (conveyor#2118, M5A).
//!
//! The per-type test files share one blueprint-loading, input-filling, compile and
//! publish-validation path, reused verbatim from `tests/define.rs` (#2064 P5): a caller input is
//! supplied only for a phase whose committed params are empty or read `run.inputs.phases.<id>`,
//! the registry facts come from the live action set, and every definition is checked by the
//! workflow crate's own publish validator.

#![allow(dead_code)] // each sibling test binary imports only the helpers it needs

use std::collections::BTreeMap;

use conveyor_domain::process::ActionFacts;
use conveyor_produce::define;
use conveyor_produce::manifest::{self, Blueprint, Phase};
use conveyor_workflow::definition::{Definition, PublishFacts, validate_publish};
use serde_json::{Value, json};

/// `showcase` has no blueprint of its own — it refactors onto `demo_video` (M1
/// `procedure-inventory.md` PR-P14), the alias `tests/procedure_rows.rs` applies.
fn blueprint_key(project_type: &str) -> &str {
    if project_type == "showcase" {
        "demo_video"
    } else {
        project_type
    }
}

/// The committed blueprint for a content project type, loaded against the live registry.
///
/// Panics naming the project type when no committed blueprint carries its key, or when any
/// committed phase names an action the registry does not serve (`unresolved` is non-empty).
pub fn load_blueprint(project_type: &str) -> Blueprint {
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names)
        .expect("the committed blueprints load against the live registry");
    assert!(
        loaded.unresolved.is_empty(),
        "the loaded manifest's unresolved list must be empty, but declares: {}",
        loaded
            .unresolved
            .iter()
            .map(|phase| format!("{}:{}", phase.blueprint, phase.phase))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let key = blueprint_key(project_type);
    loaded
        .blueprints
        .into_iter()
        .find(|blueprint| blueprint.key == key)
        .unwrap_or_else(|| panic!("{project_type}: no committed blueprint `{key}`"))
}

/// The caller inputs a blueprint requires, mirroring `define::build`'s rule: an empty-params
/// phase takes the caller's whole input, and a phase whose committed params read its own caller
/// input names fields the caller supplies. A phase whose params are self-contained (literal or
/// run/step references only) refuses a caller input, so it gets no entry here.
pub fn inputs_for(blueprint: &Blueprint) -> BTreeMap<String, Value> {
    blueprint
        .phases
        .iter()
        .filter(|phase| needs_caller_input(phase))
        .map(|phase| (phase.id.clone(), json!({})))
        .collect()
}

/// Whether a phase takes a caller input (the mirror of the crate's own predicate).
fn needs_caller_input(phase: &Phase) -> bool {
    let own = format!("run.inputs.phases.{}", phase.id);
    fn has_own(value: &Value, own: &str) -> bool {
        match value {
            Value::String(text) => text.contains(own),
            Value::Array(items) => items.iter().any(|item| has_own(item, own)),
            Value::Object(map) => map.values().any(|item| has_own(item, own)),
            _ => false,
        }
    }
    match &phase.params {
        Value::Object(map) => map.is_empty() || has_own(&phase.params, &own),
        _ => false,
    }
}

/// The registry facts `validate_publish` needs, from the live action set.
pub fn registry_facts() -> Vec<ActionFacts> {
    conveyor_actions::registry()
        .iter()
        .map(|spec| ActionFacts {
            name: spec.name.to_string(),
            idempotent: spec.idempotent,
        })
        .collect()
}

/// The committed params of blueprint phase `id`.
pub fn phase_params(blueprint: &Blueprint, id: &str) -> Value {
    blueprint
        .phases
        .iter()
        .find(|phase| phase.id == id)
        .unwrap_or_else(|| panic!("blueprint `{}` has no phase `{id}`", blueprint.key))
        .params
        .clone()
}

/// The node input template a phase compiles to: the caller's whole input when the committed
/// params are empty, otherwise the committed param document itself.
pub fn phase_input_template(blueprint: &Blueprint, id: &str) -> Value {
    let params = phase_params(blueprint, id);
    if params.as_object().is_some_and(|params| params.is_empty()) {
        json!(format!("{{{{ run.inputs.phases.{id} }}}}"))
    } else {
        params
    }
}

/// Load and compile a content project type from caller inputs into its workflow definition.
pub fn compile(project_type: &str, inputs: &BTreeMap<String, Value>) -> Definition {
    let blueprint = load_blueprint(project_type);
    define::build(&blueprint, inputs).unwrap_or_else(|error| panic!("{project_type}: {error}"))
}

/// The published procedure keys the seed commits (the SOPs a procedure-bound phase names).
pub fn seed_procedures() -> Vec<String> {
    let path = format!(
        "{}/../../seed/content-produce-procedures.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    let document: Value =
        serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {path}: {error}"));
    document["procedures"]
        .as_array()
        .expect("the procedures array")
        .iter()
        .filter_map(|row| row["key"].as_str().map(str::to_owned))
        .collect()
}

/// Assert the workflow crate's publish validator accepts `definition` against the live registry
/// and the published procedure keys the seed installs.
pub fn assert_publishable(definition: &Definition) {
    let facts = registry_facts();
    let procedures = seed_procedures();
    let publish_facts = PublishFacts {
        actions: &facts,
        procedures: &procedures,
        gates: &[],
    };
    validate_publish(definition, &publish_facts)
        .unwrap_or_else(|error| panic!("the definition must be publishable: {error}"));
}
