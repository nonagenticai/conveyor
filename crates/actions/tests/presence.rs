//! conveyor#1259 P2.1 — `presence.list`, the tenant's live-run read
//! (`docs/design/GEMBA-WALK-PRESENCE.md` §1).
//!
//! Presence is computed from the `run` row and the driving `run.execute` job's lease, never
//! stored: these tests drive the real actions and the real queue, and a worker's claim is the
//! only fixture seam. One running run is `working`; a queued run of the same tenant is listed
//! with `working = false` and its own status, so the HUD can say *waiting*, not *idle*.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};
use uuid::Uuid;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::kata::Anchor, support::Running) {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::anchor(&pg).await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let running = support::Running::start(&pg).await;
    (pg, anchor, running)
}

async fn board_and_lane(running: &support::Running) -> (String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Presence {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let (_, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    let board_id = text(&output(&view)["boards"][0], "id");
    let (_, board) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    (board_id, text(&lane["list"], "id"))
}

async fn create_card(running: &support::Running, board_id: &str, lane_id: &str) -> String {
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board_id,
                "list_id": lane_id,
                "name": format!("Presence card {}", Uuid::now_v7().simple()),
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    text(output(&card), "id")
}

async fn create_run(
    running: &support::Running,
    card_id: &str,
    anchor: &support::kata::Anchor,
) -> String {
    let (status, body) = running
        .invoke(
            "runs.create",
            "dev:alice",
            json!({
                "card_id": card_id,
                "job_binding_id": anchor.binding_id,
                "release_hash": anchor.release_hash,
                // A model-calling run needs its declared spend ceiling (§7.5, D45).
                "inputs": {"limits": {"cost_budget_usd": 5.0}},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "runs.create: {body}");
    text(output(&body), "id")
}

async fn start_run(running: &support::Running, run_id: &str) {
    let (status, started) = running
        .invoke(
            "runs.start",
            "dev:alice",
            json!({"id": run_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "runs.start: {started}");
    assert_eq!(output(&started)["status"], "running");
}

/// Lease the run's driving job exactly as a worker's claim would.
///
/// `working` is the lease, not the status (design §1): without this claim a `running` run
/// still reads `working = false`. The claim is the real queue's, not a fixture write.
async fn claim_run_job(pg: &support::Pg, tenant: conveyor_domain::TenantId, run_id: &str) {
    let want = format!("run:{run_id}");
    for _ in 0..10 {
        let job = conveyor_store::jobs::claim_with(&pg.runtime, tenant, 60, Some(&["run.execute"]))
            .await
            .expect("claim a run.execute job");
        let Some(job) = job else {
            panic!("no run.execute job to claim for {want}");
        };
        if job.dedupe_key == want {
            return;
        }
    }
    panic!("never claimed {want}");
}

async fn read_presence(running: &support::Running) -> Value {
    let (status, body) = running
        .invoke("presence.list", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "presence.list: {body}");
    output(&body).clone()
}

#[tokio::test]
/// @verify=P11.4.3
async fn presence_names_the_working_run_and_reports_the_queued_one_as_not_working() {
    let (pg, anchor, running) = fixture().await;
    let (board_id, lane_id) = board_and_lane(&running).await;
    let working_card = create_card(&running, &board_id, &lane_id).await;
    let idle_card = create_card(&running, &board_id, &lane_id).await;

    let working_run = create_run(&running, &working_card, &anchor).await;
    claim_run_job(&pg, anchor.seeded.tenant, &working_run).await;
    start_run(&running, &working_run).await;

    // Created AFTER the claim, so the working run's job is the leased one and the queued run
    // has a pending job with no lease.
    let queued_run = create_run(&running, &idle_card, &anchor).await;

    let presence = read_presence(&running).await;
    assert_eq!(presence["long_running_after_s"], 600, "{presence}");
    let items = presence["items"]
        .as_array()
        .unwrap_or_else(|| panic!("items: {presence}"));

    let working = items
        .iter()
        .find(|item| item["run_id"] == working_run.as_str())
        .unwrap_or_else(|| panic!("the running run is missing: {presence}"));
    assert_eq!(working["status"], "running", "{working}");
    assert_eq!(working["working"], true, "{working}");
    assert_eq!(working["agent"], "Kata facilitator");
    assert_eq!(
        working["job_binding_id"],
        json!(anchor.binding_id.to_string()),
        "{working}"
    );
    assert_eq!(working["executor_kind"], "internal_agent", "{working}");
    assert!(working["lease_until"].is_string(), "{working}");
    assert!(working["started_at"].is_string(), "{working}");
    assert_eq!(working["long_running"], false, "{working}");

    let queued = items
        .iter()
        .find(|item| item["run_id"] == queued_run.as_str())
        .unwrap_or_else(|| panic!("the queued run is missing: {presence}"));
    assert_eq!(queued["status"], "queued", "{queued}");
    assert_eq!(
        queued["working"], false,
        "a queued run is waiting, never working: {queued}"
    );
    assert!(queued["lease_until"].is_null(), "{queued}");
    assert!(queued["started_at"].is_null(), "{queued}");

    running.shutdown().await;
}

#[tokio::test]
async fn presence_reads_the_long_running_threshold_from_the_tenant_config() {
    let (pg, anchor, running) = fixture().await;
    let (board_id, lane_id) = board_and_lane(&running).await;
    let card = create_card(&running, &board_id, &lane_id).await;
    let run = create_run(&running, &card, &anchor).await;
    claim_run_job(&pg, anchor.seeded.tenant, &run).await;
    start_run(&running, &run).await;

    // The threshold is tenant configuration, never a client constant (design §1). One second
    // beside a run started two seconds ago is the smallest deterministic window.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, anchor.seeded.tenant)
        .await
        .expect("scope the tenant config write");
    // A jsonb merge, not `jsonb_set` on the two-element path: `jsonb_set` does not create a
    // missing INTERMEDIATE object, so that spelling silently leaves the settings untouched.
    let updated = conveyor_actions::sqlx::query(
        "UPDATE tenant
            SET settings = settings || '{\"presence\": {\"long_running_after_s\": 1}}'::jsonb
          WHERE id = $1",
    )
    .bind(anchor.seeded.tenant_id)
    .execute(&mut *tx)
    .await
    .expect("set the tenant's presence threshold");
    assert_eq!(
        updated.rows_affected(),
        1,
        "the tenant's settings were written"
    );
    conveyor_actions::sqlx::query(
        "UPDATE run SET started_at = now() - interval '2 seconds'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(anchor.seeded.tenant_id)
    .bind(Uuid::parse_str(&run).expect("a run uuid"))
    .execute(&mut *tx)
    .await
    .expect("backdate the running run");
    tx.commit().await.expect("commit the fixture");

    let presence = read_presence(&running).await;
    assert_eq!(
        presence["long_running_after_s"], 1,
        "the threshold is the tenant's, not 600: {presence}"
    );
    let item = presence["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["run_id"] == run.as_str())
        .expect("the live run");
    assert_eq!(item["long_running"], true, "{item}");
    assert_eq!(item["working"], true, "{item}");

    running.shutdown().await;
}
