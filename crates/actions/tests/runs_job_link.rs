//! #1317 (GEMBA-WALK U5) — `runs.get` names the job that drives the run.
//!
//! P3.1: a run whose `run.execute` job is claimed carries the job's id, status and deadline.
//! P3.2: a run with no matching job carries `null`, never a fabricated job, and still renders.

#[path = "support/mod.rs"]
mod support;

use conveyor_store::begin_scoped;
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

async fn board_and_lane(running: &support::Running) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Job link {}", Uuid::now_v7().simple()),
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
    (project_id, board_id, text(&lane["list"], "id"))
}

async fn create_card(running: &support::Running, board: &str, lane: &str) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Job link card {}", Uuid::now_v7().simple()),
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

/// Create one run from a fresh board and card; its `run.execute` job commits with it.
async fn create_run(pg: &support::Pg, anchor: &support::kata::Anchor) -> (support::Running, Uuid) {
    let running = support::Running::start(pg).await;
    let (_, board_id, lane_id) = board_and_lane(&running).await;
    let card_id = create_card(&running, &board_id, &lane_id).await;
    let (status, body) = running
        .invoke(
            "runs.create",
            "dev:alice",
            json!({
                "card_id": card_id,
                "job_binding_id": anchor.binding_id,
                "release_hash": anchor.release_hash,
                "inputs": {"limits": {"cost_budget_usd": 5.0}},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id = text(output(&body), "id")
        .parse::<Uuid>()
        .expect("the run id is a uuid");
    (running, run_id)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_driving_job_travels_with_the_run() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::anchor(&pg).await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let (running, run_id) = create_run(&pg, &anchor).await;

    // The run is queued, not yet worked: claiming the job is what makes a lease exist.
    let job = conveyor_store::jobs::claim_with(
        &pg.runtime,
        anchor.seeded.tenant,
        60,
        Some(&[conveyor_store::run::RUN_EXECUTE_KIND]),
    )
    .await
    .expect("claim")
    .expect("the run.execute job");

    let (status, detail) = running
        .invoke(
            "runs.get",
            "dev:alice",
            json!({"id": run_id.to_string()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{detail}");
    let job_out = &output(&detail)["job"];
    assert_eq!(job_out["id"], job.id.to_string(), "{detail}");
    assert_eq!(job_out["kind"], "run.execute", "{detail}");
    assert_eq!(job_out["status"], "running", "{detail}");
    assert_eq!(job_out["attempts"], 1, "{detail}");
    assert!(
        job_out["lease_until"].is_string(),
        "a claimed job carries its deadline: {detail}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_with_no_job_is_null_and_still_renders() {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::anchor(&pg).await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let (running, run_id) = create_run(&pg, &anchor).await;

    let mut tx = begin_scoped(&pg.runtime, anchor.seeded.tenant)
        .await
        .expect("scope");
    sqlx::query("DELETE FROM job WHERE kind = $1 AND dedupe_key = $2")
        .bind(conveyor_store::run::RUN_EXECUTE_KIND)
        .bind(conveyor_store::run::run_execute_dedupe_key(run_id))
        .execute(&mut *tx)
        .await
        .expect("remove the driving job");
    tx.commit().await.expect("commit");

    let (status, detail) = running
        .invoke(
            "runs.get",
            "dev:alice",
            json!({"id": run_id.to_string()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{detail}");
    assert!(
        output(&detail)["job"].is_null(),
        "a run with no job says null, never a fabricated one: {detail}"
    );
    assert_eq!(
        output(&detail)["run"]["id"],
        run_id.to_string(),
        "the run still renders: {detail}"
    );
    assert!(
        output(&detail)["steps"].is_array(),
        "the trace is still answered: {detail}"
    );
}
