//! #1606 P2 — a repeated run signature stops re-buying the same failure.
//!
//! The live measurement this pins: 598 runs of `cap.kanban_coach.handle_error` on 23 cards,
//! **573 on one card in 27 minutes**, `run.attempt` walking 1…573, 594 failed and 0 succeeded.
//! The coach's error loop starts its process through `process_runs.start`, which writes a ROOT
//! run pinning the process on the card — the door this guard sits in.
//!
//! Real HTTP, real Postgres, the served router: the refusal must be the action's `409`
//! `run_repeat_exhausted`, not a store error rendered as a `500`.

#[path = "support/mod.rs"]
mod support;

use conveyor_store::begin_scoped;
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
            json!({"title": format!("Repeat guard {}", Uuid::now_v7().simple()),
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

/// Two publish-legal steps; nothing executes them in this harness.
fn two_steps() -> Value {
    json!([
        {"action": "cards.claim",
         "input_template": {"id": "{{card.id}}", "_version": "{{card.version}}"}},
        {"action": "cards.comment",
         "input_template": {"id": "{{card.id}}", "body": "run {{run.inputs.ticket}}"}}
    ])
}

async fn create_process(running: &support::Running, key: &str, sop: &str) -> String {
    let mut steps = two_steps();
    for step in steps.as_array_mut().expect("steps") {
        step["procedure_id"] = json!(sop);
    }
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({"key": key, "title": format!("Process {key}"),
                   "card_type_code": "feature", "steps": steps}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn publish(running: &support::Running, process: &str) {
    let (status, body) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": process}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

async fn start(running: &support::Running, card: &str, process_key: &str) -> (u16, Value) {
    let (status, _headers, body) = running
        .invoke_full(
            "process_runs.start",
            TOKEN,
            json!({"card_id": card, "process_key": process_key,
                   "inputs": {"ticket": "T-1"}}),
            None,
            None,
            None,
        )
        .await;
    (status, body)
}

/// Fail one started run through the store's own failure path, so `finished_at` is set exactly as
/// the live loop sets it (the window is anchored on it).
async fn fail(pg: &support::Pg, seeded: &support::Seeded, run: &str) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    conveyor_store::run::fail_run_tx(
        &mut tx,
        seeded.tenant,
        Uuid::parse_str(run).expect("run id"),
        Some("test.repeat"),
        Some("the same failure the guard exists for"),
    )
    .await
    .expect("fail the run");
    tx.commit().await.expect("commit");
}

async fn run_count(pg: &support::Pg, seeded: &support::Seeded, card: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*)::bigint FROM run WHERE tenant_id = $1 AND card_id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(card).expect("card id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the card's runs")
}

/// Five terminal failed runs of `process_key` on `card`, each through a real start and the
/// store's failure path.
async fn seed_failures(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    card: &str,
    process_key: &str,
) {
    for attempt in 1..=conveyor_store::run::RUN_REPEAT_MAX_FAILURES {
        let (status, body) = start(running, card, process_key).await;
        assert_eq!(status, 201, "start {attempt}: {body}");
        fail(pg, seeded, &text(output(&body), "id")).await;
    }
}

/// @verify=AGLW.2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_repeated_run_signature_is_refused() {
    let (pg, running, seeded) = fixture().await;
    let sop = support::publish_sop(&running, "repeat-guard-sop").await;
    let (board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let process = create_process(&running, "dev-repeat", &sop).await;
    publish(&running, &process).await;

    seed_failures(&pg, &seeded, &running, &card, "dev-repeat").await;
    let before = run_count(&pg, &seeded, &card).await;

    let (status, body) = start(&running, &card, "dev-repeat").await;
    assert_eq!(status, 409, "the sixth start is refused: {body}");
    assert_eq!(slug(&body), "run_repeat_exhausted", "{body}");
    assert!(
        body.to_string().contains("5 terminal failed runs"),
        "the refusal names the count it read: {body}"
    );
    assert_eq!(
        run_count(&pg, &seeded, &card).await,
        before,
        "a refused start writes no run row"
    );
}

/// @verify=AGLW.2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_window_and_the_process_scope_admit_a_new_run() {
    let (pg, running, seeded) = fixture().await;
    let sop = support::publish_sop(&running, "repeat-window-sop").await;
    let (board, lane) = board_and_lane(&running).await;

    // (a) The same card and process, after the window closes: admitted.
    let card = create_card(&running, &board, &lane).await;
    let process = create_process(&running, "dev-window", &sop).await;
    publish(&running, &process).await;
    seed_failures(&pg, &seeded, &running, &card, "dev-window").await;
    // Backdate BOTH timestamps: the guard anchors on `finished_at`, and this arm must not depend
    // on which of the two the implementation reads.
    sqlx::query(
        "UPDATE run SET created_at = now() - interval '2 hours',
                        finished_at = now() - interval '2 hours'
          WHERE tenant_id = $1 AND card_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card).expect("card id"))
    .execute(&pg.super_pool)
    .await
    .expect("backdate the failed runs");
    let (status, admitted) = start(&running, &card, "dev-window").await;
    assert_eq!(
        status, 201,
        "the window closed; the run is admitted: {admitted}"
    );

    // (b) The SAME card, a different process: five fresh failures of `dev-window` must not
    // refuse `dev-other`. The admitted run above is made terminal first — a live run would
    // refuse any second start through `uq_run_live`, masking the guard — and it is the first
    // of the five fresh failures; the backdated five are outside the window by now.
    fail(&pg, &seeded, &text(output(&admitted), "id")).await;
    for _ in 1..conveyor_store::run::RUN_REPEAT_MAX_FAILURES {
        let (status, body) = start(&running, &card, "dev-window").await;
        assert_eq!(status, 201, "a repeat under the cap is admitted: {body}");
        fail(&pg, &seeded, &text(output(&body), "id")).await;
    }
    let other = create_process(&running, "dev-other", &sop).await;
    publish(&running, &other).await;
    let (status, body) = start(&running, &card, "dev-other").await;
    assert_eq!(
        status, 201,
        "five failures of another process do not refuse this one: {body}"
    );
}
