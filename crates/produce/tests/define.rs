//! #2064 P5 — the pure phase→workflow-definition compiler.
//!
//! The builder is proved without a database or a registry server: the sixteen committed
//! blueprints are loaded against the live registry's names, compiled, and every document is
//! checked by the workflow crate's own publish validator. The negative cases pin the refusal
//! *by name* — a missing phase input is never silently `{}` and an unknown key is never ignored.

use std::collections::BTreeMap;

use conveyor_domain::process::ActionFacts;
use conveyor_domain::template::{StepOutcome, TemplateCtx};
use conveyor_produce::define::{self, DefineError};
use conveyor_produce::manifest::{self, Blueprint, Family, Phase};
use conveyor_workflow::definition::{
    NodeKindTag, Predicate, PublishError, PublishFacts, validate_publish,
};
use conveyor_workflow::scheduler::{self, HostResult, Plan, Positions};
use conveyor_workflow::{Definition, Engine, RecordedStep, WORKFLOW_NODE_NS};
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

/// The published procedure keys the seed installs — the SOPs a procedure-bound phase names.
fn seed_procedures() -> Vec<String> {
    let path = format!(
        "{}/../../seed/content-produce-procedures.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    let document: Value =
        serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {path}: {error}"));
    document["procedures"]
        .as_array()
        .expect("procedures")
        .iter()
        .filter_map(|row| row["key"].as_str().map(str::to_owned))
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
        when: None,
        procedure_key: None,
    }
}

/// A `when` guard in the committed JSON shape: the phase runs when the named knob equals
/// `right`. Parsing through `Predicate`'s own serde form pins the wire syntax blueprint authors
/// write.
fn knob_eq(phase: &str, knob: &str, right: Value) -> Predicate {
    let predicate: Predicate = serde_json::from_value(json!({
        "op": "eq",
        "left": format!("{{{{ run.inputs.phases.{phase}.{knob} }}}}"),
        "right": right,
    }))
    .expect("the guard JSON parses as a Predicate");
    predicate
}

#[test]
// @verify=PRB.5.4 conveyor#2064: every committed blueprint compiles to a definition publish accepts.
fn every_committed_blueprint_compiles_and_publishes() {
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    assert_eq!(loaded.blueprints.len(), 16);
    assert!(loaded.unresolved.is_empty(), "unresolved.json is empty");

    let facts = registry_facts();
    let procedures = seed_procedures();
    let publish_facts = PublishFacts {
        actions: &facts,
        procedures: &procedures,
        gates: &[],
    };

    for blueprint in &loaded.blueprints {
        // The caller supplies `{}` for every phase whose input is caller-supplied; a phase whose
        // compile-time `when` guard is false under those inputs is omitted, so the selected
        // definition is an ordered subsequence of the blueprint's phases.
        let inputs = one_input_per_phase(blueprint);
        let definition = define::build(blueprint, &inputs)
            .unwrap_or_else(|error| panic!("{}: {error}", blueprint.key));
        assert!(!definition.nodes.is_empty(), "{}", blueprint.key);
        let mut remaining = blueprint.phases.iter();
        for node in &definition.nodes {
            let phase = remaining
                .by_ref()
                .find(|phase| phase.id == node.id)
                .unwrap_or_else(|| {
                    panic!(
                        "{}: node {} is out of blueprint order",
                        blueprint.key, node.id
                    )
                });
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
                    assert!(
                        procedures.contains(key),
                        "{}: committed phase {} binds unpublished procedure {key}",
                        blueprint.key,
                        phase.id
                    );
                    assert_eq!(node.kind, NodeKindTag::Procedure, "{}", phase.id);
                    assert_eq!(node.procedure_key.as_deref(), Some(key.as_str()));
                    assert!(node.action.is_none(), "{}", phase.id);
                    assert_eq!(node.inputs, Some(expected), "{}", phase.id);
                    assert!(node.input_template.is_none(), "{}", phase.id);
                }
                None => {
                    assert_eq!(node.kind, NodeKindTag::Action, "{}", phase.id);
                    assert_eq!(node.action.as_deref(), Some(phase.action.as_str()));
                    assert_eq!(node.input_template, Some(expected), "{}", phase.id);
                    assert!(node.procedure_key.is_none(), "{}", phase.id);
                    assert!(node.inputs.is_none(), "{}", phase.id);
                }
            }
            assert!(node.scenario_keys.is_empty());
        }
        // Serial edges: n-1, each pairing consecutive selected nodes.
        assert_eq!(
            definition.edges.len(),
            definition.nodes.len().saturating_sub(1)
        );
        for (edge, pair) in definition.edges.iter().zip(definition.nodes.windows(2)) {
            assert_eq!(edge.from, pair[0].id);
            assert_eq!(edge.to, pair[1].id);
            assert!(edge.when.is_none());
        }

        validate_publish(&definition, &publish_facts)
            .unwrap_or_else(|error| panic!("{}: {error}", blueprint.key));

        // `build_all` keeps every phase regardless of its `when` guard, so publish validation
        // still checks every committed declaration (action, retry policy, template vocabulary).
        let all = define::build_all(blueprint)
            .unwrap_or_else(|error| panic!("{} (all phases): {error}", blueprint.key));
        assert_eq!(all.nodes.len(), blueprint.phases.len(), "{}", blueprint.key);
        for (node, phase) in all.nodes.iter().zip(&blueprint.phases) {
            assert_eq!(node.id, phase.id);
            match &phase.procedure_key {
                Some(key) => {
                    assert_eq!(node.kind, NodeKindTag::Procedure);
                    assert_eq!(node.procedure_key.as_deref(), Some(key.as_str()));
                }
                None => {
                    assert_eq!(node.kind, NodeKindTag::Action);
                    assert_eq!(node.action.as_deref(), Some(phase.action.as_str()));
                }
            }
        }
        validate_publish(&all, &publish_facts)
            .unwrap_or_else(|error| panic!("{} (all phases): {error}", blueprint.key));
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
        [
            "outline",
            "per_lesson_compilation",
            "stitch",
            "growth_bundle",
            "thumbnail"
        ]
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
            "growth_bundle": {},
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
        when: None,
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
        when: None,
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
fn a_bound_phase_compiles_to_a_procedure_step() {
    let bound = Phase {
        id: "brief".to_owned(),
        action: "produce.brief".to_owned(),
        params: json!({}),
        when: None,
        procedure_key: Some("merqi.produce.authoring".to_owned()),
    };
    let unbound = Phase {
        id: "render".to_owned(),
        action: "media.compile_video".to_owned(),
        params: json!({}),
        when: None,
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

    // The bound procedure key is accepted by publish validation once it is published.
    let facts = registry_facts();
    let procedures = vec!["merqi.produce.authoring".to_owned()];
    let publish_facts = PublishFacts {
        actions: &facts,
        procedures: &procedures,
        gates: &[],
    };
    validate_publish(&definition, &publish_facts).expect("the bound procedure is published");
}

#[test]
fn an_empty_blueprint_is_refused() {
    let empty = blueprint("empty", Vec::new());
    let error = define::build(&empty, &BTreeMap::new()).expect_err("no phases is not a run");
    assert!(matches!(error, DefineError::NoPhases { .. }));
}

#[test]
fn a_when_false_phase_is_omitted_and_its_input_is_ignored() {
    let pinned = Phase {
        id: "pinned".to_owned(),
        action: "media.compile_video".to_owned(),
        params: json!({"duration_s": 30}),
        when: Some(knob_eq("scope", "include_llm", json!(true))),
        procedure_key: None,
    };
    let guarded = blueprint(
        "guarded",
        vec![
            phase("scope", "produce.script"),
            pinned,
            phase("ends", "media.thumbnail"),
        ],
    );
    let mut inputs = BTreeMap::new();
    inputs.insert("scope".to_owned(), json!({"include_llm": false}));
    // `pinned` has literal committed params: if it were selected this key would be refused.
    inputs.insert("pinned".to_owned(), json!({"duration_s": 60}));
    inputs.insert("ends".to_owned(), json!({}));

    let definition = define::build(&guarded, &inputs).expect("the false guard omits the phase");
    let ids: Vec<&str> = definition
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(ids, ["scope", "ends"]);
    assert!(definition.node("pinned").is_none());
    // Edges stay consecutive over the kept phases.
    assert_eq!(definition.edges.len(), 1);
    assert_eq!(definition.edges[0].from, "scope");
    assert_eq!(definition.edges[0].to, "ends");
    assert!(definition.edges[0].when.is_none());

    // With the guard true the phase is selected and its literal params still refuse a caller key.
    let mut kept = inputs.clone();
    kept.insert("scope".to_owned(), json!({"include_llm": true}));
    let error = define::build(&guarded, &kept)
        .expect_err("a selected literal phase still refuses a caller input");
    assert_eq!(
        error,
        DefineError::PhaseInputNotAccepted {
            blueprint: "guarded".to_owned(),
            phase: "pinned".to_owned(),
        }
    );
}

#[test]
fn a_when_true_phase_is_kept_and_edges_stay_consecutive() {
    let guarded = blueprint(
        "guarded",
        vec![
            phase("scope", "produce.script"),
            Phase {
                id: "optional".to_owned(),
                action: "media.compile_video".to_owned(),
                params: json!({}),
                when: Some(knob_eq("scope", "include_llm", json!(true))),
                procedure_key: None,
            },
            phase("ends", "media.thumbnail"),
        ],
    );
    let mut inputs = BTreeMap::new();
    inputs.insert("scope".to_owned(), json!({"include_llm": true}));
    inputs.insert("optional".to_owned(), json!({}));
    inputs.insert("ends".to_owned(), json!({}));

    let definition = define::build(&guarded, &inputs).expect("the true guard keeps the phase");
    let ids: Vec<&str> = definition
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(ids, ["scope", "optional", "ends"]);
    assert_eq!(definition.edges.len(), 2);
    assert_eq!(
        (
            definition.edges[0].from.as_str(),
            definition.edges[0].to.as_str()
        ),
        ("scope", "optional")
    );
    assert_eq!(
        (
            definition.edges[1].from.as_str(),
            definition.edges[1].to.as_str()
        ),
        ("optional", "ends")
    );
    let optional = definition
        .node("optional")
        .expect("the guarded phase is kept");
    assert_eq!(
        optional.input_template,
        Some(json!("{{ run.inputs.phases.optional }}"))
    );
}

#[test]
fn an_invalid_when_predicate_is_refused_with_a_typed_error() {
    let invalid: Predicate =
        serde_json::from_value(json!({"op": "and", "of": []})).expect("the and shape parses");
    let bad = blueprint(
        "bad",
        vec![Phase {
            id: "outline".to_owned(),
            action: "produce.script".to_owned(),
            params: json!({}),
            when: Some(invalid),
            procedure_key: None,
        }],
    );
    let mut inputs = BTreeMap::new();
    inputs.insert("outline".to_owned(), json!({}));
    let error = define::build(&bad, &inputs).expect_err("an empty `and` is not a predicate");
    match error {
        DefineError::WhenInvalid {
            blueprint,
            phase,
            source,
        } => {
            assert_eq!(blueprint, "bad");
            assert_eq!(phase, "outline");
            assert!(
                matches!(source.as_ref(), PublishError::EmptyPredicate { .. }),
                "{source:?}"
            );
        }
        other => panic!("expected WhenInvalid, got {other:?}"),
    }
}

#[test]
fn a_when_guard_that_cannot_be_evaluated_is_refused() {
    let when: Predicate = serde_json::from_value(json!({
        "op": "in",
        "left": "x",
        "right": 7,
    }))
    .expect("the in shape parses");
    let bad = blueprint(
        "bad",
        vec![Phase {
            id: "outline".to_owned(),
            action: "produce.script".to_owned(),
            params: json!({}),
            when: Some(when),
            procedure_key: None,
        }],
    );
    let mut inputs = BTreeMap::new();
    inputs.insert("outline".to_owned(), json!({}));
    let error = define::build(&bad, &inputs).expect_err("`in` needs an array on the right");
    match error {
        DefineError::WhenUnevaluable {
            blueprint,
            phase,
            source,
        } => {
            assert_eq!(blueprint, "bad");
            assert_eq!(phase, "outline");
            assert!(
                matches!(
                    source.as_ref(),
                    conveyor_workflow::NodeError::Predicate { .. }
                ),
                "{source:?}"
            );
        }
        other => panic!("expected WhenUnevaluable, got {other:?}"),
    }
}

#[test]
fn zero_selected_phases_is_refused() {
    let empty_selection = blueprint(
        "empty-selection",
        vec![Phase {
            id: "outline".to_owned(),
            action: "produce.script".to_owned(),
            params: json!({}),
            when: Some(knob_eq("outline", "include_llm", json!(true))),
            procedure_key: None,
        }],
    );
    let mut inputs = BTreeMap::new();
    inputs.insert("outline".to_owned(), json!({"include_llm": false}));
    let error = define::build(&empty_selection, &inputs).expect_err("no phase would run");
    assert_eq!(
        error,
        DefineError::NoSelectedPhases {
            blueprint: "empty-selection".to_owned(),
        }
    );
}

#[test]
fn build_all_keeps_guarded_phases_for_publish_validation() {
    let guarded = blueprint(
        "all-phases",
        vec![
            phase("outline", "produce.script"),
            Phase {
                id: "optional".to_owned(),
                action: "media.compile_video".to_owned(),
                params: json!({}),
                when: Some(knob_eq("outline", "include_llm", json!(true))),
                procedure_key: None,
            },
        ],
    );
    let all = define::build_all(&guarded).expect("all phases compile without caller inputs");
    let ids: Vec<&str> = all.nodes.iter().map(|node| node.id.as_str()).collect();
    assert_eq!(ids, ["outline", "optional"]);
    assert_eq!(all.edges.len(), 1);
    let facts = registry_facts();
    validate_publish(
        &all,
        &PublishFacts {
            actions: &facts,
            procedures: &[],
            gates: &[],
        },
    )
    .expect("the all-phases definition is publishable");
}

/// Drive a compiled definition through the real scheduler, returning each executed
/// `(position, node_id, resolved input)`. Templates resolve against the runner's context:
/// `steps.<n>` from the rows so far and `nodes.<id>.output` from the engine's completed outputs.
fn drive_definition(definition: &Definition, run: &Value) -> Vec<(u32, String, Value)> {
    let mut engine = Engine::resume(definition, &[]).expect("the definition resumes");
    let mut rows: Vec<RecordedStep> = Vec::new();
    let mut calls = Vec::new();
    loop {
        let ctx = TemplateCtx {
            run: run.clone(),
            steps: rows
                .iter()
                .map(|row| StepOutcome {
                    output: row.output.clone(),
                })
                .collect::<Vec<StepOutcome>>(),
            card: json!({}),
            board: json!({}),
            process: json!({}),
            loops: json!({}),
            nodes: json!({}),
            position: rows.len() + 1,
        };
        let positions = Positions::new(&rows);
        match scheduler::plan(definition, &mut engine, WORKFLOW_NODE_NS, &ctx, &positions)
            .expect("the scheduler plans")
        {
            Plan::Execute(request) | Plan::Poll(request) => {
                calls.push((
                    request.position,
                    request.node_id.clone(),
                    request.input.clone(),
                ));
                let output = json!({
                    "from": request.node_id.clone(),
                    "input": request.input.clone(),
                });
                let row = scheduler::apply(
                    definition,
                    &mut engine,
                    &request,
                    HostResult::succeeded(output),
                )
                .expect("the scheduler applies");
                rows.push(row);
            }
            Plan::Recorded(row) => {
                calls.push((row.position, row.node_id.clone(), row.input.clone()));
                rows.push(row);
            }
            Plan::Finished(_) => break,
            Plan::Gate(_) | Plan::Waiting { .. } => {
                panic!("a serial action blueprint has no gate")
            }
        }
    }
    calls
}

#[test]
fn step_numbering_is_over_selected_nodes_and_node_output_templates_resolve() {
    let guarded = blueprint(
        "variant",
        vec![
            phase("first", "produce.script"),
            Phase {
                id: "optional".to_owned(),
                action: "media.compile_video".to_owned(),
                params: json!({}),
                when: Some(knob_eq("first", "generate_video", json!(true))),
                procedure_key: None,
            },
            Phase {
                id: "third".to_owned(),
                action: "documents.compose".to_owned(),
                params: json!({
                    "by_step": "{{ steps.1.output }}",
                    "by_node": "{{ nodes.first.output }}",
                }),
                when: None,
                procedure_key: None,
            },
        ],
    );
    let mut inputs = BTreeMap::new();
    inputs.insert("first".to_owned(), json!({"generate_video": false}));
    inputs.insert("optional".to_owned(), json!({}));
    let definition = define::build(&guarded, &inputs).expect("the variant compiles");
    let ids: Vec<&str> = definition
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(ids, ["first", "third"]);

    let run = json!({"inputs": define::run_inputs(&inputs)});
    let calls = drive_definition(&definition, &run);
    let sequence: Vec<(u32, &str)> = calls
        .iter()
        .map(|(position, node, _)| (*position, node.as_str()))
        .collect();
    assert_eq!(
        sequence,
        vec![(1, "first"), (2, "third")],
        "the selected nodes are numbered 1, 2 — the omitted phase takes no position"
    );
    assert_eq!(calls[0].2, json!({"generate_video": false}));
    let first_output = json!({"from": "first", "input": {"generate_video": false}});
    assert_eq!(
        calls[1].2,
        json!({"by_step": first_output.clone(), "by_node": first_output})
    );
}

#[test]
fn a_committed_when_guard_parses_through_the_manifest_loader() {
    let document = r#"{
      "key": "variant",
      "title": "A variant blueprint",
      "family": "production",
      "phases": [
        {
          "id": "outline",
          "action": "produce.script",
          "params": {},
          "when": {
            "op": "eq",
            "left": "{{ run.inputs.phases.outline.include_llm }}",
            "right": true
          }
        }
      ],
      "unresolved": []
    }"#;
    let loaded =
        manifest::load(document, &["produce.script"]).expect("the guarded blueprint loads");
    let phase = &loaded.blueprint.phases[0];
    assert_eq!(
        phase.when,
        Some(knob_eq("outline", "include_llm", json!(true)))
    );

    let mut inputs = BTreeMap::new();
    inputs.insert("outline".to_owned(), json!({"include_llm": true}));
    let definition =
        define::build(&loaded.blueprint, &inputs).expect("the guarded blueprint compiles");
    assert_eq!(definition.nodes.len(), 1);
}
