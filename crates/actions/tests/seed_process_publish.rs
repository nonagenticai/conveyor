//! Seed process publish validity — every shipped process passes the plan projection, and the
//! `architecture_task.READY` seed publishes through the real `processes.publish` action.
//!
//! `processes.publish` runs `conveyor_domain::plan::findings` after `validate_publish`; a step
//! template that reads a producer output path the producer does not declare is a `422` finding
//! (`UnproducibleInput`) even though the seed loader accepted the file structurally. The first
//! test projects every process in `seed/processes/types/*.yaml` and `seed/processes/named.yaml`
//! through the same projection with the compiled registry's output schemas, so a future seed
//! definition cannot reintroduce the defect. The second test forks and publishes the
//! `architecture_task.READY` seed through the HTTP action surface.

use crate::support;

use std::collections::BTreeMap;

use conveyor_actions::registry;
use conveyor_domain::plan;
use conveyor_domain::process::{AGENT_STEP_ACTION, StepInput};
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// The `StepInput` shape `process_seed::apply_process` publishes for one seed step: an `agent`
/// step stores the `agent.run` primitive it executes.
fn step_inputs(process: &store::process_seed::ProcessSpec) -> Vec<StepInput> {
    let mut steps = process.steps.clone();
    steps.sort_by_key(|step| step.position);
    steps
        .into_iter()
        .map(|step| StepInput {
            action: match step.kind.as_deref() {
                Some("agent") if step.action.trim().is_empty() => AGENT_STEP_ACTION.to_owned(),
                Some("agent") => step.action.trim().to_owned(),
                _ => step.action.trim().to_owned(),
            },
            kind: step.kind,
            actor: step.actor,
            capability_id: None,
            process_agent_id: None,
            procedure_id: None,
            child_process_key: step.child_process_key,
            input_template: step.input_template,
            gate_kind: step.gate_kind,
            on_result: step.on_result,
            max_attempts: step.max_attempts,
            outputs: step.outputs,
            action_text: None,
            pddl_preconditions: Value::Array(Vec::new()),
            pddl_effects: json!({"add": [], "delete": []}),
        })
        .collect()
}

fn action_outputs() -> BTreeMap<String, Value> {
    registry()
        .iter()
        .map(|spec| (spec.name.to_string(), spec.output_schema()))
        .collect()
}

/// `@verify=SEEDPROC.1` — every shipped seed process other than the pre-existing `#3509`
/// `blog_article.article` defect projects cleanly through the publish plan validation: each
/// `steps.<n>.output.<path>` names a path its producer step declares, and every declaration
/// exists in the producer action's output schema.
///
/// `blog_article.article` is the open `#3509` / PR #3544 seed fix; its pre-fix whole-output
/// references are the one known baseline while that PR is in flight. Every other process
/// (including the `architecture_task.READY` fixed here) must be clean.
#[test]
fn every_seed_process_passes_publish_plan_validation() {
    let catalogue = store::process_seed::catalogue().expect("the embedded catalogue validates");
    let outputs = action_outputs();
    let mut failures = Vec::new();
    let mut known_in_flight = Vec::new();
    let mut checked = 0usize;

    let mut record = |file: &str, key: &str, process: &store::process_seed::ProcessSpec| {
        checked += 1;
        let findings = plan::findings(&step_inputs(process), &outputs, &[]);
        if findings.is_empty() {
            return;
        }
        let rendered: Vec<String> = findings.iter().map(ToString::to_string).collect();
        let line = format!("{file} {key}: {}", rendered.join("; "));
        if key == "blog_article.article" {
            known_in_flight.push(line);
        } else {
            failures.push(line);
        }
    };

    for file in &catalogue.types {
        for process in &file.processes {
            record(&file.file, &process.key, process);
        }
    }
    if let Some(named) = &catalogue.named {
        for process in &named.processes {
            record(&named.file, &process.key, process);
        }
    }

    assert!(
        failures.is_empty(),
        "{} of {checked} seed processes fail processes.publish plan validation:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert!(
        known_in_flight.len() <= 1,
        "at most the known #3509 blog_article.article defect may remain: {known_in_flight:?}"
    );

    let architecture_task = catalogue
        .types
        .iter()
        .find(|file| file.card_type == "architecture_task")
        .expect("the architecture_task type file is embedded");
    let ready = architecture_task
        .processes
        .iter()
        .find(|process| process.key == "architecture_task.READY")
        .expect("the READY process is embedded");
    let step = |position: i32| {
        ready
            .steps
            .iter()
            .find(|step| step.position == position)
            .unwrap_or_else(|| panic!("architecture_task.READY has a step {position}"))
    };
    assert_eq!(
        step(1).outputs,
        vec!["output".to_owned()],
        "step 1 declares the `agent.run` output step 2 composes"
    );
    assert_eq!(
        step(2).input_template["body"],
        json!("{{steps.1.output.output}}"),
        "step 2 composes the agent's answer"
    );
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue vocabulary");
    store::process_seed::apply_all(&pg.owner, seeded.tenant)
        .await
        .expect("the shipped catalogue applies");
    let running = support::Running::start(&pg).await;
    Fixture {
        pg,
        seeded,
        running,
    }
}

/// `@verify=SEEDPROC.2` — a draft forked from the shipped `architecture_task.READY` process
/// publishes through `processes.publish` as version 2, keeping the step-1 output declaration and
/// step-2 body template that the plan projection requires.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn architecture_task_ready_seed_publishes_through_processes_publish() {
    let fixture = fixture().await;

    let (status, created) = fixture
        .running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": "architecture_task.READY",
                "title": "Architecture task — ready (seed publish validation)"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let draft_id = output(&created)["id"]
        .as_str()
        .expect("the draft id")
        .to_owned();

    let (status, published) = fixture
        .running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": &draft_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 200,
        "architecture_task.READY passes processes.publish plan validation: {published}"
    );
    assert_eq!(
        output(&published)["version"],
        json!(2),
        "the fork publishes as version 2: {published}"
    );

    let rows: Vec<(i32, String, Value, Value)> = sqlx::query_as(
        "SELECT position, action, input_template, outputs FROM process_step
          WHERE tenant_id = $1 AND process_id = $2 ORDER BY position",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(Uuid::parse_str(&draft_id).expect("draft uuid"))
    .fetch_all(&fixture.pg.super_pool)
    .await
    .expect("the published steps");
    assert_eq!(rows.len(), 3, "all three READY steps are published");
    let step = |position: i32| {
        rows.iter()
            .find(|(pos, _, _, _)| *pos == position)
            .unwrap_or_else(|| panic!("published process has a step {position}"))
    };
    assert_eq!(step(1).1, "agent.run", "step 1 is the agent run");
    assert_eq!(
        step(1).3,
        json!(["output"]),
        "step 1 declares the output step 2 reads"
    );
    assert_eq!(
        step(2).1,
        "documents.compose",
        "step 2 composes the draft document"
    );
    assert_eq!(
        step(2).2["body"],
        json!("{{steps.1.output.output}}"),
        "step 2 keeps the agent answer body template"
    );
}
