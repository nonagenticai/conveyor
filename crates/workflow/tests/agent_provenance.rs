//! @verify=B08.7 — an agent step records its model and prompt hash.
//!
//! Then: `prompt_sha256` and `model_ref` are populated on the step and match the values the
//! attempt sent to the inference ledger; a non-agent step leaves both null. On this branch the
//! executor puts the pair on the agent node's output document — the same values it passes in
//! `UsageContext` — and the scheduler lifts them onto the `run_step` row (which the persistence
//! layer writes to the two nullable columns). Replay ignores them, so the trace never diverges on
//! provenance.

use conveyor_domain::template::TemplateCtx;
use conveyor_workflow::scheduler::{HostResult, Plan, Positions};
use conveyor_workflow::{Definition, Engine, RecordedStep};
use serde_json::{Value, json};
use uuid::Uuid;

const PROMPT_SHA: &str = "89b6c5e3a3d5a1c0f1b2a3d4e5f60718293a4b5c6d7e8f90123456789abcdef0";
const MODEL_REF: &str = "qwen3-coder@2026-12";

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
        position: 1,
    }
}

fn two_steps() -> Definition {
    definition(json!({
        "schema": 1,
        "nodes": [
            {"id": "computed", "kind": "action", "action": "cards.claim"},
            {"id": "agent", "kind": "action", "action": "agent.run"}
        ],
        "edges": [{"from": "computed", "to": "agent"}]
    }))
}

fn plan_once(
    definition: &Definition,
    engine: &mut Engine,
    rows: &[RecordedStep],
) -> conveyor_workflow::scheduler::NodeRequest {
    let positions = Positions::new(rows);
    match conveyor_workflow::scheduler::plan(definition, engine, Uuid::nil(), &ctx(), &positions)
        .expect("plans")
    {
        Plan::Execute(request) => request,
        plan => panic!("expected an execute, got {plan:?}"),
    }
}

#[test]
fn an_agent_step_carries_provenance_and_a_non_agent_step_does_not() {
    let definition = two_steps();
    let mut engine = Engine::new(&definition).expect("starts");
    let mut rows: Vec<RecordedStep> = Vec::new();

    let computed = plan_once(&definition, &mut engine, &rows);
    assert_eq!(computed.node_id, "computed");
    let row = conveyor_workflow::scheduler::apply(
        &definition,
        &mut engine,
        &computed,
        HostResult::succeeded(json!({"ok": true})),
    )
    .expect("applies");
    assert_eq!(row.prompt_sha256, None, "a computed step records no prompt");
    assert_eq!(row.model_ref, None, "a computed step records no model");
    rows.push(row);

    // An `agent.run` node's output is the `AgentRunOut` document: it carries the model ref and
    // the compiled prompt's hash — the same pair the inference ledger receives.
    let agent = plan_once(&definition, &mut engine, &rows);
    assert_eq!(agent.node_id, "agent");
    let row = conveyor_workflow::scheduler::apply(
        &definition,
        &mut engine,
        &agent,
        HostResult::succeeded(json!({
            "output": "draft",
            "prompt_sha256": PROMPT_SHA,
            "model_ref": MODEL_REF,
        })),
    )
    .expect("applies");
    assert_eq!(row.prompt_sha256.as_deref(), Some(PROMPT_SHA));
    assert_eq!(row.model_ref.as_deref(), Some(MODEL_REF));
    rows.push(row);

    // Replay ignores provenance for equality (the trace must not diverge on it).
    let mut replayed = Engine::resume(&definition, &rows).expect("the trace replays");
    replayed.advance(&definition);
    assert_eq!(replayed.status(), conveyor_workflow::RunStatus::Succeeded);
}
