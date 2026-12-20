//! #1577 — a converted BPMN gateway routes the run to the outcome's target.
//!
//! The converter carries a gateway's outcome→target map and the executor follows it, instead of
//! advancing linearly; an outcome with no target is refused at conversion, naming the gateway,
//! the flow and the fix.
//!
//! `cargo test -p conveyor-actions --test bpmn_gateway_routing`.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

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

fn slug(body: &Value) -> &str {
    body["type"]
        .as_str()
        .unwrap_or_else(|| panic!("no problem `type` in {body}"))
}

/// A project with its template board, and that board's `active` lane.
async fn board_and_lane(running: &support::Running) -> (String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": format!("Routing test {}", Uuid::now_v7().simple()), "project_type_code": "delivery"}),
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
            TOKEN,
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
            TOKEN,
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

async fn create_card(running: &support::Running, board: &str, lane: &str) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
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

async fn create_process(running: &support::Running, key: &str, sop: &str, steps: Value) -> String {
    let mut steps = steps;
    if let Some(items) = steps.as_array_mut() {
        for step in items {
            step["procedure_id"] = json!(sop);
        }
    }
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({"key": key, "title": format!("Process {key}"), "steps": steps}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn publish(running: &support::Running, id: &str) {
    let (status, body) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

async fn start(running: &support::Running, card: &str, key: &str) -> String {
    let (status, body) = running
        .invoke(
            "process_runs.start",
            TOKEN,
            json!({"card_id": card, "process_key": key, "inputs": {}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn execute(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    position: i32,
    attempt: i32,
) {
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        Uuid::parse_str(run).expect("run id"),
        position,
        attempt,
    )
    .await
    .unwrap_or_else(|failure| panic!("step {position}/{attempt} failed: {}", failure.message));
}

async fn run_status(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
) -> (String, Option<String>) {
    sqlx::query_as("SELECT status, error_class FROM run WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(run).expect("run id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the run row")
}

async fn seed_gate(pg: &support::Pg, tenant: conveyor_domain::TenantId, code: &str, meta: Value) {
    sqlx::query(
        "INSERT INTO catalogue_entry (tenant_id, kind, code, label, meta)
         VALUES ($1, 'gate', $2, 'Gate', $3)
         ON CONFLICT (tenant_id, kind, code) DO UPDATE SET meta = EXCLUDED.meta",
    )
    .bind(tenant.as_uuid())
    .bind(code)
    .bind(meta)
    .execute(&pg.super_pool)
    .await
    .expect("seed the gate code");
}

/// The newest process gate on a run: `(id, status, required_decisions, gate)`.
async fn approval_for(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
) -> Option<(Uuid, String, i32, String)> {
    sqlx::query_as(
        "SELECT id, status, required_decisions, gate FROM approval
          WHERE tenant_id = $1 AND run_id = $2 AND kind = 'process'
          ORDER BY created_at DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(run).expect("run id"))
    .fetch_optional(&pg.super_pool)
    .await
    .expect("the process gate")
}

async fn decide(running: &support::Running, approval: Uuid, decision: &str) -> (u16, Value) {
    running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval, "decision": decision}),
            None,
            None,
            None,
        )
        .await
}

/// Live (`pending`/`running`) jobs for one step attempt.
async fn live_jobs(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    position: i32,
    attempt: i32,
) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'process.step'
            AND payload->>'run_id' = $2
            AND payload->>'position' = $3
            AND payload->>'attempt' = $4
            AND status IN ('pending', 'running')",
    )
    .bind(seeded.tenant_id)
    .bind(run)
    .bind(position.to_string())
    .bind(attempt.to_string())
    .fetch_one(&pg.super_pool)
    .await
    .expect("live job count")
}

async fn ingest(running: &support::Running, key: &str, diagram: &str) -> (u16, Value) {
    running
        .invoke(
            "procedures.ingest_process",
            TOKEN,
            json!({
                "title": "Routing diagram",
                "process_key": key,
                "source_key": format!("{key}-bpmn"),
                "source": {
                    "kind": "bpmn",
                    "media_type": "application/xml",
                    "filename": "process.bpmn",
                    "text": diagram,
                },
            }),
            None,
            None,
            None,
        )
        .await
}

/// @verify=bpmn-outcome-routes — the approved outcome routes to its declared target, not the
/// linear next position.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn outcome_routes_to_target() {
    let (pg, running, seeded) = fixture().await;
    let sop = support::publish_sop(&running, "bpmn-routing-sop").await;
    seed_gate(&pg, seeded.tenant, "bpmn_gateway", json!({})).await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let process = create_process(
        &running,
        "bpmn-routing",
        &sop,
        json!([
            {"gate_kind": "bpmn_gateway", "input_template": {"id": "{{card.id}}"}},
            {"action": "cards.get", "input_template": {"id": "{{card.id}}"}},
            {"action": "cards.get", "input_template": {"id": "{{card.id}}"}}
        ]),
    )
    .await;
    // The converter writes this map; the test sets it on the frozen process directly. The
    // approved target is 3 and the rejected target is 2, so a linear chain would go to 2.
    sqlx::query("UPDATE process_step SET routing = $2 WHERE process_id = $1 AND position = 1")
        .bind(Uuid::parse_str(&process).expect("process id"))
        .bind(json!({
            "outcomes": {"approved": {"position": 3}, "rejected": {"position": 2}},
            "default": null,
            "max_traversals": 20
        }))
        .execute(&pg.super_pool)
        .await
        .expect("the gateway routing");
    publish(&running, &process).await;
    // The published version must carry the routing the draft declared.
    let published: Vec<(i32, Value)> = sqlx::query_as(
        "SELECT s.position, s.routing FROM process p JOIN process_step s ON s.process_id = p.id
          WHERE p.key = 'bpmn-routing' AND p.status = 'published' ORDER BY s.position",
    )
    .fetch_all(&pg.super_pool)
    .await
    .expect("the published steps");
    assert_eq!(
        published[0].1["outcomes"]["approved"]["position"], 3,
        "the published gateway carries the routing: {published:?}"
    );
    let run = start(&running, &card, "bpmn-routing").await;

    // The gate parks before it is claimed; consume the park job so the resume's own slot is the
    // one left live (the direct `execute_step` call stands in for the worker).
    execute(&pg, &seeded, &run, 1, 1).await;
    assert_eq!(run_status(&pg, &seeded, &run).await.0, "waiting_approval");
    sqlx::query(
        "UPDATE job SET status = 'succeeded'
          WHERE tenant_id = $1 AND kind = 'process.step' AND dedupe_key = $2",
    )
    .bind(seeded.tenant_id)
    .bind(format!("{run}:1:1"))
    .execute(&pg.super_pool)
    .await
    .expect("the park job is consumed");

    let (approval, _, quorum, _) = approval_for(&pg, &seeded, &run)
        .await
        .expect("the gate was opened");
    assert_eq!(quorum, 1);
    let (status, body) = decide(&running, approval, "approve").await;
    assert_eq!(status, 200, "{body}");

    execute(&pg, &seeded, &run, 1, 1).await;

    let run_state = run_status(&pg, &seeded, &run).await;
    let step_state: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT status, error FROM run_step WHERE run_id = $1 AND position = 1 AND attempt = 1",
    )
    .bind(Uuid::parse_str(&run).expect("run id"))
    .fetch_optional(&pg.super_pool)
    .await
    .expect("the gate step row");
    let jobs: Vec<(String, String)> = sqlx::query_as(
        "SELECT payload->>'position', status FROM job WHERE tenant_id = $1 AND kind = 'process.step'
          AND payload->>'run_id' = $2 ORDER BY created_at",
    )
    .bind(seeded.tenant_id)
    .bind(&run)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the step jobs");
    assert_eq!(
        live_jobs(&pg, &seeded, &run, 3, 1).await,
        1,
        "the approved outcome routes to its declared target (position 3): run={run_state:?} \
         step={step_state:?} jobs={jobs:?}"
    );
    assert_eq!(
        live_jobs(&pg, &seeded, &run, 2, 1).await,
        0,
        "the linear next position is not enqueued for a routed gateway"
    );
    assert_eq!(run_status(&pg, &seeded, &run).await.0, "running");
}

/// @verify=bpmn-missing-target-refused — an outcome that points at no element is refused at
/// conversion, naming the fix.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn outcome_without_target_is_refused() {
    let (_pg, running, _seeded) = fixture().await;
    const DIAGRAM: &str = r#"<definitions>
  <process id="gap" name="Gap">
    <startEvent id="start"/>
    <exclusiveGateway id="gate_1" name="Stock?"/>
    <task id="yes" name="Reserve"/>
    <task id="no" name="Back-order"/>
    <sequenceFlow id="flow_1" sourceRef="start" targetRef="gate_1"/>
    <sequenceFlow id="flow_2" name="yes" sourceRef="gate_1" targetRef="yes"/>
    <sequenceFlow id="flow_3" name="no" sourceRef="gate_1" targetRef="outside"/>
  </process>
</definitions>"#;
    let (status, body) = ingest(&running, "gap-handling", DIAGRAM).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(slug(&body), "converter.invalid", "{body}");
    let detail = body["detail"]
        .as_str()
        .unwrap_or_else(|| panic!("no detail in {body}"));
    assert!(
        detail.contains("gate_1") && detail.contains("flow_3") && detail.contains("existing id"),
        "the refusal names the gateway, the flow and the fix: {detail}"
    );
}
