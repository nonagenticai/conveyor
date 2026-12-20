//! #1308 (U10) P1 — the coach queue read (`coach.list`, SPEC_V2 §6.2).
//!
//! Every test drives the real handler through the registry against a real Postgres and asserts
//! on rows: the queue lists the tenant's interruptions by state with each one's remedy, never
//! another tenant's, and a role whose policy withholds `coach:read` is refused before the
//! handler runs.

#[path = "support/mod.rs"]
mod support;

use std::collections::BTreeMap;

use chrono::{Duration, Utc};
use conveyor_store::begin_scoped;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use uuid::Uuid;

use conveyor_actions::{InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::ListKind;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// The minimum the coach FKs need: a project, its board, a lane, two cards and a failed run.
async fn fixture_rows(pg: &support::Pg, seeded: &support::Seeded) -> (Uuid, Uuid, Uuid) {
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let project = conveyor_store::project::insert_project_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::project::NewProject::new("CQ", "Coach queue fixture"),
    )
    .await
    .expect("the project");
    let board = conveyor_store::board::insert_board_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::board::NewBoard::new(project.id, "Board"),
    )
    .await
    .expect("the board");
    let lane = conveyor_store::list::insert_list_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::list::NewList::new(board.id, "Active", Decimal::ZERO, ListKind::Active),
    )
    .await
    .expect("the lane");
    // The interrupted card is ordinary work, never the `coach` type: `coach.interrupt` refuses
    // to coach a coach card.
    let card_type: Uuid = sqlx::query_scalar(
        "SELECT id FROM card_type WHERE tenant_id = $1 AND code <> 'coach' ORDER BY code LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("a seeded card type");
    let card = |name: &str| {
        sqlx::query_scalar(
            "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
             VALUES ($1, $2, $3, $4, $5, 1) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(board.id)
        .bind(lane.id)
        .bind(card_type)
        .bind(name.to_owned())
    };
    let coach_card: Uuid = card("the coach card")
        .fetch_one(&mut *tx)
        .await
        .expect("coach card");
    let interrupted: Uuid = card("the interrupted card")
        .fetch_one(&mut *tx)
        .await
        .expect("interrupted card");
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, status)
         VALUES ($1, $2, $3, 'failed') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(interrupted)
    .bind(project.id)
    .fetch_one(&mut *tx)
    .await
    .expect("the failed run");
    tx.commit().await.expect("commit the fixture");
    (coach_card, interrupted, run)
}

/// One interruption; `state` other than `open` also leaves the open index.
async fn interruption(
    pg: &support::Pg,
    seeded: &support::Seeded,
    cards: (Uuid, Uuid, Uuid),
    signature: &str,
    state: &str,
) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let row = conveyor_store::coach::insert_interruption_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::coach::NewInterruption {
            coach_card_id: cards.0,
            interrupted_card_id: cards.1,
            failed_run_id: Some(cards.2),
            trigger_kind: "failed_run".to_owned(),
            signature: signature.to_owned(),
            signature_parts: json!({ "card": cards.1 }),
            window_ends_at: Utc::now() + Duration::hours(24),
        },
    )
    .await
    .expect("the interruption");
    if state != "open" {
        sqlx::query("UPDATE coach_interruption SET state = $1, closed_at = now() WHERE id = $2")
            .bind(state)
            .bind(row.id)
            .execute(&mut *tx)
            .await
            .expect("close the interruption");
    }
    tx.commit().await.expect("commit the interruption");
    row.id
}

/// A request in the engine's lane with the given role and stored scope policy.
fn request(tenant_role: Role, policy: conveyor_auth::ScopePolicy) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: "coach.list".to_owned(),
        input: json!({"limit": 10}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: Uuid::now_v7(),
        actor_kind: "user".to_owned(),
        role: tenant_role,
        policy,
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-coach".to_owned()),
        trace_id: Some("trace-coach".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

/// The coach process `coach.interrupt` starts (`COACH_ERROR_PROCESS`).
const COACH_KEY: &str = "cap.kanban_coach.handle_error.v2";

/// Import the `coach` card type so `coach.interrupt` can create its card.
async fn import_coach_card_type(pg: &support::Pg, seeded: &support::Seeded) {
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
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::catalogue::import_card_types_tx(&mut tx, seeded.tenant, &coach)
        .await
        .expect("import the coach card type");
    tx.commit().await.expect("commit the coach card type");
}

/// Publish a stand-in coach process: one `cards.get` step, enough for `process_runs.start`.
async fn publish_coach_process(running: &support::Running) {
    let (status, body) = running
        .invoke(
            "procedures.create",
            TOKEN,
            json!({
                "key": "coach.queue.test",
                "title": "Coach queue test SOP",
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
    let sop = output(&body)["id"].as_str().expect("the SOP id").to_owned();
    let (status, body) = running
        .invoke(
            "procedures.publish",
            TOKEN,
            json!({"procedure_id": sop}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": COACH_KEY,
                "title": "Coach queue test process",
                "steps": [{
                    "action": "cards.get",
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
    let process = output(&body)["id"]
        .as_str()
        .expect("the process id")
        .to_owned();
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

/// The project a card belongs to (the run FK needs it).
async fn project_of_card(pg: &support::Pg, seeded: &support::Seeded, card: Uuid) -> Uuid {
    sqlx::query_scalar(
        "SELECT b.project_id FROM card c
           JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
          WHERE c.tenant_id = $1 AND c.id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the card's project")
}

/// Insert a run in a chosen status, optionally with an error class.
async fn insert_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: Uuid,
    project: Uuid,
    status: &str,
    error_class: Option<&str>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, status, error_class)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(card)
    .bind(project)
    .bind(status)
    .bind(error_class)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the run")
}

/// P1.1 — the queue filters by state and carries each interruption's one remedy.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_queue_lists_the_tenants_interruptions_by_state() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let cards = fixture_rows(&pg, &seeded).await;
    let open = interruption(&pg, &seeded, cards, "sig-open", "open").await;
    interruption(&pg, &seeded, cards, "sig-closed", "closed").await;
    {
        let mut tx = begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scoped tx");
        conveyor_store::coach::insert_remedy_tx(
            &mut tx,
            seeded.tenant,
            open,
            "retry",
            &json!({"attempt": 2}),
        )
        .await
        .expect("the remedy");
        tx.commit().await.expect("commit the remedy");
    }
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "coach.list",
            TOKEN,
            json!({"state": "open", "limit": 10}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "only the open interruption: {body}");
    assert_eq!(items[0]["state"], "open");
    assert_eq!(items[0]["signature"], "sig-open");
    assert_eq!(
        items[0]["remedy"]["remedy_class"], "retry",
        "the remedy travels with its interruption: {body}"
    );
}

/// P1.2 — the queue never leaks another tenant's rows.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_queue_never_leaks_another_tenants_rows() {
    let pg = support::Pg::fresh().await;
    let first = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let second = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let first_cards = fixture_rows(&pg, &first).await;
    interruption(&pg, &first, first_cards, "sig-first", "open").await;
    let second_cards = fixture_rows(&pg, &second).await;
    interruption(&pg, &second, second_cards, "sig-second", "open").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke("coach.list", TOKEN, json!({"limit": 10}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "only the first tenant's row: {body}");
    assert_eq!(items[0]["signature"], "sig-first");
}

/// P1.3 — a role whose policy withholds `coach:read` is refused before the handler.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_role_without_coach_read_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let mut overrides = BTreeMap::new();
    overrides.insert("coach:read".to_owned(), false);
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(Role::Viewer, conveyor_auth::ScopePolicy::new(overrides)),
    )
    .await
    .expect_err("the scope was withdrawn");
    assert_eq!(error.status, 403, "{}", error.detail);
    assert_eq!(error.code, "action-forbidden");
}

/// @verify=COACH.6
/// Scenario: a timed-out run produces an interruption
///
/// v1-p6-5: every failing terminal state is coachable, not only `failed`. A timed-out run
/// (stored `failed` with `error_class = 'timeout'`) and an interrupted run (stored `cancelled`)
/// each open an interruption.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_failing_terminal_state_produces_an_interruption() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    import_coach_card_type(&pg, &seeded).await;
    let (_coach_card, interrupted, _first_run) = fixture_rows(&pg, &seeded).await;
    let project = project_of_card(&pg, &seeded, interrupted).await;
    let running = support::Running::start(&pg).await;
    publish_coach_process(&running).await;

    // (status, error_class, what the terminal state means)
    let states = [
        ("failed", Some("process_step_failed"), "failed"),
        ("failed", Some("timeout"), "timed out"),
        ("cancelled", None, "interrupted"),
    ];
    for (status, error_class, meaning) in states {
        let run = insert_run(&pg, &seeded, interrupted, project, status, error_class).await;
        let (code, body) = running
            .invoke(
                "coach.interrupt",
                TOKEN,
                json!({"run_id": run}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(code, 201, "a {meaning} run opens an interruption: {body}");
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM coach_interruption
              WHERE tenant_id = $1 AND failed_run_id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(run)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the interruption count");
        assert_eq!(
            count, 1,
            "a {meaning} run produced exactly one interruption"
        );
    }
}

/// @verify=COACH.5
/// Scenario: a live run does not swallow a distinct signature
///
/// v1-p6-4: there is no live-run skip and no per-card breadth cap. Two distinct signatures on a
/// card, the second observed while a run on that card is live, each survive to their own
/// interruption.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn distinct_signatures_survive_live_run_skip() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    import_coach_card_type(&pg, &seeded).await;
    let (_coach_card, interrupted, _first_run) = fixture_rows(&pg, &seeded).await;
    let project = project_of_card(&pg, &seeded, interrupted).await;
    let running = support::Running::start(&pg).await;
    publish_coach_process(&running).await;

    // A run is live on the interrupted card while the coach evaluates.
    let live = insert_run(&pg, &seeded, interrupted, project, "running", None).await;

    let (code, body) = running
        .invoke(
            "coach.interrupt",
            TOKEN,
            json!({
                "card_id": interrupted,
                "trigger_kind": "wip_breach",
                "signature": "wip_breach|active|limit:1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(code, 201, "the first signature is admitted: {body}");

    let (code, body) = running
        .invoke(
            "coach.interrupt",
            TOKEN,
            json!({
                "card_id": interrupted,
                "trigger_kind": "stale_lease",
                "signature": "stale_lease|card|48h",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        code, 201,
        "the second, distinct signature survives the live run: {body}"
    );

    let signatures: Vec<String> = sqlx::query_scalar(
        "SELECT signature FROM coach_interruption
          WHERE tenant_id = $1 AND interrupted_card_id = $2 ORDER BY signature",
    )
    .bind(seeded.tenant_id)
    .bind(interrupted)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the interruptions");
    assert_eq!(
        signatures,
        vec![
            "stale_lease|card|48h".to_owned(),
            "wip_breach|active|limit:1".to_owned(),
        ],
        "both distinct signatures are represented"
    );

    let status: String =
        sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(live)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the live run");
    assert_eq!(
        status, "running",
        "the live run is neither disturbed nor used as a skip"
    );
}
