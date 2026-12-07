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
}
