//! `workflow_runs.start|get|cancel` plus the `workflow.node` executor (S13 steps 6–7).
//!
//! The last test is the point of the slice: a published workflow runs its action node end to end —
//! start creates the run and its tick, the tick advances the engine and invokes the action, the
//! next tick settles the run — with the trace (`run_step`) as the only state between ticks.

use crate::support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn id_of(value: &Value, key: &str) -> String {
    value[key]
        .as_str()
        .unwrap_or_else(|| panic!("{key} is missing from {value}"))
        .to_owned()
}

/// A fresh database with the dev catalogue seeded (projects.create needs a board template).
async fn fixture() -> (support::Pg, support::Seeded, support::Running) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, seeded, running)
}

/// Create a project (which creates its board and lists) and one `feature` card in its second
/// lane.
async fn project_and_card(running: &support::Running) -> (String, String) {
    project_and_card_of_type(running, "feature").await
}

/// Create a project (which creates its board and lists) and one card of `card_type_code` in its
/// second lane.
async fn project_and_card_of_type(
    running: &support::Running,
    card_type_code: &str,
) -> (String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "Workflow run test"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = id_of(output(&created), "id");

    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let boards = output(&view)["boards"].as_array().expect("boards");
    let board_id = id_of(&boards[0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let list_id = id_of(&output(&board)["lists"][1]["list"], "id");

    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board_id,
                "list_id": list_id,
                "name": "First card",
                "card_type_code": card_type_code
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    (project_id, id_of(output(&card), "id"))
}

/// Create and publish a one-action workflow (`cards.get` on the run's card).
async fn published_workflow(running: &support::Running) -> String {
    let (status, created) = running
        .invoke(
            "workflows.create",
            "dev:alice",
            json!({
                "key": "cap.x",
                "title": "Capability X",
                "definition": {
                    "schema": 1,
                    "nodes": [{
                        "id": "read",
                        "kind": "action",
                        "action": "cards.get",
                        "input_template": {"id": "{{card.id}}"}
                    }],
                    "edges": []
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let workflow_id = id_of(output(&created), "workflow_id");
    let (status, published) = running
        .invoke(
            "workflows.publish",
            "dev:alice",
            json!({"workflow_id": workflow_id}),
            Some("1"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");
    workflow_id
}

/// A `strata_rag` endpoint that answers every pack read `404`: the bound pack is unpublished.
async fn unpublished_strata_stub() -> String {
    let app = axum::Router::new();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind strata stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

/// An active capability with one active executor and one REQUIRED pack nobody published.
async fn unpublished_capability(pg: &support::Pg, seeded: &support::Seeded) -> (Uuid, Uuid) {
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, $2, 'Unpublished', 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("unpublished-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed capability");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, allowed_actions)
         VALUES ($1, $2, $3, 'tool_agent', 'active', 'local-llm', ARRAY['cards.get'])
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(capability)
    .bind(format!("agent-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed agent");
    sqlx::query(
        "INSERT INTO capability_knowledge
             (tenant_id, capability_id, pack_key, pack_version, required)
         VALUES ($1, $2, 'missing-pack', 1, true)",
    )
    .bind(seeded.tenant_id)
    .bind(capability)
    .execute(&pg.super_pool)
    .await
    .expect("bind the required pack");
    (capability, agent)
}

/// A workflow run that names an executor carries that executor's capability, so the process
/// path's readiness guard applies: a required pack with no published leaves refuses before the
/// run row. Zero run rows means zero steps — and therefore zero model calls.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_workflow_run_against_an_unpublished_required_pack_is_refused() {
    let (pg, seeded, running) = fixture().await;
    let (project, card) = project_and_card(&running).await;
    let workflow = published_workflow(&running).await;
    let (_capability, agent) = unpublished_capability(&pg, &seeded).await;

    let (status, body) = running
        .invoke(
            "secrets.create",
            "dev:alice",
            json!({"name": "strata_rag.token", "value": "test-token-not-a-credential"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    support::set_env(
        "CONVEYOR_EXTERNAL_STRATA_RAG_URL",
        &unpublished_strata_stub().await,
    );

    let (status, _headers, body) = running
        .invoke_full(
            "workflow_runs.start",
            "dev:alice",
            json!({
                "workflow_id": workflow,
                "project_id": project,
                "card_id": card,
                "capability_agent_id": agent,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    let codes: Vec<&str> = body["errors"]
        .as_array()
        .map(|rows| rows.iter().filter_map(|row| row["code"].as_str()).collect())
        .unwrap_or_default();
    assert!(codes.contains(&"pack_not_published"), "{body}");

    let runs: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count runs");
    let steps: i64 = sqlx::query_scalar("SELECT count(*) FROM run_step WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count run steps");
    assert_eq!((runs, steps), (0, 0), "a refusal wrote run state");
}

#[tokio::test]
async fn start_creates_a_running_run_and_enqueues_one_tick() {
    let (pg, seeded, running) = fixture().await;
    let (project_id, card_id) = project_and_card(&running).await;
    let workflow_id = published_workflow(&running).await;

    let (status, body) = running
        .invoke(
            "workflow_runs.start",
            "dev:alice",
            json!({"workflow_id": workflow_id, "project_id": project_id, "card_id": card_id}),
            None,
            None,
            Some("rid-start"),
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run = output(&body);
    assert_eq!(run["status"], "running");
    let run_id = id_of(run, "id");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (workflow,): (Option<uuid::Uuid>,) =
        sqlx::query_as("SELECT workflow_id FROM run WHERE id = $1")
            .bind(uuid::Uuid::parse_str(&run_id).expect("uuid"))
            .fetch_one(&mut *tx)
            .await
            .expect("read run");
    let (jobs, kind): (i64, String) = sqlx::query_as(
        "SELECT count(*), min(kind) FROM job
          WHERE payload->>'run_id' = $1 AND status IN ('pending', 'running')",
    )
    .bind(&run_id)
    .fetch_one(&mut *tx)
    .await
    .expect("read jobs");
    tx.commit().await.expect("commit");
    assert_eq!(
        workflow,
        Some(uuid::Uuid::parse_str(&workflow_id).expect("uuid")),
        "the run names its workflow"
    );
    assert_eq!(jobs, 1, "one live tick per run");
    assert_eq!(kind, "workflow.node");
}

#[tokio::test]
async fn start_refuses_a_draft_and_a_second_live_run_on_the_same_card() {
    let (_pg, _seeded, running) = fixture().await;
    let (project_id, card_id) = project_and_card(&running).await;

    // A draft never runs.
    let (status, created) = running
        .invoke(
            "workflows.create",
            "dev:alice",
            json!({
                "key": "cap.draft",
                "title": "Draft",
                "definition": {"schema": 1, "nodes": [{"id": "a", "kind": "action", "action": "cards.get"}], "edges": []}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let draft_id = id_of(output(&created), "workflow_id");
    let (status, body) = running
        .invoke(
            "workflow_runs.start",
            "dev:alice",
            json!({"workflow_id": draft_id, "project_id": project_id, "card_id": card_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");

    // One live run per card is the database's rule (`uq_run_live`).
    let workflow_id = published_workflow(&running).await;
    let (status, first) = running
        .invoke(
            "workflow_runs.start",
            "dev:alice",
            json!({"workflow_id": workflow_id, "project_id": project_id, "card_id": card_id}),
            None,
            None,
            Some("rid-1"),
        )
        .await;
    assert_eq!(status, 201, "{first}");
    let (status, second) = running
        .invoke(
            "workflow_runs.start",
            "dev:alice",
            json!({"workflow_id": workflow_id, "project_id": project_id, "card_id": card_id}),
            None,
            None,
            Some("rid-2"),
        )
        .await;
    assert_eq!(status, 409, "{second}");
}

#[tokio::test]
async fn a_started_workflow_runs_its_action_node_and_succeeds() {
    let (pg, seeded, running) = fixture().await;
    let (project_id, card_id) = project_and_card(&running).await;
    let workflow_id = published_workflow(&running).await;

    let (status, body) = running
        .invoke(
            "workflow_runs.start",
            "dev:alice",
            json!({"workflow_id": workflow_id, "project_id": project_id, "card_id": card_id}),
            None,
            None,
            Some("rid-start"),
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id = uuid::Uuid::parse_str(&id_of(output(&body), "id")).expect("uuid");

    // Tick 1 executes the node; tick 2 sees every node finished and settles the run.
    for tick in 1..=2 {
        conveyor_actions::workflow::node::execute_node(&pg.runtime, seeded.tenant, "dev", run_id)
            .await
            .unwrap_or_else(|failure| panic!("tick {tick}: {}", failure.message));
    }

    let (status, run) = running
        .invoke(
            "workflow_runs.get",
            "dev:alice",
            json!({"run_id": run_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{run}");
    assert_eq!(output(&run)["status"], "succeeded");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let rows: Vec<(String, String, i32, String)> = sqlx::query_as(
        "SELECT node_id, status, position, action FROM run_step WHERE run_id = $1
          ORDER BY position, attempt",
    )
    .bind(run_id)
    .fetch_all(&mut *tx)
    .await
    .expect("read trace");
    tx.commit().await.expect("commit");
    assert_eq!(rows.len(), 1, "one executed node, one row: {rows:?}");
    assert_eq!(rows[0].0, "read");
    assert_eq!(rows[0].1, "succeeded");
    assert_eq!(rows[0].2, 1);
    assert_eq!(rows[0].3, "cards.get");
}

#[tokio::test]
async fn cancel_stops_the_tick_without_advancing_the_run() {
    let (pg, seeded, running) = fixture().await;
    let (project_id, card_id) = project_and_card(&running).await;
    let workflow_id = published_workflow(&running).await;

    let (status, body) = running
        .invoke(
            "workflow_runs.start",
            "dev:alice",
            json!({"workflow_id": workflow_id, "project_id": project_id, "card_id": card_id}),
            None,
            None,
            Some("rid-start"),
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id = uuid::Uuid::parse_str(&id_of(output(&body), "id")).expect("uuid");

    let (status, cancelled) = running
        .invoke(
            "workflow_runs.cancel",
            "dev:alice",
            json!({"run_id": run_id, "reason": "operator"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{cancelled}");
    assert_eq!(output(&cancelled)["status"], "cancelled");

    // The tick is claimed anyway; it must write nothing for a run that is no longer live.
    conveyor_actions::workflow::node::execute_node(&pg.runtime, seeded.tenant, "dev", run_id)
        .await
        .expect("a cancelled run is a no-op, not a failure");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (rows,): (i64,) = sqlx::query_as("SELECT count(*) FROM run_step WHERE run_id = $1")
        .bind(run_id)
        .fetch_one(&mut *tx)
        .await
        .expect("count rows");
    let (run_status,): (String,) = sqlx::query_as("SELECT status FROM run WHERE id = $1")
        .bind(run_id)
        .fetch_one(&mut *tx)
        .await
        .expect("read run");
    tx.commit().await.expect("commit");
    assert_eq!(rows, 0, "a cancelled run advances nothing");
    assert_eq!(run_status, "cancelled");
}

// ── SPEC_V2 §5.8 (D69): a ROOT workflow run on a work package reads the spec ────────────────

/// The two-scenario feature the work-package fixtures author; the keys are the stable ids
/// evidence names.
const WP_FEATURE: &str = r#"Feature: the work package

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

/// The six INVEST criteria, each met with evidence — an INVEST-ready definition of ready.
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

/// A structurally valid definition of ready with one criterion unmet: `cards.spec_put` stores
/// it, and the run-start gate is where the unmet criterion refuses.
fn unready_dor() -> Value {
    let mut dor = ready_dor();
    dor["small"] = json!({"met": false, "evidence": "two runs are planned"});
    dor
}

/// A `delivery` card type, plus the matrix row that lets it move between lanes.
///
/// The dev catalogue seeds only `feature`/`bug`; both §5.8's scope predicate and the lane matrix
/// key on the card type's code, so the fixture owns both.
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

/// Author the card's work-package spec through the real writer, `cards.spec_put`.
///
/// `if_match` is the spec's own version: omit it for the card's first spec, pass the value
/// `cards.spec_get` returns to rewrite an existing one.
async fn put_spec(running: &support::Running, card: &str, dor: Value, if_match: Option<&str>) {
    let (status, body) = running
        .invoke(
            "cards.spec_put",
            "dev:alice",
            json!({
                "card_id": card,
                "story_persona": "a delivery team",
                "story_action": "the work package to carry its acceptance",
                "story_benefit": "done is judged per scenario, not by a checkbox",
                "feature": WP_FEATURE,
                "dor": dor,
            }),
            if_match,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

/// SPEC_V2 §5.8 (D69): `workflow_runs.start` is a ROOT start path too, so a card-scoped root
/// run on a work package takes the same INVEST gate as `runs.create` — no spec and an unmet
/// criterion are the same refusal, before the run row, its trace and its tick.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_root_workflow_run_on_an_unready_work_package_is_refused() {
    let (pg, seeded, running) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (project_id, card_id) = project_and_card_of_type(&running, "delivery").await;
    let workflow_id = published_workflow(&running).await;

    // No spec at all: the work package is not ready to start.
    let (status, body) = running
        .invoke(
            "workflow_runs.start",
            "dev:alice",
            json!({"workflow_id": workflow_id, "project_id": project_id, "card_id": card_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "work_package_dor_unmet", "{body}");

    // A stored spec with an unmet INVEST criterion is the same refusal.
    put_spec(&running, &card_id, unready_dor(), None).await;
    let (status, body) = running
        .invoke(
            "workflow_runs.start",
            "dev:alice",
            json!({"workflow_id": workflow_id, "project_id": project_id, "card_id": card_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "work_package_dor_unmet", "{body}");

    // Both refusals precede every write: no run row, no trace step and no tick.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (runs,): (i64,) = sqlx::query_as("SELECT count(*) FROM run WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("count runs");
    let (steps,): (i64,) = sqlx::query_as("SELECT count(*) FROM run_step WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("count steps");
    let (jobs,): (i64,) =
        sqlx::query_as("SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = 'workflow.node'")
            .bind(seeded.tenant_id)
            .fetch_one(&mut *tx)
            .await
            .expect("count ticks");
    tx.commit().await.expect("commit");
    assert_eq!(
        (runs, steps, jobs),
        (0, 0, 0),
        "a refused workflow start wrote run state"
    );
}

/// A project-scoped workflow run names no card, so §5.8 does not apply: it starts even though
/// the project carries an unready work package.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_scoped_workflow_run_is_not_gated_by_a_work_package() {
    let (pg, seeded, running) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (project_id, card_id) = project_and_card_of_type(&running, "delivery").await;
    let workflow_id = published_workflow(&running).await;

    // The project's only card is a work package with an unmet criterion...
    put_spec(&running, &card_id, unready_dor(), None).await;

    // ...but this run is scoped to the project, not the card, so no §5.8 gate applies.
    let (status, body) = running
        .invoke(
            "workflow_runs.start",
            "dev:alice",
            json!({"workflow_id": workflow_id, "project_id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["status"], "running");
}

// ── queue liveness: a poll tick that appends no step still gets a successor (conveyor#2600) ──

const QL_TOKEN: &str = "dev:alice";

/// A published procedure whose one step succeeds (`cards.get` on the card).
async fn ql_sop(running: &support::Running, key: &str) -> String {
    let (status, body) = running
        .invoke(
            "procedures.create",
            QL_TOKEN,
            json!({
                "key": key,
                "title": format!("SOP {key}"),
                "acceptance_criteria": ["the step's output is complete"],
                "inspection": {"kind": "checker", "rule": "always"},
                "outputs": [],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = id_of(output(&body), "id");
    let (status, body) = running
        .invoke(
            "procedures.publish",
            QL_TOKEN,
            json!({"procedure_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    id
}

async fn ql_create_process(running: &support::Running, key: &str, steps: Value) -> String {
    let (status, body) = running
        .invoke(
            "processes.create",
            QL_TOKEN,
            json!({"key": key, "title": format!("Process {key}"), "steps": steps}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    id_of(output(&body), "id")
}

async fn ql_publish_process(running: &support::Running, id: &str) {
    let (status, body) = running
        .invoke(
            "processes.publish",
            QL_TOKEN,
            json!({"process_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

/// A published child process whose one step succeeds (`cards.get` on the card).
async fn ql_child_process(running: &support::Running, key: &str) -> String {
    let sop = ql_sop(running, &format!("{key}.sop")).await;
    let id = ql_create_process(
        running,
        key,
        json!([{"action": "cards.get", "procedure_id": sop,
                "input_template": {"id": "{{card.id}}"}}]),
    )
    .await;
    ql_publish_process(running, &id).await;
    id
}

/// A published one-node workflow whose node starts the child process named by `child`.
async fn ql_procedure_workflow(running: &support::Running, key: &str, child: &str) -> String {
    let (status, body) = running
        .invoke(
            "workflows.create",
            QL_TOKEN,
            json!({
                "key": key,
                "title": "Workflow procedure child",
                "definition": {
                    "schema": 1,
                    "nodes": [{"id": "child", "kind": "procedure", "procedure_key": child}],
                    "edges": [],
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = id_of(output(&body), "workflow_id");
    let (status, body) = running
        .invoke(
            "workflows.publish",
            QL_TOKEN,
            json!({"workflow_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    id
}

/// Claim the run's oldest pending `workflow.node` tick, as the worker's claim does.
async fn ql_claim_tick(pg: &support::Pg, run_id: Uuid) -> (Uuid, String) {
    sqlx::query_as(
        "UPDATE job
            SET status = 'running', lease_token = uuidv7(),
                lease_until = now() + interval '1 minute', updated_at = now()
          WHERE id = (
                SELECT id FROM job
                 WHERE kind = 'workflow.node' AND status = 'pending'
                   AND dedupe_key LIKE $1
                 ORDER BY created_at, id LIMIT 1)
         RETURNING id, dedupe_key",
    )
    .bind(format!("{run_id}:tick:%"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("a pending workflow tick")
}

async fn ql_finish_tick(pg: &support::Pg, job_id: Uuid) {
    sqlx::query(
        "UPDATE job
            SET status = 'succeeded', lease_token = NULL, lease_until = NULL, updated_at = now()
          WHERE id = $1",
    )
    .bind(job_id)
    .execute(&pg.super_pool)
    .await
    .expect("finish the tick job");
}

async fn ql_pending_ticks(pg: &support::Pg, run_id: Uuid) -> Vec<(Uuid, String)> {
    sqlx::query_as(
        "SELECT id, dedupe_key FROM job
          WHERE kind = 'workflow.node' AND status = 'pending' AND dedupe_key LIKE $1
          ORDER BY dedupe_key",
    )
    .bind(format!("{run_id}:tick:%"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("pending workflow ticks")
}

/// `@verify=COACHHO.48` — a workflow that was going before the no goes on: the engine still starts
/// the process its procedure node names.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_running_workflow_goes_on_while_the_card_is_held() {
    let (pg, seeded, running) = fixture().await;
    let (project_id, card_id) = project_and_card(&running).await;
    ql_child_process(&running, "held-child").await;
    let workflow_id = ql_procedure_workflow(&running, "held.flow", "held-child").await;
    let start = json!({"workflow_id": workflow_id, "project_id": project_id, "card_id": card_id});
    let (status, body) = running
        .invoke("workflow_runs.start", QL_TOKEN, start, None, None, None)
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id = Uuid::parse_str(&id_of(output(&body), "id")).expect("run id");

    let mut question =
        conveyor_store::approval::NewApproval::new("coach.ask_owner", "human_approval");
    question.card_id = Some(Uuid::parse_str(&card_id.to_string()).expect("card id"));
    question.meta = json!({"description": "Should this card go on?"});
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let question = conveyor_store::approval::insert_approval_tx(&mut tx, seeded.tenant, &question)
        .await
        .expect("the question")
        .id;
    tx.commit().await.expect("commit the question");
    let (status, body) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({"approval_id": question, "decision": "reject", "note": "not now"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    conveyor_actions::workflow::node::execute_node(&pg.runtime, seeded.tenant, "conveyor", run_id)
        .await
        .unwrap_or_else(|failure| panic!("the node: {}", failure.message));
    let children: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE parent_run_id = $1")
        .bind(run_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the child runs");
    assert_eq!(children, 1, "the running workflow started its child");
}

/// @verify=QL1.1 — a poll tick that appends no step enqueues a distinct next job.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn poll_rearm_enqueues_distinct_tick() {
    let (pg, seeded, running) = fixture().await;
    let (project_id, card_id) = project_and_card(&running).await;
    ql_child_process(&running, "ql1-child").await;
    let workflow_id = ql_procedure_workflow(&running, "ql1.flow", "ql1-child").await;

    let (status, body) = running
        .invoke(
            "workflow_runs.start",
            QL_TOKEN,
            json!({"workflow_id": workflow_id, "project_id": project_id, "card_id": card_id}),
            None,
            None,
            Some("rid-ql1"),
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id = Uuid::parse_str(&id_of(output(&body), "id")).expect("run id");

    // Tick 0 starts the child and re-arms a distinct successor while its own job is running.
    let (tick0, tick0_key) = ql_claim_tick(&pg, run_id).await;
    conveyor_actions::workflow::node::execute_node(&pg.runtime, seeded.tenant, "conveyor", run_id)
        .await
        .unwrap_or_else(|failure| panic!("tick 0: {}", failure.message));
    ql_finish_tick(&pg, tick0).await;
    let pending = ql_pending_ticks(&pg, run_id).await;
    assert_eq!(pending.len(), 1, "one successor tick: {pending:?}");
    assert_ne!(pending[0].1, tick0_key, "the successor has a distinct key");
    let tick1_key = pending[0].1.clone();

    // Tick 1 polls the still-running child: it appends no `run_step` and must still re-arm a
    // distinct successor rather than collide with its own running key.
    let (tick1, claimed_key) = ql_claim_tick(&pg, run_id).await;
    assert_eq!(claimed_key, tick1_key);
    conveyor_actions::workflow::node::execute_node(&pg.runtime, seeded.tenant, "conveyor", run_id)
        .await
        .unwrap_or_else(|failure| panic!("tick 1: {}", failure.message));
    ql_finish_tick(&pg, tick1).await;

    let steps: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run_step WHERE tenant_id = $1 AND run_id = $2")
            .bind(seeded.tenant_id)
            .bind(run_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count steps");
    assert_eq!(steps, 1, "the poll tick appended no run_step");
    let pending = ql_pending_ticks(&pg, run_id).await;
    assert_eq!(
        pending.len(),
        1,
        "the poll tick re-armed a new pending successor: {pending:?}"
    );
    assert_ne!(
        pending[0].1, claimed_key,
        "the new tick's dedupe key differs from the running poll tick's"
    );

    // Finish the child; the next ticks see it succeeded and settle the run.
    let child_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM run
          WHERE tenant_id = $1 AND parent_run_id = $2
          ORDER BY created_at, id LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the procedure child run");
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        child_id,
        1,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("child step: {}", failure.message));

    for pass in 0..2 {
        let (tick, _) = ql_claim_tick(&pg, run_id).await;
        conveyor_actions::workflow::node::execute_node(
            &pg.runtime,
            seeded.tenant,
            "conveyor",
            run_id,
        )
        .await
        .unwrap_or_else(|failure| panic!("settling tick {pass}: {}", failure.message));
        ql_finish_tick(&pg, tick).await;
    }
    let run_status: String = sqlx::query_scalar("SELECT status FROM run WHERE id = $1")
        .bind(run_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("run status");
    assert_eq!(
        run_status, "succeeded",
        "the run advanced when the child finished"
    );
}

/// @verify=QL1.2 — replaying the same enqueue still collapses onto the live job.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn duplicate_tick_enqueue_collapses() {
    use conveyor_store::workflow::run::enqueue_workflow_node_tx;

    let (pg, seeded, running) = fixture().await;
    let (project_id, card_id) = project_and_card(&running).await;
    let workflow_id = published_workflow(&running).await;
    let (status, body) = running
        .invoke(
            "workflow_runs.start",
            QL_TOKEN,
            json!({"workflow_id": workflow_id, "project_id": project_id, "card_id": card_id}),
            None,
            None,
            Some("rid-ql2"),
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id = Uuid::parse_str(&id_of(output(&body), "id")).expect("run id");

    // Replaying an enqueue while the pending tick is live collapses onto it.
    for attempt in 0..2 {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let created = enqueue_workflow_node_tx(&mut tx, seeded.tenant, run_id, 0)
            .await
            .expect("enqueue a tick");
        tx.commit().await.expect("commit");
        assert!(
            created.is_none(),
            "replay {attempt} collapses onto the pending tick"
        );
    }
    let total: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'workflow.node' AND dedupe_key LIKE $2",
    )
    .bind(seeded.tenant_id)
    .bind(format!("{run_id}:tick:%"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count ticks");
    assert_eq!(total, 1, "one live tick row");

    // While the caller's tick is running, the first enqueue makes a distinct successor and a
    // replay of the same enqueue collapses onto that pending successor.
    let (_tick, running_key) = ql_claim_tick(&pg, run_id).await;
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let first = enqueue_workflow_node_tx(&mut tx, seeded.tenant, run_id, 0)
        .await
        .expect("enqueue the successor");
    tx.commit().await.expect("commit");
    let first = first.expect("the running tick's enqueue inserts a distinct successor");
    let first_key: String = sqlx::query_scalar("SELECT dedupe_key FROM job WHERE id = $1")
        .bind(first)
        .fetch_one(&pg.super_pool)
        .await
        .expect("successor key");
    assert_ne!(first_key, running_key);

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let replay = enqueue_workflow_node_tx(&mut tx, seeded.tenant, run_id, 0)
        .await
        .expect("replay the enqueue");
    tx.commit().await.expect("commit");
    assert!(
        replay.is_none(),
        "the replay collapses onto the pending successor"
    );

    let pending = ql_pending_ticks(&pg, run_id).await;
    assert_eq!(
        pending.len(),
        1,
        "exactly one pending successor: {pending:?}"
    );
    assert_eq!(pending[0].1, first_key);
    let total: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'workflow.node' AND dedupe_key LIKE $2",
    )
    .bind(seeded.tenant_id)
    .bind(format!("{run_id}:tick:%"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count ticks");
    assert_eq!(total, 2, "the running tick and its one successor");
}

/// Overlapping running ticks (the previous tick still `running` while the next re-arms) must
/// still produce exactly one pending successor and let the run advance.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn overlapping_running_ticks_rearm_one_successor() {
    let (pg, seeded, running) = fixture().await;
    let (project_id, card_id) = project_and_card(&running).await;
    ql_child_process(&running, "ql-overlap-child").await;
    let workflow_id = ql_procedure_workflow(&running, "ql.overlap", "ql-overlap-child").await;
    let (status, body) = running
        .invoke(
            "workflow_runs.start",
            QL_TOKEN,
            json!({"workflow_id": workflow_id, "project_id": project_id, "card_id": card_id}),
            None,
            None,
            Some("rid-ql-overlap"),
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id = Uuid::parse_str(&id_of(output(&body), "id")).expect("run id");

    // Tick 0 starts the child and re-arms tick 1; leave tick 0 `running` as a worker finishing
    // its job row would.
    let (tick0, tick0_key) = ql_claim_tick(&pg, run_id).await;
    conveyor_actions::workflow::node::execute_node(&pg.runtime, seeded.tenant, "conveyor", run_id)
        .await
        .unwrap_or_else(|failure| panic!("tick 0: {}", failure.message));
    let pending = ql_pending_ticks(&pg, run_id).await;
    assert_eq!(pending.len(), 1, "one successor tick: {pending:?}");
    assert_ne!(pending[0].1, tick0_key);
    let tick1_key = pending[0].1.clone();

    // Tick 1 is claimed while tick 0 is still `running`.
    let (tick1, claimed_key) = ql_claim_tick(&pg, run_id).await;
    assert_eq!(claimed_key, tick1_key);
    let running_ticks: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE kind = 'workflow.node' AND status = 'running' AND dedupe_key LIKE $1",
    )
    .bind(format!("{run_id}:tick:%"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count running ticks");
    assert_eq!(running_ticks, 2, "tick 0 and tick 1 are both running");

    // Tick 1 polls the live child and re-arms: two running ticks must not suppress the successor.
    conveyor_actions::workflow::node::execute_node(&pg.runtime, seeded.tenant, "conveyor", run_id)
        .await
        .unwrap_or_else(|failure| panic!("tick 1: {}", failure.message));
    let pending = ql_pending_ticks(&pg, run_id).await;
    assert_eq!(
        pending.len(),
        1,
        "exactly one pending successor despite overlapping running ticks: {pending:?}"
    );
    assert_ne!(pending[0].1, tick0_key);
    assert_ne!(pending[0].1, tick1_key);

    ql_finish_tick(&pg, tick0).await;
    ql_finish_tick(&pg, tick1).await;

    // Finish the child; the run advances to succeeded through the successor.
    let child_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM run
          WHERE tenant_id = $1 AND parent_run_id = $2
          ORDER BY created_at, id LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the procedure child run");
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        child_id,
        1,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("child step: {}", failure.message));

    for pass in 0..2 {
        let (tick, _) = ql_claim_tick(&pg, run_id).await;
        conveyor_actions::workflow::node::execute_node(
            &pg.runtime,
            seeded.tenant,
            "conveyor",
            run_id,
        )
        .await
        .unwrap_or_else(|failure| panic!("settling tick {pass}: {}", failure.message));
        ql_finish_tick(&pg, tick).await;
    }
    let run_status: String = sqlx::query_scalar("SELECT status FROM run WHERE id = $1")
        .bind(run_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("run status");
    assert_eq!(
        run_status, "succeeded",
        "the run advanced when the child finished"
    );
}

/// Issue #2601: `workflow_runs.start` is a ROOT start seam, so a card carrying a WBS node of
/// another project is refused `409 project_mismatch` before any run row, trace step or tick.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_root_workflow_run_refuses_card_node_project_mismatch() {
    let (pg, seeded, running) = fixture().await;
    let workflow_id = published_workflow(&running).await;

    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Workflow mismatch A {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_a = id_of(output(&created), "id");
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Workflow mismatch B {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_b = id_of(output(&created), "id");

    let (status, node) = running
        .invoke(
            "wbs.create",
            "dev:alice",
            json!({
                "project_id": project_b,
                "kind": "deliverable",
                "title": "Project B deliverable",
                "business_value": 1,
                "time_criticality": 0,
                "risk_reduction": 0,
                "job_size": 1,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{node}");
    let node_id = id_of(output(&node), "id");

    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project_a}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_a = id_of(&output(&view)["boards"][0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board_a}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lane_a = id_of(&output(&board)["lists"][1]["list"], "id");
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board_a,
                "list_id": lane_a,
                "name": "Project B work on project A's board",
                "card_type_code": "feature",
                "meta": {"wbs_node_id": node_id},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    let card_id = id_of(output(&card), "id");
    let card_uuid = Uuid::parse_str(&card_id).expect("card uuid");

    let (status, refused) = running
        .invoke(
            "workflow_runs.start",
            "dev:alice",
            json!({"workflow_id": workflow_id, "project_id": project_a, "card_id": card_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "the mismatch is refused: {refused}");
    assert_eq!(refused["type"], "project_mismatch", "{refused}");

    let runs: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND card_id = $2")
            .bind(seeded.tenant_id)
            .bind(card_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the card's runs");
    assert_eq!(runs, 0, "the refusal writes no run row");
}

/// @verify=GT6.4 — a paused project's workflow start, root process start and `runs.create` are
/// refused `409 project_not_active` naming the project as not active; none creates a run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn paused_project_workflow_start_refused() {
    let (pg, seeded, running) = fixture().await;
    let (project_id, card_id) = project_and_card(&running).await;
    let workflow_id = published_workflow(&running).await;

    let (status, paused) = running
        .invoke(
            "projects.pause",
            "dev:alice",
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{paused}");

    let sop = ql_sop(&running, "gt64.sop").await;
    let process_id = ql_create_process(
        &running,
        "gt64.process",
        json!([{
            "action": "cards.get",
            "procedure_id": sop,
            "input_template": {"id": "{{card.id}}"},
        }]),
    )
    .await;
    ql_publish_process(&running, &process_id).await;

    let (status, refused) = running
        .invoke(
            "workflow_runs.start",
            "dev:alice",
            json!({
                "workflow_id": &workflow_id,
                "project_id": &project_id,
                "card_id": &card_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "project_not_active", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("not active"),
        "{refused}"
    );

    let (status, refused) = running
        .invoke(
            "process_runs.start",
            "dev:alice",
            json!({"card_id": &card_id, "process_id": &process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "project_not_active", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("not active"),
        "{refused}"
    );

    // #2604 P3: `runs.create` shares the root-run gate, so it refuses the same paused project.
    let (status, refused) = running
        .invoke(
            "runs.create",
            "dev:alice",
            json!({"card_id": &card_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "project_not_active", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("not active"),
        "{refused}"
    );

    let runs: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND card_id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&card_id).expect("card uuid"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the card's runs");
    assert_eq!(runs, 0, "the refusals write no run row");
}

/// @verify=UF6.1 — a card-less `workflow_runs.start` of a published procedure-node workflow is
/// refused with the typed `card_id` refusal naming the workflow and the procedure phase, before
/// any run row; the same workflow starts when it is card-scoped.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn card_less_procedure_workflow_start_refused() {
    let (pg, seeded, running) = fixture().await;
    let (project_id, card_id) = project_and_card(&running).await;
    ql_child_process(&running, "uf61-child").await;
    let workflow_id = ql_procedure_workflow(&running, "uf61.flow", "uf61-child").await;

    let (status, refused) = running
        .invoke(
            "workflow_runs.start",
            QL_TOKEN,
            json!({"workflow_id": workflow_id, "project_id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["type"], "action-invalid-input", "{refused}");
    assert_eq!(refused["status"], 422, "{refused}");
    let errors = refused["errors"].as_array().expect("errors array");
    assert_eq!(errors.len(), 1, "{refused}");
    assert_eq!(errors[0]["field"], "card_id", "{refused}");
    assert_eq!(
        errors[0]["code"], "produce.procedure_requires_card",
        "{refused}"
    );
    let detail = errors[0]["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("uf61.flow"),
        "the refusal names the workflow: {refused}"
    );
    assert!(
        detail.contains("child"),
        "the refusal names the procedure phase: {refused}"
    );
    assert!(
        detail.contains("card_id"),
        "the refusal names the missing field: {refused}"
    );

    // The refusal precedes every write: no run row, trace step or tick.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (runs,): (i64,) = sqlx::query_as("SELECT count(*) FROM run WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("count runs");
    let (steps,): (i64,) = sqlx::query_as("SELECT count(*) FROM run_step WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("count steps");
    let (jobs,): (i64,) =
        sqlx::query_as("SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = 'workflow.node'")
            .bind(seeded.tenant_id)
            .fetch_one(&mut *tx)
            .await
            .expect("count ticks");
    tx.commit().await.expect("commit");
    assert_eq!(
        (runs, steps, jobs),
        (0, 0, 0),
        "a refused card-less procedure workflow start wrote run state"
    );

    // The same workflow starts when the run names a card.
    let (status, started) = running
        .invoke(
            "workflow_runs.start",
            QL_TOKEN,
            json!({
                "workflow_id": workflow_id,
                "project_id": project_id,
                "card_id": card_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{started}");
}

/// No workflow opens the project closure gate: a document that names it is not created, edited or
/// published, and a run of one stored with it fails without waiting for a gate that does not exist.
/// @verify=CLOSUREROUTE.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_workflow_node_does_not_open_the_closure_gate() {
    let (pg, seeded, running) = fixture().await;
    let (project_id, card_id) = project_and_card(&running).await;
    // The name is refused also where the tenant's catalogue carries it.
    sqlx::query(
        "INSERT INTO catalogue_entry (tenant_id, kind, code, label, meta)
         VALUES ($1, 'gate', 'closure', 'Closure', '{}'::jsonb)
         ON CONFLICT DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("seed the gate code");
    let definition = json!({
        "schema": 1,
        "nodes": [{"id": "close", "kind": "gate", "gate_kind": "closure"}],
        "edges": []
    });
    let refused = |(status, body): (u16, Value)| {
        assert_eq!(status, 422, "{body}");
        assert_eq!(body["type"], "closure_gate_internal", "{body}");
    };
    refused(
        running
            .invoke(
                "workflows.create",
                "dev:alice",
                json!({"key": "cap.close", "title": "Close", "definition": definition}),
                None,
                None,
                None,
            )
            .await,
    );

    let (status, created) = running
        .invoke(
            "workflows.create",
            "dev:alice",
            json!({"key": "cap.close", "title": "Close"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let draft = id_of(output(&created), "workflow_id");
    refused(
        running
            .invoke(
                "workflows.update",
                "dev:alice",
                json!({"workflow_id": draft, "definition": definition}),
                Some("1"),
                None,
                None,
            )
            .await,
    );
    let published = published_workflow(&running).await;
    for workflow in [&draft, &published] {
        sqlx::query("UPDATE workflow SET definition = $2 WHERE id = $1::uuid")
            .bind(workflow)
            .bind(&definition)
            .execute(&pg.super_pool)
            .await
            .expect("name the gate");
    }
    refused(
        running
            .invoke(
                "workflows.publish",
                "dev:alice",
                json!({"workflow_id": draft}),
                Some("1"),
                None,
                None,
            )
            .await,
    );

    let (status, body) = running
        .invoke(
            "workflow_runs.start",
            "dev:alice",
            json!({"workflow_id": published, "project_id": project_id, "card_id": card_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id = Uuid::parse_str(&id_of(output(&body), "id")).expect("uuid");
    let failure =
        conveyor_actions::workflow::node::execute_node(&pg.runtime, seeded.tenant, "dev", run_id)
            .await
            .expect_err("the node opens no gate");
    assert!(!failure.retryable, "{}", failure.message);
    let run_status = async || -> String {
        sqlx::query_scalar("SELECT status FROM run WHERE id = $1")
            .bind(run_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the run")
    };
    assert_eq!(run_status().await, "running", "the run waits for nothing");

    // The worker dead-letters a permanent failure, and its sweep fails the run.
    sqlx::query(
        "UPDATE job SET status = 'dead', attempts = max_attempts
          WHERE kind = 'workflow.node' AND dedupe_key LIKE $1",
    )
    .bind(format!("{run_id}:tick:%"))
    .execute(&pg.super_pool)
    .await
    .expect("dead-letter the tick");
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    conveyor_store::run::reap_dead_runs_tx(&mut tx, seeded.tenant)
        .await
        .expect("sweep");
    tx.commit().await.expect("commit");
    assert_eq!(run_status().await, "failed");
    let gates: i64 = sqlx::query_scalar("SELECT count(*) FROM approval WHERE run_id = $1")
        .bind(run_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the gates");
    assert_eq!(gates, 0);
}
