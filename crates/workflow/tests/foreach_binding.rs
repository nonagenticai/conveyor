//! @verify=B08.1 — a foreach loop binds the current item into its body.
//!
//! Then: the emitted `Step` carries iteration 2, and the scheduler resolves `loops.<id>.item` to
//! the second value for every body node's template. The engine test asserts the `Step`; the
//! scheduler test asserts the resolved input the host would receive.

use conveyor_domain::template::TemplateCtx;
use conveyor_workflow::engine::{RecordedStatus, RecordedStep};
use conveyor_workflow::scheduler::{HostResult, NodeRequest, Plan, Positions};
use conveyor_workflow::{Definition, Engine, NodeOutcome, RunStatus};
use serde_json::{Value, json};
use uuid::Uuid;

fn definition(raw: Value) -> Definition {
    Definition::decode(&serde_json::to_vec(&raw).expect("serialises")).expect("decodes")
}

/// A loop over three values with a TWO-node body, so the binding is proved for every body node,
/// not only the first one.
fn foreach() -> Definition {
    definition(json!({
        "schema": 1,
        "nodes": [
            {"id": "L", "kind": "loop", "items": "{{run.inputs.items}}", "max_iterations": 5},
            {"id": "B1", "kind": "action", "action": "cards.claim",
             "input_template": {"which": "{{loops.L.item}}"}},
            {"id": "B2", "kind": "action", "action": "cards.claim",
             "input_template": {"which": "{{loops.L.item}}"}}
        ],
        "edges": [
            {"from": "L", "to": "B1", "when": "each"},
            {"from": "B1", "to": "B2"},
            {"from": "B2", "to": "L"}
        ]
    }))
}

fn ctx() -> TemplateCtx {
    TemplateCtx {
        run: json!({"id": "run-1", "inputs": {"items": [10, 20, 30]}}),
        steps: Vec::new(),
        card: json!({}),
        board: json!({}),
        process: json!({"key": "wf", "version": 1}),
        loops: json!({}),
        nodes: serde_json::json!({}),
        position: 1,
    }
}

#[test]
fn the_emitted_step_carries_the_iteration_index() {
    let definition = foreach();
    let mut engine = Engine::new(&definition).expect("starts");
    let first = engine.advance(&definition);
    assert_eq!(first.steps[0].node_id, "L");
    engine
        .succeeded(
            &definition,
            "L",
            Some(NodeOutcome::LoopItems(vec![
                json!(10),
                json!(20),
                json!(30),
            ])),
        )
        .expect("items resolve");

    let one = engine.advance(&definition);
    assert_eq!(one.steps[0].node_id, "B1");
    assert_eq!(one.steps[0].iteration, Some(1), "{:?}", one.steps[0]);
    engine.succeeded(&definition, "B1", None).expect("succeeds");
    let two = engine.advance(&definition);
    assert_eq!(two.steps[0].node_id, "B2");
    assert_eq!(two.steps[0].iteration, Some(1), "{:?}", two.steps[0]);
    engine.succeeded(&definition, "B2", None).expect("succeeds");

    // Iteration 2: the Step names it, which is what the scheduler records on the attempt.
    let three = engine.advance(&definition);
    assert_eq!(three.steps[0].node_id, "B1");
    assert_eq!(three.steps[0].iteration, Some(2), "{:?}", three.steps[0]);
}

#[test]
fn the_scheduler_resolves_the_second_item_into_every_body_template() {
    let definition = foreach();
    let ctx = ctx();
    let mut engine = Engine::new(&definition).expect("starts");
    let mut rows: Vec<RecordedStep> = Vec::new();

    // The loop node itself records its resolved array exactly once, before the first body node.
    let positions = Positions::new(&rows);
    let plan =
        conveyor_workflow::scheduler::plan(&definition, &mut engine, Uuid::nil(), &ctx, &positions)
            .expect("plans");
    match plan {
        Plan::Recorded(row) => {
            assert_eq!(row.node_id, "L");
            assert_eq!(row.status, RecordedStatus::Succeeded);
            assert_eq!(row.output, json!({"items": 3, "foreach": [10, 20, 30]}));
            rows.push(row);
        }
        plan => panic!("expected the loop row, got {plan:?}"),
    }

    // Drive iterations 1 and 2, each body node in turn. The second iteration's input is the
    // assertion: every body node's template reads `loops.L.item`, the current iteration's value.
    for expected_iteration in 1..=2 {
        for node in ["B1", "B2"] {
            let positions = Positions::new(&rows);
            let plan = conveyor_workflow::scheduler::plan(
                &definition,
                &mut engine,
                Uuid::nil(),
                &ctx,
                &positions,
            )
            .expect("plans");
            let request: NodeRequest = match plan {
                Plan::Execute(request) => request,
                plan => panic!("expected an execute for {node}, got {plan:?}"),
            };
            assert_eq!(request.node_id, node);
            assert_eq!(request.iteration, Some(expected_iteration), "{request:?}");
            let expected = if expected_iteration == 1 {
                json!(10)
            } else {
                json!(20)
            };
            assert_eq!(
                request.input,
                json!({"which": expected}),
                "iteration {expected_iteration} node {node} must read loops.L.item"
            );
            let row = conveyor_workflow::scheduler::apply(
                &definition,
                &mut engine,
                &request,
                HostResult::succeeded(json!({"node": node})),
            )
            .expect("applies");
            rows.push(row);
        }
    }

    assert_eq!(engine.status(), RunStatus::Running);
}
