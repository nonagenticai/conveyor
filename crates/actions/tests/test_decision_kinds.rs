//! #2181 — the decisions the approvals panel offers execute server-side.
//!
//! @verify=ADP.P1.1 rework on a process gate re-runs the gated step
//! @verify=ADP.P1.2 rework on a workflow gate is refused and the run is unchanged
//! @verify=ADP.P2.1 delegate records under the published decision document's authority
//! @verify=ADP.P3.1 an unknown `allowed_decisions` value is refused at request time
//!
//! `cargo test -p conveyor-actions --test test_decision_kinds`.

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

/// A project with its template board, and that board's `active` lane.
async fn board_and_lane(running: &support::Running) -> (String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": format!("Decision test {}", Uuid::now_v7().simple()), "project_type_code": "delivery"}),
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

async fn start(running: &support::Running, card: &str, key: &str, inputs: Value) -> String {
    let (status, body) = running
        .invoke(
            "process_runs.start",
            TOKEN,
            json!({"card_id": card, "process_key": key, "inputs": inputs}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// Run one step attempt exactly as the worker's `process.step` arm does.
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

async fn gates_for(pg: &support::Pg, seeded: &support::Seeded, run: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM approval
          WHERE tenant_id = $1 AND run_id = $2 AND kind = 'process'",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(run).expect("run id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("gate count")
}

async fn decide(running: &support::Running, approval: Uuid, decision: &str) -> (u16, Value) {
    decide_with_delegation(running, approval, decision, None).await
}

async fn decide_with_delegation(
    running: &support::Running,
    approval: Uuid,
    decision: &str,
    delegation_ref: Option<Uuid>,
) -> (u16, Value) {
    let mut input = json!({"approval_id": approval, "decision": decision});
    if let Some(reference) = delegation_ref {
        input["delegation_ref"] = json!(reference);
    }
    running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            input,
            None,
            None,
            None,
        )
        .await
}

async fn step_row(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    position: i32,
    attempt: i32,
) -> (String, Option<String>) {
    sqlx::query_as(
        "SELECT status, error FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = $3 AND attempt = $4",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(run).expect("run id"))
    .bind(position)
    .bind(attempt)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the run_step row")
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

/// A process run whose single gate step waits at a pending approval.
async fn parked_run(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    key: &str,
    steps: Value,
) -> (String, Uuid) {
    let sop = support::publish_sop(running, "process-step-sop").await;
    seed_gate(pg, seeded.tenant, "human_approval", json!({})).await;
    let (board, lane) = board_and_lane(running).await;
    let card = create_card(running, &board, &lane).await;
    let process = create_process(running, key, &sop, steps).await;
    publish(running, &process).await;
    let run = start(running, &card, key, json!({})).await;
    execute(pg, seeded, &run, 1, 1).await;
    let (approval, _, _, _) = approval_for(pg, seeded, &run)
        .await
        .expect("the gate was opened");
    (run, approval)
}

// @verify=ADP.P1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rework_on_a_process_gate_reruns_the_gated_step() {
    let (pg, running, seeded) = fixture().await;
    // The step declares no `on_result`, so the default is `fail` — proving rework forces the
    // retry rather than riding the step's own policy.
    let (run, approval) = parked_run(
        &pg,
        &running,
        &seeded,
        "dev-rework",
        json!([{"gate_kind": "human_approval",
                "input_template": {"id": "{{card.id}}"},
                "max_attempts": 2}]),
    )
    .await;

    let (status, body) = decide(&running, approval, "rework").await;
    assert_eq!(status, 200, "{body}");

    let (decision, via): (String, Value) = sqlx::query_as(
        "SELECT decision, via FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(approval)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the recorded decision");
    assert_eq!(decision, "reject", "the row keeps the quorum vocabulary");

    assert_eq!(via["decision"], "rework", "via keeps the offered decision");

    let (first, error) = step_row(&pg, &seeded, &run, 1, 1).await;
    assert_eq!(first, "failed", "the step is recorded for a retry");
    assert!(
        error
            .as_deref()
            .is_some_and(|error| error.contains("process.gate_rework")),
        "the rework reason is kept on the row, got {error:?}"
    );
    let (second, _) = step_row(&pg, &seeded, &run, 1, 2).await;
    assert_eq!(second, "queued", "a new attempt is enqueued");
    let (run_state, run_error) = run_status(&pg, &seeded, &run).await;
    assert_eq!(run_state, "running", "the run does not settle as failed");
    assert_eq!(run_error, None);
    assert_eq!(live_jobs(&pg, &seeded, &run, 1, 2).await, 1);

    // The retry genuinely re-runs: attempt 2 re-enters the same gate.
    execute(&pg, &seeded, &run, 1, 2).await;
    assert_eq!(gates_for(&pg, &seeded, &run).await, 2);
}

// @verify=ADP.P1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rework_on_a_workflow_gate_is_refused_with_the_runs_state_unchanged() {
    let (pg, running, seeded) = fixture().await;
    // A real run parked at a gate; the refusal is keyed on the gate's kind, which the workflow
    // executor fixes at open, so a `workflow` row is exactly the workflow executor's own gate
    // shape.
    let (run, _process_gate) = parked_run(
        &pg,
        &running,
        &seeded,
        "dev-workflow-rework",
        json!([{"gate_kind": "human_approval",
                "input_template": {"id": "{{card.id}}"}}]),
    )
    .await;
    let before = run_status(&pg, &seeded, &run).await.0;
    let workflow_gate: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, run_id, gate, kind)
         VALUES ($1, $2, 'workflow_approval', 'workflow') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&run).expect("run id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the workflow gate row");

    let (status, body) = decide(&running, workflow_gate, "rework").await;
    assert!(
        (400..500).contains(&status),
        "the server refuses rework on a workflow gate, got {status}: {body}"
    );
    let detail = body.to_string();
    assert!(
        detail.contains("rework") && detail.contains("workflow gate"),
        "the refusal names rework and workflow gates: {body}"
    );

    let gate_status: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(workflow_gate)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the gate row");
    assert_eq!(gate_status, "pending", "the gate is untouched");
    let decisions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_decision WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(workflow_gate)
    .fetch_one(&pg.super_pool)
    .await
    .expect("decision count");
    assert_eq!(decisions, 0, "a refused rework writes no decision row");
    assert_eq!(
        run_status(&pg, &seeded, &run).await.0,
        before,
        "the run's state is unchanged"
    );
}

// @verify=ADP.P2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn delegate_records_under_the_published_decision_documents_authority() {
    let (pg, running, seeded) = fixture().await;
    let (run, approval) = parked_run(
        &pg,
        &running,
        &seeded,
        "dev-delegate",
        json!([{"gate_kind": "human_approval",
                "input_template": {"id": "{{card.id}}"}}]),
    )
    .await;
    // The published decision document is the authority the delegate acts under.
    let document: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, category, published_at)
         VALUES ($1, 'Owner decision: the reviewer may delegate', 'decision', now())
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the published decision document");

    // A reference that fails the document's validation refuses the decision and leaves no row.
    let (status, body) =
        decide_with_delegation(&running, approval, "delegate", Some(Uuid::now_v7())).await;
    assert!(
        (400..500).contains(&status),
        "an unknown delegation is refused, got {status}: {body}"
    );
    assert!(
        body.to_string().contains("delegation_ref"),
        "the refusal names the invalid reference: {body}"
    );
    assert_eq!(
        approval_for(&pg, &seeded, &run).await.map(|row| row.1),
        Some("pending".to_owned()),
        "the gate is still pending"
    );

    let (status, body) =
        decide_with_delegation(&running, approval, "delegate", Some(document)).await;
    assert_eq!(status, 200, "{body}");

    let (decision, decided_by_kind, via): (String, String, Value) = sqlx::query_as(
        "SELECT decision, decided_by_kind, via FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(approval)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the recorded decision");
    assert_eq!(decision, "approve", "a delegate counts towards the quorum");
    assert_eq!(decided_by_kind, "rule", "the rule acted under the document");
    assert_eq!(via["delegation_ref"], document.to_string());
    assert_eq!(via["decision"], "delegate");
    assert_eq!(
        approval_for(&pg, &seeded, &run).await.map(|row| row.1),
        Some("approved".to_owned())
    );
    assert_eq!(run_status(&pg, &seeded, &run).await.0, "running");
}

// @verify=ADP.P3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unknown_allowed_decision_is_refused_at_request_time() {
    let (pg, running, seeded) = fixture().await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;

    let (status, body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "card_id": card,
                "gate": "design_review",
                "kind": "question",
                "allowed_decisions": ["approve", "teleport"],
            }),
            None,
            None,
            None,
        )
        .await;
    assert!(
        (400..500).contains(&status),
        "an unknown decision is refused at request time, got {status}: {body}"
    );
    assert!(
        body.to_string().contains("unknown decision"),
        "the refusal names the unknown value: {body}"
    );
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1 AND card_id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&card).expect("card id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("approval count");
    assert_eq!(rows, 0, "no approval row carries the unvalidated value");

    // The server's whole vocabulary is accepted — request time and decision time agree.
    let (status, body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "card_id": card,
                "gate": "design_review",
                "kind": "question",
                "allowed_decisions": ["approve", "reject", "rework", "delegate"],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["allowed_decisions"],
        json!(["approve", "reject", "rework", "delegate"])
    );
}
