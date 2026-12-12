//! @verify=B08.3 — foreach runs serially and replays from the run trace.
//!
//! Then: a fresh engine resumes from the recorded rows and replans the same iteration sequence
//! without `TraceDiverge`, and no second body node runs while one is in flight.

use conveyor_domain::template::TemplateCtx;
use conveyor_workflow::engine::RecordedStep;
use conveyor_workflow::scheduler::{HostResult, Plan, Positions};
use conveyor_workflow::{Definition, Engine, RunStatus};
use serde_json::{Value, json};
use uuid::Uuid;

fn definition(raw: Value) -> Definition {
    Definition::decode(&serde_json::to_vec(&raw).expect("serialises")).expect("decodes")
}

fn three_iterations() -> Definition {
    definition(json!({
        "schema": 1,
        "nodes": [
            {"id": "L", "kind": "loop", "items": ["x", "y", "z"], "max_iterations": 5},
            {"id": "B1", "kind": "action", "action": "cards.claim",
             "input_template": {"item": "{{loops.L.item}}"}},
            {"id": "B2", "kind": "action", "action": "cards.claim"}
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
        run: json!({"id": "run-1", "inputs": {}}),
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
fn the_run_is_serial_and_a_fresh_engine_replans_the_same_sequence() {
    let definition = three_iterations();
    let ctx = ctx();
    let mut engine = Engine::new(&definition).expect("starts");
    let mut rows: Vec<RecordedStep> = Vec::new();
    let mut iterations = Vec::new();

    loop {
        let positions = Positions::new(&rows);
        let plan = conveyor_workflow::scheduler::plan(
            &definition,
            &mut engine,
            Uuid::nil(),
            &ctx,
            &positions,
        )
        .expect("plans");
        match plan {
            Plan::Recorded(row) => rows.push(row),
            Plan::Execute(request) => {
                if let Some(iteration) = request.iteration {
                    iterations.push((request.node_id.clone(), iteration));
                }
                // Serial: with this attempt in flight, the engine plans nothing else.
                let while_running = engine.advance(&definition);
                assert!(
                    while_running.steps.is_empty(),
                    "a second node was planned while {:?} was in flight",
                    request.node_id
                );
                assert_eq!(while_running.status, RunStatus::Running);
                let row = conveyor_workflow::scheduler::apply(
                    &definition,
                    &mut engine,
                    &request,
                    HostResult::succeeded(
                        json!({"node": request.node_id, "iteration": request.iteration}),
                    ),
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

    assert_eq!(
        iterations,
        vec![
            ("B1".to_owned(), 1),
            ("B2".to_owned(), 1),
            ("B1".to_owned(), 2),
            ("B2".to_owned(), 2),
            ("B1".to_owned(), 3),
            ("B2".to_owned(), 3),
        ]
    );

    // A fresh engine resumes the whole trace without divergence and derives the same outputs.
    let mut replayed = Engine::resume(&definition, &rows).expect("the trace replays");
    replayed.advance(&definition);
    assert_eq!(replayed.status(), RunStatus::Succeeded);
    assert_eq!(replayed.loop_outputs("L"), engine.loop_outputs("L"));

    // A prefix ending after iteration 2's last body row plans iteration 3 next.
    let prefix = &rows[..5];
    let mut resumed = Engine::resume(&definition, prefix).expect("the prefix replays");
    let next = resumed.advance(&definition);
    assert_eq!(next.steps[0].node_id, "B1");
    assert_eq!(next.steps[0].iteration, Some(3));
}
