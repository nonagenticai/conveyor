//! conveyor#1453 P1 — the gate-open presence pointer (`docs/design/GEMBA-WALK-SPEC.md` §5).
//!
//! A gated step parks its run at `waiting_approval` before the step is claimed. The
//! `presence.changed` pointer must commit in the same transaction as that run transition, and
//! `presence.list` must tell the same story, so a HUD shows the queue truth instead of a silent
//! stream. The tests drive the real executor, the real gate and the real read model.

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
            json!({"title": format!("Presence gate {}", Uuid::now_v7().simple()),
                   "project_type_code": "delivery"}),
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

/// A gate code in the tenant's catalogue, with the meta the executor reads.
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

/// The newest `presence.changed` pointer for one run, read through the tenant scope the event
/// stream itself uses.
async fn presence_pointer(pg: &support::Pg, seeded: &support::Seeded, run: &str) -> Value {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the event read");
    let payload: Value = sqlx::query_scalar(
        "SELECT payload FROM event
          WHERE tenant_id = $1 AND topic = $2 AND type = 'presence.changed'
            AND aggregate_id = $3
          ORDER BY seq DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(format!("presence:{}", seeded.tenant_id))
    .bind(Uuid::parse_str(run).expect("run id"))
    .fetch_one(&mut *tx)
    .await
    .expect("the gate-open presence pointer");
    tx.commit().await.expect("commit the event read");
    payload
}

/// P1 / live-record-contract.1 — a run parked at an approval gate appears on the tenant stream
/// with `status = waiting_approval` and `working = false`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_parked_at_a_gate_appears_on_the_tenant_stream() {
    let (pg, running, seeded) = fixture().await;
    let sop = support::publish_sop(&running, "presence-gate-sop").await;
    seed_gate(
        &pg,
        seeded.tenant,
        "human_approval",
        json!({"dual_control": true}),
    )
    .await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let process = create_process(
        &running,
        "dev-presence-gate",
        &sop,
        json!([
            {"gate_kind": "human_approval", "input_template": {"id": "{{card.id}}"}},
            {"action": "cards.get", "input_template": {"id": "{{card.id}}"}}
        ]),
    )
    .await;
    publish(&running, &process).await;
    let run = start(&running, &card, "dev-presence-gate", json!({})).await;

    execute(&pg, &seeded, &run, 1, 1).await;

    let payload = presence_pointer(&pg, &seeded, &run).await;
    assert_eq!(payload["run_id"], json!(run), "{payload}");
    assert_eq!(payload["status"], "waiting_approval", "{payload}");
    assert_eq!(
        payload["working"], false,
        "a parked run is not working: {payload}"
    );

    running.shutdown().await;
}

/// P1 / live-record-contract.2 — the stream and `presence.list` agree after the gate opens.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_stream_and_the_read_model_agree_after_the_gate_opens() {
    let (pg, running, seeded) = fixture().await;
    let sop = support::publish_sop(&running, "presence-gate-read-sop").await;
    seed_gate(
        &pg,
        seeded.tenant,
        "human_approval",
        json!({"dual_control": true}),
    )
    .await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let process = create_process(
        &running,
        "dev-presence-read",
        &sop,
        json!([
            {"gate_kind": "human_approval", "input_template": {"id": "{{card.id}}"}},
            {"action": "cards.get", "input_template": {"id": "{{card.id}}"}}
        ]),
    )
    .await;
    publish(&running, &process).await;
    let run = start(&running, &card, "dev-presence-read", json!({})).await;

    execute(&pg, &seeded, &run, 1, 1).await;

    let payload = presence_pointer(&pg, &seeded, &run).await;
    assert_eq!(payload["status"], "waiting_approval", "{payload}");

    let (status, body) = running
        .invoke("presence.list", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let item = output(&body)["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["run_id"] == json!(run))
        .unwrap_or_else(|| panic!("the parked run is live in presence.list: {body}"));
    assert_eq!(item["status"], "waiting_approval", "{item}");
    assert_eq!(
        item["working"], payload["working"],
        "the stream and the read model cannot disagree: {item} vs {payload}"
    );

    running.shutdown().await;
}
