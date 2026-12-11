//! Row-shape half of B08.7 — a step records model and prompt-hash provenance only when it is an
//! agent step.
//!
//! This target pins the **row-shape** half of the scenario: a node that is not an agent step leaves
//! both columns null, and replay never diverges on the pair. The scenario's single `@verify` binding
//! lives on the decisive producer test in
//! `crates/actions/tests/agent_run_resolved.rs::the_agent_step_row_records_the_model_and_prompt_hash_the_ledger_saw`,
//! which drives the real `agent::drive` producer; provenance is written by the executor
//! (`workflow::node::persist_tick`) from the output `agent::drive` produces, not by a value the
//! scheduler can fabricate.

use conveyor_domain::template::TemplateCtx;
use conveyor_workflow::scheduler::{HostResult, Plan, Positions};
use conveyor_workflow::{Definition, Engine, RunStatus};
use serde_json::{Value, json};
use uuid::Uuid;

fn definition(raw: Value) -> Definition {
    Definition::decode(&serde_json::to_vec(&raw).expect("serialises")).expect("decodes")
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

fn two_computed_steps() -> Definition {
    definition(json!({
        "schema": 1,
        "nodes": [
            {"id": "first", "kind": "action", "action": "cards.claim"},
            {"id": "second", "kind": "action", "action": "cards.claim"}
        ],
        "edges": [{"from": "first", "to": "second"}]
    }))
}

#[test]
fn a_non_agent_step_records_no_provenance_and_replay_ignores_it() {
    let definition = two_computed_steps();
    let mut engine = Engine::new(&definition).expect("starts");
    let mut rows = Vec::new();

    for node in ["first", "second"] {
        let positions = Positions::new(&rows);
        let plan = conveyor_workflow::scheduler::plan(
            &definition,
            &mut engine,
            Uuid::nil(),
            &ctx(),
            &positions,
        )
        .expect("plans");
        let request = match plan {
            Plan::Execute(request) => request,
            plan => panic!("expected an execute for {node}, got {plan:?}"),
        };
        assert_eq!(request.node_id, node);
        let row = conveyor_workflow::scheduler::apply(
            &definition,
            &mut engine,
            &request,
            HostResult::succeeded(json!({"ok": true})),
        )
        .expect("applies");
        assert_eq!(
            row.prompt_sha256, None,
            "a computed step records no prompt hash"
        );
        assert_eq!(row.model_ref, None, "a computed step records no model");
        rows.push(row);
    }

    // The trace replays: provenance is absent, and its absence never diverges a replay.
    let mut replayed = Engine::resume(&definition, &rows).expect("the trace replays");
    replayed.advance(&definition);
    assert_eq!(replayed.status(), RunStatus::Succeeded);
}
