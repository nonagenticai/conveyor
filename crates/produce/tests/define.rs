//! #2064 P5 — the pure phase→workflow-definition compiler.
//!
//! The builder is proved without a database or a registry server: the sixteen committed
//! blueprints are loaded against the live registry's names, compiled, and every document is
//! checked by the workflow crate's own publish validator. The negative cases pin the refusal
//! *by name* — a missing phase input is never silently `{}` and an unknown key is never ignored.

use std::collections::BTreeMap;

use conveyor_domain::process::ActionFacts;
use conveyor_produce::define::{self, DefineError};
use conveyor_produce::manifest::{self, Blueprint, Family, Phase};
use conveyor_workflow::definition::{NodeKindTag, PublishFacts, validate_publish};
use serde_json::{Value, json};

/// Every phase's input, empty — enough for a blueprint whose committed params say nothing.
fn one_input_per_phase(blueprint: &Blueprint) -> BTreeMap<String, Value> {
    blueprint
        .phases
        .iter()
        // A params-bearing phase (conveyor#2107's `store`) carries its own template and refuses
        // a caller-supplied input; only the empty-param phases take one.
        .filter(|phase| params_empty(phase))
        .map(|phase| (phase.id.clone(), json!({})))
        .collect()
}

/// Whether a phase leaves its input to the caller.
fn params_empty(phase: &Phase) -> bool {
    match &phase.params {
        Value::Object(map) => map.is_empty(),
        _ => false,
    }
}

/// The registry facts `validate_publish` needs, from the live action set.
fn registry_facts() -> Vec<ActionFacts> {
    conveyor_actions::registry()
        .iter()
        .map(|spec| ActionFacts {
            name: spec.name.to_string(),
            idempotent: spec.idempotent,
        })
        .collect()
}

fn blueprint(key: &str, phases: Vec<Phase>) -> Blueprint {
    Blueprint {
        key: key.to_owned(),
        title: "A synthetic blueprint".to_owned(),
        family: Family::Production,
        phases,
    }
}

fn phase(id: &str, action: &str) -> Phase {
    Phase {
        id: id.to_owned(),
        action: action.to_owned(),
        params: json!({}),
    }
}

#[test]
// @verify=PRB.5.4 conveyor#2064: every committed blueprint compiles to a definition publish accepts.
fn every_committed_blueprint_compiles_and_publishes() {
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    assert_eq!(loaded.blueprints.len(), 16);
    assert!(loaded.unresolved.is_empty(), "unresolved.json is empty");

    let facts = registry_facts();
    let publish_facts = PublishFacts {
        actions: &facts,
        procedures: &[],
        gates: &[],
    };

    for blueprint in &loaded.blueprints {
        let inputs = one_input_per_phase(blueprint);
        let definition = define::build(blueprint, &inputs)
            .unwrap_or_else(|error| panic!("{}: {error}", blueprint.key));

        // One action node per phase, in blueprint order.
        assert_eq!(
            definition.nodes.len(),
            blueprint.phases.len(),
            "{}",
            blueprint.key
        );
        for (node, phase) in definition.nodes.iter().zip(&blueprint.phases) {
            assert_eq!(node.id, phase.id);
            assert_eq!(node.kind, NodeKindTag::Action);
            assert_eq!(node.action.as_deref(), Some(phase.action.as_str()));
            assert_eq!(
                node.input_template,
                Some(if params_empty(phase) {
                    json!(format!("{{{{ run.inputs.phases.{} }}}}", phase.id))
                } else {
                    // A params-bearing phase's declared params ARE its input template.
                    phase.params.clone()
                })
            );
            assert!(node.scenario_keys.is_empty());
        }
        // Serial edges: n-1, each pairing consecutive nodes.
        assert_eq!(
            definition.edges.len(),
            blueprint.phases.len().saturating_sub(1)
        );
        for (edge, pair) in definition.edges.iter().zip(definition.nodes.windows(2)) {
            assert_eq!(edge.from, pair[0].id);
            assert_eq!(edge.to, pair[1].id);
            assert!(edge.when.is_none());
        }

        validate_publish(&definition, &publish_facts)
            .unwrap_or_else(|error| panic!("{}: {error}", blueprint.key));
    }
}

#[test]
fn course_keeps_its_order_and_run_inputs() {
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    let course = loaded
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == "course")
        .expect("course is committed");

    let inputs = one_input_per_phase(course);
    let definition = define::build(course, &inputs).expect("course compiles");

    let ids: Vec<&str> = definition
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(
        ids,
        ["outline", "per_lesson_compilation", "stitch", "thumbnail"]
    );
    assert_eq!(
        definition.nodes[0].action.as_deref(),
        Some("produce.script")
    );

    assert_eq!(
        define::run_inputs(&inputs),
        json!({"phases": {
            "outline": {},
            "per_lesson_compilation": {},
            "stitch": {},
            "thumbnail": {},
        }})
    );
}

#[test]
fn a_missing_phase_input_is_refused_by_name() {
    let course = blueprint(
        "course",
        vec![
            phase("outline", "produce.script"),
            phase("stitch", "media.compile_video"),
        ],
    );
    let error = define::build(&course, &BTreeMap::new()).expect_err("an empty map is refused");
    assert_eq!(
        error,
        DefineError::PhaseInputMissing {
            blueprint: "course".to_owned(),
            phase: "outline".to_owned(),
        }
    );
}

#[test]
fn an_unknown_phase_key_is_refused_by_name() {
    let course = blueprint("course", vec![phase("outline", "produce.script")]);
    let mut inputs = BTreeMap::new();
    inputs.insert("not_a_phase".to_owned(), json!({}));
    let error = define::build(&course, &inputs).expect_err("an unknown key is refused");
    assert_eq!(
        error,
        DefineError::PhaseInputUnknown {
            blueprint: "course".to_owned(),
            phase: "not_a_phase".to_owned(),
        }
    );
}

#[test]
fn an_unsafe_phase_id_is_refused() {
    let unsafe_blueprint = blueprint("x", vec![phase("a.b", "produce.script")]);
    let inputs = one_input_per_phase(&unsafe_blueprint);
    let error = define::build(&unsafe_blueprint, &inputs).expect_err("a dotted id is refused");
    assert!(matches!(error, DefineError::UnsafePhaseId { .. }));
}

#[test]
fn committed_params_become_the_literal_template() {
    let pinned = Phase {
        id: "outline".to_owned(),
        action: "produce.script".to_owned(),
        params: json!({"duration_s": 30}),
    };
    let pinned_blueprint = blueprint("pinned", vec![pinned]);
    let definition = define::build(&pinned_blueprint, &BTreeMap::new())
        .expect("committed params need no caller input");
    assert_eq!(
        definition.nodes[0].input_template,
        Some(json!({"duration_s": 30}))
    );

    let mut inputs = BTreeMap::new();
    inputs.insert("outline".to_owned(), json!({"duration_s": 60}));
    let error = define::build(&pinned_blueprint, &inputs)
        .expect_err("a caller input for a pinned phase is refused, never ignored");
    assert!(matches!(error, DefineError::PhaseInputNotAccepted { .. }));
}

#[test]
fn an_empty_blueprint_is_refused() {
    let empty = blueprint("empty", Vec::new());
    let error = define::build(&empty, &BTreeMap::new()).expect_err("no phases is not a run");
    assert!(matches!(error, DefineError::NoPhases { .. }));
}
