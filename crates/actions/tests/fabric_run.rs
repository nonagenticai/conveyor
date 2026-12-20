//! M5A — the w2v run lifecycle runs on the one run machine.
//!
//! P1 maps every operation the legacy lifecycle offered onto a primitive that already exists
//! (or an explicit refusal). P3 proves the call edge and the tree's depth cap a content work
//! package relies on: a call step starts a published procedure under the parent's own step, and
//! the tree refuses a fifth level with a typed refusal rather than a second scheduler.
//!
//! P11.3.2's blueprint-procedure-step form is live: a blueprint phase that binds a published
//! procedure compiles to a `procedure` node carrying its key and caller input, while an unbound
//! phase stays an `action` node (`crates/produce/src/define.rs`).

#[path = "support/mod.rs"]
mod support;

use std::collections::BTreeSet;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

/// The mapping of record, read by the test rather than copied into it.
const LIFECYCLE_MAPPING: &str = include_str!("../../../docs/plans/merqi/M5A/lifecycle-mapping.md");

/// Every operation the w2v run lifecycle offered, one mapping row each.
const CONTENT_OPERATIONS: [&str; 11] = [
    "cancel",
    "pause",
    "resume",
    "regenerate",
    "regenerate-clip",
    "renarrate-clip",
    "reorder",
    "apply-edits",
    "checkpoints",
    "restart-plan",
    "SSE",
];

/// The mechanisms a primitive may name. A scheduler is not among them: the fabric composes these
/// and never gains a second.
const MECHANISMS: [&str; 6] = [
    "cascade",
    "gate",
    "child-run",
    "published-version",
    "attempt-rows",
    "presence-pointer",
];

#[derive(Debug)]
struct MappingRow {
    operation: String,
    primitive: String,
    mechanism: String,
}

/// The data rows of the lifecycle table: `| operation | primitive | mechanism | note |`.
fn mapping_rows() -> Vec<MappingRow> {
    let mut rows = Vec::new();
    for line in LIFECYCLE_MAPPING.lines() {
        let line = line.trim();
        if !line.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        if cells.len() < 3 || cells[0] == "w2v operation" {
            continue;
        }
        if cells
            .iter()
            .all(|cell| cell.chars().all(|ch| ch == '-' || ch == ':'))
        {
            continue;
        }
        rows.push(MappingRow {
            operation: cells[0].to_owned(),
            primitive: cells[1].trim_matches('`').to_owned(),
            mechanism: cells[2].to_owned(),
        });
    }
    rows
}

/// @verify=P11.1.3
#[test]
fn every_content_operation_names_an_existing_primitive() {
    let rows = mapping_rows();
    let operations: BTreeSet<&str> = rows.iter().map(|row| row.operation.as_str()).collect();
    assert_eq!(
        rows.len(),
        CONTENT_OPERATIONS.len(),
        "one row per operation, no duplicates: {operations:?}"
    );
    for operation in CONTENT_OPERATIONS {
        assert!(
            operations.contains(operation),
            "the mapping is missing {operation:?}"
        );
    }
    let registry = conveyor_actions::registry();
    for row in &rows {
        let primitive = row.primitive.as_str();
        assert!(
            !primitive.to_lowercase().contains("scheduler"),
            "{} names a second scheduler: {primitive}",
            row.operation
        );
        if let Some(refusal) = primitive.strip_prefix("refused:") {
            assert!(
                !refusal.trim().is_empty(),
                "{} names an empty refusal",
                row.operation
            );
            continue;
        }
        assert!(
            registry.get(primitive).is_some(),
            "{} names {primitive:?}, which the registry does not serve",
            row.operation
        );
        assert!(
            MECHANISMS.contains(&row.mechanism.as_str()),
            "{} names mechanism {:?}, which is not one of {MECHANISMS:?}",
            row.operation,
            row.mechanism
        );
    }
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

/// A project with its template board, and that board's `active` lane.
async fn board_and_lane(running: &support::Running, token: &str) -> (String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            token,
            json!({"title": format!("Fabric test {}", Uuid::now_v7().simple()), "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");

    let (status, view) = running
        .invoke(
            "projects.get",
            token,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");

    let (status, board) = running
        .invoke(
            "boards.get",
            token,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    (board_id, text(&lane["list"], "id"))
}

async fn create_card(running: &support::Running, token: &str, board: &str, lane: &str) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            token,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Card {}", Uuid::now_v7().simple()),
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    text(output(&created), "id")
}

async fn create_process(
    running: &support::Running,
    token: &str,
    key: &str,
    sop: &str,
    steps: Value,
) -> String {
    // S13: every step names the published SOP it is judged against.
    let mut steps = steps;
    if let Some(items) = steps.as_array_mut() {
        for step in items {
            step["procedure_id"] = json!(sop);
        }
    }
    let (status, body) = running
        .invoke(
            "processes.create",
            token,
            json!({"key": key, "title": format!("Process {key}"), "steps": steps}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn publish(running: &support::Running, token: &str, id: &str) {
    let (status, body) = running
        .invoke(
            "processes.publish",
            token,
            json!({"process_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

async fn start(running: &support::Running, token: &str, card: &str, key: &str) -> String {
    let (status, body) = running
        .invoke(
            "process_runs.start",
            token,
            json!({"card_id": card, "process_key": key, "inputs": {}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn execute(pg: &support::Pg, seeded: &support::Seeded, run: &str, position: i32) {
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        Uuid::parse_str(run).expect("run id"),
        position,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("step {position} failed: {}", failure.message));
}

/// @verify=P11.3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_call_step_starts_a_child_procedure_under_the_parent() {
    let (pg, running, seeded) = fixture().await;
    let sop = support::publish_sop(&running, "fabric-call-leaf").await;
    let leaf = create_process(
        &running,
        TOKEN,
        "fabric-leaf",
        &sop,
        json!([{"action": "cards.get", "input_template": {"id": "{{card.id}}"}, "procedure_id": sop}]),
    )
    .await;
    publish(&running, TOKEN, &leaf).await;
    // root -> d1 -> d2 -> d3 -> leaf; each level is one published process with one call step.
    for (key, child) in [
        ("fabric-d3", "fabric-leaf"),
        ("fabric-d2", "fabric-d3"),
        ("fabric-d1", "fabric-d2"),
        ("fabric-root", "fabric-d1"),
    ] {
        let id = create_process(
            &running,
            TOKEN,
            key,
            &sop,
            json!([{
                "kind": "call",
                "child_process_key": child,
                "input_template": {"id": "{{card.id}}"},
                "procedure_id": sop,
            }]),
        )
        .await;
        publish(&running, TOKEN, &id).await;
    }
    let (board, lane) = board_and_lane(&running, TOKEN).await;
    let card = create_card(&running, TOKEN, &board, &lane).await;
    let root = start(&running, TOKEN, &card, "fabric-root").await;
    let root_id = Uuid::parse_str(&root).expect("run id");

    // The call step starts d1 on the run-tree edge: `parent_run_id` is the parent run and
    // `step_id` is the parent's own published step (a `process_step`), one level down.
    execute(&pg, &seeded, &root, 1).await;
    let (child, parent_run, child_step, depth): (Uuid, Option<Uuid>, Option<Uuid>, i32) =
        sqlx::query_as(
            "SELECT id, parent_run_id, step_id, depth FROM run
              WHERE tenant_id = $1 AND parent_run_id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(root_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the child run");
    assert_eq!(parent_run, Some(root_id), "the child names its parent run");
    let (definition_step,): (Option<Uuid>,) = sqlx::query_as(
        "SELECT process_step_id FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(root_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the parent's call step row");
    assert_eq!(
        child_step, definition_step,
        "the child names the parent's own published step, not a bare parent"
    );
    assert!(
        child_step.is_some(),
        "the run-tree edge is exactly one step of the parent"
    );
    assert_eq!(depth, 1, "a child sits one level below its parent");

    // Drive the chain to depth 3: d1 -> d2 -> d3.
    let mut at = child;
    for expected in [2, 3] {
        execute(&pg, &seeded, &at.to_string(), 1).await;
        let (next, depth): (Uuid, i32) =
            sqlx::query_as("SELECT id, depth FROM run WHERE tenant_id = $1 AND parent_run_id = $2")
                .bind(seeded.tenant_id)
                .bind(at)
                .fetch_one(&pg.super_pool)
                .await
                .expect("the next child run");
        assert_eq!(depth, expected, "the tree grows one level per call");
        at = next;
    }

    // d3's call step would start a fifth level. The typed depth cap refuses it before the insert
    // and the step records the refusal; no child exists below d3.
    let _ = conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        at,
        1,
        1,
    )
    .await;
    let (status, error): (String, Option<String>) = sqlx::query_as(
        "SELECT status, error FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1
          ORDER BY attempt DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(at)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the refused call step");
    assert_eq!(status, "failed", "the refused call step is recorded failed");
    let error = error.expect("the refusal is recorded on the step");
    assert!(
        error.contains("run.depth_exceeded"),
        "the refusal names its class: {error}"
    );
    assert!(
        error.contains("3 levels"),
        "the refusal names the limit: {error}"
    );
    let (children,): (i64,) =
        sqlx::query_as("SELECT count(*) FROM run WHERE tenant_id = $1 AND parent_run_id = $2")
            .bind(seeded.tenant_id)
            .bind(at)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the child count");
    assert_eq!(children, 0, "no child is started past the depth cap");
}

/// @verify=P11.3.2
/// @verify=BP7.1
/// @verify=BP7.2
#[test]
fn a_blueprint_phase_runs_as_a_procedure_step() {
    use std::collections::BTreeMap;

    use conveyor_produce::manifest::{self, Family, Phase};
    use conveyor_workflow::definition::NodeKindTag;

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

    const PROCEDURE: &str = "merqi.produce.authoring";

    // The seed publishes the authoring procedure the bound test blueprint names.
    let root = env!("CARGO_MANIFEST_DIR");
    let seed_path = format!("{root}/../../seed/content-produce-procedures.json");
    let raw = std::fs::read_to_string(&seed_path)
        .unwrap_or_else(|error| panic!("read {seed_path}: {error}"));
    let seed: Value =
        serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {seed_path}: {error}"));
    assert!(
        seed.get("procedures")
            .and_then(Value::as_array)
            .expect("procedures is an array")
            .iter()
            .any(|row| row["key"] == PROCEDURE),
        "the seed publishes {PROCEDURE}"
    );

    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");

    // The committed production blueprints already bind their published procedures (conveyor#2477):
    // a phase naming a procedure key compiles to a procedure node, the others stay action nodes.
    for blueprint in loaded
        .blueprints
        .iter()
        .filter(|blueprint| blueprint.family == Family::Production)
    {
        let inputs: BTreeMap<String, Value> = blueprint
            .phases
            .iter()
            .filter(|phase| needs_caller_input(phase))
            .map(|phase| (phase.id.clone(), json!({})))
            .collect();
        let definition = conveyor_produce::define::build(blueprint, &inputs)
            .unwrap_or_else(|error| panic!("{}: {error}", blueprint.key));
        for (node, phase) in definition.nodes.iter().zip(&blueprint.phases) {
            match &phase.procedure_key {
                Some(key) => {
                    assert_eq!(
                        node.kind,
                        NodeKindTag::Procedure,
                        "{} phase {:?} binds {key} and compiles to a procedure node",
                        blueprint.key,
                        phase.id
                    );
                    assert_eq!(node.procedure_key.as_deref(), Some(key.as_str()));
                    assert!(node.action.is_none());
                }
                None => {
                    assert_eq!(
                        node.kind,
                        NodeKindTag::Action,
                        "{} phase {:?} stays an action node",
                        blueprint.key,
                        phase.id
                    );
                    assert_eq!(node.action.as_deref(), Some(phase.action.as_str()));
                    assert!(node.procedure_key.is_none());
                }
            }
        }
    }

    // BP7.1: a blueprint whose phases bind the published procedure compiles them as procedure
    // steps, while its unbound phases stay action nodes.
    for (key, bound_ids) in [
        ("action_reel", vec!["brief"]),
        ("generic", vec!["brief", "script", "storyboard"]),
    ] {
        let mut blueprint = loaded
            .blueprints
            .iter()
            .find(|blueprint| blueprint.key == key)
            .unwrap_or_else(|| panic!("{key} is committed"))
            .clone();
        // Phases the committed blueprint already binds to a published procedure (conveyor#2477)
        // are procedure steps too; the list below rebinds the authoring phases under test.
        let already_bound: Vec<String> = blueprint
            .phases
            .iter()
            .filter(|phase| phase.procedure_key.is_some())
            .map(|phase| phase.id.clone())
            .collect();
        for id in &bound_ids {
            let phase = blueprint
                .phases
                .iter_mut()
                .find(|phase| phase.id == *id)
                .unwrap_or_else(|| panic!("{key} has phase {id}"));
            phase.procedure_key = Some(PROCEDURE.to_owned());
        }
        let inputs: BTreeMap<String, Value> = blueprint
            .phases
            .iter()
            .filter(|phase| needs_caller_input(phase))
            .map(|phase| (phase.id.clone(), json!({})))
            .collect();
        let definition = conveyor_produce::define::build(&blueprint, &inputs)
            .unwrap_or_else(|error| panic!("{key}: {error}"));
        assert_eq!(definition.nodes.len(), blueprint.phases.len());
        for (node, phase) in definition.nodes.iter().zip(&blueprint.phases) {
            if bound_ids.contains(&phase.id.as_str()) || already_bound.contains(&phase.id) {
                assert_eq!(
                    node.kind,
                    NodeKindTag::Procedure,
                    "phase {:?} binds a published procedure and runs as a procedure step, not an action node",
                    node.id
                );
                if bound_ids.contains(&phase.id.as_str()) {
                    assert_eq!(
                        node.procedure_key.as_deref(),
                        Some(PROCEDURE),
                        "phase {:?} carries its procedure key",
                        node.id
                    );
                } else {
                    assert!(
                        node.procedure_key.is_some(),
                        "phase {:?} carries its committed procedure key",
                        node.id
                    );
                }
                assert!(
                    node.inputs.is_some(),
                    "phase {:?} carries its caller input template",
                    node.id
                );
                assert!(
                    node.action.is_none(),
                    "phase {:?} is a procedure step, not an action node",
                    node.id
                );
            } else {
                assert_eq!(
                    node.kind,
                    NodeKindTag::Action,
                    "unbound phase {:?} stays an action node",
                    node.id
                );
                assert_eq!(
                    node.action.as_deref(),
                    Some(phase.action.as_str()),
                    "phase {:?} keeps its action",
                    node.id
                );
                assert!(
                    node.procedure_key.is_none(),
                    "unbound phase {:?} names no procedure",
                    node.id
                );
            }
        }
        assert_eq!(definition.edges.len(), blueprint.phases.len() - 1);
    }
}

/// A bound blueprint phase executes through the workflow executor as a procedure step: the
/// compiled definition starts the published procedure as a child run under the phase's step.
///
/// @verify=UF4.2 — the bound blueprint phase executes as a procedure step: the workflow tick
/// starts the published procedure as a child run under the phase's step and parks on it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_bound_blueprint_phase_executes_as_a_procedure_step() {
    use std::collections::BTreeMap;

    use conveyor_domain::process::ActionFacts;
    use conveyor_produce::{define, manifest};
    use conveyor_workflow::definition::{NodeKindTag, PublishFacts, validate_publish};

    const PROCEDURE: &str = "merqi.produce.authoring";

    let (pg, running, seeded) = fixture().await;

    // Publish both halves the procedure step needs: the SOP key the definition validator checks
    // and the published process key `start_procedure` starts at runtime.
    let sop = support::publish_sop(&running, PROCEDURE).await;
    let process = create_process(
        &running,
        TOKEN,
        PROCEDURE,
        &sop,
        json!([{"action": "cards.get", "input_template": {"id": "{{card.id}}"}}]),
    )
    .await;
    publish(&running, TOKEN, &process).await;

    // Compile an in-memory blueprint whose brief phase binds the published procedure.
    let names = conveyor_actions::registry().names();
    let loaded = manifest::load_all(&names).expect("the committed blueprints load");
    let mut blueprint = loaded
        .blueprints
        .iter()
        .find(|blueprint| blueprint.key == "action_reel")
        .expect("action_reel is committed")
        .clone();
    blueprint
        .phases
        .iter_mut()
        .find(|phase| phase.id == "brief")
        .expect("action_reel has a brief phase")
        .procedure_key = Some(PROCEDURE.to_owned());
    // An authored phase's params read the caller's own phase input (`run.inputs.phases.<id>.<key>`),
    // so the run must carry one concrete value per authored field: the node's template is resolved
    // at tick time and a missing path is refused.
    let inputs: BTreeMap<String, Value> = blueprint
        .phases
        .iter()
        .map(|phase| {
            let own = format!("run.inputs.phases.{}", phase.id);
            let fields: serde_json::Map<String, Value> = match &phase.params {
                Value::Object(params) => params
                    .iter()
                    .filter_map(|(key, value)| {
                        let template = value.as_str()?;
                        template
                            .contains(&own)
                            .then(|| (key.clone(), json!(format!("{}-{key}", phase.id))))
                    })
                    .collect(),
                _ => serde_json::Map::new(),
            };
            (phase.id.clone(), Value::Object(fields))
        })
        .collect();
    let definition = define::build(&blueprint, &inputs).expect("the bound blueprint compiles");
    assert_eq!(definition.nodes[0].kind, NodeKindTag::Procedure);

    // Publish validation accepts the definition because the bound procedure key is published.
    let facts: Vec<ActionFacts> = conveyor_actions::registry()
        .iter()
        .map(|spec| ActionFacts {
            name: spec.name.to_string(),
            idempotent: spec.idempotent,
        })
        .collect();
    let mut procedures = vec![PROCEDURE.to_owned()];
    for phase in &blueprint.phases {
        if let Some(key) = &phase.procedure_key
            && !procedures.contains(key)
        {
            procedures.push(key.clone());
        }
    }
    validate_publish(
        &definition,
        &PublishFacts {
            actions: &facts,
            procedures: &procedures,
            gates: &[],
        },
    )
    .expect("the bound procedure key is published");

    // Store and publish the compiled definition as a workflow.
    let definition_doc = serde_json::to_value(&definition).expect("definition serializes");
    let (status, body) = running
        .invoke(
            "workflows.create",
            TOKEN,
            json!({
                "key": format!("fabric-bound-{}", Uuid::now_v7().simple()),
                "title": "Bound blueprint procedure step",
                "definition": definition_doc,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let workflow_id = text(output(&body), "workflow_id");
    let (status, body) = running
        .invoke(
            "workflows.publish",
            TOKEN,
            json!({"workflow_id": workflow_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (board, lane) = board_and_lane(&running, TOKEN).await;
    let card = create_card(&running, TOKEN, &board, &lane).await;
    let project: Uuid = sqlx::query_scalar("SELECT project_id FROM board WHERE id = $1")
        .bind(Uuid::parse_str(&board).expect("board id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the board's project");
    let (status, body) = running
        .invoke(
            "workflow_runs.start",
            TOKEN,
            json!({
                "workflow_id": workflow_id,
                "project_id": project,
                "card_id": card,
                "inputs": define::run_inputs(&inputs),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id = text(output(&body), "id");
    let run_uuid = Uuid::parse_str(&run_id).expect("run id");

    // One tick runs the bound brief phase: it starts the child procedure and parks on it.
    conveyor_actions::workflow::node::execute_node(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        run_uuid,
    )
    .await
    .unwrap_or_else(|failure| panic!("workflow tick: {}", failure.message));

    let (node_id, action, status, step_id, step_output): (
        Option<String>,
        String,
        String,
        Uuid,
        Value,
    ) = sqlx::query_as(
        "SELECT node_id, action, status, id, output FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(run_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the brief run_step row");
    assert_eq!(node_id.as_deref(), Some("brief"));
    assert_eq!(
        action, PROCEDURE,
        "the procedure step records its procedure key"
    );
    assert_eq!(
        status, "running",
        "the bound phase is parked on its child procedure"
    );
    let child_id = step_output["child_run_id"]
        .as_str()
        .expect("the step records its child run id")
        .to_owned();
    let child_uuid = Uuid::parse_str(&child_id).expect("child run id");

    let (parent_run, child_workflow_step, depth, child_status, child_step): (
        Option<Uuid>,
        Option<Uuid>,
        i32,
        String,
        Option<Uuid>,
    ) = sqlx::query_as(
        "SELECT parent_run_id, workflow_step_id, depth, status, step_id FROM run
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(child_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the child procedure run");
    assert_eq!(
        parent_run,
        Some(run_uuid),
        "the child procedure runs under the blueprint run"
    );
    assert_eq!(
        child_workflow_step,
        Some(step_id),
        "the run-tree edge names the bound phase's run_step"
    );
    assert_eq!(depth, 1, "a child sits one level below its parent");
    assert_eq!(child_status, "running");
    assert_eq!(
        child_step, None,
        "a workflow child names no process_step (the edge is a run_step, 0037)"
    );

    // Execute the child procedure's step, then tick the parent once: the bound phase settles.
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        child_uuid,
        1,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("child step: {}", failure.message));
    conveyor_actions::workflow::node::execute_node(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        run_uuid,
    )
    .await
    .unwrap_or_else(|failure| panic!("settling tick: {}", failure.message));

    let (status, output): (String, Value) = sqlx::query_as(
        "SELECT status, output FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(run_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the settled brief row");
    assert_eq!(
        status, "succeeded",
        "the bound phase succeeds once its child procedure does"
    );
    assert_eq!(output["child_run_id"], json!(child_id));
}
