//! §5.8's per-step declaration (conveyor#1589): a workflow node names the scenarios its attempt
//! verifies, the declaration reaches `run_step.scenario_keys`, and a key outside the run's plan
//! is refused before any row is written — at run creation with the typed 422, and at the step
//! write with a permanent failure. A gate records a decision, not an acceptance, so its row never
//! carries a declaration.
//!
//! `cargo test -p conveyor-actions --test work_package_step_declaration`.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{
    ActionError, Authority, InvokeOutcome, InvokeRequest, Precondition, invoke, registry,
};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const APP_KEY: &str = "conveyor-test";

fn request_with(
    actor: Uuid,
    action: &str,
    input: Value,
    precondition: Option<Precondition>,
) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some(format!("rid-decl-{}", Uuid::now_v7())),
        trace_id: Some("trace-decl".to_owned()),
        depth: 0,
        app_key: APP_KEY.to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    request_with(actor, action, input, None)
}

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    request: InvokeRequest,
) -> Result<InvokeOutcome, ActionError> {
    invoke(&pg.runtime, registry(), seeded.tenant, request).await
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

async fn fixture() -> (support::Pg, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    (pg, seeded)
}

/// A delivery project, its board, and the `active` and `done` lanes.
async fn board_and_lanes(
    pg: &support::Pg,
    seeded: &support::Seeded,
) -> (String, String, String, String) {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "projects.create",
            json!({
                "title": format!("Declaration {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery"
            }),
        ),
    )
    .await
    .expect("create the project");
    assert_eq!(created.status, 201, "{}", created.body);
    let project = text(output(&created.body), "id");
    let view = call(
        pg,
        seeded,
        request(seeded.user_id, "projects.get", json!({ "id": project })),
    )
    .await
    .expect("read the project");
    assert_eq!(view.status, 200, "{}", view.body);
    let board_id = text(&output(&view.body)["boards"][0], "id");
    let board = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "boards.get",
            json!({ "id": board_id.clone() }),
        ),
    )
    .await
    .expect("read the board");
    assert_eq!(board.status, 200, "{}", board.body);
    let lists = output(&board.body)["lists"]
        .as_array()
        .expect("the board's lanes");
    let lane = |kind: &str| {
        lists
            .iter()
            .find(|row| row["list"]["kind"] == kind)
            .map(|row| text(&row["list"], "id"))
            .unwrap_or_else(|| panic!("no {kind} lane in {}", board.body))
    };
    (project, board_id, lane("active"), lane("done"))
}

/// A `delivery` card type and the matrix row that lets it move `active → done`.
async fn seed_delivery_card_type(pg: &support::Pg, seeded: &support::Seeded) {
    sqlx::query(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'delivery', 'Delivery')
         ON CONFLICT (tenant_id, code) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the delivery card type");
    sqlx::query(
        "UPDATE catalogue_entry
            SET meta = jsonb_set(meta, '{matrix,delivery}',
                                 '{\"intake\": [\"active\"], \"active\": [\"done\"]}'::jsonb)
          WHERE tenant_id = $1 AND kind = 'project_type' AND code = 'delivery'",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the delivery matrix");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
}

async fn create_delivery_card(
    pg: &support::Pg,
    seeded: &support::Seeded,
    board: &str,
    lane: &str,
) -> String {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "cards.create",
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Declaration card {}", Uuid::now_v7().simple()),
                "card_type_code": "delivery"
            }),
        ),
    )
    .await
    .expect("create the card");
    assert_eq!(created.status, 201, "{}", created.body);
    text(output(&created.body), "id")
}

/// Two scenarios; the keys are the stable name slugs the plan and the step carry.
const FEATURE: &str = r#"Feature: the work package

  @verify=V1
  Scenario: the first part
    Given a work package
    When the first part is executed
    Then the first scenario passes

  @verify=V2
  Scenario: the second part
    Given a work package
    When the second part is executed
    Then the second scenario passes
"#;

fn ready_dor() -> Value {
    json!({
        "independent": {"met": true, "evidence": "no blocked-by link"},
        "negotiable": {"met": true, "evidence": "outcome fixed; approach settled at delivery"},
        "valuable": {"met": true, "evidence": "the story's so-that names the benefit"},
        "estimable": {"met": true, "evidence": "baseline and every file are named"},
        "small": {"met": true, "evidence": "one work package, one run"},
        "testable": {"met": true, "evidence": "every scenario carries @verify"},
    })
}

async fn put_spec(pg: &support::Pg, seeded: &support::Seeded, card: &str) {
    let stored = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "cards.spec_put",
            json!({
                "card_id": card,
                "story_persona": "a delivery team",
                "story_action": "the node to declare the scenarios it verifies",
                "story_benefit": "a step is evidence only for the scenario it carries",
                "feature": FEATURE,
                "dor": ready_dor(),
            }),
        ),
    )
    .await
    .expect("store the spec");
    assert_eq!(stored.status, 200, "{}", stored.body);
}

/// Create and publish a one-version workflow over the supplied nodes.
async fn published_workflow(pg: &support::Pg, seeded: &support::Seeded, nodes: Value) -> String {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "workflows.create",
            json!({
                "key": format!("decl.{}", Uuid::now_v7().simple()),
                "title": "Declaration workflow",
                "definition": {"schema": 1, "nodes": nodes, "edges": []}
            }),
        ),
    )
    .await
    .expect("create the workflow");
    assert_eq!(created.status, 201, "{}", created.body);
    let workflow_id = text(output(&created.body), "workflow_id");
    let published = call(
        pg,
        seeded,
        request_with(
            seeded.user_id,
            "workflows.publish",
            json!({"workflow_id": workflow_id}),
            Some(Precondition::Version(1)),
        ),
    )
    .await
    .expect("publish the workflow");
    assert_eq!(published.status, 200, "{}", published.body);
    workflow_id
}

async fn start_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    workflow: &str,
    project: &str,
    card: &str,
) -> String {
    let started = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "workflow_runs.start",
            json!({"workflow_id": workflow, "project_id": project, "card_id": card}),
        ),
    )
    .await
    .expect("start the run");
    assert_eq!(started.status, 201, "{}", started.body);
    text(output(&started.body), "id")
}

/// The run's trace rows as `(node_id, status, scenario_keys)`.
async fn step_rows(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
) -> Vec<(String, String, Vec<String>)> {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let rows: Vec<(String, String, Vec<String>)> = sqlx::query_as(
        "SELECT node_id, status, scenario_keys FROM run_step WHERE run_id = $1::uuid
          ORDER BY position, attempt",
    )
    .bind(run)
    .fetch_all(&mut *tx)
    .await
    .expect("read the trace");
    tx.commit().await.expect("commit");
    rows
}

async fn run_count(pg: &support::Pg, seeded: &support::Seeded) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count runs")
}

async fn step_count(pg: &support::Pg, seeded: &support::Seeded) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM run_step WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count steps")
}

/// @verify=bdd-decl-step-row — a node's declared scenario keys reach the step row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_node_declaration_reaches_the_step_row() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (project, board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let card = create_delivery_card(&pg, &seeded, &board, &active).await;
    put_spec(&pg, &seeded, &card).await;
    let workflow = published_workflow(
        &pg,
        &seeded,
        json!([{
            "id": "read",
            "kind": "action",
            "action": "cards.get",
            "input_template": {"id": "{{card.id}}"},
            "scenario_keys": ["the-first-part"]
        }]),
    )
    .await;
    let run = start_run(&pg, &seeded, &workflow, &project, &card).await;

    conveyor_actions::workflow::node::execute_node(
        &pg.runtime,
        seeded.tenant,
        "dev",
        Uuid::parse_str(&run).expect("run id"),
    )
    .await
    .expect("the node executes");

    let rows = step_rows(&pg, &seeded, &run).await;
    assert_eq!(rows.len(), 1, "one executed node, one row: {rows:?}");
    assert_eq!(rows[0].0, "read");
    assert_eq!(rows[0].1, "succeeded");
    assert_eq!(
        rows[0].2,
        vec!["the-first-part".to_owned()],
        "the node's declaration reaches the step row"
    );
}

/// @verify=bdd-decl-outside-plan — a declaration outside the plan is refused at run creation.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_key_outside_the_plan_is_refused_at_run_creation() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (project, board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let card = create_delivery_card(&pg, &seeded, &board, &active).await;
    put_spec(&pg, &seeded, &card).await;
    let workflow = published_workflow(
        &pg,
        &seeded,
        json!([{
            "id": "read",
            "kind": "action",
            "action": "cards.get",
            "input_template": {"id": "{{card.id}}"},
            "scenario_keys": ["not-a-scenario"]
        }]),
    )
    .await;

    let refused = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "workflow_runs.start",
            json!({"workflow_id": workflow, "project_id": project, "card_id": card}),
        ),
    )
    .await
    .expect_err("a declaration outside the plan cannot start");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_scenario_unknown");
    assert_eq!(run_count(&pg, &seeded).await, 0, "a refusal wrote no run");
    assert_eq!(step_count(&pg, &seeded).await, 0, "a refusal wrote no step");
}

/// A project-scoped run records no plan, so its plan is empty: a declaration is outside it and
/// the start refuses before a run row exists. Without the fix the run starts and the step write
/// refuses it later, permanently — fail-closed, but not the typed 422 at creation.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_scoped_run_refuses_a_declaration_at_creation() {
    let (pg, seeded) = fixture().await;
    let (project, _board, _active, _done) = board_and_lanes(&pg, &seeded).await;
    let workflow = published_workflow(
        &pg,
        &seeded,
        json!([{
            "id": "read",
            "kind": "action",
            "action": "cards.get",
            "input_template": {},
            "scenario_keys": ["the-first-part"]
        }]),
    )
    .await;

    let refused = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "workflow_runs.start",
            json!({"workflow_id": workflow, "project_id": project}),
        ),
    )
    .await
    .expect_err("a run with no plan cannot declare a scenario");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_scenario_unknown");
    assert_eq!(run_count(&pg, &seeded).await, 0, "a refusal wrote no run");
}

/// A repeated key within one node's declaration: the database CHECK would refuse the step row,
/// and retrying can never fix it, so run creation refuses it by name first.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_repeated_declaration_key_is_refused_at_run_creation() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (project, board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let card = create_delivery_card(&pg, &seeded, &board, &active).await;
    put_spec(&pg, &seeded, &card).await;
    let workflow = published_workflow(
        &pg,
        &seeded,
        json!([{
            "id": "read",
            "kind": "action",
            "action": "cards.get",
            "input_template": {"id": "{{card.id}}"},
            "scenario_keys": ["the-first-part", "the-first-part"]
        }]),
    )
    .await;

    let refused = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "workflow_runs.start",
            json!({"workflow_id": workflow, "project_id": project, "card_id": card}),
        ),
    )
    .await
    .expect_err("a repeated declaration key cannot start");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_scenario_invalid");
    assert_eq!(run_count(&pg, &seeded).await, 0, "a refusal wrote no run");
}

/// A blank key is not a scenario; the declaration is refused before the run exists rather than
/// at the step write, where the database CHECK would surface as a retryable fault.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_blank_declaration_key_is_refused_at_run_creation() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (project, board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let card = create_delivery_card(&pg, &seeded, &board, &active).await;
    put_spec(&pg, &seeded, &card).await;
    let workflow = published_workflow(
        &pg,
        &seeded,
        json!([{
            "id": "read",
            "kind": "action",
            "action": "cards.get",
            "input_template": {"id": "{{card.id}}"},
            "scenario_keys": ["the-first-part", "   "]
        }]),
    )
    .await;

    let refused = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "workflow_runs.start",
            json!({"workflow_id": workflow, "project_id": project, "card_id": card}),
        ),
    )
    .await
    .expect_err("a blank declaration key cannot start");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_scenario_invalid");
    assert_eq!(run_count(&pg, &seeded).await, 0, "a refusal wrote no run");
}

/// @verify=bdd-decl-outside-plan — the store guard refuses a doctored plan before the INSERT.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_doctored_plan_refuses_the_step_before_the_insert() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (project, board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let card = create_delivery_card(&pg, &seeded, &board, &active).await;
    put_spec(&pg, &seeded, &card).await;
    let workflow = published_workflow(
        &pg,
        &seeded,
        json!([{
            "id": "read",
            "kind": "action",
            "action": "cards.get",
            "input_template": {"id": "{{card.id}}"},
            "scenario_keys": ["the-second-part"]
        }]),
    )
    .await;
    let run = start_run(&pg, &seeded, &workflow, &project, &card).await;

    // A stale or doctored plan is the store's own guard: the step write must refuse it, and the
    // refusal is permanent (retrying the same tick can never make the key enter the plan).
    sqlx::query(
        "UPDATE run SET scenario_keys = ARRAY['the-first-part']::text[]
          WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&run)
    .execute(&pg.super_pool)
    .await
    .expect("doctor the plan");

    let failure = conveyor_actions::workflow::node::execute_node(
        &pg.runtime,
        seeded.tenant,
        "dev",
        Uuid::parse_str(&run).expect("run id"),
    )
    .await
    .expect_err("the step is outside the recorded plan");
    assert!(!failure.retryable, "an out-of-plan key is permanent");
    assert!(
        failure.message.contains("outside the run's plan"),
        "{}",
        failure.message
    );
    assert!(
        step_rows(&pg, &seeded, &run).await.is_empty(),
        "a refused step writes no row"
    );
}

/// A CHECK violation on the step row is deterministic. A definition doctored after run creation
/// (the engine re-reads the workflow row on every tick) reaches the database's second door, and
/// the refusal must be permanent rather than an endless retry.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_repeated_key_that_reaches_the_check_is_permanent() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (project, board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let card = create_delivery_card(&pg, &seeded, &board, &active).await;
    put_spec(&pg, &seeded, &card).await;
    let workflow = published_workflow(
        &pg,
        &seeded,
        json!([{
            "id": "read",
            "kind": "action",
            "action": "cards.get",
            "input_template": {"id": "{{card.id}}"},
            "scenario_keys": ["the-first-part"]
        }]),
    )
    .await;
    let run = start_run(&pg, &seeded, &workflow, &project, &card).await;

    // Doctor the definition AFTER creation, so the duplicate is exactly what run creation now
    // refuses: only the database CHECK remains between the row and the executor.
    sqlx::query(
        "UPDATE workflow
            SET definition = jsonb_set(definition, '{nodes,0,scenario_keys}',
                                       '[\"the-first-part\",\"the-first-part\"]'::jsonb)
          WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&workflow)
    .execute(&pg.super_pool)
    .await
    .expect("doctor the definition");

    let failure = conveyor_actions::workflow::node::execute_node(
        &pg.runtime,
        seeded.tenant,
        "dev",
        Uuid::parse_str(&run).expect("run id"),
    )
    .await
    .expect_err("the duplicate key reaches the database CHECK");
    assert!(!failure.retryable, "a CHECK violation is permanent");
    assert!(
        failure.message.contains("run_step_scenario_keys_unique"),
        "{}",
        failure.message
    );
    assert!(
        step_rows(&pg, &seeded, &run).await.is_empty(),
        "a refused step writes no row"
    );
}

/// @verify=bdd-decl-gate-empty — a gate row records a decision, not an acceptance.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gate_row_verifies_nothing() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    sqlx::query(
        "INSERT INTO catalogue_entry (tenant_id, kind, code, label, meta)
         VALUES ($1, 'gate', 'human_approval', 'Approval', '{}'::jsonb)
         ON CONFLICT (tenant_id, kind, code) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("seed the gate code");
    let (project, board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let card = create_delivery_card(&pg, &seeded, &board, &active).await;
    put_spec(&pg, &seeded, &card).await;
    let workflow = published_workflow(
        &pg,
        &seeded,
        json!([{
            "id": "approve",
            "kind": "gate",
            "gate_kind": "human_approval",
            // A gate never reads this, but the document may carry it; the row writer must drop it.
            "scenario_keys": ["the-first-part"]
        }]),
    )
    .await;
    let run = start_run(&pg, &seeded, &workflow, &project, &card).await;
    let run_id = Uuid::parse_str(&run).expect("run id");

    // Tick 1 opens the gate; the approval is the row the decision lands on.
    conveyor_actions::workflow::node::execute_node(&pg.runtime, seeded.tenant, "dev", run_id)
        .await
        .expect("the gate opens");
    let approval: Uuid = sqlx::query_scalar(
        "SELECT id FROM approval
          WHERE tenant_id = $1 AND run_id = $2 AND kind = 'workflow'
          ORDER BY created_at DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the pending gate");
    let reviewer = support::reviewer_id(&pg).await;
    let decided = call(
        &pg,
        &seeded,
        request(
            reviewer,
            "approvals.decide",
            json!({
                "approval_id": approval.to_string(),
                "decision": "approve",
                "note": "the gate is satisfied"
            }),
        ),
    )
    .await
    .expect("decide the gate");
    assert_eq!(decided.status, 200, "{}", decided.body);

    // Tick 2 replays the approval and records the gate row.
    conveyor_actions::workflow::node::execute_node(&pg.runtime, seeded.tenant, "dev", run_id)
        .await
        .expect("the approved gate is recorded");

    let rows = step_rows(&pg, &seeded, &run).await;
    assert_eq!(rows.len(), 1, "the gate row is the only row: {rows:?}");
    assert_eq!(rows[0].0, "approve");
    assert!(
        rows[0].2.is_empty(),
        "a gate records a decision, not an acceptance: {:?}",
        rows[0].2
    );
}
