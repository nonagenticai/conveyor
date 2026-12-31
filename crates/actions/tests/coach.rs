//! T4 — the kanban coach (SPEC_V2 §6.2 · §10.4; issue #75).
//!
//! Every test drives the real handlers and the real registry against a real Postgres, then
//! asserts on rows — never on a return value alone. The ten scenarios are the issue's:
//!
//! P1.1 one interruption, one coach card, one triage, one remedy · P1.2 the closed sets refuse ·
//! P1.3 a low-confidence triage routes to `ask` and a human gate · P2.1 a repeat signature
//! escalates · P2.2 an escalated signature is not retried · P3.1 a failed coach run never opens
//! a coach card · P3.2 no further `err.card` job exists · P4.1 a systemic class opens one kata ·
//! P4.2 a transient class opens none.
//!
//! Most tests publish a stand-in process and call `coach.triage` / `coach.remedy` directly. The
//! seeded `cap.kanban_coach.handle_error.v2` is exercised end to end by
//! `the_seeded_coach_process_yields_one_card_one_triage_and_one_remedy`: it is applied from the
//! shipped catalogue, started by `err.card`, its agent step is driven through the real step
//! executor against a stub inference router, and its computed step writes the remedy.
//!
//! `coach.remedy` is applied, not just recorded: `retry` starts the failed process again,
//! `repull` queues the board's `wip.pull`, `move` / `block` move the card through `cards.move`,
//! and `ask` opens the one approval that carries the question. A failed effect rolls the remedy back.

use crate::support;

use std::sync::{Arc, Mutex};

use rust_decimal::Decimal;
use serde_json::{Value, json};
use uuid::Uuid;

use conveyor_domain::ListKind;

const TOKEN: &str = "dev:alice";
const APP_KEY: &str = "conveyor";

/// @verify=TESTORDER.1 — the three environment-binding tests are serialised so the binary is
/// order-independent under the libtest harness.
///
/// Serialises the three tests that bind the process-global external URLs.
///
/// Under the libtest harness one binary's tests share a process: two of these setting the same
/// `CONVEYOR_EXTERNAL_*` keys can point one test's executor at another test's stub. Measured:
/// the judge-recorder test saw no request when the whole binary ran, while it passed alone and
/// under nextest (one process per test). This is the coach suite's `STUBS` guard.
static URL_STUBS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// The coach process `err.card` starts (`COACH_ERROR_PROCESS`).
const COACH_KEY: &str = "cap.kanban_coach.handle_error.v2";

/// A process in the coach FAMILY whose one step always fails — the "coach's own run fails" case.
const BROKEN_COACH_KEY: &str = "cap.kanban_coach.handle_error.broken";

/// The kata process a systemic class opens.
const KATA_KEY: &str = "kata.open";

/// A second failing process that only reads, so one card can carry two different signatures.
const FAILING_TWICE_KEY: &str = "coach-test.failing-twice";

/// A failing process that publishes: its ask is the owner's.
const PUBLISHING_KEY: &str = "coach-test.publishing";

/// A process whose run stays LIVE: the injected failure a retry's live-root guard sees.
const HOLD_KEY: &str = "coach-test.hold";

/// The interrupted card's process: one step that addresses a card that does not exist, so the
/// step fails with a permanent `404` and the run ends `failed` with `process_step_failed`.
const FAILING_KEY: &str = "coach-test.failing";

const MISSING_CARD: &str = "00000000-0000-0000-0000-000000000000";

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    // The full catalogue export carries the `coach` card type; the light `seed::catalogue`
    // above carries only the three types a project needs. Importing the one type here also
    // proves the seed file really carries it.
    let export = conveyor_store::seed::catalogue_export().expect("the catalogue export");
    let coach: Vec<_> = export
        .card_types
        .into_iter()
        .filter(|card_type| card_type.code == "coach")
        .collect();
    assert_eq!(
        coach.len(),
        1,
        "the catalogue seed carries the coach card type"
    );
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::catalogue::import_card_types_tx(&mut tx, seeded.tenant, &coach)
        .await
        .expect("import the coach card type");
    tx.commit().await.expect("commit the card type");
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

/// A project with a board and both lanes `err.card` needs: `active` (where a card is born) and
/// `waiting` (where a failed card is blocked).
async fn board_lanes(pg: &support::Pg, seeded: &support::Seeded) -> (String, String, String) {
    let tenant = seeded.tenant;
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scoped tx");
    // A project type with a matrix, so the card can really enter `waiting` (err.card's move) and
    // leave it again (the `move` remedy). Without a type every cross-kind move is refused.
    sqlx::query(
        "INSERT INTO catalogue_entry (tenant_id, kind, code, label, meta, sort)
         VALUES ($1, 'project_type', 'coach_fixture', 'Coach fixture', $2, 0)
         ON CONFLICT (tenant_id, kind, code) DO UPDATE SET meta = excluded.meta",
    )
    .bind(tenant.as_uuid())
    .bind(json!({
        "matrix": {"feature": {
            "active": ["active", "waiting"],
            "waiting": ["active", "waiting"]
        }}
    }))
    .execute(&mut *tx)
    .await
    .expect("the fixture project type");
    let mut project_input = conveyor_store::project::NewProject::new(
        format!("C{}", Uuid::now_v7().simple()),
        "Coach fixture",
    );
    project_input.project_type_code = Some("coach_fixture".to_owned());
    let project = conveyor_store::project::insert_project_tx(&mut tx, tenant, &project_input)
        .await
        .expect("the project");
    let board = conveyor_store::board::insert_board_tx(
        &mut tx,
        tenant,
        &conveyor_store::board::NewBoard::new(project.id, "Board"),
    )
    .await
    .expect("the board");
    let active = conveyor_store::list::insert_list_tx(
        &mut tx,
        tenant,
        &conveyor_store::list::NewList::new(board.id, "Active", Decimal::ZERO, ListKind::Active),
    )
    .await
    .expect("the active lane");
    let waiting = conveyor_store::list::insert_list_tx(
        &mut tx,
        tenant,
        &conveyor_store::list::NewList::new(
            board.id,
            "Waiting",
            Decimal::from(1),
            ListKind::Waiting,
        ),
    )
    .await
    .expect("the waiting lane");
    tx.commit().await.expect("commit the fixture board");
    (
        board.id.to_string(),
        active.id.to_string(),
        waiting.id.to_string(),
    )
}

async fn create_card(
    running: &support::Running,
    board: &str,
    lane: &str,
    card_type_code: &str,
    name: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": name,
                "card_type_code": card_type_code,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// A card that names its job binding — the binding a measurable kata opens under (§4.4).
async fn create_bound_card(
    running: &support::Running,
    board: &str,
    lane: &str,
    card_type_code: &str,
    name: &str,
    binding: Uuid,
) -> String {
    let (status, body) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": name,
                "card_type_code": card_type_code,
                "job_binding_id": binding,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// v1-p6-6: a coach card exists only as the record of an interruption. The public create path
/// (a person or an agent) is refused, so an orphan coach card nothing can triage is impossible;
/// the coach's own path creates its card inside `coach.interrupt`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_coach_card_cannot_be_created_through_the_public_path() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;

    let (status, body) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": active,
                "name": "orphan coach",
                "card_type_code": "coach",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "a public coach card is refused: {body}");
    assert_eq!(body["type"], json!("coach_card_internal"), "{body}");

    // The coach's own path still creates one: the interruption test's fixture proves it, and
    // this row asserts no orphan can be counted on the board.
    let cards: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM card c
           JOIN card_type ct ON ct.tenant_id = c.tenant_id AND ct.id = c.card_type_id
          WHERE c.tenant_id = $1 AND ct.code = 'coach'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the coach card count");
    assert_eq!(cards, 0, "no orphan coach card exists");
}

/// A laya-inspected SOP: the judge contract `the_judge_request_carries_the_triage...` exercises.
///
/// The shipped coach SOPs are checker-judged (the actions enforce the triage facts and a laya
/// reject on a one-shot step cannot be retried, coach#1642), so the judge-evidence test repoints
/// the coached step at this SOP to keep proving `laya_verdict`'s case-input merge.
async fn publish_laya_sop(running: &support::Running, key: &str) -> String {
    let (status, body) = running
        .invoke(
            "procedures.create",
            TOKEN,
            json!({
                "key": key,
                "title": format!("SOP {key}"),
                "acceptance_criteria": [
                    {"name": "the_output_is_complete", "text": "The step output is complete."}
                ],
                "inspection": {"kind": "laya", "threshold": 0.5, "max_rejects": 1},
                "outputs": [],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "procedures.publish",
            TOKEN,
            json!({"procedure_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    id
}

/// Repoint the seeded coach process's step 1 at `sop`, published as a new version of the key.
async fn repoint_coach_triage(running: &support::Running, sop: &str) {
    let key = "cap.kanban_coach.handle_error.v2";
    let (status, body) = running
        .invoke(
            "processes.get",
            TOKEN,
            json!({"key": key}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let published = output(&body);
    let mut steps = published["steps"]
        .as_array()
        .expect("the published process carries its steps")
        .clone();
    steps[0]["procedure_id"] = json!(sop);
    let title = text(published, "title");
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({"key": key, "title": title}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let draft = output(&body);
    let id = text(draft, "id");
    let lock = draft["lock_version"]
        .as_i64()
        .expect("the draft's lock_version")
        .to_string();
    let (status, body) = running
        .invoke(
            "processes.update",
            TOKEN,
            json!({"process_id": id, "steps": steps}),
            Some(lock.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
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

async fn publish_sop(running: &support::Running, key: &str) -> String {
    let (status, body) = running
        .invoke(
            "procedures.create",
            TOKEN,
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
    let id = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "procedures.publish",
            TOKEN,
            json!({"procedure_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    id
}

/// Publish a one-step process. `template` is the step's own input document.
async fn publish_process(
    running: &support::Running,
    key: &str,
    action: &str,
    sop: &str,
    template: Value,
) -> String {
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": key,
                "title": format!("Process {key}"),
                "steps": [{"action": action, "procedure_id": sop, "input_template": template}],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = text(output(&body), "id");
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
    id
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

/// The three processes every test needs: the coach stand-in, its always-failing family twin,
/// a kata stand-in, and the failing process for the interrupted card.
async fn publish_processes(running: &support::Running) {
    let coach_sop = publish_sop(running, "coach.test.coach").await;
    publish_process(
        running,
        COACH_KEY,
        "cards.get",
        &coach_sop,
        json!({"id": "{{card.id}}"}),
    )
    .await;
    let broken_sop = publish_sop(running, "coach.test.broken").await;
    publish_process(
        running,
        BROKEN_COACH_KEY,
        "cards.get",
        &broken_sop,
        json!({"id": MISSING_CARD}),
    )
    .await;
    let kata_sop = publish_sop(running, "coach.test.kata").await;
    publish_process(
        running,
        KATA_KEY,
        "cards.get",
        &kata_sop,
        json!({"id": "{{card.id}}"}),
    )
    .await;
    let hold_sop = publish_sop(running, "coach.test.hold").await;
    publish_process(
        running,
        HOLD_KEY,
        "cards.get",
        &hold_sop,
        json!({"id": "{{card.id}}"}),
    )
    .await;
    let failing_sop = publish_sop(running, "coach.test.failing").await;
    publish_process(
        running,
        FAILING_KEY,
        "cards.get",
        &failing_sop,
        json!({"id": MISSING_CARD}),
    )
    .await;
}

/// Drive one step attempt, then assert the run reached the expected status: a permanent step
/// failure is recorded on the run and ends it `failed` (the handler returns `Ok` once the
/// failure is recorded — the worker's job is done either way).
async fn execute_step(pg: &support::Pg, seeded: &support::Seeded, run: &str, expect_failure: bool) {
    let result = conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        APP_KEY,
        Uuid::parse_str(run).expect("run id"),
        1,
        1,
    )
    .await;
    let status: String =
        sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(run).expect("run id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the run status");
    if expect_failure {
        assert_eq!(status, "failed", "the run ends failed: {result:?}");
    } else {
        assert!(result.is_ok(), "the step was expected to pass: {result:?}");
        assert_ne!(status, "failed", "the run did not fail");
    }
}

/// Start `key` on `card`, fail its first step, and return the failed run id.
async fn fail_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    card: &str,
    key: &str,
) -> String {
    let run = start(running, card, key, json!({})).await;
    execute_step(pg, seeded, &run, true).await;
    run
}

/// `err.card`, exactly as the worker's arm runs it.
async fn err_card(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
) -> conveyor_actions::board::pull::ErrCardOutcome {
    conveyor_actions::board::pull::err_card(
        &pg.runtime,
        APP_KEY,
        seeded.tenant,
        Uuid::parse_str(run).expect("run id"),
    )
    .await
    .expect("err.card")
}

async fn count_cards_of_type(
    pg: &support::Pg,
    seeded: &support::Seeded,
    board: &str,
    code: &str,
) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM card c
           JOIN card_type ct ON ct.tenant_id = c.tenant_id AND ct.id = c.card_type_id
          WHERE c.tenant_id = $1 AND c.board_id = $2 AND ct.code = $3",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(board).expect("board"))
    .bind(code)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the card count")
}

async fn coach_card_id(pg: &support::Pg, seeded: &support::Seeded, board: &str) -> Uuid {
    sqlx::query_scalar(
        "SELECT c.id FROM card c
           JOIN card_type ct ON ct.tenant_id = c.tenant_id AND ct.id = c.card_type_id
          WHERE c.tenant_id = $1 AND c.board_id = $2 AND ct.code = 'coach'
          ORDER BY c.created_at DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(board).expect("board"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the coach card")
}

async fn interruption_row(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
) -> (Uuid, String, String, Option<String>, Option<Uuid>) {
    sqlx::query_as(
        "SELECT id, state, signature, triage_class, approval_id FROM coach_interruption
          WHERE tenant_id = $1 AND interrupted_card_id = $2
          ORDER BY created_at DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(card).expect("card"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the interruption")
}

/// @verify=COACH.3
/// Scenario: two concurrent identical signatures yield one open interruption
///
/// Two evaluations of the same signature race `uq_coach_interruption_open`. Exactly one
/// admission creates; the loser is a typed non-created escalation, never an internal error.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn coach_concurrent_signature() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "race the signature").await;
    let card_id = Uuid::parse_str(&card.to_string()).expect("the card id");

    let input = json!({
        "card_id": card,
        "trigger_kind": "wip_breach",
        "signature": "wip_breach|active|limit:1",
    });
    let (first, second) = tokio::join!(
        running.invoke("coach.interrupt", TOKEN, input.clone(), None, None, None),
        running.invoke("coach.interrupt", TOKEN, input.clone(), None, None, None),
    );
    let (first_status, first_body) = first;
    let (second_status, second_body) = second;

    assert!(
        first_status < 500,
        "the first must be typed: {first_status} {first_body}"
    );
    assert!(
        second_status < 500,
        "the loser must be typed: {second_status} {second_body}"
    );

    let created = [&first_body, &second_body]
        .into_iter()
        .filter(|body| output(body)["created"] == json!(true))
        .count();
    assert_eq!(
        created, 1,
        "exactly one admission creates: {first_body} / {second_body}"
    );

    let loser = if output(&first_body)["created"] == json!(true) {
        &second_body
    } else {
        &first_body
    };
    assert_eq!(
        output(loser)["created"],
        json!(false),
        "the loser is a typed duplicate, not an error: {loser}"
    );
    assert_eq!(
        output(loser)["escalated"],
        json!(true),
        "the loser escalates the winner's signature: {loser}"
    );

    let open: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM coach_interruption
          WHERE tenant_id = $1 AND interrupted_card_id = $2 AND closed_at IS NULL",
    )
    .bind(seeded.tenant_id)
    .bind(card_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the open-interruption count");
    assert_eq!(
        open, 1,
        "exactly one open interruption exists after the race"
    );
}

async fn remedy_count(pg: &support::Pg, seeded: &support::Seeded, interruption: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM coach_remedy WHERE tenant_id = $1 AND interruption_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(interruption)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the remedy count")
}

async fn err_card_jobs_for(pg: &support::Pg, seeded: &support::Seeded, run: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = 'err.card' AND dedupe_key = $2",
    )
    .bind(seeded.tenant_id)
    .bind(format!("err.card:{run}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the err.card job count")
}

/// The one remedy's `detail`, including the effect it applied.
async fn remedy_detail(pg: &support::Pg, seeded: &support::Seeded, interruption: Uuid) -> Value {
    sqlx::query_scalar(
        "SELECT detail FROM coach_remedy WHERE tenant_id = $1 AND interruption_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(interruption)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the remedy detail")
}

/// How many ROOT runs of one process KEY the card has (the original + a retry).
async fn root_runs_for(pg: &support::Pg, seeded: &support::Seeded, card: &str, key: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM run r
           JOIN process p ON p.tenant_id = r.tenant_id AND p.id = r.process_id
          WHERE r.tenant_id = $1 AND r.card_id = $2 AND p.key = $3
            AND r.parent_run_id IS NULL",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(card).expect("card"))
    .bind(key)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the root run count")
}

async fn card_lane(pg: &support::Pg, seeded: &support::Seeded, card: &str) -> Uuid {
    sqlx::query_scalar("SELECT list_id FROM card WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(card).expect("card"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the card's lane")
}

async fn escalate(running: &support::Running, interruption: Uuid, reason: &str) -> (u16, Value) {
    running
        .invoke(
            "coach.escalate",
            TOKEN,
            json!({"interruption_id": interruption, "reason": reason}),
            None,
            None,
            None,
        )
        .await
}

/// Drive one step attempt at `position` and require it not to fail the run.
async fn execute_at(pg: &support::Pg, seeded: &support::Seeded, run: &str, position: i32) {
    let result = conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        APP_KEY,
        Uuid::parse_str(run).expect("run id"),
        position,
        1,
    )
    .await;
    let (status, error_class, error): (String, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT status, error_class, error_message FROM run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(run).expect("run id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the run status");
    assert!(
        result.is_ok(),
        "step {position} was expected to pass: {result:?}"
    );
    assert_ne!(
        status, "failed",
        "step {position} failed the run: {error_class:?} {error:?}"
    );
}

async fn triage(
    running: &support::Running,
    interruption: Uuid,
    class: &str,
    confidence: f64,
) -> (u16, Value) {
    running
        .invoke(
            "coach.triage",
            TOKEN,
            json!({
                "interruption_id": interruption,
                "triage_class": class,
                "confidence": confidence,
                "narrative": "the failing step addresses a card that does not exist",
            }),
            None,
            None,
            None,
        )
        .await
}

async fn remedy(
    running: &support::Running,
    interruption: Uuid,
    class: Option<&str>,
) -> (u16, Value) {
    let mut input = json!({"interruption_id": interruption});
    if let Some(class) = class {
        input["remedy_class"] = json!(class);
    }
    running
        .invoke("coach.remedy", TOKEN, input, None, None, None)
        .await
}

// ── P1.1 — one interruption, one coach card, one triage, one remedy ────────────────────────

/// Structural criterion `one_interruption_one_card` (#1613 P3): every admitted interruption has
/// exactly one coach card and at most one remedy; a repeat signature inside the window escalates
/// to a human instead of opening a second card, and a coach card never produces a coach card.
/// This test is its primary engine proof (one card, one triage, one remedy); the remaining
/// clauses are proved by `a_duplicate_remedy_is_refused`,
/// `a_repeat_signature_escalates_instead_of_a_second_card`,
/// `an_escalated_signature_is_not_retried`, `a_failed_coach_run_never_opens_a_coach_card`,
/// `a_nested_coach_run_is_refused` and `the_coach_chain_settles_at_one_card`, and end to end on
/// the shipped seed by `the_seeded_coach_process_yields_one_card_one_triage_and_one_remedy`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_interruption_yields_one_coach_card_one_triage_and_one_remedy() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "the interrupted card").await;

    let run = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let outcome = err_card(&pg, &seeded, &run).await;
    assert!(!outcome.coach_skipped, "the coach is admitted: {outcome:?}");
    assert_eq!(
        count_cards_of_type(&pg, &seeded, &board, "coach").await,
        1,
        "exactly one coach card"
    );

    let (interruption, state, _signature, _class, _approval) =
        interruption_row(&pg, &seeded, &card).await;
    assert_eq!(state, "open");

    let (status, body) = triage(&running, interruption, "transient", 0.9).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(text(output(&body), "remedy_class"), "retry");

    let (_, state, _, class, _) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(state, "remedied");
    assert_eq!(class.as_deref(), Some("transient"));
    assert_eq!(remedy_count(&pg, &seeded, interruption).await, 1);
}

/// P1.1's other half: an interruption carries exactly one remedy, and a second `coach.remedy`
/// naming the same interruption is refused by name (`409 coach.already_remedied`) without a
/// second row. A sequential second call normally meets `coach.not_open` because the first
/// remedy closed the interruption, so the test re-opens it to reach the existing-remedy guard —
/// the state a concurrent writer leaves behind.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_duplicate_remedy_is_refused() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "duplicate remedy").await;
    let run = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &run).await;
    let (interruption, _, _, _, _) = interruption_row(&pg, &seeded, &card).await;

    let (status, body) = triage(&running, interruption, "transient", 0.9).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(text(output(&body), "remedy_class"), "retry");
    assert_eq!(remedy_count(&pg, &seeded, interruption).await, 1);

    // The first remedy marked the interruption `remedied`; re-open it so the second call meets
    // the existing-remedy guard instead of the earlier `coach.not_open` state check.
    sqlx::query("UPDATE coach_interruption SET state = 'open' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(interruption)
        .execute(&pg.super_pool)
        .await
        .expect("re-open the interruption");

    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(status, 409, "a duplicate remedy is refused: {body}");
    assert_eq!(
        body["type"], "coach.already_remedied",
        "the refusal is typed: {body}"
    );
    assert_eq!(
        remedy_count(&pg, &seeded, interruption).await,
        1,
        "the refused duplicate wrote no second remedy"
    );
}

/// `@verify=COACH.3` — two concurrent evaluations of the same signature yield exactly one open
/// interruption, and the loser meets `uq_coach_interruption_open` as a typed duplicate, never a
/// database error.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn coach_concurrent_signature_store_duplicate() {
    use chrono::{Duration, Utc};
    use conveyor_store::begin_scoped;
    use conveyor_store::coach::{CoachStoreError, NewInterruption, insert_interruption_tx};

    let (pg, running, seeded) = fixture().await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "concurrent signature").await;
    let card = Uuid::parse_str(&card).expect("card id");
    let tenant = seeded.tenant;

    let signature = format!("board_event|concurrent|{}", Uuid::new_v4());
    let new = || NewInterruption {
        coach_card_id: card,
        interrupted_card_id: card,
        failed_run_id: None,
        trigger_kind: "board_event".to_owned(),
        signature: signature.clone(),
        signature_parts: json!({ "trigger_kind": "board_event" }),
        window_ends_at: Utc::now() + Duration::hours(1),
    };

    // Two independent transactions insert the same signature. The second blocks on the partial
    // unique index until the first commits, then meets it.
    let mut winner = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("the winner's scope");
    let loser = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("the loser's scope");
    let first = insert_interruption_tx(&mut winner, tenant, &new())
        .await
        .expect("the first insert wins");
    let second_new = new();
    let pending = tokio::spawn(async move {
        let mut loser = loser;
        let result = insert_interruption_tx(&mut loser, tenant, &second_new).await;
        (result, loser)
    });
    winner.commit().await.expect("commit the winner");
    let (second, loser) = pending.await.expect("the loser's task");
    match second {
        Err(CoachStoreError::Duplicate { signature: refused }) => {
            assert_eq!(refused, signature, "the duplicate names the signature");
        }
        other => panic!("the loser must be a typed duplicate, not {other:?}"),
    }
    loser.rollback().await.expect("roll back the loser");

    let open: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM coach_interruption
          WHERE tenant_id = $1 AND signature = $2 AND closed_at IS NULL",
    )
    .bind(seeded.tenant_id)
    .bind(&signature)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the open count");
    assert_eq!(open, 1, "exactly one open interruption for the signature");
    assert_eq!(first.signature, signature);
}

// ── P1.2 — the closed sets refuse ──────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_out_of_set_triage_or_remedy_is_refused() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "closed sets").await;
    let run = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &run).await;
    let (interruption, _, _, _, _) = interruption_row(&pg, &seeded, &card).await;

    let (status, body) = triage(&running, interruption, "banana", 0.9).await;
    assert_eq!(status, 422, "an out-of-set triage is refused: {body}");
    let (_, _, _, class, _) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(class, None, "the refused triage wrote nothing");

    let (status, body) = triage(&running, interruption, "transient", 0.9).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = remedy(&running, interruption, Some("explode")).await;
    assert_eq!(status, 422, "an out-of-set remedy is refused: {body}");
    assert_eq!(remedy_count(&pg, &seeded, interruption).await, 0);
}

/// Action-side coverage for the same matrix cell as COACH.1 (not a second `@verify` binding):
/// a refused cell is a typed refusal naming the cell, no remedy is written, and the class's
/// default still proceeds.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_matrix_cell_is_refused_by_the_action() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "matrix refusal").await;
    let run = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &run).await;
    let (interruption, _, _, _, _) = interruption_row(&pg, &seeded, &card).await;
    let (status, body) = triage(&running, interruption, "conveyor_defect", 0.9).await;
    assert_eq!(status, 200, "{body}");

    // `retry` is the transient class's instrument: for a conveyor defect it is a refused cell.
    let (status, body) = remedy(&running, interruption, Some("retry")).await;
    assert_eq!(status, 409, "a refused matrix cell is refused: {body}");
    assert_eq!(
        body["type"], "coach.remedy_refused",
        "the refusal is typed: {body}"
    );
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("conveyor_defect") && detail.contains("retry")),
        "the refusal names the cell: {body}"
    );
    assert_eq!(
        remedy_count(&pg, &seeded, interruption).await,
        0,
        "the refused cell wrote no remedy"
    );

    // The class's default cell proceeds, so the interruption still carries its one remedy.
    let (status, body) = remedy(&running, interruption, Some("block")).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(text(output(&body), "remedy_class"), "block");
}

/// `@verify=COACH.1` — T4-AM-01's 5×6 matrix classifies every one of its thirty cells: exactly
/// one `Default` per row and it is the class's documented instrument, `ask`/`note` (which never
/// act) and `move` (a card placement) are `Allowed` everywhere, and the three fault instruments
/// are `Refused` outside their own class. Every `Default`/`Allowed` cell proceeds and every
/// `Refused` cell is the typed refusal `resolve_remedy` returns.
#[test]
fn the_remedy_matrix_classifies_every_cell() {
    use conveyor_store::coach::{
        REMEDY_CLASSES, REMEDY_MATRIX, RemedyCell, TRIAGE_CLASSES, matrix_default,
        remedy_matrix_cell,
    };

    // The instrument each class's row defaults to (SPEC_V2 §6.2 / T4-AM-01).
    const DOCUMENTED: [(&str, &str); 5] = [
        ("transient", "retry"),
        ("conveyor_defect", "block"),
        ("job_defect", "repull"),
        ("project_decision", "ask"),
        ("external", "note"),
    ];
    // The fault instruments: each is `Default` in its own class and `Refused` in every other.
    const INSTRUMENTS: [(&str, &str); 3] = [
        ("transient", "retry"),
        ("conveyor_defect", "block"),
        ("job_defect", "repull"),
    ];

    assert_eq!(
        REMEDY_MATRIX.len(),
        TRIAGE_CLASSES.len(),
        "one matrix row per triage class"
    );
    let mut cells = 0;
    for (row, triage) in TRIAGE_CLASSES.iter().enumerate() {
        assert_eq!(
            REMEDY_MATRIX[row].len(),
            REMEDY_CLASSES.len(),
            "{triage}: one matrix column per remedy"
        );
        let defaults: Vec<&str> = REMEDY_CLASSES
            .iter()
            .enumerate()
            .filter(|(column, _)| REMEDY_MATRIX[row][*column] == RemedyCell::Default)
            .map(|(_, remedy)| *remedy)
            .collect();
        assert_eq!(
            defaults.len(),
            1,
            "{triage} has exactly one Default cell: {defaults:?}"
        );
        let documented = DOCUMENTED
            .iter()
            .find(|(class, _)| class == triage)
            .map(|(_, instrument)| *instrument)
            .unwrap_or_else(|| panic!("{triage} is a documented triage class"));
        assert_eq!(
            defaults[0], documented,
            "{triage}'s Default is its documented instrument"
        );
        assert_eq!(matrix_default(triage), Some(documented));

        for (column, remedy) in REMEDY_CLASSES.iter().enumerate() {
            cells += 1;
            let cell = REMEDY_MATRIX[row][column];
            assert_eq!(
                remedy_matrix_cell(triage, remedy),
                Some(cell),
                "({triage}, {remedy}) resolves to its recorded cell"
            );
            match *remedy {
                // `ask` and `note` never act; `move` is a bounded card placement. All three are
                // lawful whatever the class — a class may set one as its Default, but none is
                // ever Refused.
                "ask" | "note" | "move" => assert_ne!(
                    cell,
                    RemedyCell::Refused,
                    "({triage}, {remedy}) is a bounded remedy and must not be Refused"
                ),
                // A fault instrument belongs to exactly one class: Default there, Refused
                // everywhere else.
                instrument => {
                    let owner = INSTRUMENTS
                        .iter()
                        .find(|(_, named)| *named == instrument)
                        .map(|(class, _)| *class)
                        .unwrap_or_else(|| panic!("{instrument} is a fault instrument"));
                    if owner == *triage {
                        assert_eq!(
                            cell,
                            RemedyCell::Default,
                            "({triage}, {remedy}) is the class's own instrument"
                        );
                    } else {
                        assert_eq!(
                            cell,
                            RemedyCell::Refused,
                            "({triage}, {remedy}) is another class's instrument and must be Refused"
                        );
                    }
                }
            }
        }
    }
    assert_eq!(
        cells, 30,
        "the matrix is exactly 5 triage classes × 6 remedies"
    );
}

/// `@verify=COACH.2` — a `Refused` cell is refused by the action as the typed
/// `coach.remedy_refused`, naming both the triage class and the remedy, and no remedy is written;
/// an `Allowed` cell (`transient` may `ask`) proceeds.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refused_cell_is_refused_naming_class_and_remedy() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;

    let refused_pairs = [
        ("transient", "repull"),
        ("conveyor_defect", "retry"),
        ("job_defect", "block"),
        ("project_decision", "retry"),
        ("external", "block"),
    ];
    let mut transient_interruption = None;
    for (index, (class, remedy_class)) in refused_pairs.iter().enumerate() {
        let card = create_card(
            &running,
            &board,
            &active,
            "feature",
            &format!("refused cell {index}"),
        )
        .await;
        let run = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
        err_card(&pg, &seeded, &run).await;
        let (interruption, _, _, _, _) = interruption_row(&pg, &seeded, &card).await;
        let (status, body) = triage(&running, interruption, class, 0.9).await;
        assert_eq!(status, 200, "{body}");

        let (status, body) = remedy(&running, interruption, Some(*remedy_class)).await;
        assert_eq!(
            status, 409,
            "({class}, {remedy_class}) is a refused cell: {body}"
        );
        assert_eq!(
            body["type"], "coach.remedy_refused",
            "({class}, {remedy_class}) is a typed refusal: {body}"
        );
        let detail = body["detail"].as_str().unwrap_or_default();
        assert!(
            detail.contains(*class) && detail.contains(*remedy_class),
            "the refusal names both terms of the cell: {body}"
        );
        assert_eq!(
            remedy_count(&pg, &seeded, interruption).await,
            0,
            "the refused ({class}, {remedy_class}) cell wrote no remedy"
        );
        if *class == "transient" {
            transient_interruption = Some(interruption);
        }
    }

    // An Allowed cell proceeds: `ask` never acts on the fault and is lawful for a transient.
    let interruption = transient_interruption.expect("the transient interruption");
    let (status, body) = remedy(&running, interruption, Some("ask")).await;
    assert_eq!(
        status, 201,
        "the allowed (transient, ask) cell proceeds: {body}"
    );
    assert_eq!(text(output(&body), "remedy_class"), "ask");
}

/// The narrative guard: `coach.triage` refuses a blank diagnosis. With the closed-set and
/// confidence guards this is the action-side enforcement the triage SOP's criterion names —
/// which is why the SOP's inspection is a deterministic checker (#1609) and a laya verdict on
/// this one-shot step is neither needed nor retryable (#1642).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_empty_triage_narrative_is_refused() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "empty narrative").await;
    let run = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &run).await;
    let (interruption, _, _, _, _) = interruption_row(&pg, &seeded, &card).await;

    let (status, body) = running
        .invoke(
            "coach.triage",
            TOKEN,
            json!({
                "interruption_id": interruption,
                "triage_class": "transient",
                "confidence": 0.9,
                "narrative": "   ",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "a blank narrative is refused: {body}");
    let (_, _, _, class, _) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(class, None, "the refused triage wrote nothing");
}

// ── P1.3 — a low-confidence triage routes to ask ──────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_low_confidence_triage_routes_to_ask() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "low confidence").await;
    let run = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &run).await;
    let (interruption, _, _, _, _) = interruption_row(&pg, &seeded, &card).await;
    let (status, body) = triage(&running, interruption, "transient", 0.2).await;
    assert_eq!(status, 200, "{body}");

    // An explicit action below the floor is refused: a low-confidence triage never retries.
    let (status, body) = remedy(&running, interruption, Some("retry")).await;
    assert_eq!(status, 409, "a low-confidence retry is refused: {body}");
    assert_eq!(remedy_count(&pg, &seeded, interruption).await, 0);

    // The derived remedy is `ask`, and it opens the human gate.
    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(text(output(&body), "remedy_class"), "ask");
    let (_, _, _, _, approval) = interruption_row(&pg, &seeded, &card).await;
    assert!(approval.is_some(), "the ask opens a human gate");
    let gates: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND gate = 'coach.ask'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the ask gate");
    assert_eq!(gates, 1, "one human gate for the ask");

    // The ask is APPLIED: the effect names the one approval, and no run was started for it.
    let detail = remedy_detail(&pg, &seeded, interruption).await;
    assert_eq!(detail["effect"]["kind"], json!("ask"), "{detail}");
    assert_eq!(
        detail["effect"]["approval_id"],
        json!(approval.expect("the gate")),
        "{detail}"
    );
    assert!(
        detail["effect"]["run_id"].is_null(),
        "an ask is a question, not a second run with its own gate: {detail}"
    );
}

// ── #4593 — one question, one approval, and who answers it ───────────────────────────────

/// Publish the two extra failing processes the ask tests need.
async fn publish_ask_processes(running: &support::Running) {
    publish_processes(running).await;
    let sop = publish_sop(running, "coach.test.failing-twice").await;
    publish_process(
        running,
        FAILING_TWICE_KEY,
        "cards.get",
        &sop,
        json!({"id": MISSING_CARD}),
    )
    .await;
    let sop = publish_sop(running, "coach.test.publishing").await;
    publish_process(
        running,
        PUBLISHING_KEY,
        "documents.publish",
        &sop,
        json!({"id": MISSING_CARD, "publish": true}),
    )
    .await;
}

/// Fail `key` on the card and return the interruption that failure opened.
async fn interrupted_by(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    card: &str,
    key: &str,
) -> Uuid {
    let run = fail_run(pg, seeded, running, card, key).await;
    err_card(pg, seeded, &run).await;
    sqlx::query_scalar(
        "SELECT id FROM coach_interruption WHERE tenant_id = $1 AND failed_run_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&run).expect("run id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the interruption of this run")
}

/// Triage below the floor, then let the coach derive its remedy: an ask.
async fn ask(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    interruption: Uuid,
) -> Value {
    let (status, body) = triage(running, interruption, "job_defect", 0.2).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = remedy(running, interruption, None).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(text(output(&body), "remedy_class"), "ask");
    remedy_detail(pg, seeded, interruption).await["effect"].clone()
}

/// Every pending approval on the card: `(id, gate, meta)`, oldest first.
async fn pending_gates(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
) -> Vec<(Uuid, String, Value)> {
    sqlx::query_as(
        "SELECT id, gate, meta FROM approval
          WHERE tenant_id = $1 AND card_id = $2 AND status = 'pending'
          ORDER BY created_at, id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(card).expect("card"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("the card's pending gates")
}

/// The approval an interruption waits on.
async fn asked_of(pg: &support::Pg, seeded: &support::Seeded, interruption: Uuid) -> Option<Uuid> {
    sqlx::query_scalar(
        "SELECT approval_id FROM coach_interruption WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(interruption)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the interruption's approval")
}

/// Mint one agent principal.
async fn agent_principal(pg: &support::Pg, seeded: &support::Seeded, key: &str) -> Uuid {
    let mut conn = pg.owner.acquire().await.expect("owner connection");
    conveyor_store::identity::ensure_agent_principal_tx(&mut conn, seeded.tenant, key)
        .await
        .expect("mint the agent principal");
    sqlx::query_scalar("SELECT id FROM app_user WHERE kind = 'agent' AND oidc_subject LIKE $1")
        .bind(format!("%{key}"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the agent principal")
}

/// One agent decision through the one decision writer.
async fn agent_decides(
    pg: &support::Pg,
    seeded: &support::Seeded,
    approval: Uuid,
    agent: Uuid,
) -> Result<(), conveyor_store::approval::ApprovalStoreError> {
    let mut decision = conveyor_domain::Decision::approve(agent);
    decision.note = "try it once more".to_owned();
    decision.decided_by_kind = conveyor_domain::DeciderKind::Agent;
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::approval::record_decision_tx(
        &mut tx,
        seeded.tenant,
        approval,
        &decision,
        false,
    )
    .await?;
    tx.commit().await.expect("commit the decision");
    Ok(())
}

/// The tenant's own act: an agent may answer the coach's internal asks.
async fn allow_agent_answers(running: &support::Running, gate: &str) -> (u16, Value) {
    running
        .invoke(
            "approval_policies.set",
            TOKEN,
            json!({
                "action": gate,
                "approval": "required",
                "self_approval": "forbidden",
                "approver_kind": "agent",
                "required_decisions": 1,
            }),
            None,
            None,
            None,
        )
        .await
}

/// Invoke one action as a machine principal, the way the engine does.
async fn invoke_as(
    pg: &support::Pg,
    seeded: &support::Seeded,
    (actor_kind, actor_id, role): (&str, Uuid, conveyor_auth::Role),
    action: &str,
    input: Value,
) -> Result<(), conveyor_actions::ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id,
            actor_kind: actor_kind.to_owned(),
            role,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Internal,
            request_id: Some(format!("rid-coach-{action}")),
            trace_id: None,
            depth: 1,
            app_key: APP_KEY.to_owned(),
            usage: None::<conveyor_actions::UsageContext>,
        },
    )
    .await
    .map(|_| ())
}

/// Remedy as the seeded process does: `agent` triaged, and the remedy step runs as a service.
async fn remedied_for(pg: &support::Pg, seeded: &support::Seeded, interruption: Uuid, agent: Uuid) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::coach::set_triaged_by_tx(&mut tx, seeded.tenant, interruption, agent)
        .await
        .expect("the agent triaged");
    tx.commit().await.expect("commit the triager");
    invoke_as(
        pg,
        seeded,
        ("service", Uuid::nil(), conveyor_auth::Role::KataExecutor),
        "coach.remedy",
        json!({"interruption_id": interruption}),
    )
    .await
    .unwrap_or_else(|error| panic!("the remedy step: {}", error.detail));
}

/// Publish a process that fails at its first step and would go on to `next`.
async fn publish_failing_before(running: &support::Running, key: &str, sop: &str, mut next: Value) {
    next["procedure_id"] = json!(sop);
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": key,
                "title": format!("Process {key}"),
                "steps": [
                    {
                        "action": "cards.get",
                        "procedure_id": sop,
                        "input_template": {"id": MISSING_CARD},
                    },
                    next,
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{key}: {body}");
    let id = text(output(&body), "id");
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
    assert_eq!(status, 200, "{key}: {body}");
}

/// Fail a process that would go on to `next` on its own card; return the ask's effect and why it
/// is the owner's.
async fn ask_about(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    (board, active): (&str, &str),
    (key, sop): (&str, &str),
    next: Value,
) -> (Value, String) {
    publish_failing_before(running, key, sop, next).await;
    let card = create_card(running, board, active, "feature", key).await;
    let interruption = interrupted_by(pg, seeded, running, &card, key).await;
    let effect = ask(pg, seeded, running, interruption).await;
    let meta = pending_gates(pg, seeded, &card).await[0].2.clone();
    let reason = meta["owner_only"].as_str().unwrap_or_default().to_owned();
    (effect["gate"].clone(), reason)
}

/// `@verify=COACHHO.4` — a second question about a card that already waits on one joins it: both
/// interruptions reach the same approver, and nobody gets a second approval.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_second_ask_on_a_card_joins_the_open_one() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "asked twice").await;
    let first = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let second = interrupted_by(&pg, &seeded, &running, &card, FAILING_TWICE_KEY).await;
    assert_ne!(first, second, "two signatures, two interruptions");

    let effect = ask(&pg, &seeded, &running, first).await;
    assert_eq!(effect["gate"], json!("coach.ask"), "{effect}");
    assert_eq!(effect["joined"], json!(false), "{effect}");
    let effect = ask(&pg, &seeded, &running, second).await;
    assert_eq!(effect["joined"], json!(true), "{effect}");

    let gates = pending_gates(&pg, &seeded, &card).await;
    assert_eq!(gates.len(), 1, "one approval for the card: {gates:?}");
    let (approval, _, meta) = &gates[0];
    assert_eq!(asked_of(&pg, &seeded, first).await, Some(*approval));
    assert_eq!(asked_of(&pg, &seeded, second).await, Some(*approval));
    assert_eq!(
        meta["joined"][0]["interruption_id"],
        json!(second),
        "the approver sees the second interruption: {meta}"
    );
    assert_eq!(meta["requires_answer"], json!(true), "{meta}");
    assert!(
        meta["description"]
            .as_str()
            .is_some_and(|text| text.contains("asked twice")),
        "the question names the card: {meta}"
    );
}

/// `@verify=COACHHO.5` — a live run on the card does not swallow the question.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_live_run_on_the_card_does_not_block_the_ask() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "still running").await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
    start(&running, &card, HOLD_KEY, json!({})).await;

    ask(&pg, &seeded, &running, interruption).await;
    let gates = pending_gates(&pg, &seeded, &card).await;
    assert_eq!(
        gates.len(),
        1,
        "the question reached an approver: {gates:?}"
    );
    assert_eq!(asked_of(&pg, &seeded, interruption).await, Some(gates[0].0));
}

/// `@verify=COACHHO.6` — an internal ask is an agent's to answer once the tenant says so, never
/// the asking agent's own, and the decision is recorded as an agent's.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_answers_an_internal_ask_it_did_not_ask() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "internal ask").await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let coach = agent_principal(&pg, &seeded, "coach-test.asker").await;
    let approver = agent_principal(&pg, &seeded, "coach-test.approver").await;
    let (status, body) = triage(&running, interruption, "job_defect", 0.2).await;
    assert_eq!(status, 200, "{body}");
    remedied_for(&pg, &seeded, interruption, coach).await;
    let approval = pending_gates(&pg, &seeded, &card).await[0].0;

    let refused = agent_decides(&pg, &seeded, approval, approver).await;
    assert!(refused.is_err(), "without a policy only a person decides");
    let (status, body) = allow_agent_answers(&running, "coach.ask").await;
    assert_eq!(status, 200, "{body}");
    let refused = agent_decides(&pg, &seeded, approval, coach).await;
    assert!(refused.is_err(), "the agent that asked may not answer");
    agent_decides(&pg, &seeded, approval, approver)
        .await
        .expect("another agent answers");
    let decided_by: String = sqlx::query_scalar(
        "SELECT decided_by_kind FROM approval_decision WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(approval)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the one decision");
    assert_eq!(decided_by, "agent", "the record says an agent decided");
}

/// `@verify=COACHHO.7` — a card whose process publishes, and a card the engine cannot classify,
/// ask the owner: no policy lets an agent answer, and an owner's question never joins an ask an
/// agent may answer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_publishing_or_unknown_card_asks_the_owner() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "owner ask").await;
    let internal = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let publishing = interrupted_by(&pg, &seeded, &running, &card, PUBLISHING_KEY).await;
    let (status, body) = running
        .invoke(
            "coach.interrupt",
            TOKEN,
            json!({
                "card_id": card,
                "trigger_kind": "board_event",
                "signature": format!("board_event|card.moved|to:{active}"),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let unknown = Uuid::parse_str(&text(output(&body), "interruption_id")).expect("id");

    assert_eq!(
        ask(&pg, &seeded, &running, internal).await["gate"],
        json!("coach.ask")
    );
    let effect = ask(&pg, &seeded, &running, publishing).await;
    assert_eq!(effect["gate"], json!("coach.ask_owner"), "{effect}");
    assert_eq!(effect["joined"], json!(false), "{effect}");
    let effect = ask(&pg, &seeded, &running, unknown).await;
    assert_eq!(effect["gate"], json!("coach.ask_owner"), "{effect}");
    assert_eq!(effect["joined"], json!(true), "{effect}");

    let owner_gate = asked_of(&pg, &seeded, publishing).await.expect("the gate");
    let gates = pending_gates(&pg, &seeded, &card).await;
    let (_, _, meta) = gates
        .iter()
        .find(|(id, _, _)| *id == owner_gate)
        .expect("the owner's gate is open");
    assert!(
        meta["owner_only"]
            .as_str()
            .is_some_and(|reason| reason.contains("documents.publish")),
        "the gate says why it is the owner's: {meta}"
    );

    let (status, body) = allow_agent_answers(&running, "coach.ask_owner").await;
    assert_eq!(
        status, 422,
        "the owner's gate takes no agent policy: {body}"
    );
    // Even a policy row written past the action does not admit a machine.
    sqlx::query(
        "INSERT INTO approval_policy (tenant_id, action, approval, self_approval, approver_kind)
         VALUES ($1, 'coach.ask_owner', 'required', 'forbidden', 'agent')",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("force the policy row");
    let agent = agent_principal(&pg, &seeded, "coach-test.approver").await;
    assert!(
        matches!(
            agent_decides(&pg, &seeded, owner_gate, agent).await,
            Err(conveyor_store::approval::ApprovalStoreError::HumanOnlyGate { .. })
        ),
        "only a person answers the owner's ask"
    );
}

/// `@verify=COACHHO.8` — a systemic class that is asked about carries its kata candidate on the
/// same approval.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_systemic_ask_is_one_approval() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "systemic ask").await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let (status, body) = triage(&running, interruption, "conveyor_defect", 0.2).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(status, 201, "{body}");

    let gates = pending_gates(&pg, &seeded, &card).await;
    assert_eq!(gates.len(), 1, "one question, one approval: {gates:?}");
    let detail = remedy_detail(&pg, &seeded, interruption).await;
    assert_eq!(
        detail["effect"]["kata_escalation"],
        json!(gates[0].0),
        "{detail}"
    );
    assert_eq!(
        gates[0].2["kata_candidates"][0]["interruption_id"],
        json!(interruption),
        "{gates:?}"
    );
}

/// `@verify=COACHHO.12` — a wait step calls its action on every poll, so one that publishes or
/// spends makes the ask the owner's; one that reads the conveyor's own record does not.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_wait_step_that_publishes_or_spends_asks_the_owner() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let sop = publish_sop(&running, "coach.test.waits").await;
    for (action, template, gate) in [
        (
            "youtube.upload",
            json!({"document_id": MISSING_CARD, "title": "A video", "privacy": "public"}),
            "coach.ask_owner",
        ),
        (
            "media.generate_video",
            json!({"prompt": "a conveyor belt"}),
            "coach.ask_owner",
        ),
        ("cards.get", json!({"id": "{{card.id}}"}), "coach.ask"),
    ] {
        let (asked, reason) = ask_about(
            &pg,
            &seeded,
            &running,
            (&board, &active),
            (&format!("coach-test.wait-{action}"), &sop),
            json!({"kind": "wait", "action": action, "input_template": template}),
        )
        .await;
        assert_eq!(asked, json!(gate), "{action}: {reason}");
        if gate == "coach.ask_owner" {
            assert!(reason.contains(action), "{action}: {reason}");
        }
    }
}

/// `@verify=COACHHO.13` — a step that moves the card is judged by what the move starts: entering
/// the active lane starts work, and a card or lane nobody knows beforehand is the owner's.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_move_is_judged_by_what_it_starts() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let sop = publish_sop(&running, "coach.test.moves").await;
    let own = "{{card.id}}";
    for (name, card, lane, gate, why) in [
        ("waiting", own, "{{board.lists.waiting}}", "coach.ask", ""),
        ("done", own, "{{board.lists.done}}", "coach.ask", ""),
        ("archive", own, "{{board.lists.archive}}", "coach.ask", ""),
        (
            "active",
            own,
            "{{board.lists.active}}",
            "coach.ask_owner",
            "intake",
        ),
        (
            "template",
            own,
            "{{card.list_id}}",
            "coach.ask_owner",
            "not known",
        ),
        (
            "literal",
            own,
            active.as_str(),
            "coach.ask_owner",
            "not known",
        ),
        (
            "other-card",
            MISSING_CARD,
            "{{board.lists.done}}",
            "coach.ask_owner",
            "not known",
        ),
    ] {
        let (asked, reason) = ask_about(
            &pg,
            &seeded,
            &running,
            (&board, &active),
            (&format!("coach-test.move-{name}"), &sop),
            json!({
                "action": "cards.move",
                "input_template": {"id": card, "list_id": lane, "_version": "{{card.version}}"},
            }),
        )
        .await;
        assert_eq!(asked, json!(gate), "{name}: {reason}");
        assert!(reason.contains(why), "{name}: {reason}");
    }
}

/// `@verify=COACHHO.14` — the next run starts the published version, so that one is judged, when
/// the ask opens and again when an agent answers it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_ask_is_judged_by_the_version_that_runs_next() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let sop = publish_sop(&running, "coach.test.versions").await;
    let publishes = json!({"action": "documents.publish", "input_template": {"id": MISSING_CARD, "publish": true}});
    let reads = json!({"action": "cards.get", "input_template": {"id": "{{card.id}}"}});

    // The failed version only read; the one published since then publishes.
    let card = create_card(&running, &board, &active, "feature", "newer version").await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, FAILING_TWICE_KEY).await;
    publish_failing_before(&running, FAILING_TWICE_KEY, &sop, publishes.clone()).await;
    let effect = ask(&pg, &seeded, &running, interruption).await;
    assert_eq!(effect["gate"], json!("coach.ask_owner"), "{effect}");

    // An ask an agent may answer becomes the owner's while it waits.
    let card = create_card(&running, &board, &active, "feature", "changed meanwhile").await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let effect = ask(&pg, &seeded, &running, interruption).await;
    assert_eq!(effect["gate"], json!("coach.ask"), "{effect}");
    let (status, body) = allow_agent_answers(&running, "coach.ask").await;
    assert_eq!(status, 200, "{body}");
    let approval = pending_gates(&pg, &seeded, &card).await[0].0;
    let approver = agent_principal(&pg, &seeded, "coach-test.approver").await;
    let answer = json!({"approval_id": approval, "decision": "approve", "note": "try again"});
    let agent = ("agent", approver, conveyor_auth::Role::Admin);

    publish_failing_before(&running, FAILING_KEY, &sop, publishes).await;
    let refused = invoke_as(&pg, &seeded, agent, "approvals.decide", answer.clone())
        .await
        .expect_err("the process publishes now");
    assert_eq!(refused.code, "human_only_gate", "{}", refused.detail);
    assert!(
        refused.detail.contains("documents.publish"),
        "{}",
        refused.detail
    );
    assert_eq!(
        pending_gates(&pg, &seeded, &card).await.len(),
        1,
        "the ask stays open for a person"
    );

    publish_failing_before(&running, FAILING_KEY, &sop, reads).await;
    invoke_as(&pg, &seeded, agent, "approvals.decide", answer)
        .await
        .unwrap_or_else(|error| panic!("the process only reads again: {}", error.detail));
    // The answer is allowed, but the process is not the one the question was about.
    assert_eq!(root_runs_for(&pg, &seeded, &card, FAILING_KEY).await, 1);
    let gates = pending_gates(&pg, &seeded, &card).await;
    assert_eq!(gates.len(), 1, "a person is asked again: {gates:?}");
    assert_eq!(gates[0].1, "coach.ask_owner", "{gates:?}");
}

/// `@verify=COACHHO.15` — one approval carries the questions of two agents; neither may answer
/// it, and a third may.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nobody_whose_question_joined_an_ask_answers_it() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "two askers").await;
    let first = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let second = interrupted_by(&pg, &seeded, &running, &card, FAILING_TWICE_KEY).await;
    let mut askers = Vec::new();
    for (interruption, name) in [(first, "coach-test.first"), (second, "coach-test.second")] {
        let (status, body) = triage(&running, interruption, "job_defect", 0.2).await;
        assert_eq!(status, 200, "{body}");
        let agent = agent_principal(&pg, &seeded, name).await;
        remedied_for(&pg, &seeded, interruption, agent).await;
        askers.push(agent);
    }
    let gates = pending_gates(&pg, &seeded, &card).await;
    assert_eq!(gates.len(), 1, "one approval for the card: {gates:?}");
    let (status, body) = allow_agent_answers(&running, "coach.ask").await;
    assert_eq!(status, 200, "{body}");

    for asker in askers {
        let refused = agent_decides(&pg, &seeded, gates[0].0, asker).await;
        assert!(
            matches!(
                refused,
                Err(conveyor_store::approval::ApprovalStoreError::Illegal(
                    conveyor_domain::ApprovalError::RequesterCannotDecide
                ))
            ),
            "an asker may not answer: {refused:?}"
        );
    }
    let approver = agent_principal(&pg, &seeded, "coach-test.approver").await;
    agent_decides(&pg, &seeded, gates[0].0, approver)
        .await
        .expect("an agent that asked nothing answers");
}

/// `@verify=COACHHO.16` — a repeated signature escalates, and the question that was already open
/// still holds the card.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_escalated_repeat_leaves_the_open_ask_holding_the_card() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "asked, then repeated").await;
    let cause = json!({
        "card_id": card,
        "trigger_kind": "board_event",
        "signature": format!("board_event|card.moved|to:{active}"),
    });
    let (status, body) = running
        .invoke("coach.interrupt", TOKEN, cause.clone(), None, None, None)
        .await;
    assert_eq!(status, 201, "{body}");
    let interruption = Uuid::parse_str(&text(output(&body), "interruption_id")).expect("id");
    ask(&pg, &seeded, &running, interruption).await;
    let owner_ask = asked_of(&pg, &seeded, interruption).await;

    let (_, body) = running
        .invoke("coach.interrupt", TOKEN, cause, None, None, None)
        .await;
    assert_eq!(output(&body)["escalated"], json!(true), "{body}");
    let escalation = asked_of(&pg, &seeded, interruption)
        .await
        .expect("the escalation");
    assert_ne!(
        Some(escalation),
        owner_ask,
        "the interruption names the escalation"
    );
    // Only the owner's question is left: settle the escalation the way a decision would.
    sqlx::query("UPDATE approval SET status = 'approved' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(escalation)
        .execute(&pg.super_pool)
        .await
        .expect("settle the escalation");

    let (status, body) = running
        .invoke(
            "process_runs.start",
            TOKEN,
            json!({"card_id": card, "process_key": FAILING_KEY, "inputs": {}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "the open question holds the card: {body}");
    assert!(body.to_string().contains("coach_ask_pending"), "{body}");
}

// ── #4593 — a meeting does not answer the coach's questions ──────────────────────────────

/// Invoke one action as the signed-in person; anything but a success fails the test.
async fn act(running: &support::Running, action: &str, input: Value) -> Value {
    let (status, body) = running.invoke(action, TOKEN, input, None, None, None).await;
    assert!((200..300).contains(&status), "{action}: {status} {body}");
    output(&body).clone()
}

/// One open question of each kind: `(coach.ask, coach.ask_owner)`.
async fn both_asks(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    board: &str,
    active: &str,
) -> [Uuid; 2] {
    publish_ask_processes(running).await;
    let mut asks = Vec::new();
    for (key, gate) in [
        (FAILING_KEY, "coach.ask"),
        (PUBLISHING_KEY, "coach.ask_owner"),
    ] {
        let card = create_card(running, board, active, "feature", gate).await;
        let interruption = interrupted_by(pg, seeded, running, &card, key).await;
        let effect = ask(pg, seeded, running, interruption).await;
        assert_eq!(effect["gate"], json!(gate), "{effect}");
        asks.push(
            asked_of(pg, seeded, interruption)
                .await
                .expect("the open question"),
        );
    }
    [asks[0], asks[1]]
}

/// A pending approval any meeting may decide.
async fn ordinary_approval(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions)
         VALUES ($1, 'meeting_test', 'meeting', 'pending', 1) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the ordinary approval")
}

/// Open a meeting whose agenda takes up to `limit` pending approvals; return its id.
async fn open_meeting(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    lane: &str,
    limit: i64,
) -> Uuid {
    let export = conveyor_store::seed::catalogue_export().expect("the catalogue export");
    let meeting: Vec<_> = export
        .card_types
        .into_iter()
        .filter(|card_type| card_type.code == "meeting")
        .collect();
    assert_eq!(meeting.len(), 1, "the catalogue carries the meeting type");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::catalogue::import_card_types_tx(&mut tx, seeded.tenant, &meeting)
        .await
        .expect("import the meeting card type");
    tx.commit().await.expect("commit the card type");
    let scheduled = act(
        running,
        "meetings.schedule",
        json!({
            "title": "A meeting over approvals",
            "list_id": lane,
            "meeting_type_key": "coach_test_board",
            "convener_kind": "app_user",
            "convener_id": seeded.user_id,
            "policy": {
                "name": "Board",
                "decision_rule": "majority",
                "quorum": 1,
                "agenda_sources": [{"kind": "approval", "limit": limit}],
                "required_participation": [],
                "evidence_minimum": 0,
            },
        }),
    )
    .await;
    let id = text(&scheduled, "id");
    act(running, "meetings.open", json!({"meeting_id": id})).await;
    Uuid::parse_str(&id).expect("the meeting id")
}

/// The meeting's agenda: `(item, what it is about)`, in order.
async fn agenda_of(pg: &support::Pg, seeded: &support::Seeded, meeting: Uuid) -> Vec<(Uuid, Uuid)> {
    sqlx::query_as(
        "SELECT id, resolved_id FROM meeting_agenda_item
          WHERE tenant_id = $1 AND meeting_id = $2 ORDER BY sequence",
    )
    .bind(seeded.tenant_id)
    .bind(meeting)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the agenda")
}

/// An approval's status and how many decisions it holds.
async fn approval_state(
    pg: &support::Pg,
    seeded: &support::Seeded,
    approval: Uuid,
) -> (String, i64) {
    sqlx::query_as(
        "SELECT a.status, (SELECT count(*) FROM approval_decision d
                            WHERE d.tenant_id = a.tenant_id AND d.approval_id = a.id)
           FROM approval a WHERE a.tenant_id = $1 AND a.id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(approval)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the approval")
}

/// Take the caller's own seat and approve one agenda item.
async fn approve_item(
    running: &support::Running,
    seeded: &support::Seeded,
    meeting: Uuid,
    item: Uuid,
) {
    act(
        running,
        "meetings.position",
        json!({
            "meeting_id": meeting,
            "agenda_item_id": item,
            "participant_kind": "app_user",
            "participant_id": seeded.user_id,
            "stance": "approve",
            "surface": "web",
        }),
    )
    .await;
}

/// Seat the caller as an accepted member.
async fn take_seat(running: &support::Running, seeded: &support::Seeded, meeting: Uuid) {
    act(
        running,
        "meetings.invite",
        json!({
            "meeting_id": meeting,
            "participant_kind": "app_user",
            "participant_id": seeded.user_id,
            "seat": "member",
        }),
    )
    .await;
    act(
        running,
        "meetings.respond",
        json!({
            "meeting_id": meeting,
            "participant_kind": "app_user",
            "participant_id": seeded.user_id,
            "response": "accepted",
        }),
    )
    .await;
}

/// `@verify=COACHHO.17` — the agenda query leaves out both of the coach's questions, and they take
/// no place from the approvals a meeting may decide.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_meeting_agenda_leaves_out_coach_questions() {
    let (pg, running, seeded) = fixture().await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let asks = both_asks(&pg, &seeded, &running, &board, &active).await;
    let ordinary = ordinary_approval(&pg, &seeded).await;

    let decidable: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM approval
          WHERE tenant_id = $1 AND status = 'pending' AND NOT id = ANY($2)
          ORDER BY created_at, id",
    )
    .bind(seeded.tenant_id)
    .bind(asks.to_vec())
    .fetch_all(&pg.super_pool)
    .await
    .expect("the approvals a meeting may decide");
    assert_eq!(decidable.last(), Some(&ordinary), "the newest approval");

    // The questions are older than the ordinary approval, so a query that counted them would
    // reach the limit before it.
    let limit = i64::try_from(decidable.len()).expect("a small count");
    let meeting = open_meeting(&pg, &seeded, &running, &active, limit).await;
    let about: Vec<Uuid> = agenda_of(&pg, &seeded, meeting)
        .await
        .into_iter()
        .map(|(_, about)| about)
        .collect();
    assert_eq!(about, decidable, "the questions are {asks:?}");
}

/// `@verify=COACHHO.18` — adding one of the coach's questions by hand is refused by name.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_coach_question_cannot_be_added_to_an_agenda() {
    let (pg, running, seeded) = fixture().await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    // Opened first, so the agenda is empty whatever its query takes.
    let meeting = open_meeting(&pg, &seeded, &running, &active, 20).await;
    for approval in both_asks(&pg, &seeded, &running, &board, &active).await {
        let (status, body) = running
            .invoke(
                "meetings.agenda_add",
                TOKEN,
                json!({
                    "meeting_id": meeting,
                    "resolved_kind": "approval",
                    "resolved_id": approval,
                    "evidence_refs": [],
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 422, "{body}");
        assert_eq!(
            body["type"],
            json!("coach_ask_meeting_unsupported"),
            "{body}"
        );
    }
    let agenda = agenda_of(&pg, &seeded, meeting).await;
    assert!(agenda.is_empty(), "nothing was added: {agenda:?}");
}

/// `@verify=COACHHO.19` — a question that is on an agenda already is not decided there: the close
/// and the decision writer both refuse, the question stays open, and the item can be deferred so
/// the meeting can still end.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_meeting_does_not_decide_a_coach_question() {
    let (pg, running, seeded) = fixture().await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let meeting = open_meeting(&pg, &seeded, &running, &active, 20).await;
    take_seat(&running, &seeded, meeting).await;
    let asks = both_asks(&pg, &seeded, &running, &board, &active).await;
    let via = json!({"surface": "meeting", "channel": "web", "meeting_id": meeting});
    for (approval, sequence) in asks.into_iter().zip(1_i32..) {
        let item: Uuid = sqlx::query_scalar(
            "INSERT INTO meeting_agenda_item
                 (tenant_id, meeting_id, sequence, resolved_kind, resolved_id)
             VALUES ($1, $2, $3, 'approval', $4) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(meeting)
        .bind(sequence)
        .bind(approval)
        .fetch_one(&pg.super_pool)
        .await
        .expect("an item from before the rule");
        approve_item(&running, &seeded, meeting, item).await;

        let close = json!({"meeting_id": meeting, "agenda_item_id": item});
        let (status, body) = running
            .invoke("meetings.close_item", TOKEN, close, None, None, None)
            .await;
        assert_eq!(status, 422, "{body}");
        assert_eq!(
            body["type"],
            json!("coach_ask_meeting_unsupported"),
            "{body}"
        );

        let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scoped tx");
        let refused = conveyor_store::approval::record_meeting_decisions_tx(
            &mut tx,
            seeded.tenant,
            approval,
            &[conveyor_store::approval::MeetingDecisionRow {
                approver_id: Some(seeded.user_id),
                job_binding_id: None,
                participant_kind: "human",
                decision: "approve",
                note: "decided in a meeting",
                via: &via,
                decided_by_kind: "human",
            }],
            true,
        )
        .await;
        assert!(
            matches!(
                refused,
                Err(conveyor_store::approval::ApprovalStoreError::CoachAskMeetingUnsupported)
            ),
            "the decision writer refuses: {refused:?}"
        );
        // Committed, so a row written before the refusal would show.
        tx.commit().await.expect("commit");
        assert_eq!(
            approval_state(&pg, &seeded, approval).await,
            ("pending".to_owned(), 0),
            "the question stays open"
        );

        let deferred = act(
            &running,
            "meetings.defer",
            json!({
                "meeting_id": meeting,
                "agenda_item_id": item,
                "reason": "answered through approvals.decide",
            }),
        )
        .await;
        assert_eq!(deferred["outcome"], json!("deferred"), "{deferred}");
    }
    // No item holds the meeting open any more; only its minutes are missing.
    let (status, body) = running
        .invoke(
            "meetings.close",
            TOKEN,
            json!({"meeting_id": meeting}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("minutes_not_published"), "{body}");
}

/// `@verify=COACHHO.20` — beside an open question of the coach, a meeting still takes up and
/// decides an ordinary approval.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_meeting_still_decides_an_ordinary_approval() {
    let (pg, running, seeded) = fixture().await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let asks = both_asks(&pg, &seeded, &running, &board, &active).await;
    let ordinary = ordinary_approval(&pg, &seeded).await;
    let meeting = open_meeting(&pg, &seeded, &running, &active, 20).await;
    take_seat(&running, &seeded, meeting).await;
    let agenda = agenda_of(&pg, &seeded, meeting).await;
    assert!(
        agenda.iter().all(|(_, about)| !asks.contains(about)),
        "no question of the coach: {agenda:?}"
    );
    let (item, _) = *agenda
        .iter()
        .find(|(_, about)| *about == ordinary)
        .expect("the ordinary approval is on the agenda");

    approve_item(&running, &seeded, meeting, item).await;
    let closed = act(
        &running,
        "meetings.close_item",
        json!({"meeting_id": meeting, "agenda_item_id": item}),
    )
    .await;
    assert_eq!(closed["approval_status"], json!("approved"), "{closed}");
    assert_eq!(
        approval_state(&pg, &seeded, ordinary).await,
        ("approved".to_owned(), 1)
    );
    for approval in asks {
        assert_eq!(
            approval_state(&pg, &seeded, approval).await,
            ("pending".to_owned(), 0)
        );
    }
}

// ── REMEDY.1 / REMEDY.2 — the implied remedy must be one the interruption can carry (#1645) ──

/// `@verify=REMEDY.1` — a transient triage on a flow interruption routes to a remedy it can
/// apply. A flow interruption has no failed run, so its class's retry is not applicable; the
/// coach routes to the human ask and records the refused class, instead of failing with
/// `coach.no_run`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_flow_interruption_routes_to_a_remedy_it_can_apply() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "flow interrupted").await;
    let (status, body) = running
        .invoke(
            "coach.interrupt",
            TOKEN,
            json!({
                "card_id": card,
                "trigger_kind": "board_event",
                // A flow input carries its own repeat key (the producer's signature).
                "signature": format!("board_event|card.moved|to:{active}"),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let interruption =
        Uuid::parse_str(&text(output(&body), "interruption_id")).expect("the interruption id");

    let (status, body) = triage(&running, interruption, "transient", 0.9).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(
        status, 201,
        "a lawful triage produces a lawful remedy: {body}"
    );
    assert_eq!(text(output(&body), "remedy_class"), "ask");

    // The retry was refused by the interruption's own state, and the ask was APPLIED.
    let detail = remedy_detail(&pg, &seeded, interruption).await;
    assert_eq!(detail["effect"]["kind"], json!("ask"), "{detail}");
    assert_eq!(
        detail["fallback_from"]["remedy_class"],
        json!("retry"),
        "{detail}"
    );
    assert!(
        detail["fallback_from"]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("coach.no_run")),
        "the record names the refused class and its reason: {detail}"
    );
    let (_, state, _, _, approval) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(state, "remedied");
    assert!(approval.is_some(), "the ask opens a human gate");
}

/// `@verify=REMEDY.2` — a conveyor_defect triage on an intake card does not fail the run. The
/// class's block cannot move a card from intake to waiting; the coach routes to the human ask
/// and records the refused move, instead of failing with `card-move-not-allowed`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_defect_triage_on_an_intake_card_routes_to_ask() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, _active, _waiting) = board_lanes(&pg, &seeded).await;
    // The fixture board gets its intake lane; the project type's matrix has no intake entry, so
    // a move out of intake is refused exactly as the live board refused it.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let intake = conveyor_store::list::insert_list_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::list::NewList::new(
            Uuid::parse_str(&board).expect("board"),
            "Intake",
            Decimal::from(2),
            ListKind::Intake,
        ),
    )
    .await
    .expect("the intake lane")
    .id
    .to_string();
    tx.commit().await.expect("commit the intake lane");

    let card = create_card(&running, &board, &intake, "feature", "intake card").await;
    let run = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &run).await;
    let (interruption, _, _, _, _) = interruption_row(&pg, &seeded, &card).await;

    let (status, body) = triage(&running, interruption, "conveyor_defect", 0.95).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(
        status, 201,
        "a lawful triage produces a lawful remedy: {body}"
    );
    assert_eq!(text(output(&body), "remedy_class"), "ask");

    // The block was refused by the board's rules, and the ask was APPLIED.
    let detail = remedy_detail(&pg, &seeded, interruption).await;
    assert_eq!(detail["effect"]["kind"], json!("ask"), "{detail}");
    assert_eq!(
        detail["fallback_from"]["remedy_class"],
        json!("block"),
        "{detail}"
    );
    assert!(
        detail["fallback_from"]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("card-move-not-allowed")),
        "the record names the refused move: {detail}"
    );
    assert_eq!(
        card_lane(&pg, &seeded, &card).await,
        Uuid::parse_str(&intake).expect("intake id"),
        "the card stays in intake: the block was not half-applied"
    );
    let (_, state, _, _, approval) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(state, "remedied");
    assert!(approval.is_some(), "the ask opens a human gate");
}

// ── P2.1 — a repeat signature escalates ───────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_repeat_signature_escalates_instead_of_a_second_card() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "repeat").await;

    let first = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &first).await;
    let (interruption, _, signature, _, _) = interruption_row(&pg, &seeded, &card).await;

    // The same process, the same step, the same error class: the signature repeats.
    let second = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let outcome = err_card(&pg, &seeded, &second).await;
    assert!(
        outcome.coach_skipped,
        "a repeat never starts a second coach: {outcome:?}"
    );
    assert_eq!(
        count_cards_of_type(&pg, &seeded, &board, "coach").await,
        1,
        "still exactly one coach card"
    );
    let (_, state, signature_after, _, approval) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(signature_after, signature, "the same signature");
    assert_eq!(state, "escalated");
    assert!(approval.is_some(), "the escalation names its approval");
    let id = interruption;
    assert_eq!(remedy_count(&pg, &seeded, id).await, 0);
}

// ── P2.2 — an escalated signature is not retried ──────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_escalated_signature_is_not_retried() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "escalated").await;

    let first = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &first).await;
    let second = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &second).await;
    let (interruption, state, _, _, _) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(state, "escalated");

    // The escalated interruption carries no remedy and refuses one.
    let (status, body) = remedy(&running, interruption, Some("retry")).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(remedy_count(&pg, &seeded, interruption).await, 0);

    // A triage on it cannot be added either, and the card stays blocked where it is.
    let (_, state, _, _, _) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(
        state, "escalated",
        "an escalated signature stays blocked for its human"
    );
}

// ── P3.1 — a failed coach run never opens a coach card ────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_coach_run_never_opens_a_coach_card() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "coach fails").await;
    let run = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let outcome = err_card(&pg, &seeded, &run).await;
    let coach = coach_card_id(&pg, &seeded, &board).await;
    // The coach run occupies the coach card's one live root slot; finish it first.
    let coach_run = outcome.coach_run_id.expect("the coach run");
    execute_step(&pg, &seeded, &coach_run.to_string(), false).await;

    // The coach card's own run fails (a process in the coach family, on the coach card).
    let failed = fail_run(&pg, &seeded, &running, &coach.to_string(), BROKEN_COACH_KEY).await;

    // The handler refuses (defence for an already-queued job) and records the failure on the
    // coach card itself.
    let outcome = err_card(&pg, &seeded, &failed).await;
    assert!(outcome.coach_skipped, "no coach about a coach: {outcome:?}");
    assert_eq!(outcome.coach_run_id, None, "no run was started");
    assert!(
        outcome.commented,
        "the failure is recorded on the coach card"
    );
    assert_eq!(
        count_cards_of_type(&pg, &seeded, &board, "coach").await,
        1,
        "still exactly one coach card"
    );
    let bodies: Vec<String> =
        sqlx::query_scalar("SELECT body FROM comment WHERE tenant_id = $1 AND card_id = $2")
            .bind(seeded.tenant_id)
            .bind(coach)
            .fetch_all(&pg.super_pool)
            .await
            .expect("the coach card's comments");
    assert_eq!(bodies.len(), 1, "one failure comment on the coach card");
    assert!(bodies[0].contains("BLOCKED/flow_error"), "{bodies:?}");
}

// ── P3.2 — no further err.card job exists ────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_coach_chain_settles_at_one_card() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "chain").await;
    let run = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    assert_eq!(
        err_card_jobs_for(&pg, &seeded, &run).await,
        1,
        "the failure queues one job"
    );
    let outcome = err_card(&pg, &seeded, &run).await;
    let coach = coach_card_id(&pg, &seeded, &board).await;
    let coach_run = outcome.coach_run_id.expect("the coach run");
    execute_step(&pg, &seeded, &coach_run.to_string(), false).await;

    let failed = fail_run(&pg, &seeded, &running, &coach.to_string(), BROKEN_COACH_KEY).await;
    assert_eq!(
        err_card_jobs_for(&pg, &seeded, &failed).await,
        0,
        "a coach run's failure queues no err.card job at all"
    );
    assert_eq!(count_cards_of_type(&pg, &seeded, &board, "coach").await, 1);
}

// ── P4.1 — a systemic class opens one kata ───────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_systemic_class_without_a_pinned_instrument_escalates() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "systemic").await;
    let run = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &run).await;
    let (interruption, _, _, _, _) = interruption_row(&pg, &seeded, &card).await;
    let (status, body) = triage(&running, interruption, "conveyor_defect", 0.9).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(text(output(&body), "remedy_class"), "block");
    // Without a pin the coach cannot name an instrument: §6.3 forbids opening an unmeasurable
    // kata, so the candidate escalates to a person and no kata row is created (v1-p6-2).
    assert!(
        output(&body)["kata_id"].is_null(),
        "no kata without a pin: {body}"
    );
    let detail = remedy_detail(&pg, &seeded, interruption).await;
    assert!(
        detail["effect"]["kata_escalation"].is_string(),
        "the candidate escalates: {detail}"
    );
    let gates: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND gate = 'coach.kata'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the kata gates");
    assert_eq!(gates, 1, "one human gate names the missing instrument");
    let katas: i64 = sqlx::query_scalar("SELECT count(*) FROM kata WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the kata rows");
    assert_eq!(katas, 0, "an unmeasurable kata is not opened");
}

/// Structural criterion `a_systemic_class_opens_one_kata` (#1613 P3): a class the tenant policy
/// marks systemic opens exactly one kata and records it as the coach card's candidate; every
/// other class opens none. This test is its engine proof (exactly one measured kata, recorded in
/// the remedy's effect); `a_systemic_class_without_a_pinned_instrument_escalates` proves a
/// systemic policy with no pinned instrument opens none, and `a_transient_class_opens_no_kata`
/// proves a non-systemic class opens none.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_systemic_class_opens_one_measured_kata() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    // The card names its binding and the policy names a real locked instrument, the held-out
    // split and the pre-registered prediction — the three things §6.3 says a kata measures.
    let spine = support::kata::spine(&pg, &seeded).await;
    let instrument = support::kata::instrument(&pg, &seeded, &[0.5], &[0.0], &[0.5], &[0.0]).await;
    let pin = json!({
        "systemic_classes": ["conveyor_defect"],
        "kata": {
            "instrument_kind": "eval",
            "instrument_id": instrument.version_id,
            "instrument_version": "eval@1",
            "split": "test",
            "split_sha256": "a".repeat(64),
            "prediction": {
                "statement": "the coach removes the systemic class",
                "threshold": 0.05,
            },
            "base_ref": {"kind": "fixture", "version": 1},
        },
    });
    sqlx::query(
        "INSERT INTO decision_policy (tenant_id, kind, threshold, fail_policy, action, meta)
         VALUES ($1, 'coach.window', 0.5, 'open', 'block', $2)",
    )
    .bind(seeded.tenant_id)
    .bind(&pin)
    .execute(&pg.super_pool)
    .await
    .expect("the coach policy");
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_bound_card(
        &running,
        &board,
        &active,
        "feature",
        "systemic",
        spine.binding_id,
    )
    .await;
    let run = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &run).await;
    let (interruption, _, signature, _, _) = interruption_row(&pg, &seeded, &card).await;
    let (status, body) = triage(&running, interruption, "conveyor_defect", 0.9).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(text(output(&body), "remedy_class"), "block");
    let kata_id = output(&body)["kata_id"]
        .as_str()
        .expect("the systemic class opened a kata")
        .to_owned();

    let (signature_row, instrument_version): (String, String) = sqlx::query_as(
        "SELECT signature, instrument_version FROM kata WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&kata_id).expect("kata id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the kata row");
    assert_eq!(
        signature_row, signature,
        "the kata names the repeat signature"
    );
    assert_eq!(
        instrument_version, "eval@1",
        "the pinned instrument is recorded"
    );
    let katas: i64 = sqlx::query_scalar("SELECT count(*) FROM kata WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the kata count");
    assert_eq!(katas, 1, "the systemic class opens exactly one kata");

    // No documentation run: the systemic path opens the measured kata itself.
    let kata_runs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run r
           JOIN process p ON p.tenant_id = r.tenant_id AND p.id = r.process_id
          WHERE r.tenant_id = $1 AND r.card_id = $2 AND p.key = $3",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card).expect("card"))
    .bind(KATA_KEY)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the kata runs");
    assert_eq!(kata_runs, 0, "the old process-run path is gone");

    let detail = remedy_detail(&pg, &seeded, interruption).await;
    assert_eq!(detail["effect"]["kind"], json!("block"), "{detail}");
    assert_eq!(
        detail["effect"]["kata_id"].as_str(),
        Some(kata_id.as_str()),
        "the effect records the kata: {detail}"
    );
}

// ── P4.2 — a transient class opens none ─────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_transient_class_opens_no_kata() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "transient").await;
    let run = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &run).await;
    let (interruption, _, _, _, _) = interruption_row(&pg, &seeded, &card).await;
    let (status, body) = triage(&running, interruption, "transient", 0.9).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(status, 201, "{body}");
    assert!(output(&body)["kata_id"].is_null(), "no kata: {body}");
    let kata_run_rows: i64 = sqlx::query_scalar("SELECT count(*) FROM kata WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the kata rows");
    assert_eq!(kata_run_rows, 0, "a transient class opens no kata");
    let kata_runs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run r
           JOIN process p ON p.tenant_id = r.tenant_id AND p.id = r.process_id
          WHERE r.tenant_id = $1 AND r.card_id = $2 AND p.key = $3",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card).expect("card"))
    .bind(KATA_KEY)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the kata runs");
    assert_eq!(kata_runs, 0);
}

/// @verify=COACH.4 — a systemic finding does not stop at the process-run id (T4, v1-p6-2): the
/// coach opens one measured kata candidate at `kata.open`, carrying its record, instrument,
/// threshold, held-out measurement pin and adoption gate, and the T5 handoff begins there.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn systemic_finding_produces_a_kata_candidate() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    // The card names its binding and the policy names a real locked instrument, the held-out
    // split and the pre-registered prediction — the three things §6.3 says a kata measures.
    let spine = support::kata::spine(&pg, &seeded).await;
    let instrument = support::kata::instrument(&pg, &seeded, &[0.5], &[0.0], &[0.5], &[0.0]).await;
    let pin = json!({
        "systemic_classes": ["conveyor_defect"],
        "kata": {
            "instrument_kind": "eval",
            "instrument_id": instrument.version_id,
            "instrument_version": "eval@1",
            "split": "test",
            "split_sha256": "a".repeat(64),
            "prediction": {
                "statement": "the coach removes the systemic class",
                "threshold": 0.05,
            },
            "base_ref": {"kind": "fixture", "version": 1},
        },
    });
    sqlx::query(
        "INSERT INTO decision_policy (tenant_id, kind, threshold, fail_policy, action, meta)
         VALUES ($1, 'coach.window', 0.5, 'open', 'block', $2)",
    )
    .bind(seeded.tenant_id)
    .bind(&pin)
    .execute(&pg.super_pool)
    .await
    .expect("the coach policy");
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_bound_card(
        &running,
        &board,
        &active,
        "feature",
        "systemic",
        spine.binding_id,
    )
    .await;
    let run = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &run).await;
    let (interruption, _, signature, _, _) = interruption_row(&pg, &seeded, &card).await;
    let (status, body) = triage(&running, interruption, "conveyor_defect", 0.9).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(status, 201, "{body}");
    let kata_id = output(&body)["kata_id"]
        .as_str()
        .expect("the systemic finding opened a kata candidate")
        .to_owned();

    // The record: the kata row carries the signature, the instrument, the threshold and the
    // held-out measurement pin.
    let (sig, instrument_version, threshold, split, prediction): (
        String,
        Option<String>,
        Option<f64>,
        Option<String>,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT signature, instrument_version, threshold, split,
                prediction_payload->>'statement'
           FROM kata WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&kata_id).expect("kata id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the kata record");
    assert_eq!(sig, signature, "the kata records the repeat signature");
    assert_eq!(
        instrument_version.as_deref(),
        Some("eval@1"),
        "the instrument is recorded"
    );
    assert_eq!(threshold, Some(0.05), "the threshold is recorded");
    assert_eq!(
        split.as_deref(),
        Some("test"),
        "the measurement reads the held-out split"
    );
    assert!(
        prediction.is_some(),
        "the pre-registered prediction is recorded"
    );

    // The adoption gate: the candidate opens at `proposed`, titled by the signature.
    let (candidate_title, candidate_rationale, candidate_status): (String, String, String) =
        sqlx::query_as(
            "SELECT title, rationale, status
               FROM kata_candidate WHERE tenant_id = $1 AND kata_id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&kata_id).expect("kata id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the kata candidate");
    assert_eq!(
        candidate_title, signature,
        "the candidate is titled by the repeat signature"
    );
    assert_eq!(
        candidate_rationale, "Coach escalation",
        "the candidate records the coach escalation"
    );
    assert_eq!(
        candidate_status, "proposed",
        "the candidate opens at the adoption gate"
    );

    // The handoff starts at `kata.open`: the measured kata is opened directly, not by a
    // documentation run of the kata process.
    let kata_runs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run r
           JOIN process p ON p.tenant_id = r.tenant_id AND p.id = r.process_id
          WHERE r.tenant_id = $1 AND r.card_id = $2 AND p.key = $3",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card).expect("card"))
    .bind(KATA_KEY)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the kata runs");
    assert_eq!(
        kata_runs, 0,
        "the handoff opens the measured kata at kata.open; no documentation run is spawned"
    );

    let detail = remedy_detail(&pg, &seeded, interruption).await;
    assert_eq!(
        detail["effect"]["kata_id"].as_str(),
        Some(kata_id.as_str()),
        "the effect records the kata: {detail}"
    );
}

// ── P6 — the remedy is applied, not only recorded ─────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_injected_failure_plus_coach_remedy_changes_the_run_state() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "retry applied").await;
    let failed = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &failed).await;
    let (interruption, _, _, _, _) = interruption_row(&pg, &seeded, &card).await;
    let (status, body) = triage(&running, interruption, "transient", 0.9).await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(status, 201, "{body}");

    // The retry is a real second run of the failed process on the interrupted card — not only a
    // remedy row. Its id is the effect the remedy recorded.
    let detail = remedy_detail(&pg, &seeded, interruption).await;
    assert_eq!(detail["effect"]["kind"], json!("retry"), "{detail}");
    let effect_run = Uuid::parse_str(
        detail["effect"]["run_id"]
            .as_str()
            .unwrap_or_else(|| panic!("no effect run id in {detail}")),
    )
    .expect("the effect run id");
    assert_eq!(
        root_runs_for(&pg, &seeded, &card, FAILING_KEY).await,
        2,
        "the failure and its rerun"
    );
    let (run_card, run_status): (Option<Uuid>, String) =
        sqlx::query_as("SELECT card_id, status FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(effect_run)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the retry run");
    assert_eq!(run_card, Some(Uuid::parse_str(&card).expect("card")));
    assert_eq!(run_status, "running", "the rerun is started, not queued");

    let (_, state, _, class, _) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(state, "remedied");
    assert_eq!(class.as_deref(), Some("transient"));
    assert_eq!(remedy_count(&pg, &seeded, interruption).await, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_move_remedy_returns_the_card_to_the_active_lane() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "move applied").await;
    let failed = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &failed).await;
    assert_eq!(
        card_lane(&pg, &seeded, &card).await,
        Uuid::parse_str(&waiting).expect("waiting lane"),
        "err.card blocked the card first"
    );
    let (interruption, _, _, _, _) = interruption_row(&pg, &seeded, &card).await;
    let (status, body) = triage(&running, interruption, "transient", 0.9).await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = remedy(&running, interruption, Some("move")).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(
        card_lane(&pg, &seeded, &card).await,
        Uuid::parse_str(&active).expect("active lane"),
        "the move remedy moved the card through cards.move"
    );
    let detail = remedy_detail(&pg, &seeded, interruption).await;
    assert_eq!(detail["effect"]["kind"], json!("move"), "{detail}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_repull_remedy_queues_the_boards_pull() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "repull applied").await;
    let failed = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &failed).await;
    let (interruption, _, _, _, _) = interruption_row(&pg, &seeded, &card).await;
    let (status, body) = triage(&running, interruption, "job_defect", 0.9).await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(text(output(&body), "remedy_class"), "repull");

    let detail = remedy_detail(&pg, &seeded, interruption).await;
    assert_eq!(detail["effect"]["kind"], json!("repull"), "{detail}");
    let jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'wip.pull' AND status = 'pending'
            AND payload->>'board_id' = $2",
    )
    .bind(seeded.tenant_id)
    .bind(&board)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the re-pull job");
    assert_eq!(jobs, 1, "the repull remedy queues the board's pull");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_remedy_whose_effect_fails_is_not_marked_remedied() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "effect fails").await;
    let failed = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &failed).await;
    let (interruption, _, _, _, _) = interruption_row(&pg, &seeded, &card).await;
    let (status, body) = triage(&running, interruption, "transient", 0.9).await;
    assert_eq!(status, 200, "{body}");

    // Inject the failure: a live root run on the card makes the retry's `uq_run_live` guard
    // refuse, which is exactly the production "something is already executing" answer.
    start(&running, &card, HOLD_KEY, json!({})).await;

    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(status, 409, "the failed effect refuses the remedy: {body}");
    assert_eq!(
        remedy_count(&pg, &seeded, interruption).await,
        0,
        "no remedy is written for an effect that did not happen"
    );
    let (_, state, _, class, _) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(state, "open", "the interruption is still open");
    assert_eq!(class.as_deref(), Some("transient"));
}

// ── #4593 — which reruns the coach starts by itself ───────────────────────────────────────

/// Fail `key` on a new card, triage it `transient` with confidence and let the coach derive its
/// remedy. Returns the card, the interruption, the remedy's class and its recorded detail.
async fn confident_retry(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    (board, active): (&str, &str),
    key: &str,
) -> (String, Uuid, String, Value) {
    let card = create_card(running, board, active, "feature", key).await;
    let interruption = interrupted_by(pg, seeded, running, &card, key).await;
    let (class, detail) = derive_retry(pg, seeded, running, interruption).await;
    (card, interruption, class, detail)
}

/// Triage an interruption `transient` with confidence and let the coach derive its remedy.
async fn derive_retry(
    pg: &support::Pg,
    seeded: &support::Seeded,
    running: &support::Running,
    interruption: Uuid,
) -> (String, Value) {
    let (status, body) = triage(running, interruption, "transient", 0.95).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = remedy(running, interruption, None).await;
    assert_eq!(status, 201, "{body}");
    (
        text(output(&body), "remedy_class"),
        remedy_detail(pg, seeded, interruption).await,
    )
}

/// The remedy asked a person instead of starting `key` again, and says why.
async fn assert_a_person_decides(
    pg: &support::Pg,
    seeded: &support::Seeded,
    (card, key): (&str, &str),
    (class, detail): (&str, &Value),
    why: &str,
) {
    assert_eq!(class, "ask", "{key}: {detail}");
    assert_eq!(
        root_runs_for(pg, seeded, card, key).await,
        1,
        "{key}: only the failed run exists"
    );
    assert_eq!(
        detail["effect"]["gate"],
        json!("coach.ask_owner"),
        "{key}: {detail}"
    );
    let fallback = &detail["fallback_from"];
    assert_eq!(fallback["remedy_class"], json!("retry"), "{key}: {detail}");
    let reason = fallback["reason"].as_str().unwrap_or_default();
    assert!(
        reason.contains("coach.rerun_needs_person") && reason.contains(why),
        "{key}: the record names why a person decides: {detail}"
    );
    let gates = pending_gates(pg, seeded, card).await;
    assert_eq!(gates.len(), 1, "{key}: one question: {gates:?}");
    assert_eq!(gates[0].1, "coach.ask_owner", "{key}: {gates:?}");
}

/// `@verify=COACHHO.21` — a person decides whether a process that publishes, spends, deletes or
/// contacts someone runs again, however sure the coach is of its diagnosis.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rerun_that_acts_outside_the_board_asks_a_person() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let sop = publish_sop(&running, "coach.test.acting").await;
    for (action, kind, template) in [
        (
            "documents.publish",
            "computed",
            json!({"id": MISSING_CARD, "publish": true}),
        ),
        (
            "media.generate_video",
            "wait",
            json!({"prompt": "a conveyor belt"}),
        ),
        ("cards.archive", "computed", json!({"id": "{{card.id}}"})),
        (
            "youtube.upload",
            "wait",
            json!({"document_id": MISSING_CARD, "title": "A video", "privacy": "public"}),
        ),
    ] {
        let key = format!("coach-test.acting-{action}");
        publish_failing_before(
            &running,
            &key,
            &sop,
            json!({"kind": kind, "action": action, "input_template": template}),
        )
        .await;
        let (card, _, class, detail) =
            confident_retry(&pg, &seeded, &running, (&board, &active), &key).await;
        assert_a_person_decides(&pg, &seeded, (&card, &key), (&class, &detail), action).await;
    }
}

/// `@verify=COACHHO.22` — a process that only reads and does listed internal work starts again by
/// itself, and nobody is asked.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rerun_of_internal_work_starts_by_itself() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let sop = publish_sop(&running, "coach.test.board_only").await;
    for (action, template) in [
        ("cards.get", json!({"id": "{{card.id}}"})),
        (
            "cards.comment",
            json!({"id": "{{card.id}}", "body": "done"}),
        ),
    ] {
        let key = format!("coach-test.internal-{action}");
        publish_failing_before(
            &running,
            &key,
            &sop,
            json!({"action": action, "input_template": template}),
        )
        .await;
        let (card, _, class, detail) =
            confident_retry(&pg, &seeded, &running, (&board, &active), &key).await;
        assert_eq!(class, "retry", "{action}: {detail}");
        assert_eq!(
            root_runs_for(&pg, &seeded, &card, &key).await,
            2,
            "{action}"
        );
        assert!(
            pending_gates(&pg, &seeded, &card).await.is_empty(),
            "{action}: nobody is asked"
        );
    }
}

/// `@verify=COACHHO.23` — a person decides when the engine cannot tell what the rerun would do. The
/// version that would start is the one judged, not the version that failed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rerun_the_engine_cannot_classify_asks_a_person() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let lanes = (board.as_str(), active.as_str());
    let sop = publish_sop(&running, "coach.test.unclassified").await;

    // A step whose card nobody knows before the run.
    let key = "coach-test.unclassified-step";
    publish_failing_before(
        &running,
        key,
        &sop,
        json!({
            "action": "cards.move",
            "input_template": {"id": MISSING_CARD, "list_id": "{{board.lists.done}}"},
        }),
    )
    .await;
    let (card, _, class, detail) = confident_retry(&pg, &seeded, &running, lanes, key).await;
    assert_a_person_decides(&pg, &seeded, (&card, key), (&class, &detail), "not known").await;

    // The version that failed only read; the one published since then publishes.
    let key = "coach-test.newer-version";
    let reads = json!({"action": "cards.get", "input_template": {"id": "{{card.id}}"}});
    publish_failing_before(&running, key, &sop, reads).await;
    let card = create_card(&running, &board, &active, "feature", key).await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, key).await;
    let publishes = json!({
        "action": "documents.publish",
        "input_template": {"id": MISSING_CARD, "publish": true},
    });
    publish_failing_before(&running, key, &sop, publishes).await;
    let (class, detail) = derive_retry(&pg, &seeded, &running, interruption).await;
    assert_a_person_decides(
        &pg,
        &seeded,
        (&card, key),
        (&class, &detail),
        "documents.publish",
    )
    .await;

    // No published version is left to read.
    let key = "coach-test.no-version";
    let process = publish_process(
        &running,
        key,
        "cards.get",
        &sop,
        json!({"id": MISSING_CARD}),
    )
    .await;
    let card = create_card(&running, &board, &active, "feature", key).await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, key).await;
    act(&running, "processes.retire", json!({"process_id": process})).await;
    let (class, detail) = derive_retry(&pg, &seeded, &running, interruption).await;
    assert_a_person_decides(
        &pg,
        &seeded,
        (&card, key),
        (&class, &detail),
        "no published version",
    )
    .await;
}

/// `@verify=COACHHO.24` — naming the retry in the call does not replace the question: the call is
/// refused, nothing starts, and the interruption stays open for the derived remedy, which asks.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_named_retry_that_needs_a_person_is_refused() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "named retry").await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, PUBLISHING_KEY).await;
    let (status, body) = triage(&running, interruption, "transient", 0.95).await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = remedy(&running, interruption, Some("retry")).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("coach.rerun_needs_person"), "{body}");
    assert_eq!(root_runs_for(&pg, &seeded, &card, PUBLISHING_KEY).await, 1);
    assert_eq!(remedy_count(&pg, &seeded, interruption).await, 0);

    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(status, 201, "{body}");
    let class = text(output(&body), "remedy_class");
    let detail = remedy_detail(&pg, &seeded, interruption).await;
    assert_a_person_decides(
        &pg,
        &seeded,
        (&card, PUBLISHING_KEY),
        (&class, &detail),
        "documents.publish",
    )
    .await;
}

/// `@verify=COACHHO.25` — a move that would start the card type's own process follows the same
/// rule: the card stays where it is until a person decides.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_move_that_starts_outside_work_needs_a_person() {
    const CARD_TYPE: &str = "development_feature_new";
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue vocabulary");
    conveyor_store::process_seed::apply_type(&pg.runtime, seeded.tenant, CARD_TYPE)
        .await
        .expect("the card type's processes publish");
    let (board, active, waiting) = board_lanes(&pg, &seeded).await;
    sqlx::query(
        "UPDATE catalogue_entry SET meta = $2
          WHERE tenant_id = $1 AND kind = 'project_type' AND code = 'coach_fixture'",
    )
    .bind(seeded.tenant_id)
    .bind(json!({"matrix": {CARD_TYPE: {
        "active": ["active", "waiting"],
        "waiting": ["active", "waiting"]
    }}}))
    .execute(&pg.super_pool)
    .await
    .expect("the card type's matrix");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);

    let card = create_card(&running, &board, &active, CARD_TYPE, "moved back").await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let waiting = Uuid::parse_str(&waiting).expect("the waiting lane");
    assert_eq!(card_lane(&pg, &seeded, &card).await, waiting);
    let (status, body) = triage(&running, interruption, "transient", 0.95).await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = remedy(&running, interruption, Some("move")).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("coach.rerun_needs_person"), "{body}");
    let started = format!("{CARD_TYPE}.DOING");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains(&started)),
        "{body}"
    );
    assert_eq!(root_runs_for(&pg, &seeded, &card, &started).await, 0);
    assert_eq!(card_lane(&pg, &seeded, &card).await, waiting);

    // The same move by a person starts it.
    let (status, view) = running
        .invoke("cards.get", TOKEN, json!({"id": card}), None, None, None)
        .await;
    assert_eq!(status, 200, "{view}");
    let etag = format!("\"{}\"", output(&view)["card"]["version"]);
    let (status, body) = running
        .invoke(
            "cards.move",
            TOKEN,
            json!({"id": card, "list_id": active}),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(root_runs_for(&pg, &seeded, &card, &started).await, 1);
}

/// `@verify=COACHHO.26` — a pull of the board would start work on a card that waits in intake, and
/// nobody knows beforehand which: a person decides.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_repull_of_a_card_in_intake_asks_a_person() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, _active, _waiting) = board_lanes(&pg, &seeded).await;
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let intake = conveyor_store::list::insert_list_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::list::NewList::new(
            Uuid::parse_str(&board).expect("board"),
            "Intake",
            Decimal::from(2),
            ListKind::Intake,
        ),
    )
    .await
    .expect("the intake lane")
    .id;
    tx.commit().await.expect("commit the intake lane");

    let card = create_card(
        &running,
        &board,
        &intake.to_string(),
        "feature",
        "waits in intake",
    )
    .await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
    assert_eq!(card_lane(&pg, &seeded, &card).await, intake);
    let (status, body) = triage(&running, interruption, "job_defect", 0.95).await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = remedy(&running, interruption, Some("repull")).await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], json!("coach.rerun_needs_person"), "{body}");
    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(text(output(&body), "remedy_class"), "ask");
    let detail = remedy_detail(&pg, &seeded, interruption).await;
    assert_eq!(
        detail["fallback_from"]["remedy_class"],
        json!("repull"),
        "{detail}"
    );
    assert_eq!(
        detail["effect"]["gate"],
        json!("coach.ask_owner"),
        "{detail}"
    );
    let jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'wip.pull' AND payload->>'board_id' = $2",
    )
    .bind(seeded.tenant_id)
    .bind(&board)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the re-pull jobs");
    assert_eq!(jobs, 0, "no pull is queued");
}

// ── #4593 — what the answer to a question does ────────────────────────────────────────────

/// Answer a question as a second person: whoever asked may not answer.
async fn answers(running: &support::Running, approval: Uuid, decision: &str) -> (u16, Value) {
    running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval, "decision": decision, "note": "decided"}),
            None,
            None,
            None,
        )
        .await
}

/// Start `key` on the card the way the engine does.
async fn engine_starts(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
    key: &str,
) -> Result<(), conveyor_actions::ActionError> {
    invoke_as(
        pg,
        seeded,
        ("service", Uuid::nil(), conveyor_auth::Role::KataExecutor),
        "process_runs.start",
        json!({"card_id": card, "process_key": key, "inputs": {}}),
    )
    .await
}

/// Change the card's description as a person does.
async fn describe(running: &support::Running, card: &str, description: &str) {
    let view = act(running, "cards.get", json!({"id": card})).await;
    let etag = format!("\"{}\"", view["card"]["version"]);
    let (status, body) = running
        .invoke(
            "cards.update",
            TOKEN,
            json!({"id": card, "description": description}),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

/// What the engine recorded about the answer to a question.
async fn outcome_of(pg: &support::Pg, seeded: &support::Seeded, approval: Uuid) -> Value {
    sqlx::query_scalar(
        "SELECT coalesce(meta->'outcome', 'null'::jsonb) FROM approval
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(approval)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the answered question")
}

/// `@verify=COACHHO.28` — after a no, no retry, move, repull or automatic start begins work on the
/// card; a person's own start does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_no_holds_the_card_until_a_person_starts_it() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "answered no").await;
    let asked = interrupted_by(&pg, &seeded, &running, &card, PUBLISHING_KEY).await;
    let transient = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let defect = interrupted_by(&pg, &seeded, &running, &card, FAILING_TWICE_KEY).await;
    let lane = card_lane(&pg, &seeded, &card).await;
    let (class, detail) = derive_retry(&pg, &seeded, &running, asked).await;
    assert_eq!(class, "ask", "{detail}");
    let question = pending_gates(&pg, &seeded, &card).await[0].0;
    let (status, body) = answers(&running, question, "reject").await;
    assert_eq!(status, 200, "{body}");

    for (interruption, class, remedies) in [
        (transient, "transient", vec!["retry", "move"]),
        (defect, "job_defect", vec!["repull"]),
    ] {
        let (status, body) = triage(&running, interruption, class, 0.95).await;
        assert_eq!(status, 200, "{body}");
        for named in remedies {
            let (status, body) = remedy(&running, interruption, Some(named)).await;
            assert_eq!(status, 409, "{named}: {body}");
            assert_eq!(body["type"], json!("coach_answered_no"), "{named}: {body}");
        }
    }
    for key in [FAILING_KEY, PUBLISHING_KEY] {
        let refused = engine_starts(&pg, &seeded, &card, key)
            .await
            .expect_err("an automatic start of held work");
        assert_eq!(refused.code, "coach_answered_no", "{}", refused.detail);
        assert_eq!(root_runs_for(&pg, &seeded, &card, key).await, 1, "{key}");
    }
    assert_eq!(card_lane(&pg, &seeded, &card).await, lane);

    // A person starts it, and that lifts the hold.
    act(
        &running,
        "process_runs.start",
        json!({"card_id": card, "process_key": FAILING_KEY, "inputs": {}}),
    )
    .await;
    assert_eq!(
        root_runs_for(&pg, &seeded, &card, FAILING_KEY).await,
        2,
        "the person's own start"
    );
    let refusal = conveyor_store::coach::dispatch_refusal_tx(
        &mut pg.super_pool.acquire().await.expect("connection"),
        seeded.tenant,
        Uuid::parse_str(&card).expect("card"),
    )
    .await
    .expect("the card's hold");
    assert!(refusal.is_none(), "nothing holds the card: {refusal:?}");
}

/// `@verify=COACHHO.29` — after a no, the coach may ask again. The new question is a person's, also
/// for internal work, and a yes to it starts that work.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_later_yes_lifts_an_earlier_no() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "asked again").await;
    let first = interrupted_by(&pg, &seeded, &running, &card, PUBLISHING_KEY).await;
    let second = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
    derive_retry(&pg, &seeded, &running, first).await;
    let question = pending_gates(&pg, &seeded, &card).await[0].0;
    let (status, body) = answers(&running, question, "reject").await;
    assert_eq!(status, 200, "{body}");

    let (class, detail) = derive_retry(&pg, &seeded, &running, second).await;
    assert_eq!(class, "ask", "the earlier no still holds: {detail}");
    assert_eq!(
        detail["effect"]["gate"],
        json!("coach.ask_owner"),
        "{detail}"
    );
    assert_eq!(root_runs_for(&pg, &seeded, &card, FAILING_KEY).await, 1);
    let again = pending_gates(&pg, &seeded, &card).await[0].0;
    let (status, body) = answers(&running, again, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(root_runs_for(&pg, &seeded, &card, FAILING_KEY).await, 2);
    assert_eq!(root_runs_for(&pg, &seeded, &card, PUBLISHING_KEY).await, 1);
}

/// `@verify=COACHHO.50` — a person lifts a block: by starting the card, or with a yes to the question
/// the coach asks instead of a remedy the block refuses. An automatic start does not.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_person_lifts_a_block() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    for asked in [false, true] {
        let card = create_card(&running, &board, &active, "feature", "blocked").await;
        let defect = interrupted_by(&pg, &seeded, &running, &card, PUBLISHING_KEY).await;
        let other = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
        let (status, body) = triage(&running, defect, "conveyor_defect", 0.95).await;
        assert_eq!(status, 200, "{body}");
        let (status, body) = remedy(&running, defect, Some("block")).await;
        assert_eq!(status, 201, "{body}");
        let refused = engine_starts(&pg, &seeded, &card, FAILING_KEY)
            .await
            .expect_err("an automatic start of a blocked card");
        assert_eq!(refused.code, "coach_blocked", "{}", refused.detail);

        if asked {
            let (class, detail) = derive_retry(&pg, &seeded, &running, other).await;
            assert_eq!(class, "ask", "{detail}");
            let gate = &detail["effect"]["gate"];
            assert_eq!(gate, &json!("coach.ask_owner"), "{detail}");
            let question = pending_gates(&pg, &seeded, &card).await[0].0;
            let (status, body) = answers(&running, question, "approve").await;
            assert_eq!(status, 200, "{body}");
        } else {
            start(&running, &card, FAILING_KEY, json!({})).await;
        }
        assert_eq!(
            root_runs_for(&pg, &seeded, &card, FAILING_KEY).await,
            2,
            "asked: {asked}"
        );
        let refusal = conveyor_store::coach::dispatch_refusal_tx(
            &mut pg.super_pool.acquire().await.expect("connection"),
            seeded.tenant,
            Uuid::parse_str(&card).expect("card"),
        )
        .await
        .expect("the card's hold");
        assert!(refusal.is_none(), "nothing holds the card: {refusal:?}");
    }
}

/// `@verify=COACHHO.51` — a block that came after the question voids the yes: a person is asked again,
/// and the yes to that question starts the work.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_yes_from_before_a_block_asks_again() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "blocked later").await;
    let asked = interrupted_by(&pg, &seeded, &running, &card, PUBLISHING_KEY).await;
    let defect = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let (class, detail) = derive_retry(&pg, &seeded, &running, asked).await;
    assert_eq!(class, "ask", "{detail}");
    let (status, body) = triage(&running, defect, "conveyor_defect", 0.95).await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = remedy(&running, defect, Some("block")).await;
    assert_eq!(status, 201, "{body}");

    let question = pending_gates(&pg, &seeded, &card).await[0].0;
    let (status, body) = answers(&running, question, "approve").await;
    assert_eq!(status, 200, "{body}");
    let runs = root_runs_for(&pg, &seeded, &card, PUBLISHING_KEY).await;
    assert_eq!(runs, 1, "the yes was given before the block");
    let gates = pending_gates(&pg, &seeded, &card).await;
    assert_eq!(gates.len(), 1, "{gates:?}");
    assert_eq!(gates[0].1, "coach.ask_owner");
    let (status, body) = answers(&running, gates[0].0, "approve").await;
    assert_eq!(status, 200, "{body}");
    let runs = root_runs_for(&pg, &seeded, &card, PUBLISHING_KEY).await;
    assert_eq!(runs, 2, "the later yes counts");
}

/// `@verify=COACHHO.30` — a yes starts the work the question named, once, and a second answer starts
/// nothing. It holds for a person's answer and for an agent's.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_yes_starts_the_asked_work_once() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let (card, _, class, detail) =
        confident_retry(&pg, &seeded, &running, (&board, &active), PUBLISHING_KEY).await;
    assert_eq!(class, "ask", "{detail}");
    let (question, _, meta) = pending_gates(&pg, &seeded, &card).await[0].clone();
    assert!(
        meta["description"]
            .as_str()
            .is_some_and(|text| text.contains("Yes starts") && text.contains(PUBLISHING_KEY)),
        "the question says what a yes does: {meta}"
    );
    let (status, body) = answers(&running, question, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(root_runs_for(&pg, &seeded, &card, PUBLISHING_KEY).await, 2);
    let outcome = outcome_of(&pg, &seeded, question).await;
    assert_eq!(outcome["state"], json!("started"), "{outcome}");
    let (status, body) = answers(&running, question, "approve").await;
    assert_eq!(status, 409, "an answered question: {body}");
    assert_eq!(root_runs_for(&pg, &seeded, &card, PUBLISHING_KEY).await, 2);

    let card = create_card(&running, &board, &active, "feature", "an agent's yes").await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let effect = ask(&pg, &seeded, &running, interruption).await;
    assert_eq!(effect["gate"], json!("coach.ask"), "{effect}");
    let (status, body) = allow_agent_answers(&running, "coach.ask").await;
    assert_eq!(status, 200, "{body}");
    let question = pending_gates(&pg, &seeded, &card).await[0].0;
    let approver = agent_principal(&pg, &seeded, "coach-test.approver").await;
    invoke_as(
        &pg,
        &seeded,
        ("agent", approver, conveyor_auth::Role::Admin),
        "approvals.decide",
        json!({"approval_id": question, "decision": "approve", "note": "again"}),
    )
    .await
    .unwrap_or_else(|error| panic!("the agent's yes: {}", error.detail));
    assert_eq!(root_runs_for(&pg, &seeded, &card, FAILING_KEY).await, 2);
}

/// `@verify=COACHHO.31` — a yes is for the card and the process the question was about. When either
/// has changed, nothing starts and a person is asked again; the yes to that question starts it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_yes_after_a_change_asks_again() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let sop = publish_sop(&running, "coach.test.changed").await;
    let key = "coach-test.changed";
    let publishes = |id: &str| {
        json!({
            "action": "documents.publish",
            "input_template": {"id": id, "publish": true},
        })
    };
    publish_failing_before(&running, key, &sop, publishes(MISSING_CARD)).await;

    for changed in ["description", "process"] {
        let (card, _, class, detail) =
            confident_retry(&pg, &seeded, &running, (&board, &active), key).await;
        assert_eq!(class, "ask", "{changed}: {detail}");
        let question = pending_gates(&pg, &seeded, &card).await[0].0;
        if changed == "description" {
            describe(&running, &card, "Something else entirely").await;
        } else {
            publish_failing_before(&running, key, &sop, publishes("{{card.id}}")).await;
        }

        let (status, body) = answers(&running, question, "approve").await;
        assert_eq!(status, 200, "{changed}: {body}");
        assert_eq!(
            root_runs_for(&pg, &seeded, &card, key).await,
            1,
            "{changed}: nothing starts"
        );
        let outcome = outcome_of(&pg, &seeded, question).await;
        assert_eq!(outcome["state"], json!("lapsed"), "{changed}: {outcome}");
        assert_eq!(outcome["changed"], json!([changed]), "{outcome}");
        let gates = pending_gates(&pg, &seeded, &card).await;
        assert_eq!(gates.len(), 1, "{changed}: asked again: {gates:?}");
        assert_eq!(gates[0].1, "coach.ask_owner", "{changed}: {gates:?}");
        assert_ne!(gates[0].0, question, "{changed}");
        let refused = engine_starts(&pg, &seeded, &card, key)
            .await
            .expect_err("the new question holds the card");
        assert_eq!(refused.code, "coach_ask_pending", "{}", refused.detail);

        let (status, body) = answers(&running, gates[0].0, "approve").await;
        assert_eq!(status, 200, "{changed}: {body}");
        assert_eq!(
            root_runs_for(&pg, &seeded, &card, key).await,
            2,
            "{changed}"
        );
    }
}

/// Add an intake lane to the fixture board.
async fn intake_lane(pg: &support::Pg, seeded: &support::Seeded, board: Uuid) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let intake = conveyor_store::list::insert_list_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::list::NewList::new(board, "Intake", Decimal::from(2), ListKind::Intake),
    )
    .await
    .expect("the intake lane")
    .id;
    tx.commit().await.expect("commit the intake lane");
    intake
}

/// `@verify=COACHHO.32` — a yes about a card in intake queues the pull of that card, once. A card
/// that changes before the pull reaches it is asked about again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_yes_about_an_intake_card_queues_its_pull() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, _active, _waiting) = board_lanes(&pg, &seeded).await;
    let board_id = Uuid::parse_str(&board).expect("board");
    sqlx::query(
        "UPDATE catalogue_entry SET meta = $2
          WHERE tenant_id = $1 AND kind = 'project_type' AND code = 'coach_fixture'",
    )
    .bind(seeded.tenant_id)
    .bind(json!({"matrix": {"feature": {
        "intake": ["active"],
        "active": ["active", "waiting"],
        "waiting": ["active", "waiting"]
    }}}))
    .execute(&pg.super_pool)
    .await
    .expect("the card type's matrix");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
    let intake = intake_lane(&pg, &seeded, board_id).await;

    let mut asked = Vec::new();
    for name in ["pulled after the yes", "changed after the yes"] {
        let card = create_card(&running, &board, &intake.to_string(), "feature", name).await;
        let interruption = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
        let effect = ask(&pg, &seeded, &running, interruption).await;
        assert_eq!(effect["gate"], json!("coach.ask_owner"), "{name}: {effect}");
        let question = pending_gates(&pg, &seeded, &card).await[0].0;
        let (status, body) = answers(&running, question, "approve").await;
        assert_eq!(status, 200, "{name}: {body}");
        let jobs: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM job
              WHERE tenant_id = $1 AND kind = 'wip.pull' AND payload->>'card_id' = $2",
        )
        .bind(seeded.tenant_id)
        .bind(&card)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the pull of this card");
        assert_eq!(jobs, 1, "{name}: one pull, for this card");
        let outcome = outcome_of(&pg, &seeded, question).await;
        assert_eq!(outcome["state"], json!("queued"), "{name}: {outcome}");
        asked.push((card, question));
    }
    describe(&running, &asked[1].0, "Something else entirely").await;

    for _ in 0..2 {
        conveyor_actions::board::pull::wip_pull(&pg.runtime, APP_KEY, seeded.tenant, board_id)
            .await
            .expect("wip.pull");
    }
    let (card, question) = &asked[0];
    assert_ne!(card_lane(&pg, &seeded, card).await, intake, "it was pulled");
    let outcome = outcome_of(&pg, &seeded, *question).await;
    assert_eq!(outcome["state"], json!("started"), "{outcome}");
    let runs: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND card_id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(card).expect("card"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the card's runs");
    assert_eq!(runs, 2, "the failed run and one new run");

    let (card, question) = &asked[1];
    assert_eq!(card_lane(&pg, &seeded, card).await, intake, "it stays");
    let outcome = outcome_of(&pg, &seeded, *question).await;
    assert_eq!(outcome["state"], json!("lapsed"), "{outcome}");
    let gates = pending_gates(&pg, &seeded, card).await;
    assert_eq!(gates.len(), 1, "asked again: {gates:?}");
}

/// `@verify=COACHHO.38` — a yes about a project's start card starts that card's own process: no pull
/// starts work on a start card.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_yes_about_a_start_card_starts_its_process() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, _active, _waiting) = board_lanes(&pg, &seeded).await;
    let intake = intake_lane(&pg, &seeded, Uuid::parse_str(&board).expect("board")).await;
    let code = "project_start_request_analysis";
    sqlx::query(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, $2, 'Start')
         ON CONFLICT (tenant_id, code) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .bind(code)
    .execute(&pg.super_pool)
    .await
    .expect("the start card's type");
    let card = create_card(&running, &board, &intake.to_string(), code, "the start").await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, FAILING_KEY).await;
    ask(&pg, &seeded, &running, interruption).await;
    let question = pending_gates(&pg, &seeded, &card).await[0].0;
    let (status, body) = answers(&running, question, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        root_runs_for(&pg, &seeded, &card, FAILING_KEY).await,
        2,
        "the yes started the card's process"
    );
    let outcome = outcome_of(&pg, &seeded, question).await;
    assert_eq!(outcome["state"], json!("started"), "{outcome}");
}

/// `@verify=COACHHO.39` — a yes counts for the state the question was asked in. When another run of
/// the card has ended since, nothing starts and a person is asked again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_yes_after_another_run_ended_asks_again() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "done meanwhile").await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, PUBLISHING_KEY).await;
    let other = start(&running, &card, HOLD_KEY, json!({})).await;
    ask(&pg, &seeded, &running, interruption).await;
    let question = pending_gates(&pg, &seeded, &card).await[0].0;
    let ended = sqlx::query(
        "UPDATE run SET status = 'succeeded', started_at = coalesce(started_at, now()),
                finished_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&other).expect("run id"))
    .execute(&pg.super_pool)
    .await
    .expect("the other run ends");
    assert_eq!(ended.rows_affected(), 1);

    let (status, body) = answers(&running, question, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        root_runs_for(&pg, &seeded, &card, PUBLISHING_KEY).await,
        1,
        "nothing starts"
    );
    let outcome = outcome_of(&pg, &seeded, question).await;
    assert_eq!(outcome["state"], json!("lapsed"), "{outcome}");
    assert_eq!(pending_gates(&pg, &seeded, &card).await.len(), 1);
}

/// `@verify=COACHHO.40` — a yes covers the processes the asked process calls. When one of them has a
/// new version, nothing starts and a person is asked again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_yes_covers_the_called_processes() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let sop = publish_sop(&running, "coach.test.calling").await;
    let key = "coach-test.calling";
    let call = json!({
        "kind": "call",
        "child_process_key": HOLD_KEY,
        "input_template": {"id": "{{card.id}}"},
    });
    publish_failing_before(&running, key, &sop, call).await;
    let card = create_card(&running, &board, &active, "feature", "calls another").await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, key).await;
    ask(&pg, &seeded, &running, interruption).await;
    let question = pending_gates(&pg, &seeded, &card).await[0].0;
    publish_process(
        &running,
        HOLD_KEY,
        "cards.get",
        &sop,
        json!({"id": MISSING_CARD}),
    )
    .await;

    let (status, body) = answers(&running, question, "approve").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(root_runs_for(&pg, &seeded, &card, key).await, 1, "no start");
    let outcome = outcome_of(&pg, &seeded, question).await;
    assert_eq!(outcome["state"], json!("lapsed"), "{outcome}");
    assert_eq!(outcome["changed"], json!(["process"]), "{outcome}");
}

/// Make a call the way the assistant does in a person's conversation: that person's identity, with
/// the assistant recorded as the caller.
async fn assistant_calls(
    pg: &support::Pg,
    seeded: &support::Seeded,
    person: Uuid,
    proposal: Option<Uuid>,
    (action, input): (&str, Value),
) -> Result<(), conveyor_actions::ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: proposal,
            actor_id: person,
            actor_kind: "user".to_owned(),
            role: conveyor_auth::Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-assistant-{action}")),
            trace_id: None,
            depth: 0,
            app_key: APP_KEY.to_owned(),
            usage: Some(conveyor_actions::UsageContext {
                caller_kind: conveyor_domain::inference::CallerKind::Copilot,
                run_id: None,
                run_step_id: None,
                conversation_turn_id: None,
                eval_run_id: None,
                benchmark_case_id: None,
                call_role: None,
                prompt_ref: None,
                prompt_version: None,
                prompt_sha256: None,
                correlation_id: None,
            }),
        },
    )
    .await
    .map(|_| ())
}

/// The second person of every fixture.
async fn second_person(pg: &support::Pg) -> Uuid {
    sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = $1")
        .bind(support::REVIEWER)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the second person")
}

/// `@verify=COACHHO.41` — a person answers and releases in their own name: the assistant in that
/// person's conversation does neither.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_assistant_does_not_answer_for_a_person() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let person = second_person(&pg).await;
    let (card, _, class, detail) =
        confident_retry(&pg, &seeded, &running, (&board, &active), PUBLISHING_KEY).await;
    assert_eq!(class, "ask", "{detail}");
    let question = pending_gates(&pg, &seeded, &card).await[0].0;

    let refused = assistant_calls(
        &pg,
        &seeded,
        person,
        None,
        (
            "approvals.decide",
            json!({"approval_id": question, "decision": "approve", "note": "go on"}),
        ),
    )
    .await
    .expect_err("the assistant's yes");
    assert_eq!(refused.code, "human_only_gate", "{}", refused.detail);
    assert_eq!(pending_gates(&pg, &seeded, &card).await.len(), 1);

    let (status, body) = answers(&running, question, "reject").await;
    assert_eq!(status, 200, "{body}");
    let refused = assistant_calls(
        &pg,
        &seeded,
        person,
        None,
        (
            "process_runs.start",
            json!({"card_id": card, "process_key": PUBLISHING_KEY, "inputs": {}}),
        ),
    )
    .await
    .expect_err("the assistant's start of held work");
    assert_eq!(refused.code, "coach_answered_no", "{}", refused.detail);
    assert_eq!(
        root_runs_for(&pg, &seeded, &card, PUBLISHING_KEY).await,
        1,
        "only the failed run"
    );
}

/// `@verify=COACHHO.44` — a confirmed proposal of the assistant is not the person's own start: the
/// card stays held.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_confirmed_proposal_does_not_lift_a_no() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let person = second_person(&pg).await;
    let (card, _, class, detail) =
        confident_retry(&pg, &seeded, &running, (&board, &active), PUBLISHING_KEY).await;
    assert_eq!(class, "ask", "{detail}");
    let question = pending_gates(&pg, &seeded, &card).await[0].0;
    let (status, body) = answers(&running, question, "reject").await;
    assert_eq!(status, 200, "{body}");
    let refused = assistant_calls(
        &pg,
        &seeded,
        person,
        Some(Uuid::now_v7()),
        (
            "process_runs.start",
            json!({"card_id": card, "process_key": PUBLISHING_KEY, "inputs": {}}),
        ),
    )
    .await
    .expect_err("a start the assistant proposed");
    assert_eq!(refused.code, "coach_answered_no", "{}", refused.detail);
    assert_eq!(
        root_runs_for(&pg, &seeded, &card, PUBLISHING_KEY).await,
        1,
        "only the failed run"
    );
}

/// `@verify=COACHHO.45` — naming a live run as the parent does not start work on a held card: only
/// the engine continues a run, with the process that run's step calls.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_named_parent_does_not_lift_the_hold() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "still running").await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, PUBLISHING_KEY).await;
    let live = start(&running, &card, HOLD_KEY, json!({})).await;
    let (step, row): (Uuid, Uuid) = sqlx::query_as(
        "SELECT process_step_id, id FROM run_step WHERE tenant_id = $1 AND run_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&live).expect("run id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the live run's step");
    ask(&pg, &seeded, &running, interruption).await;
    let question = pending_gates(&pg, &seeded, &card).await[0].0;
    let (status, body) = answers(&running, question, "reject").await;
    assert_eq!(status, 200, "{body}");

    let agent = agent_principal(&pg, &seeded, "coach-test.starter").await;
    for (kind, id, role) in [
        ("service", Uuid::nil(), conveyor_auth::Role::KataExecutor),
        ("agent", agent, conveyor_auth::Role::Admin),
    ] {
        for (edge, named) in [("workflow_step_id", row), ("step_id", step)] {
            let mut input = json!({
                "card_id": card,
                "process_key": FAILING_KEY,
                "parent_run_id": live,
                "inputs": {},
            });
            input[edge] = json!(named);
            let refused = invoke_as(&pg, &seeded, (kind, id, role), "process_runs.start", input)
                .await
                .err()
                .unwrap_or_else(|| panic!("{kind}, {edge}: the held card started"));
            assert_eq!(
                refused.code, "coach_answered_no",
                "{kind}, {edge}: {}",
                refused.detail
            );
        }
    }
}

/// `@verify=COACHHO.47` — a run that was going before the no goes on: the engine still starts the
/// process its step calls.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_running_process_goes_on_while_the_card_is_held() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let sop = publish_sop(&running, "coach.test.caller").await;
    let key = "coach-test.caller";
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": key,
                "title": "Calls another process",
                "steps": [{
                    "kind": "call",
                    "child_process_key": HOLD_KEY,
                    "procedure_id": sop,
                    "input_template": {"id": "{{card.id}}"},
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    act(
        &running,
        "processes.publish",
        json!({"process_id": text(output(&body), "id")}),
    )
    .await;
    let card = create_card(&running, &board, &active, "feature", "still going").await;
    let interruption = interrupted_by(&pg, &seeded, &running, &card, PUBLISHING_KEY).await;
    let parent = start(&running, &card, key, json!({})).await;
    ask(&pg, &seeded, &running, interruption).await;
    let question = pending_gates(&pg, &seeded, &card).await[0].0;
    let (status, body) = answers(&running, question, "reject").await;
    assert_eq!(status, 200, "{body}");

    execute_step(&pg, &seeded, &parent, false).await;
    let children: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND parent_run_id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&parent).expect("run id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the child runs");
    assert_eq!(children, 1, "the running process called its child");
}

/// `@verify=COACHHO.42` — two questions about one card in intake that were both answered yes are
/// both settled by the one pull.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_pull_settles_every_yes_about_the_card() {
    let (pg, running, seeded) = fixture().await;
    publish_ask_processes(&running).await;
    let (board, _active, _waiting) = board_lanes(&pg, &seeded).await;
    let board_id = Uuid::parse_str(&board).expect("board");
    sqlx::query(
        "UPDATE catalogue_entry
            SET meta = jsonb_set(meta, '{matrix,feature,intake}', '[\"active\"]'::jsonb)
          WHERE tenant_id = $1 AND kind = 'project_type' AND code = 'coach_fixture'",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the card type's matrix");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
    let intake = intake_lane(&pg, &seeded, board_id).await;
    let card = create_card(
        &running,
        &board,
        &intake.to_string(),
        "feature",
        "asked twice",
    )
    .await;
    let mut interruptions = Vec::new();
    for key in [FAILING_KEY, FAILING_TWICE_KEY] {
        interruptions.push(interrupted_by(&pg, &seeded, &running, &card, key).await);
    }
    let mut questions = Vec::new();
    for interruption in interruptions {
        ask(&pg, &seeded, &running, interruption).await;
        let question = pending_gates(&pg, &seeded, &card).await[0].0;
        let (status, body) = answers(&running, question, "approve").await;
        assert_eq!(status, 200, "{body}");
        questions.push(question);
    }

    conveyor_actions::board::pull::wip_pull(&pg.runtime, APP_KEY, seeded.tenant, board_id)
        .await
        .expect("wip.pull");
    assert_ne!(
        card_lane(&pg, &seeded, &card).await,
        intake,
        "it was pulled"
    );
    for question in questions {
        let outcome = outcome_of(&pg, &seeded, question).await;
        assert_eq!(outcome["state"], json!("started"), "{outcome}");
    }
}

/// `@verify=COACHHO.33` — a yes about a delivery run that failed starts that delivery again, once.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_yes_starts_a_failed_delivery_again() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "delivery failed").await;
    let created = act(
        &running,
        "runs.create",
        json!({"card_id": card, "inputs": {"asked_for": "the same inputs"}}),
    )
    .await;
    let failed = text(&created, "id");
    act(&running, "runs.start", json!({"id": failed})).await;
    act(
        &running,
        "runs.finish",
        json!({"id": failed, "outcome": "failed", "error_class": "test"}),
    )
    .await;
    err_card(&pg, &seeded, &failed).await;
    let (interruption, ..) = interruption_row(&pg, &seeded, &card).await;
    let effect = ask(&pg, &seeded, &running, interruption).await;
    assert_eq!(effect["gate"], json!("coach.ask_owner"), "{effect}");
    let question = pending_gates(&pg, &seeded, &card).await[0].0;
    let (status, body) = answers(&running, question, "approve").await;
    assert_eq!(status, 200, "{body}");
    let runs: Vec<Value> = sqlx::query_scalar(
        "SELECT inputs FROM run WHERE tenant_id = $1 AND card_id = $2 ORDER BY attempt",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card).expect("card"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("the card's runs");
    assert_eq!(runs.len(), 2, "{runs:?}");
    assert_eq!(runs[1]["asked_for"], json!("the same inputs"), "{runs:?}");
}

/// `@verify=COACHHO.49` — a yes repeats the run that failed under the job that run named; when that
/// job no longer takes runs, the question says that a yes starts nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_yes_repeats_a_delivery_under_its_own_job() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    for retired in [false, true] {
        let (job, release) = crate::card_binding::seed_binding(
            &pg,
            seeded.tenant,
            "again",
            conveyor_domain::organisation::BindingStatus::Active,
        )
        .await;
        let card = create_card(&running, &board, &active, "feature", "its own job").await;
        let created = act(
            &running,
            "runs.create",
            json!({"card_id": card, "job_binding_id": job}),
        )
        .await;
        let failed = text(&created, "id");
        sqlx::query(
            "UPDATE run SET status = 'failed', error_class = 'test', started_at = now(),
                    finished_at = now()
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&failed).expect("run id"))
        .execute(&pg.super_pool)
        .await
        .expect("the run fails");
        if retired {
            sqlx::query("UPDATE job_binding SET status = 'retired' WHERE id = $1")
                .bind(job)
                .execute(&pg.super_pool)
                .await
                .expect("retire the job binding");
        }
        err_card(&pg, &seeded, &failed).await;
        let (interruption, ..) = interruption_row(&pg, &seeded, &card).await;
        ask(&pg, &seeded, &running, interruption).await;
        let question = pending_gates(&pg, &seeded, &card).await[0].0;
        let (status, body) = answers(&running, question, "approve").await;
        assert_eq!(status, 200, "{body}");
        let jobs: Vec<(Option<Uuid>, Option<String>)> = sqlx::query_as(
            "SELECT job_binding_id, release_hash FROM run
              WHERE tenant_id = $1 AND card_id = $2 ORDER BY attempt",
        )
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&card).expect("card"))
        .fetch_all(&pg.super_pool)
        .await
        .expect("the card's runs");
        let run = (Some(job), Some(release));
        let expected = if retired {
            vec![run]
        } else {
            vec![run.clone(), run]
        };
        assert_eq!(jobs, expected, "retired: {retired}");
    }
}

// ── T4 — the seeded process, end to end ───────────────────────────────────────────────────

/// One local stub server (the inference router and laya are process-global env keys).
struct Stub {
    base: String,
    task: tokio::task::JoinHandle<()>,
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn serve(app: axum::Router) -> Stub {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let base = format!("http://{}", listener.local_addr().expect("stub addr"));
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    Stub { base, task }
}

/// The router's first call (no tool message yet) asks for `coach.triage` with the interruption
/// id the seeded step puts in its user message; the second answers with prose.
async fn coach_model_reply(axum::Json(body): axum::Json<Value>) -> axum::Json<Value> {
    let messages = body["messages"].as_array().cloned().unwrap_or_default();
    let saw_tool = messages
        .iter()
        .any(|message| message["role"] == json!("tool"));
    let text = messages
        .iter()
        .filter_map(|message| message["content"].as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let interruption = text.split("INTERRUPTION=").nth(1).and_then(|rest| {
        let end = rest
            .find(|character: char| !(character.is_ascii_hexdigit() || character == '-'))
            .unwrap_or(rest.len());
        Uuid::parse_str(&rest[..end]).ok()
    });
    let message = match (saw_tool, interruption) {
        (false, Some(id)) => json!({
            "role": "assistant",
            "content": Value::Null,
            "tool_calls": [{
                "id": "call-triage",
                "type": "function",
                "function": {
                    "name": "coach.triage",
                    "arguments": json!({
                        "interruption_id": id,
                        "triage_class": "transient",
                        "confidence": 0.9,
                        "narrative": "the failing step addressed a card that does not exist",
                    }).to_string(),
                }
            }]
        }),
        _ => json!({"role": "assistant", "content": "triaged"}),
    };
    axum::Json(json!({
        "id": "chatcmpl-coach",
        "choices": [{"index": 0, "message": message, "finish_reason": "stop"}],
        "usage": {"total_tokens": 12}
    }))
}

async fn inference_stub() -> Stub {
    serve(axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(coach_model_reply),
    ))
    .await
}

/// The laya judge: an accepted verdict above the SOP's 0.7 threshold.
async fn laya_stub() -> Stub {
    laya_stub_recording().await.0
}

/// The laya judge, recording every request body it answers.
///
/// #1613: the judge request is the delivered path's observable — the test asserts on the body
/// the stub received, never on `judge_case_input`'s return.
async fn laya_stub_recording() -> (Stub, Arc<Mutex<Vec<Value>>>) {
    let recorded: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let state = recorded.clone();
    let stub = serve(axum::Router::new().fallback(axum::routing::post(
        move |axum::Json(body): axum::Json<Value>| {
            let state = state.clone();
            async move {
                state.lock().expect("the recorded laya requests").push(body);
                axum::Json(json!({
                    "answers": {"accept": {"score": 0.9, "reason": "meets the criteria"}}
                }))
            }
        },
    )))
    .await;
    (stub, recorded)
}

async fn seal_laya_token(pg: &support::Pg, seeded: &support::Seeded) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the laya token");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "decision_model.token",
        b"test-laya-token",
        "tenant",
    )
    .await
    .expect("seal the laya token");
    tx.commit().await.expect("commit the laya token");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_seeded_coach_process_yields_one_card_one_triage_and_one_remedy() {
    let _guard = URL_STUBS.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue vocabulary");
    conveyor_store::process_seed::apply_all(&pg.runtime, seeded.tenant)
        .await
        .expect("apply the shipped catalogue");
    let running = support::Running::start(&pg).await;
    let inference = inference_stub().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &inference.base, None)
        .await;
    let laya = laya_stub().await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya.base, None)
        .await;
    seal_laya_token(&pg, &seeded).await;

    // Only the interrupted card's process is a stand-in: the coach, kata and ask processes are
    // the shipped catalogue's own rows.
    let failing_sop = publish_sop(&running, "coach.test.failing").await;
    publish_process(
        &running,
        FAILING_KEY,
        "cards.get",
        &failing_sop,
        json!({"id": MISSING_CARD}),
    )
    .await;

    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "seeded coach").await;
    let failed = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;

    let outcome = err_card(&pg, &seeded, &failed).await;
    assert!(!outcome.coach_skipped, "the coach is admitted: {outcome:?}");
    assert_eq!(
        count_cards_of_type(&pg, &seeded, &board, "coach").await,
        1,
        "exactly one coach card"
    );
    let coach_run = outcome.coach_run_id.expect("the seeded coach run");
    let (interruption, _, _, class, _) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(class, None, "the seeded process has not triaged yet");

    // Step 1 is the seeded agent: the real executor, the real prompt, the real tool loop.
    execute_at(&pg, &seeded, &coach_run.to_string(), 1).await;
    let (_, _, _, class, _) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(
        class.as_deref(),
        Some("transient"),
        "the seeded agent step recorded the one triage"
    );
    // The interruption names the agent that triaged, so an ask of it can
    // refuse that agent as its own approver (#4593).
    let triaged_by: Option<String> = sqlx::query_scalar(
        "SELECT u.kind FROM coach_interruption i
           JOIN app_user u ON u.id::text = i.signature_parts->>'triaged_by'
          WHERE i.tenant_id = $1 AND i.id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(interruption)
    .fetch_optional(&pg.super_pool)
    .await
    .expect("who triaged");
    assert_eq!(triaged_by.as_deref(), Some("agent"));

    // Step 2 is the computed `coach.remedy`.
    execute_at(&pg, &seeded, &coach_run.to_string(), 2).await;
    let (_, state, _, class, _) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(state, "remedied");
    assert_eq!(class.as_deref(), Some("transient"));
    assert_eq!(remedy_count(&pg, &seeded, interruption).await, 1);
    let detail = remedy_detail(&pg, &seeded, interruption).await;
    assert_eq!(detail["effect"]["kind"], json!("retry"), "{detail}");
    assert_eq!(
        root_runs_for(&pg, &seeded, &card, FAILING_KEY).await,
        2,
        "the computed step applied the retry"
    );
    let run_status: String =
        sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(coach_run)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the seeded coach run");
    assert_eq!(run_status, "succeeded", "both seeded steps ran");
}

/// `@verify=AGCTX.1` — the interrupt carries the interrupted card. The v2 run the handler starts
/// names the interruption and the interrupted card, and the step-1 input the engine resolves from
/// the shipped template carries all three keys plus a message telling the agent to read that card.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_interrupt_carries_the_interrupted_card() {
    let _guard = URL_STUBS.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue vocabulary");
    conveyor_store::process_seed::apply_all(&pg.runtime, seeded.tenant)
        .await
        .expect("apply the shipped catalogue");
    let running = support::Running::start(&pg).await;
    let inference = inference_stub().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &inference.base, None)
        .await;
    let laya = laya_stub().await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya.base, None)
        .await;
    seal_laya_token(&pg, &seeded).await;

    // Only the interrupted card's process is a stand-in; the coach process is the shipped one.
    let failing_sop = publish_sop(&running, "coach.test.failing").await;
    publish_process(
        &running,
        FAILING_KEY,
        "cards.get",
        &failing_sop,
        json!({"id": MISSING_CARD}),
    )
    .await;

    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let name = "the carried card";
    let card = create_card(&running, &board, &active, "feature", name).await;
    let failed = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let outcome = err_card(&pg, &seeded, &failed).await;
    assert!(!outcome.coach_skipped, "the coach is admitted: {outcome:?}");
    let coach_run = outcome.coach_run_id.expect("the coach run");
    let (interruption, _, _, _, _) = interruption_row(&pg, &seeded, &card).await;

    // The run the handler started names the interrupted card, not only the interruption.
    let run_inputs: Value =
        sqlx::query_scalar("SELECT inputs FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(coach_run)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the coach run's inputs");
    assert_eq!(
        run_inputs["interruption_id"],
        json!(interruption),
        "the run names the interruption: {run_inputs}"
    );
    assert_eq!(
        run_inputs["interrupted_card_id"],
        json!(card),
        "the run names the interrupted card: {run_inputs}"
    );
    assert_eq!(
        run_inputs["interrupted_card_name"],
        json!(name),
        "the run names the interrupted card's name: {run_inputs}"
    );

    // Drive step 1 so the engine resolves the shipped template into the input it hands the agent.
    execute_at(&pg, &seeded, &coach_run.to_string(), 1).await;
    let step_input: Value = sqlx::query_scalar(
        "SELECT input FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(coach_run)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the step-1 input");
    assert_eq!(
        step_input["interruption_id"],
        json!(interruption),
        "step 1 carries the interruption id: {step_input}"
    );
    assert_eq!(
        step_input["interrupted_card_id"],
        json!(card),
        "step 1 carries the interrupted card id: {step_input}"
    );
    assert_eq!(
        step_input["interrupted_card_name"],
        json!(name),
        "step 1 carries the interrupted card name: {step_input}"
    );
    let message = step_input["messages"][0]["content"]
        .as_str()
        .unwrap_or_else(|| panic!("the step-1 user message is a string: {step_input}"));
    assert!(
        message.contains("read") && message.contains("interrupted card") && message.contains(name),
        "the message tells the agent to read the interrupted card: {message}"
    );
}

/// `@verify=AGCTX.2` — the judge request carries the triage the agent step committed.
///
/// The seeded v2 coach process is applied from the shipped catalogue and started by `err.card`;
/// step 1 is driven through the real step executor, so `laya_verdict` builds the `laya.judge`
/// request from the step output and the case input it merges. The assertions are on the request
/// body the laya stub received — never on `judge_case_input`'s return — so removing the merge
/// from `laya_verdict` reds this test.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_judge_request_carries_the_triage_the_agent_step_committed() {
    let _guard = URL_STUBS.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue vocabulary");
    conveyor_store::process_seed::apply_all(&pg.runtime, seeded.tenant)
        .await
        .expect("apply the shipped catalogue");
    let running = support::Running::start(&pg).await;
    let inference = inference_stub().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &inference.base, None)
        .await;
    let (laya, recorded) = laya_stub_recording().await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &laya.base, None)
        .await;
    seal_laya_token(&pg, &seeded).await;

    // The shipped coach SOPs are checker-judged (#1609). This test proves the laya judge-evidence
    // contract, so step 1 is repointed at a laya-inspected SOP; the coach process itself stays the
    // shipped catalogue's row, with only that one step's SOP re-versioned.
    let laya_triage_sop = publish_laya_sop(&running, "coach.test.triage.laya").await;
    repoint_coach_triage(&running, &laya_triage_sop).await;

    // Only the interrupted card's process is a stand-in; the coach process and its SOP are the
    // shipped catalogue's own rows.
    let failing_sop = publish_sop(&running, "coach.test.failing").await;
    publish_process(
        &running,
        FAILING_KEY,
        "cards.get",
        &failing_sop,
        json!({"id": MISSING_CARD}),
    )
    .await;

    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let name = "the judge evidence card";
    let card = create_card(&running, &board, &active, "feature", name).await;
    let failed = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let outcome = err_card(&pg, &seeded, &failed).await;
    assert!(!outcome.coach_skipped, "the coach is admitted: {outcome:?}");
    let coach_run = outcome.coach_run_id.expect("the coach run");

    let (interruption, interruption_state, _, class, _) =
        interruption_row(&pg, &seeded, &card).await;
    assert_eq!(interruption_state, "open");
    assert_eq!(class, None, "the agent step has not triaged yet");
    let coach_card = coach_card_id(&pg, &seeded, &board).await;

    // Step 1 is the seeded agent (its `coach.triage` tool call commits the triage) and the real
    // executor's laya judge. `execute_at` completes only after both have run.
    execute_at(&pg, &seeded, &coach_run.to_string(), 1).await;
    let (_, _, _, class, _) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(class.as_deref(), Some("transient"), "the triage committed");

    // The request the laya judge actually received. `judge::request` puts the case input in the
    // second half of `state`; `laya_verdict`'s `judge_case_input` merge is what puts it there.
    let sent = recorded.lock().expect("the recorded laya requests").clone();
    let request = sent
        .iter()
        .find(|request| {
            request
                .get("state")
                .and_then(Value::as_str)
                .is_some_and(|state| state.contains(&coach_card.to_string()))
        })
        .unwrap_or_else(|| panic!("the laya.judge request for this coach card: {sent:?}"));
    let state = request["state"].as_str().expect("the laya request state");
    assert!(
        state.starts_with("Step output:\n") && state.contains("\"tool_calls\""),
        "the state starts from the agent step's own output: {state}"
    );
    let case_input: Value = serde_json::from_str(
        state
            .split("\n\nStep input / card facts:\n")
            .nth(1)
            .unwrap_or_else(|| panic!("the judge state carries the case input: {state}")),
    )
    .expect("the case input is a JSON document");

    // The post-triage interruption: the evidence the step output cannot carry.
    assert_eq!(case_input["triage"]["interruption_id"], json!(interruption));
    assert_eq!(case_input["triage"]["class"], json!("transient"));
    assert_eq!(case_input["triage"]["confidence"], json!(0.9));
    assert_eq!(
        case_input["triage"]["narrative"],
        json!("the failing step addressed a card that does not exist")
    );
    assert_eq!(case_input["triage"]["trigger_kind"], json!("failed_run"));
    assert_eq!(case_input["triage"]["state"], json!("open"));

    // Both cards: the coach card the interruption opened and the card it interrupted.
    assert_eq!(case_input["coach_card"]["id"], json!(coach_card));
    assert_eq!(
        case_input["coach_card"]["name"],
        json!(format!("Coach: {name}"))
    );
    let interrupted_card = Uuid::parse_str(&card).expect("the interrupted card id");
    assert_eq!(
        case_input["interrupted_card"]["id"],
        json!(interrupted_card)
    );
    assert_eq!(case_input["interrupted_card"]["name"], json!(name));

    // The failed run behind the interruption: its failed step and error.
    let failed_run = Uuid::parse_str(&failed).expect("the failed run id");
    assert_eq!(case_input["failed_run"]["run_id"], json!(failed_run));
    assert_eq!(case_input["failed_run"]["card_id"], json!(interrupted_card));
    assert_eq!(case_input["failed_run"]["status"], json!("failed"));
    assert_eq!(
        case_input["failed_run"]["failed_step_position"],
        json!(1),
        "the failing step's position"
    );
    assert_eq!(
        case_input["failed_run"]["error_class"],
        json!("process_step_failed")
    );
    let error = case_input["failed_run"]["error_message"]
        .as_str()
        .expect("the failed run's error message");
    assert!(
        error.starts_with("step 1 "),
        "the error names the failed step: {error}"
    );
}

// ── T4 — the agent principal's refusal, and the explicit escalation ───────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_principal_cannot_remedy_but_a_person_can() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "agent principal").await;
    let failed = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &failed).await;
    let (interruption, _, _, _, _) = interruption_row(&pg, &seeded, &card).await;
    let (status, body) = triage(&running, interruption, "transient", 0.9).await;
    assert_eq!(status, 200, "{body}");

    // The licence-bearer session's own mapping: actor_kind `agent`, an MCP channel authority.
    // `coach.remedy` is not in that channel's compiled allowlist, so the existing boundary
    // refuses it — no second authorization path.
    let request = conveyor_actions::InvokeRequest {
        credential_alias: None,
        action: "coach.remedy".to_owned(),
        input: json!({"interruption_id": interruption}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: Uuid::nil(),
        actor_kind: "agent".to_owned(),
        role: conveyor_auth::Role::KataExecutor,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Channel(conveyor_auth::ChannelAuthority::new(
            "mcp",
            None,
            Default::default(),
        )),
        request_id: None,
        trace_id: None,
        depth: 0,
        app_key: APP_KEY.to_owned(),
        usage: None,
    };
    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request,
    )
    .await
    .expect_err("an agent channel is not allowed to remedy");
    assert_eq!(error.status, 403, "{}", error.detail);
    assert_eq!(error.code, "action-forbidden");
    assert_eq!(
        remedy_count(&pg, &seeded, interruption).await,
        0,
        "the refusal wrote nothing"
    );

    // A person (the HTTP dev principal) succeeds through the same action.
    let (status, body) = remedy(&running, interruption, None).await;
    assert_eq!(status, 201, "a person may remedy: {body}");
    assert_eq!(remedy_count(&pg, &seeded, interruption).await, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_person_escalates_an_open_interruption_and_a_closed_one_refuses() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;

    let card = create_card(&running, &board, &active, "feature", "escalate open").await;
    let failed = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    err_card(&pg, &seeded, &failed).await;
    let (interruption, state, _, _, _) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(state, "open");

    let (status, body) = escalate(&running, interruption, "the flow is replayable").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "state"), "escalated");
    let approval_id = output(&body)["approval_id"]
        .as_str()
        .unwrap_or_else(|| panic!("no approval id in {body}"))
        .to_owned();

    let (_, state, _, _, approval) = interruption_row(&pg, &seeded, &card).await;
    assert_eq!(state, "escalated");
    assert_eq!(approval.map(|id| id.to_string()), Some(approval_id.clone()));
    let gate: String =
        sqlx::query_scalar("SELECT gate FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&approval_id).expect("approval id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the escalation gate");
    assert_eq!(gate, "coach.escalation");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND type = 'coach.escalated' AND aggregate_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(interruption)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the escalation event");
    assert_eq!(events, 1, "one coach.escalated event");

    // A closed interruption refuses: it is history, and no gate is raised for it.
    let closed_card = create_card(&running, &board, &active, "feature", "escalate closed").await;
    let closed_failed = fail_run(&pg, &seeded, &running, &closed_card, FAILING_KEY).await;
    err_card(&pg, &seeded, &closed_failed).await;
    let (closed, _, _, _, _) = interruption_row(&pg, &seeded, &closed_card).await;
    sqlx::query(
        "UPDATE coach_interruption SET state = 'closed', closed_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(closed)
    .execute(&pg.super_pool)
    .await
    .expect("close the interruption");

    let (status, body) = escalate(&running, closed, "too late").await;
    assert_eq!(status, 409, "a closed interruption refuses: {body}");
    assert_eq!(body["type"], json!("coach.not_open"));
    let gates: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval
          WHERE tenant_id = $1 AND gate = 'coach.escalation' AND card_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&closed_card).expect("card"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the closed card's gates");
    assert_eq!(gates, 0, "the refusal raised no gate");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_nested_coach_run_is_refused() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "nesting").await;
    let run = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let outcome = err_card(&pg, &seeded, &run).await;
    let coach = coach_card_id(&pg, &seeded, &board).await;
    let coach_run = outcome.coach_run_id.expect("the coach run");
    execute_step(&pg, &seeded, &coach_run.to_string(), false).await;

    // A coach card's own failure is the nested path: `err.card` skips it, and the action itself
    // must refuse it too (a queued job cannot slip past the queue-time guard).
    let nested = fail_run(&pg, &seeded, &running, &coach.to_string(), BROKEN_COACH_KEY).await;
    let skipped = err_card(&pg, &seeded, &nested).await;
    assert!(skipped.coach_skipped, "no coach about a coach: {skipped:?}");

    let (status, body) = running
        .invoke(
            "coach.interrupt",
            TOKEN,
            json!({"run_id": nested}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "a nested coach run is refused: {body}");
    assert_eq!(body["type"], json!("coach.about_a_coach"));
    assert_eq!(
        count_cards_of_type(&pg, &seeded, &board, "coach").await,
        1,
        "still exactly one coach card"
    );
}

/// @verify=UF7.1 — `err.card` on a project that may not start
///
/// Scenario: err.card on a paused project records the coach skip instead of failing
///
/// Given a failed card-scoped run on a project that is paused or dependency-blocked
/// When `err.card` runs for the failed run
/// Then the card is in the waiting lane with its comment and the coach start is skipped with
/// the named refusal
/// And `err.card` returns its outcome rather than a permanent 4xx failure
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn err_card_on_paused_project_does_not_dead_letter() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;

    // Paused project: fail a real card-scoped run while the project is active, then pause the
    // project so the coach's root start would meet `409 project_not_active`.
    let (board, active, waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "paused error").await;
    let failed = fail_run(&pg, &seeded, &running, &card, FAILING_KEY).await;
    let paused_project: Uuid =
        sqlx::query_scalar("SELECT project_id FROM board WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&board).expect("board"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the board's project");
    let (status, paused) = running
        .invoke(
            "projects.pause",
            TOKEN,
            json!({"id": paused_project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{paused}");

    let outcome = conveyor_actions::board::pull::err_card(
        &pg.runtime,
        APP_KEY,
        seeded.tenant,
        Uuid::parse_str(&failed).expect("run id"),
    )
    .await
    .expect("err.card returns an outcome on a paused project, never a permanent 4xx");
    assert_eq!(outcome.card_id, Some(Uuid::parse_str(&card).expect("card")));
    assert!(outcome.moved, "the card moves to waiting: {outcome:?}");
    assert!(
        outcome.commented,
        "the failure is still commented: {outcome:?}"
    );
    assert!(outcome.coach_skipped, "the coach is skipped: {outcome:?}");
    assert_eq!(outcome.coach_run_id, None, "no coach run was started");
    assert_eq!(
        outcome.coach_skip_reason,
        Some("project_not_active"),
        "the named refusal is recorded: {outcome:?}"
    );
    assert_eq!(
        card_lane(&pg, &seeded, &card).await,
        Uuid::parse_str(&waiting).expect("waiting lane"),
        "the card sits in the waiting lane"
    );
    let bodies: Vec<String> =
        sqlx::query_scalar("SELECT body FROM comment WHERE tenant_id = $1 AND card_id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&card).expect("card"))
            .fetch_all(&pg.super_pool)
            .await
            .expect("the card's comments");
    assert_eq!(bodies.len(), 1, "one failure comment: {bodies:?}");
    assert!(bodies[0].contains("BLOCKED/flow_error"), "{bodies:?}");
    assert!(bodies[0].contains(&failed), "{bodies:?}");
    assert_eq!(
        count_cards_of_type(&pg, &seeded, &board, "coach").await,
        0,
        "no coach card is opened on a project that may not start"
    );

    // Dependency-blocked project: the same authority refuses with `blocked_by` when an open
    // typed `blocks` edge names an active blocker.
    let (blocker_board, blocker_active, _blocker_waiting) = board_lanes(&pg, &seeded).await;
    let _blocker_card = create_card(
        &running,
        &blocker_board,
        &blocker_active,
        "feature",
        "blocker",
    )
    .await;
    let blocker_project: Uuid =
        sqlx::query_scalar("SELECT project_id FROM board WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&blocker_board).expect("blocker board"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the blocker's project");
    let (blocked_board, blocked_active, blocked_waiting) = board_lanes(&pg, &seeded).await;
    let blocked_card = create_card(
        &running,
        &blocked_board,
        &blocked_active,
        "feature",
        "blocked error",
    )
    .await;
    let blocked_failed = fail_run(&pg, &seeded, &running, &blocked_card, FAILING_KEY).await;
    let blocked_project: Uuid =
        sqlx::query_scalar("SELECT project_id FROM board WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&blocked_board).expect("blocked board"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the blocked board's project");
    sqlx::query(
        "INSERT INTO project_dependency (tenant_id, from_project, to_project, kind)
         VALUES ($1, $2, $3, 'blocks')",
    )
    .bind(seeded.tenant_id)
    .bind(blocker_project)
    .bind(blocked_project)
    .execute(&pg.super_pool)
    .await
    .expect("the open blocking dependency");

    let blocked = conveyor_actions::board::pull::err_card(
        &pg.runtime,
        APP_KEY,
        seeded.tenant,
        Uuid::parse_str(&blocked_failed).expect("blocked run id"),
    )
    .await
    .expect("err.card returns an outcome on a dependency-blocked project");
    assert!(blocked.moved, "the card moves to waiting: {blocked:?}");
    assert!(blocked.commented, "the failure is commented: {blocked:?}");
    assert!(blocked.coach_skipped, "the coach is skipped: {blocked:?}");
    assert_eq!(
        blocked.coach_skip_reason,
        Some("blocked_by"),
        "the named refusal is recorded: {blocked:?}"
    );
    assert_eq!(
        card_lane(&pg, &seeded, &blocked_card).await,
        Uuid::parse_str(&blocked_waiting).expect("blocked waiting lane"),
        "the blocked card sits in the waiting lane"
    );
    assert_eq!(
        count_cards_of_type(&pg, &seeded, &blocked_board, "coach").await,
        0,
        "no coach card is opened on a blocked project"
    );
}

/// v1-p6-5: a §6.2 flow input opens an interruption with no run. The producer carries its own
/// repeat key, and the row records which input opened it — so a WIP breach no longer waits for a
/// downstream crash to be noticed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_flow_input_opens_an_interruption_without_a_run() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "over wip").await;

    let (status, body) = running
        .invoke(
            "coach.interrupt",
            TOKEN,
            json!({
                "card_id": card,
                "trigger_kind": "wip_breach",
                "signature": "wip_breach|active|limit:1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let interruption =
        Uuid::parse_str(&text(output(&body), "interruption_id")).expect("an interruption id");

    let (failed_run_id, trigger_kind, signature): (Option<Uuid>, String, String) = sqlx::query_as(
        "SELECT failed_run_id, trigger_kind, signature FROM coach_interruption
              WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(interruption)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the interruption row");
    assert_eq!(failed_run_id, None, "a flow input carries no failed run");
    assert_eq!(trigger_kind, "wip_breach");
    assert_eq!(signature, "wip_breach|active|limit:1");

    // The coach card and its run exist: a flow interruption is triaged like any other.
    assert_eq!(count_cards_of_type(&pg, &seeded, &board, "coach").await, 1);
    assert!(
        !text(output(&body), "coach_run_id").is_empty(),
        "the coach run starts for a flow input too: {body}"
    );
}

/// v1-p54-1: the coach reads the card's Definition-of-Done override reason and surfaces it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_coach_surfaces_the_definition_of_done_override_reason() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "dod override").await;

    // The card's card_done gate carries an explicit waiver: the approval the move reads.
    let (status, gate) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "card_id": card,
                "gate": "card_done",
                "kind": "card_dod",
                "require_evidence": true,
                "evidence_waiver_reason": "the acceptance was verified by inspection",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{gate}");
    let gate_id = text(output(&gate), "id");
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({
                "approval_id": gate_id,
                "decision": "approve",
                "note": "verified by inspection",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");

    let (status, body) = running
        .invoke(
            "coach.interrupt",
            TOKEN,
            json!({
                "card_id": card,
                "trigger_kind": "wip_breach",
                "signature": "wip_breach|active|limit:1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let interruption = text(output(&body), "interruption_id");
    let (status, triaged) = running
        .invoke(
            "coach.triage",
            TOKEN,
            json!({
                "interruption_id": interruption,
                "triage_class": "project_decision",
                "confidence": 0.9,
                "narrative": "the card's DoD was waived explicitly",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{triaged}");
    assert_eq!(
        output(&triaged)["override_reason"],
        json!("the acceptance was verified by inspection"),
        "{triaged}"
    );
}

/// An interruption names exactly one cause, and a flow cause carries its own repeat key.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_flow_input_must_name_its_cause_and_signature() {
    let (pg, running, seeded) = fixture().await;
    let (board, active, _waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "no cause").await;

    let (status, body) = running
        .invoke(
            "coach.interrupt",
            TOKEN,
            json!({ "card_id": card }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["type"], json!("coach.no_cause"));

    let (status, body) = running
        .invoke(
            "coach.interrupt",
            TOKEN,
            json!({ "card_id": card, "trigger_kind": "wip_breach" }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["type"], json!("coach.no_signature"));
}

/// v1-p6-5: a card moved into a blocked lane is a §6.2 board event, and the move opens exactly
/// one interruption — inside the move's own transaction.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_move_into_a_blocked_lane_opens_one_board_event_interruption() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "block me").await;

    let (status, body) = running
        .invoke(
            "cards.move",
            TOKEN,
            json!({ "id": card, "list_id": waiting, "_version": 1 }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let rows: Vec<(String, Option<Uuid>, String)> = sqlx::query_as(
        "SELECT trigger_kind, failed_run_id, signature FROM coach_interruption
          WHERE tenant_id = $1 AND interrupted_card_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card).expect("card"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("the interruptions");
    assert_eq!(rows.len(), 1, "one move, one interruption: {rows:?}");
    assert_eq!(rows[0].0, "board_event");
    assert_eq!(rows[0].1, None, "a flow input carries no failed run");
    assert_eq!(rows[0].2, format!("board_event|card.moved|to:{waiting}"));
    assert_eq!(count_cards_of_type(&pg, &seeded, &board, "coach").await, 1);
}

/// v1-p6-5: a move that takes its lane past `wip_limit` is a breach, and a breach pre-empts the
/// blocked-lane event, so one move still yields one interruption.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_move_past_the_wip_limit_opens_one_breach_interruption() {
    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, waiting) = board_lanes(&pg, &seeded).await;
    let waiting_id = Uuid::parse_str(&waiting).expect("waiting");
    sqlx::query("UPDATE list SET wip_limit = 1 WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(waiting_id)
        .execute(&pg.super_pool)
        .await
        .expect("set the wip limit");

    let first = create_card(&running, &board, &active, "feature", "first").await;
    let second = create_card(&running, &board, &active, "feature", "second").await;
    for card in [&first, &second] {
        let (status, body) = running
            .invoke(
                "cards.move",
                TOKEN,
                json!({ "id": card, "list_id": waiting, "_version": 1 }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{body}");
    }

    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT trigger_kind, signature FROM coach_interruption
          WHERE tenant_id = $1 AND interrupted_card_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&second).expect("second"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("the interruptions");
    assert_eq!(
        rows,
        vec![(
            "wip_breach".to_owned(),
            format!("wip_breach|list:{waiting}|limit:1")
        )],
        "a breach pre-empts the board event: one move, one interruption"
    );
}

/// v1-p6-5: `internal_coach` is the engine's marker for a move made while an existing
/// interruption is handled — never a caller's switch. A role-token move that names it is
/// refused at the invocation boundary and writes nothing; the same move without it is the
/// ordinary §6.2 board event. The served schema does not advertise the member.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_public_move_cannot_hide_itself_from_the_coach() {
    let schema = serde_json::to_string(
        &conveyor_actions::registry::registry()
            .get("cards.move")
            .expect("cards.move is registered")
            .input_schema(),
    )
    .expect("serialise the input schema");
    assert!(
        !schema.contains("internal_coach"),
        "the engine's marker is not part of the public input contract: {schema}"
    );

    let (pg, running, seeded) = fixture().await;
    publish_processes(&running).await;
    let (board, active, waiting) = board_lanes(&pg, &seeded).await;
    let card = create_card(&running, &board, &active, "feature", "not hidden").await;
    let card_id = Uuid::parse_str(&card).expect("card");

    let (status, body) = running
        .invoke(
            "cards.move",
            TOKEN,
            json!({
                "id": card,
                "list_id": waiting,
                "_version": 1,
                "internal_coach": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], json!("engine_only_input"), "{body}");

    let (lane, version): (Uuid, i64) =
        sqlx::query_as("SELECT list_id, version FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(card_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the refused card");
    assert_eq!(lane, Uuid::parse_str(&active).expect("active"));
    assert_eq!(version, 1, "the refused move wrote nothing");
    let hidden: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM coach_interruption
          WHERE tenant_id = $1 AND interrupted_card_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(card_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the interruptions");
    assert_eq!(hidden, 0, "a refused move opens no interruption");

    // The same move, without the engine's marker, is the ordinary flow event.
    let (status, body) = running
        .invoke(
            "cards.move",
            TOKEN,
            json!({ "id": card, "list_id": waiting, "_version": 1 }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT trigger_kind, signature FROM coach_interruption
          WHERE tenant_id = $1 AND interrupted_card_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(card_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the interruptions");
    assert_eq!(rows.len(), 1, "one move, one interruption: {rows:?}");
    assert_eq!(rows[0].0, "board_event");
    assert_eq!(rows[0].1, format!("board_event|card.moved|to:{waiting}"));
    assert_eq!(count_cards_of_type(&pg, &seeded, &board, "coach").await, 1);
}

// ── P4.1 — the copilot proposal gate honours the tenant quorum (COACH.13) ────────────────

/// @verify=COACH.13
///
/// v1-u5-copilot-gate-quorum: the proposal a copilot tool call opens is an `approval` row, and
/// the invoke boundary re-reads the tenant policy's decision count rather than trusting the
/// row's own `required_decisions`. A proposal opened at two decisions under a three-decision
/// policy authorises nothing, whichever door opened it, and the refusal names the floor.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn copilot_proposal_gate_honours_tenant_quorum() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // The tenant's policy row is the only quorum floor (owner ruling 2026-12-04).
    sqlx::query(
        "INSERT INTO approval_policy
             (tenant_id, action, approval, self_approval, approver_kind, conditions,
              required_decisions, updated_by)
         VALUES ($1, 'ops.k8s_scale', 'required', 'forbidden', 'human', '{}'::jsonb, 3, $2)",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("the tenant's policy raises the floor to three");

    // The proposal (the approval row a copilot tool call opens), at the old quorum of two.
    let target = "conveyor/deployment/conveyor/scale/3".to_owned();
    let proposal_id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, 'ops.k8s_scale', 'gate', 'approved', 2, $2)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(json!({ "target": target }))
    .fetch_one(&pg.super_pool)
    .await
    .expect("open the proposal below the floor");

    // The call names the proposal. The gate re-reads the floor and refuses it, before any
    // client is built, naming the three decisions the tenant requires.
    let request = conveyor_actions::InvokeRequest {
        credential_alias: None,
        action: "ops.k8s_scale".to_owned(),
        input: json!({
            "namespace": "conveyor",
            "deployment": "conveyor",
            "replicas": 3,
            "dry_run": true,
        }),
        precondition: None,
        idempotency_key: None,
        approval_id: Some(proposal_id),
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: conveyor_auth::Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Internal,
        request_id: Some("rid-copilot-quorum".to_owned()),
        trace_id: Some("trace-copilot-quorum".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    };
    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request,
    )
    .await
    .expect_err("a proposal below the policy floor authorises nothing");
    assert_eq!(error.status, 403, "{}", error.detail);
    assert!(
        error.detail.contains('3') && error.detail.contains("decision"),
        "the refusal names the tenant floor: {}",
        error.detail
    );
}

// ── P4.2 — the AG-UI adapter names its live consumer (COACH.14) ──────────────────────────

/// @verify=COACH.14
///
/// S10-R4 asked which live consumer the AG-UI adapter serves. The module header records the
/// measured answer — a live consumer, not retirement — so no open question is left. The
/// adapter lives in `crates/api`, and the decision lives in its header; a change must keep the
/// answer explicit and name a concrete endpoint.
#[test]
fn ag_ui_adapter_has_named_live_consumer_or_is_retired() {
    let source = include_str!("../../api/src/copilot/agui.rs");
    assert!(
        source.contains("live consumer"),
        "the AG-UI adapter header must name its live consumer or record retirement"
    );
    assert!(
        source.contains("/api/agui/threads"),
        "the named live consumer must be a concrete endpoint"
    );
    assert!(
        !source.to_ascii_lowercase().contains("open question"),
        "S10-R4 must be resolved, not left as an open question"
    );
}

// ── P4.6 — incident-reference lessons are typed 422 refusals (COACH.18) ─────────────────

/// @verify=COACH.18
///
/// T7's incident is a card of the catalogue type `incident` (§9.2; §10.3 adds no incident
/// table), so an `incident` evidence reference now resolves to that card. An unresolvable
/// incident id is refused as `422 lesson_evidence_unknown` naming the incident and the id, and
/// a kind this build cannot verify is the unchanged `422 lesson_evidence_kind_unsupported` —
/// never a 500 from a query against a missing table.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn incident_reference_lessons_typed_422() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let unknown = Uuid::now_v7();
    let request = conveyor_actions::InvokeRequest {
        credential_alias: None,
        action: "lessons.propose".to_owned(),
        input: json!({
            "statement": "an incident is a lesson's evidence",
            "evidence": [{ "kind": "incident", "id": unknown }],
        }),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: conveyor_auth::Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Internal,
        request_id: Some("rid-incident-lesson".to_owned()),
        trace_id: Some("trace-incident-lesson".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    };
    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request,
    )
    .await
    .expect_err("an unresolvable incident reference is refused");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.code, "lesson_evidence_unknown", "{}", error.detail);
    assert!(
        error.detail.contains("incident"),
        "the refusal names the incident kind: {}",
        error.detail
    );
    assert!(
        error.detail.contains(&unknown.to_string()),
        "the refusal names the unresolvable incident id: {}",
        error.detail
    );

    let request = conveyor_actions::InvokeRequest {
        credential_alias: None,
        action: "lessons.propose".to_owned(),
        input: json!({
            "statement": "a widget is not a lesson's evidence",
            "evidence": [{ "kind": "widget", "id": Uuid::now_v7() }],
        }),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: conveyor_auth::Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Internal,
        request_id: Some("rid-widget-lesson".to_owned()),
        trace_id: Some("trace-widget-lesson".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    };
    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request,
    )
    .await
    .expect_err("a kind this build cannot verify is refused");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(
        error.code, "lesson_evidence_kind_unsupported",
        "{}",
        error.detail
    );
    assert!(
        error.detail.contains("widget"),
        "the refusal names the unverifiable kind: {}",
        error.detail
    );
}

// ── COACH.16 — a business refusal is never retryable ─────────────────────────────────────

/// @verify=COACH.16
///
/// A platform's business refusal (a 4xx: the bot is blocked, the chat is gone, the payload is
/// rejected) is answered the same way however many times it is replayed. The connector outcome
/// classifies it as a typed `BusinessRefusal`, which is non-retryable, and its delivery budget
/// collapses to one attempt — at the store's terminal threshold (`attempts >= max_attempts`
/// lands `failed`), so no replay is scheduled. A transient failure keeps the ordinary budget.
#[test]
fn business_refusal_is_not_retryable() {
    use conveyor_actions::channel::connectors::{SendClass, SendOutcome};
    use conveyor_store::delivery::DELIVERY_MAX_ATTEMPTS;

    // Given an external command whose business refusal is mapped to a retryable status
    let refusal = SendOutcome::business_refusal(422, "the gateway refused the command");

    // When the connector outcome is classified
    let class = refusal.classify();

    // Then it is non-retryable and typed, and no replay is scheduled.
    assert_eq!(class, SendClass::BusinessRefusal { status: 422 });
    assert!(!refusal.is_retryable());
    assert_eq!(
        refusal.attempt_budget(DELIVERY_MAX_ATTEMPTS),
        1,
        "a business refusal is terminal on the first attempt: no replay is scheduled"
    );

    // The rule reads the platform's decision, not the status class alone: a transient failure —
    // a 5xx, a timeout with no answer, or the explicitly transient 408/425/429 — stays retryable
    // and keeps the caller's budget.
    let unavailable = SendOutcome::failed(Some(503), "the gateway is unavailable");
    assert_eq!(unavailable.classify(), SendClass::Retryable);
    assert_eq!(
        unavailable.attempt_budget(DELIVERY_MAX_ATTEMPTS),
        DELIVERY_MAX_ATTEMPTS
    );

    let silence = SendOutcome::failed(None, "the request timed out");
    assert!(silence.is_retryable());

    for status in [408, 425, 429] {
        assert!(
            SendOutcome::failed(Some(status), "transient").is_retryable(),
            "{status} is a transient 4xx"
        );
    }
}

// ── COACH.11 — the archive claim names its indexes ───────────────────────────────────────

/// The CREATE INDEX statement for `name` in one migration file, from `CREATE` to the `;`.
fn index_statement<'a>(sql: &'a str, name: &str) -> &'a str {
    let marker = format!("CREATE INDEX {name}");
    let start = sql
        .find(&marker)
        .unwrap_or_else(|| panic!("{name} is created in this migration"));
    let rest = &sql[start..];
    let end = rest.find(';').expect("the CREATE INDEX statement ends") + 1;
    &rest[..end]
}

/// @verify=COACH.11
///
/// v1-s03-2 (S03 compliance review; design review GAP-2091-8): the plan claimed every hot index
/// filters archived cards, but 0002 gave the predicate to only the two board-scan indexes. The
/// realized truth is the before/after pair: 0002 created `card_assignee_lease_idx` and
/// `card_tsv_idx` without the predicate, and migration 0129 (#1389) redefined both with it. The
/// plan's claim is therefore true of four named indexes, not of every index.
///
/// Carried half — a named finding, never a silent pass: `card_name_trgm_idx` and
/// `card_wbs_node_idx` add no `archived_at` predicate and still index stamped cards. That half of
/// v1-s03-2 remains carried under GAP-2091-7 (the unit's disposition; the design review files the
/// archive item at GAP-2091-8), refined — ADR 0030.
#[test]
fn archive_claim_names_board_scan_indexes() {
    const DOMAIN: &str = include_str!("../../../migrations/0002_domain.sql");
    const ARCHIVE_EXCLUSION: &str =
        include_str!("../../../migrations/0129_card_hot_index_archive_exclusion.sql");

    // The two board scans have carried the exclusion since the domain migration.
    for index in ["card_board_list_position_idx", "card_board_position_idx"] {
        let statement = index_statement(DOMAIN, index);
        assert!(
            statement.contains("archived_at IS NULL"),
            "the board scan {index} excludes stamped cards: {statement}"
        );
    }

    // The lease and search indexes did not carry it in 0002; 0129 is the redefinition that makes
    // the claim true of them, so the test proves the pair rather than reading the redefinition as
    // if it had always been there.
    for index in ["card_assignee_lease_idx", "card_tsv_idx"] {
        assert!(
            !index_statement(DOMAIN, index).contains("archived_at IS NULL"),
            "the 0002 form of {index} is the pre-0129 form the review measured"
        );
        assert!(
            index_statement(ARCHIVE_EXCLUSION, index).contains("archived_at IS NULL"),
            "migration 0129 redefines {index} to exclude stamped cards"
        );
    }

    // 0129 redefined only that pair; the trigram and WBS indexes are the carried half above.
    assert!(
        !ARCHIVE_EXCLUSION.contains("card_name_trgm_idx")
            && !ARCHIVE_EXCLUSION.contains("card_wbs_node_idx"),
        "0129 redefined only the lease/search pair"
    );
}

// ── COACH.12 — the run-tree reference matches the migration tree ─────────────────────────

/// @verify=COACH.12
///
/// Design review GAP-2091-8: the plan's run-tree reference cited migration 0033 and `step_id`,
/// and named one reader against §2.3/§2.4. The run tree's columns land in 0037 as
/// `workflow_step_id`, and the plan now names two readers — a first reader and a second reader
/// against §2.3/§2.4 — as the review asks.
#[test]
fn run_tree_reference_cites_migration_0037_and_has_two_readers() {
    const PLAN: &str = include_str!("../../../docs/plans/slices/S03-domain-schema.md");

    assert!(
        PLAN.contains("The columns land in migration `0037`"),
        "the run-tree reference cites migration 0037"
    );
    assert!(
        !PLAN.contains("The columns land in migration `0033`"),
        "the run-tree reference no longer cites migration 0033"
    );
    assert!(
        PLAN.contains("workflow_step_id"),
        "the run tree's column is workflow_step_id"
    );
    assert!(
        !PLAN.contains("`step_id uuid → process_step`"),
        "the old step_id column name is gone"
    );

    let readers = PLAN.matches("reader against §2.3/§2.4").count();
    assert!(
        readers >= 2,
        "a first reader and a second reader against §2.3/§2.4 are present; found {readers}"
    );
}

// ── COACH.20 — the four recorded design deviations are resolved ──────────────────────────

/// @verify=COACH.20
///
/// Design review GAP-2091-13: the T4 design and the delivered build differ in the migration name,
/// a column, the card type and placement, and the register did not carry the four. The closure
/// review now records each with its source and a disposition — a recorded decision or a matching
/// code change — so none is left as a silent pass.
#[test]
fn four_recorded_design_deviations_are_resolved() {
    const REGISTER: &str =
        include_str!("../../../docs/evidence/standards-authoring/closure-review/T4.md");

    // 1. Migration name — 0052_t4_coach.sql shipped as 0057_coach.sql.
    assert!(REGISTER.contains("migration name"));
    assert!(REGISTER.contains("0052_t4_coach.sql"));
    assert!(REGISTER.contains("0057_coach.sql"));

    // 2. Column — state/closed_at shipped as status.
    assert!(REGISTER.contains("column"));
    assert!(REGISTER.contains("`state` / `closed_at`"));
    assert!(REGISTER.contains("`status`"));

    // 3. Card type — coach_interruption shipped as coach.
    assert!(REGISTER.contains("card type"));
    assert!(REGISTER.contains("coach_interruption"));
    assert!(REGISTER.contains("`coach`"));

    // 4. Placement — the design's table/module placement shipped in the coach migration/modules.
    assert!(REGISTER.contains("placement"));
    assert!(REGISTER.contains("the design's table/module placement"));

    // Each row cites the T4 closure review as its source and ends in a disposition.
    assert!(
        REGISTER.matches("T4 closure review").count() >= 4,
        "each of the four deviations names the T4 closure review as its source"
    );
    let dispositions = REGISTER.matches("Recorded decision").count()
        + REGISTER.matches("Resolved by code").count();
    assert_eq!(
        dispositions, 4,
        "each deviation is closed by a recorded decision or a matching code change"
    );
    assert!(
        REGISTER.contains("GAP-2091-13"),
        "the register cites the design review's gap"
    );
}

/// @verify=COACHHO.11 — a newly registered `get` or `list` action is nobody's by default: this
/// fails until someone puts it on one of the two lists. A listed harmless read is a read this
/// service answers itself.
#[test]
fn every_get_and_list_action_is_classified_for_the_coach() {
    use conveyor_actions::coach::reads::{INTERNAL_READS, OWNER_READS};
    use conveyor_actions::spec::{ActionKind, Effect};
    use std::collections::BTreeSet;

    let internal: BTreeSet<&str> = INTERNAL_READS.iter().copied().collect();
    let owner: BTreeSet<&str> = OWNER_READS.iter().copied().collect();
    assert_eq!(
        internal.len(),
        INTERNAL_READS.len(),
        "a name is listed twice"
    );
    assert_eq!(owner.len(), OWNER_READS.len(), "a name is listed twice");
    let both: Vec<_> = internal.intersection(&owner).collect();
    assert!(both.is_empty(), "on both lists: {both:?}");

    let registry = conveyor_actions::registry::registry();
    let registered: BTreeSet<&str> = registry
        .iter()
        .map(|spec| spec.name.as_ref())
        .filter(|name| matches!(name.rsplit(['.', '_']).next(), Some("get" | "list")))
        .collect();
    let listed: BTreeSet<&str> = internal.union(&owner).copied().collect();
    let unlisted: Vec<_> = registered.difference(&listed).collect();
    assert!(
        unlisted.is_empty(),
        "put each on INTERNAL_READS or OWNER_READS in crates/actions/src/coach/reads.rs: \
         {unlisted:?}"
    );
    let gone: Vec<_> = listed.difference(&registered).collect();
    assert!(gone.is_empty(), "listed but not registered: {gone:?}");

    for name in INTERNAL_READS {
        let spec = registry.get(name).expect("a listed action is registered");
        assert_eq!(spec.effect, Effect::Read, "{name}");
        assert_eq!(spec.kind, ActionKind::Internal, "{name}");
    }
}
