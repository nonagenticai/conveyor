//! #2064 P5 — the pure phase→workflow-definition compiler.
//!
//! The builder is proved without a database or a registry server: the sixteen committed
//! blueprints are loaded against the live registry's names, compiled, and every document is
//! checked by the workflow crate's own publish validator. The negative cases pin the refusal
//! *by name* — a missing phase input is never silently `{}` and an unknown key is never ignored.

use std::collections::{BTreeMap, BTreeSet};

use conveyor_domain::process::ActionFacts;
use conveyor_produce::define::{self, DefineError};
use conveyor_produce::manifest::{self, Blueprint, Family, Phase};
use conveyor_workflow::definition::{NodeKindTag, PublishFacts, validate_publish};
use serde_json::{Value, json};

/// The phases that require a caller input, matching `define::build`'s rule: an empty-param phase
/// takes the default template, and a phase whose committed params read its own caller input
/// (`run.inputs.phases.<id>`) names the fields the caller supplies. A phase whose params are
/// self-contained (run/step references only) refuses a caller input.
fn one_input_per_phase(blueprint: &Blueprint) -> BTreeMap<String, Value> {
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
        procedure_key: None,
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
    let procedures: Vec<String> = loaded
        .blueprints
        .iter()
        .flat_map(|blueprint| blueprint.phases.iter())
        .filter_map(|phase| phase.procedure_key.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let publish_facts = PublishFacts {
        actions: &facts,
        procedures: &procedures,
        gates: &[],
    };

    for blueprint in &loaded.blueprints {
        let inputs = one_input_per_phase(blueprint);
        let definition = define::build(blueprint, &inputs)
            .unwrap_or_else(|error| panic!("{}: {error}", blueprint.key));

        // One node per phase, in blueprint order: a bound phase is a procedure node and an
        // unbound phase stays an action node.
        assert_eq!(
            definition.nodes.len(),
            blueprint.phases.len(),
            "{}",
            blueprint.key
        );
        for (node, phase) in definition.nodes.iter().zip(&blueprint.phases) {
            assert_eq!(node.id, phase.id);
            // An empty-params phase carries the caller's whole input; a phase with committed
            // fields carries its own document (which may itself read the caller's input).
            let expected = if phase
                .params
                .as_object()
                .is_some_and(|params| !params.is_empty())
            {
                phase.params.clone()
            } else {
                json!(format!("{{{{ run.inputs.phases.{} }}}}", phase.id))
            };
            match &phase.procedure_key {
                Some(key) => {
                    assert_eq!(node.kind, NodeKindTag::Procedure, "{}", phase.id);
                    assert_eq!(node.procedure_key.as_deref(), Some(key.as_str()));
                    assert_eq!(node.inputs.as_ref(), Some(&expected), "{}", phase.id);
                    assert!(node.action.is_none(), "{}", phase.id);
                    assert!(node.input_template.is_none(), "{}", phase.id);
                }
                None => {
                    assert_eq!(node.kind, NodeKindTag::Action, "{}", phase.id);
                    assert_eq!(node.action.as_deref(), Some(phase.action.as_str()));
                    assert_eq!(
                        node.input_template.as_ref(),
                        Some(&expected),
                        "{}",
                        phase.id
                    );
                    assert!(node.procedure_key.is_none(), "{}", phase.id);
                    assert!(node.inputs.is_none(), "{}", phase.id);
                }
            }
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
    // The outline phase binds the published authoring procedure.
    assert_eq!(definition.nodes[0].kind, NodeKindTag::Procedure);
    assert_eq!(
        definition.nodes[0].procedure_key.as_deref(),
        Some("merqi.produce.authoring")
    );
    assert_eq!(
        definition.nodes[0].inputs,
        Some(json!("{{ run.inputs.phases.outline }}"))
    );
    assert!(definition.nodes[0].action.is_none());
    // An unbound phase stays an action node.
    assert_eq!(definition.nodes[1].kind, NodeKindTag::Action);
    assert_eq!(
        definition.nodes[1].action.as_deref(),
        Some("media.compile_video")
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
        procedure_key: None,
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
fn a_templated_phase_requires_and_carries_the_caller_input() {
    // #2109 P5.1: a capture phase names its fields as references to the caller's phase input,
    // so the values travel per run and the committed document is the node's template.
    let capture = Phase {
        id: "site_capture".to_owned(),
        action: "media.record_browser".to_owned(),
        params: json!({
            "url": "{{ run.inputs.phases.site_capture.url }}",
            "session": "{{ run.inputs.phases.site_capture.session }}",
        }),
        procedure_key: None,
    };
    let capture_blueprint = blueprint("generic", vec![capture]);

    let error = define::build(&capture_blueprint, &BTreeMap::new())
        .expect_err("a templated phase still needs the caller's input");
    assert_eq!(
        error,
        DefineError::PhaseInputMissing {
            blueprint: "generic".to_owned(),
            phase: "site_capture".to_owned(),
        }
    );

    let mut inputs = BTreeMap::new();
    inputs.insert(
        "site_capture".to_owned(),
        json!({"url": "https://example.test/"}),
    );
    let definition =
        define::build(&capture_blueprint, &inputs).expect("the templated phase compiles");
    assert_eq!(
        definition.nodes[0].input_template,
        Some(json!({
            "url": "{{ run.inputs.phases.site_capture.url }}",
            "session": "{{ run.inputs.phases.site_capture.session }}",
        }))
    );
}

#[test]
// @verify=BP7.1 conveyor#2606: a phase binding a published procedure compiles to a procedure step.
fn a_bound_phase_compiles_to_a_procedure_step() {
    let bound = Phase {
        id: "brief".to_owned(),
        action: "produce.brief".to_owned(),
        params: json!({}),
        procedure_key: Some("merqi.produce.authoring".to_owned()),
    };
    let unbound = Phase {
        id: "render".to_owned(),
        action: "media.compile_video".to_owned(),
        params: json!({}),
        procedure_key: None,
    };
    let mixed = blueprint("mixed", vec![bound, unbound]);
    let inputs = one_input_per_phase(&mixed);
    let definition = define::build(&mixed, &inputs).expect("the mixed blueprint compiles");

    let brief = &definition.nodes[0];
    assert_eq!(brief.id, "brief");
    assert_eq!(brief.kind, NodeKindTag::Procedure);
    assert_eq!(
        brief.procedure_key.as_deref(),
        Some("merqi.produce.authoring")
    );
    assert_eq!(brief.inputs, Some(json!("{{ run.inputs.phases.brief }}")));
    assert!(brief.action.is_none());
    assert!(brief.input_template.is_none());

    let render = &definition.nodes[1];
    assert_eq!(render.id, "render");
    assert_eq!(render.kind, NodeKindTag::Action);
    assert_eq!(render.action.as_deref(), Some("media.compile_video"));
    assert_eq!(
        render.input_template,
        Some(json!("{{ run.inputs.phases.render }}"))
    );
    assert!(render.procedure_key.is_none());
    assert!(render.inputs.is_none());

    assert_eq!(definition.edges.len(), 1);
    assert_eq!(definition.edges[0].from, "brief");
    assert_eq!(definition.edges[0].to, "render");
}

#[test]
fn an_empty_blueprint_is_refused() {
    let empty = blueprint("empty", Vec::new());
    let error = define::build(&empty, &BTreeMap::new()).expect_err("no phases is not a run");
    assert!(matches!(error, DefineError::NoPhases { .. }));
}
