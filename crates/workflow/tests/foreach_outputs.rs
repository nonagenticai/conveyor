//! @verify=B08.2 — a foreach loop collects body outputs in iteration order.
//!
//! Then: `loops.<id>.outputs` holds one entry per completed iteration in order, and the same
//! array is visible in the recorded flow. The terminal body node's output per iteration is the
//! entry; it is derived by replay (`recorded_flow::loop_outputs`), never stored on the loop row.

use std::collections::VecDeque;

use conveyor_domain::template::TemplateCtx;
use conveyor_workflow::engine::{RecordedStatus, RecordedStep};
use conveyor_workflow::scheduler::{HostResult, Plan, Positions};
use conveyor_workflow::{Definition, Engine, RunStatus};
use serde_json::{Value, json};
use uuid::Uuid;

fn definition(raw: Value) -> Definition {
    Definition::decode(&serde_json::to_vec(&raw).expect("serialises")).expect("decodes")
}

fn body_loop() -> Definition {
    definition(json!({
        "schema": 1,
        "nodes": [
            {"id": "L", "kind": "loop", "items": "{{run.inputs.items}}", "max_iterations": 5},
            {"id": "B1", "kind": "action", "action": "cards.claim"},
            {"id": "B2", "kind": "action", "action": "cards.claim"},
            {"id": "D", "kind": "action", "action": "cards.claim",
             "input_template": {"collected": "{{loops.L.outputs}}"}}
        ],
        "edges": [
            {"from": "L", "to": "B1", "when": "each"},
            {"from": "B1", "to": "B2"},
            {"from": "B2", "to": "L"},
            {"from": "L", "to": "D", "when": "done"}
        ]
    }))
}

fn ctx() -> TemplateCtx {
    TemplateCtx {
        run: json!({"id": "run-1", "inputs": {"items": ["a", "b"]}}),
        steps: Vec::new(),
        card: json!({}),
        board: json!({}),
        process: json!({"key": "wf", "version": 1}),
        loops: json!({}),
        nodes: serde_json::json!({}),
        position: 1,
    }
}

/// Drive the run once, returning every recorded row and the `D` request the scheduler produced.
fn drive(definition: &Definition) -> (Vec<RecordedStep>, Value) {
    let ctx = ctx();
    let mut engine = Engine::new(definition).expect("starts");
    let mut rows: Vec<RecordedStep> = Vec::new();
    // B1, B2 for iteration 1; B1, B2 for iteration 2; then D.
    let mut results: VecDeque<HostResult> = VecDeque::from(vec![
        HostResult::succeeded(json!({"step": "B1", "iteration": 1})),
        HostResult::succeeded(json!({"step": "B2", "iteration": 1})),
        HostResult::succeeded(json!({"step": "B1", "iteration": 2})),
        HostResult::succeeded(json!({"step": "B2", "iteration": 2})),
        HostResult::succeeded(json!({"step": "D"})),
    ]);
    let mut done_input = Value::Null;
    loop {
        let positions = Positions::new(&rows);
        let plan = conveyor_workflow::scheduler::plan(
            definition,
            &mut engine,
            Uuid::nil(),
            &ctx,
            &positions,
        )
        .expect("plans");
        match plan {
            Plan::Recorded(row) => {
                assert_eq!(row.status, RecordedStatus::Succeeded);
                rows.push(row);
            }
            Plan::Execute(request) => {
                if request.node_id == "D" {
                    // The Done target reads the collected array through the template root.
                    done_input = request.input.clone();
                    assert_eq!(engine.loop_outputs("L").map(<[Value]>::len), Some(2));
                }
                let result = results.pop_front().expect("a scripted result per attempt");
                let row =
                    conveyor_workflow::scheduler::apply(definition, &mut engine, &request, result)
                        .expect("applies");
                rows.push(row);
            }
            Plan::Finished(status) => {
                assert_eq!(status, RunStatus::Succeeded);
                return (rows, done_input);
            }
            plan => panic!("unexpected plan {plan:?}"),
        }
    }
}

#[test]
fn collected_outputs_are_one_entry_per_iteration_in_order() {
    let definition = body_loop();
    let (rows, done_input) = drive(&definition);

    let expected = json!([
        {"step": "B2", "iteration": 1},
        {"step": "B2", "iteration": 2}
    ]);
    assert_eq!(
        done_input,
        json!({"collected": expected}),
        "the Done target reads loops.L.outputs"
    );

    // The same array is derivable from the recorded flow alone.
    let projected = conveyor_workflow::recorded_flow::loop_outputs(&definition, &rows)
        .expect("the recorded trace replays");
    assert_eq!(
        projected.get("L"),
        Some(&vec![
            json!({"step": "B2", "iteration": 1}),
            json!({"step": "B2", "iteration": 2})
        ])
    );

    // A copy that replays the rows and reads the engine exposes the same array.
    let replayed = Engine::resume(&definition, &rows).expect("the trace replays");
    assert_eq!(
        replayed.loop_outputs("L"),
        Some(
            [
                json!({"step": "B2", "iteration": 1}),
                json!({"step": "B2", "iteration": 2})
            ]
            .as_slice()
        )
    );

    // A body node is addressed through `loops.<id>.outputs`, never by `nodes.<id>`: the final
    // iteration's row is not reset, so the exclusion must be structural, not a reset side effect.
    let nodes = replayed.completed_outputs();
    assert!(
        nodes.get("B1").is_none(),
        "a body node is not addressable by id: {nodes}"
    );
    assert!(
        nodes.get("B2").is_none(),
        "a body node is not addressable by id: {nodes}"
    );
    assert!(
        nodes.get("L").is_some(),
        "the loop node is a completed non-body node"
    );
}

/// A branching body: a condition routes each item to arm `A` (true) or arm `B` (false); both arms
/// feed the loop back. Only one arm runs per iteration.
fn branching_loop() -> Definition {
    definition(json!({
        "schema": 1,
        "nodes": [
            {"id": "L", "kind": "loop", "items": "{{run.inputs.items}}", "max_iterations": 5},
            {"id": "C", "kind": "condition",
             "predicate": {"op": "eq", "left": "{{loops.L.item}}", "right": "a"}},
            {"id": "A", "kind": "action", "action": "cards.claim",
             "input_template": {"arm": "A"}},
            {"id": "B", "kind": "action", "action": "cards.claim",
             "input_template": {"arm": "B"}},
            {"id": "D", "kind": "action", "action": "cards.claim",
             "input_template": {"collected": "{{loops.L.outputs}}"}}
        ],
        "edges": [
            {"from": "L", "to": "C", "when": "each"},
            {"from": "C", "to": "A", "when": "true"},
            {"from": "C", "to": "B", "when": "false"},
            {"from": "A", "to": "L"},
            {"from": "B", "to": "L"},
            {"from": "L", "to": "D", "when": "done"}
        ]
    }))
}

/// The collected entry is the arm the iteration actually took. A body that branches leaves the
/// other arm `Pending`; selecting the document-last terminal would attribute the output to the
/// arm this run never reached (`terminal_body_node`).
#[test]
fn a_branching_body_collects_the_arm_it_actually_took() {
    let definition = branching_loop();
    let mut engine = Engine::new(&definition).expect("starts");
    let mut rows: Vec<RecordedStep> = Vec::new();
    let mut done_input = Value::Null;
    let mut guard = 0;
    loop {
        guard += 1;
        assert!(guard < 100, "the branch loop must terminate");
        let positions = Positions::new(&rows);
        let plan = conveyor_workflow::scheduler::plan(
            &definition,
            &mut engine,
            Uuid::nil(),
            &ctx(),
            &positions,
        )
        .expect("plans");
        match plan {
            Plan::Recorded(row) => rows.push(row),
            Plan::Execute(request) => {
                if request.node_id == "D" {
                    done_input = request.input.clone();
                }
                let output = match request.node_id.as_str() {
                    "A" => json!({"arm": "A", "item": "a"}),
                    "B" => json!({"arm": "B", "item": "b"}),
                    "D" => json!({"done": true}),
                    other => panic!("unexpected execute for {other}"),
                };
                let row = conveyor_workflow::scheduler::apply(
                    &definition,
                    &mut engine,
                    &request,
                    HostResult::succeeded(output),
                )
                .expect("applies");
                rows.push(row);
            }
            Plan::Finished(status) => {
                assert_eq!(status, RunStatus::Succeeded);
                break;
            }
            plan => panic!("unexpected plan {plan:?}"),
        }
    }

    let expected = json!([
        {"arm": "A", "item": "a"},
        {"arm": "B", "item": "b"}
    ]);
    assert_eq!(
        done_input,
        json!({"collected": expected}),
        "the Done target reads the arm each iteration took"
    );
    let arm_a = json!({"arm": "A", "item": "a"});
    let arm_b = json!({"arm": "B", "item": "b"});
    assert_eq!(
        engine.loop_outputs("L"),
        Some([arm_a.clone(), arm_b.clone()].as_slice())
    );
    let replayed = Engine::resume(&definition, &rows).expect("the trace replays");
    assert_eq!(replayed.loop_outputs("L"), engine.loop_outputs("L"));
}

/// A condition-entered loop: the loop's only entry is a true edge from a condition, and the
/// body→loop back-edge must not count as an entry condition. Without that exclusion the body is
/// Pending, the loop's inbound is never decided, and the loop can never become ready
/// (conveyor#1979, R07).
#[test]
fn a_condition_entered_loop_becomes_ready() {
    let definition = definition(json!({
        "schema": 1,
        "nodes": [
            {"id": "C", "kind": "condition",
             "predicate": {"op": "eq", "left": "{{run.inputs.go}}", "right": true}},
            {"id": "L", "kind": "loop", "items": "{{run.inputs.items}}", "max_iterations": 3},
            {"id": "B", "kind": "action", "action": "cards.claim",
             "input_template": {"which": "{{loops.L.item}}"}}
        ],
        "edges": [
            {"from": "C", "to": "L", "when": "true"},
            {"from": "L", "to": "B", "when": "each"},
            {"from": "B", "to": "L"}
        ]
    }));
    let mut ctx = ctx();
    ctx.run["inputs"]["go"] = json!(true);
    let mut engine = Engine::new(&definition).expect("starts");
    let mut rows: Vec<RecordedStep> = Vec::new();

    let positions = Positions::new(&rows);
    let plan =
        conveyor_workflow::scheduler::plan(&definition, &mut engine, Uuid::nil(), &ctx, &positions)
            .expect("plans");
    match plan {
        Plan::Recorded(row) => {
            assert_eq!(row.node_id, "C");
            rows.push(row);
        }
        other => panic!("expected the condition row, got {other:?}"),
    }

    let positions = Positions::new(&rows);
    let plan =
        conveyor_workflow::scheduler::plan(&definition, &mut engine, Uuid::nil(), &ctx, &positions)
            .expect("plans");
    match plan {
        Plan::Recorded(row) => {
            assert_eq!(row.node_id, "L", "the condition-entered loop is ready");
            assert_eq!(row.output["items"], json!(2));
        }
        other => panic!("expected the loop row, got {other:?}"),
    }
}
