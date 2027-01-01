//! C2 — a card moved into the Active lane starts the seeded development process its card type
//! selects (conveyor#4310).
//!
//! `crates/actions/src/board/delivery.rs:start_development_process_tx`, called from `cards.move`
//! in the move's own transaction, resolves the published `<card_type_code>.DOING` process for a
//! `development_*` card type and starts it through `process_runs_start`. A card type that names
//! no published development process moves exactly as today, and the existing `delivery`-card
//! binding refusal stays ahead of the move.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue vocabulary");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

/// A project type whose matrix lets a card of `card_type_code` move `intake → active → done`.
async fn seed_project_type(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project_type_code: &str,
    card_type_code: &str,
) {
    let matrix = json!({
        card_type_code: {
            "intake": ["active"],
            "active": ["done"],
            "done": ["archive"],
        }
    });
    sqlx::query(
        "INSERT INTO catalogue_entry (tenant_id, kind, code, label, meta, sort)
         VALUES ($1, 'project_type', $2, $2, $3, 0)
         ON CONFLICT (tenant_id, kind, code) DO UPDATE SET meta = excluded.meta",
    )
    .bind(seeded.tenant_id)
    .bind(project_type_code)
    .bind(json!({ "matrix": matrix }))
    .execute(&pg.super_pool)
    .await
    .expect("seed the project type");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
}

/// A project of `project_type_code`, its board, and its intake and active lanes.
async fn project_board_lanes(
    running: &support::Running,
    project_type_code: &str,
) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Process start {}", Uuid::now_v7().simple()),
                "project_type_code": project_type_code,
            }),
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
    let lists = output(&board)["lists"]
        .as_array()
        .expect("the board's lanes");
    let lane = |kind: &str| {
        lists
            .iter()
            .find(|row| row["list"]["kind"] == kind)
            .map(|row| text(&row["list"], "id"))
            .unwrap_or_else(|| panic!("no {kind} lane in {board}"))
    };
    (board_id, lane("intake"), lane("active"))
}

async fn create_card(
    running: &support::Running,
    board: &str,
    lane: &str,
    card_type_code: &str,
) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Card {}", Uuid::now_v7().simple()),
                "card_type_code": card_type_code,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    text(output(&created), "id")
}

async fn etag_of_card(running: &support::Running, card: &str) -> String {
    let (status, view) = running
        .invoke("cards.get", TOKEN, json!({"id": card}), None, None, None)
        .await;
    assert_eq!(status, 200, "{view}");
    let version = output(&view)["card"]["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("no version in {view}"));
    format!("\"{version}\"")
}

/// The card's runs as `(run_id, status, process_key)`.
async fn card_runs(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
) -> Vec<(Uuid, String, String)> {
    sqlx::query_as(
        "SELECT r.id, r.status, key
           FROM run r
           JOIN process p ON p.tenant_id = r.tenant_id AND p.id = r.process_id
          WHERE r.tenant_id = $1 AND r.card_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(card).expect("card id"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("the card's runs")
}

/// A `delivery` card type and the matrix row letting it move `intake → active`.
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

/// @verify=CARDSTART.1 — a card of a seeded development type moved into Active starts its
/// published `development_feature_new.DOING` process on the card.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_card_moved_into_active_starts_its_seeded_development_process() {
    let (pg, running, seeded) = fixture().await;
    seed_project_type(
        &pg,
        &seeded,
        "development_process_start",
        "development_feature_new",
    )
    .await;
    conveyor_store::process_seed::apply_type(&pg.runtime, seeded.tenant, "development_feature_new")
        .await
        .expect("the development_feature_new processes publish");
    let (board, intake, active) = project_board_lanes(&running, "development_process_start").await;
    let card = create_card(&running, &board, &intake, "development_feature_new").await;
    let etag = etag_of_card(&running, &card).await;

    let (status, moved) = running
        .invoke(
            "cards.move",
            TOKEN,
            json!({"id": card, "list_id": active}),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{moved}");

    let (status, view) = running
        .invoke("cards.get", TOKEN, json!({"id": card}), None, None, None)
        .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(
        output(&view)["card"]["list_id"],
        json!(active),
        "the card is in the active lane: {view}"
    );

    let runs = card_runs(&pg, &seeded, &card).await;
    assert_eq!(runs.len(), 1, "the move started exactly one run: {runs:?}");
    assert_eq!(runs[0].1, "running", "{runs:?}");
    assert_eq!(runs[0].2, "development_feature_new.DOING", "{runs:?}");

    let steps: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run_step WHERE tenant_id = $1 AND run_id = $2")
            .bind(seeded.tenant_id)
            .bind(runs[0].0)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the run's materialised steps");
    assert_eq!(steps, 5, "the DOING process materialised its five steps");
}

/// @verify=CARDSTART.2 — a card whose type names no seeded development process moves exactly as
/// today and starts no run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_card_type_with_no_seeded_process_moves_unchanged() {
    let (pg, running, seeded) = fixture().await;
    seed_project_type(&pg, &seeded, "unmapped_process_start", "architecture_task").await;
    let (board, intake, active) = project_board_lanes(&running, "unmapped_process_start").await;
    let card = create_card(&running, &board, &intake, "architecture_task").await;
    let etag = etag_of_card(&running, &card).await;

    let (status, moved) = running
        .invoke(
            "cards.move",
            TOKEN,
            json!({"id": card, "list_id": active}),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{moved}");
    let (status, view) = running
        .invoke("cards.get", TOKEN, json!({"id": card}), None, None, None)
        .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(output(&view)["card"]["list_id"], json!(active), "{view}");
    assert!(
        card_runs(&pg, &seeded, &card).await.is_empty(),
        "no process is published for architecture_task, so the move starts no run"
    );
}

/// @verify=CARDSTART.3 — a `delivery` card with no job binding is still refused
/// `422 card_unassigned` ahead of the move, stays in intake and starts no run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_delivery_card_without_a_binding_is_refused_card_unassigned() {
    let (pg, running, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, intake, active) = project_board_lanes(&running, "delivery").await;
    let card = create_card(&running, &board, &intake, "delivery").await;
    let etag = etag_of_card(&running, &card).await;

    let (status, refused) = running
        .invoke(
            "cards.move",
            TOKEN,
            json!({"id": card, "list_id": active}),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["type"],
        json!("card_unassigned"),
        "the existing binding refusal is unchanged: {refused}"
    );
    let (status, view) = running
        .invoke("cards.get", TOKEN, json!({"id": card}), None, None, None)
        .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(output(&view)["card"]["list_id"], json!(intake), "{view}");
    assert!(
        card_runs(&pg, &seeded, &card).await.is_empty(),
        "a refused move starts no run"
    );
}

// ── #4690 automatic card-pull brake ────────────────────────────────────────────────────────

async fn prepare_pull_board(
    running: &support::Running,
    pg: &support::Pg,
    seeded: &support::Seeded,
    wip_limit: Option<i32>,
) -> (String, String, String, String) {
    seed_project_type(pg, seeded, "pull_brake", "development_feature_new").await;
    conveyor_store::process_seed::apply_type(&pg.runtime, seeded.tenant, "development_feature_new")
        .await
        .expect("the development_feature_new processes publish");
    let (board, intake, active) = project_board_lanes(running, "pull_brake").await;
    let board_uuid = Uuid::parse_str(&board).expect("board uuid");
    sqlx::query(
        "UPDATE project SET status = 'active'
          WHERE tenant_id = $1
            AND id = (SELECT project_id FROM board WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(seeded.tenant_id)
    .bind(board_uuid)
    .execute(&pg.super_pool)
    .await
    .expect("activate the project");
    sqlx::query("UPDATE list SET wip_limit = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&active).expect("active uuid"))
        .bind(wip_limit)
        .execute(&pg.super_pool)
        .await
        .expect("set the active wip_limit");
    // The project-start card is not part of the delivery backlog; archive it so the pull only
    // selects the 200 work cards.
    sqlx::query(
        "UPDATE card SET archived_at = now()
          WHERE tenant_id = $1 AND board_id = $2
            AND card_type_id = (SELECT id FROM card_type
                                 WHERE tenant_id = $1 AND code = 'project_start_request_analysis')",
    )
    .bind(seeded.tenant_id)
    .bind(board_uuid)
    .execute(&pg.super_pool)
    .await
    .expect("archive the start card");
    let done: Uuid = sqlx::query_scalar(
        "SELECT id FROM list WHERE tenant_id = $1 AND board_id = $2 AND kind = 'done' LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(board_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("done lane");
    (board, intake, active, done.to_string())
}

async fn bulk_pull_cards(
    running: &support::Running,
    pg: &support::Pg,
    seeded: &support::Seeded,
    board: &str,
    intake: &str,
) -> String {
    let template = create_card(running, board, intake, "development_feature_new").await;
    let template_uuid = Uuid::parse_str(&template).expect("template uuid");
    let _clones: Vec<Uuid> = sqlx::query_scalar(
        "INSERT INTO card
             (tenant_id, board_id, list_id, card_type_id, name, description, position, due_at,
              start_at, assignee_id, created_by, job_binding_id, feature_id, meta)
         SELECT tenant_id, board_id, list_id, card_type_id,
                name || ' #' || g, description, COALESCE(position, 0) + g, due_at,
                start_at, assignee_id, created_by, job_binding_id, feature_id, meta
           FROM card CROSS JOIN generate_series(1, 199) AS g
          WHERE tenant_id = $1 AND id = $2
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(template_uuid)
    .fetch_all(&pg.super_pool)
    .await
    .expect("bulk cards");
    template
}

/// Approve the card's Definition-of-Done gate through the product actions: `dev:alice`
/// requests the `card_done` gate with a waiver reason, the distinct `dev:reviewer` approves it.
async fn approve_card_done(running: &support::Running, card: &str) {
    let (status, body) = running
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
    assert!(
        status == 200 || status == 201,
        "open the card_done gate: {status} {body}"
    );
    let approval = body["output"]["id"]
        .as_str()
        .or_else(|| body["id"].as_str())
        .unwrap_or_else(|| panic!("approval id: {body}"))
        .to_owned();
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({
                "approval_id": approval,
                "decision": "approve",
                "note": "the Definition of Done is met",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approve the card_done gate: {decided}");
}

async fn move_card(running: &support::Running, card: &str, list: &str) {
    let etag = etag_of_card(running, card).await;
    let (status, body) = running
        .invoke(
            "cards.move",
            TOKEN,
            json!({"id": card, "list_id": list}),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "cards.move {card} -> {list}: {body}");
}

async fn active_pull_cards(pg: &support::Pg, seeded: &support::Seeded, active: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM card
          WHERE tenant_id = $1 AND list_id = $2 AND archived_at IS NULL",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(active).expect("active uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count active cards")
}

async fn runs_on_active_cards(pg: &support::Pg, seeded: &support::Seeded, active: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM run r
           JOIN card c ON c.tenant_id = r.tenant_id AND c.id = r.card_id
          WHERE r.tenant_id = $1 AND c.list_id = $2 AND c.archived_at IS NULL",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(active).expect("active uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count active-card runs")
}

async fn pull_pg(
    pg: &support::Pg,
    seeded: &support::Seeded,
    board: &str,
) -> conveyor_actions::board::pull::PullOutcome {
    conveyor_actions::board::pull::wip_pull(
        &pg.runtime,
        "conveyor",
        seeded.tenant,
        Uuid::parse_str(board).expect("board uuid"),
    )
    .await
    .expect("wip.pull")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn automatic_pull_defaults_null_wip_limit_to_three_active_cards_and_runs() {
    let (pg, running, seeded) = fixture().await;
    let (board, intake, active, _done) = prepare_pull_board(&running, &pg, &seeded, None).await;
    let first = bulk_pull_cards(&running, &pg, &seeded, &board, &intake).await;

    // One hand move into Active is the card.moved trigger; the automatic pull then fills the
    // default cap of three active cards and each active card holds a run.
    move_card(&running, &first, &active).await;
    let mut pulls = 0;
    loop {
        let outcome = pull_pg(&pg, &seeded, &board).await;
        pulls += 1;
        if outcome.moved == 0 {
            break;
        }
        assert!(
            pulls <= 5,
            "the chained card.moved pulls must stop: {outcome:?}"
        );
    }
    assert_eq!(
        active_pull_cards(&pg, &seeded, &active).await,
        3,
        "NULL wip_limit defaults to 3 active cards per board"
    );
    assert_eq!(
        runs_on_active_cards(&pg, &seeded, &active).await,
        3,
        "all three active cards carry their delivery run"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn automatic_pull_keeps_an_explicit_wip_limit_of_five() {
    let (pg, running, seeded) = fixture().await;
    let (board, intake, active, _done) = prepare_pull_board(&running, &pg, &seeded, Some(5)).await;
    let _first = bulk_pull_cards(&running, &pg, &seeded, &board, &intake).await;
    let outcome = pull_pg(&pg, &seeded, &board).await;
    assert_eq!(
        outcome.moved, 5,
        "explicit wip_limit 5 keeps precedence: {outcome:?}"
    );
    assert_eq!(active_pull_cards(&pg, &seeded, &active).await, 5);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn automatic_pull_refuses_a_paused_tranche() {
    let (pg, running, seeded) = fixture().await;
    let (board, intake, active, _done) = prepare_pull_board(&running, &pg, &seeded, None).await;
    let _first = bulk_pull_cards(&running, &pg, &seeded, &board, &intake).await;
    let board_uuid = Uuid::parse_str(&board).expect("board uuid");
    let project: Uuid =
        sqlx::query_scalar("SELECT project_id FROM board WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(board_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("board project");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Paused pull') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("programme");
    sqlx::query(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 0, 'paused')",
    )
    .bind(seeded.tenant_id)
    .bind(programme)
    .execute(&pg.super_pool)
    .await
    .expect("paused tranche");
    sqlx::query(
        "UPDATE project SET programme_id = $3, meta = meta || '{\"tranche\": 0}'::jsonb
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .bind(programme)
    .execute(&pg.super_pool)
    .await
    .expect("bind project to paused tranche");

    let error =
        conveyor_actions::board::pull::wip_pull(&pg.runtime, "conveyor", seeded.tenant, board_uuid)
            .await
            .expect_err("a paused tranche refuses the automatic pull");
    assert_eq!(error.status, 409, "{}", error.detail);
    assert_eq!(error.code, "tranche_not_authorised", "{}", error.detail);
    assert_eq!(active_pull_cards(&pg, &seeded, &active).await, 0);
    let lane: String = sqlx::query_scalar(
        "SELECT l.kind FROM card c
           JOIN list l ON l.tenant_id = c.tenant_id AND l.id = c.list_id
          WHERE c.tenant_id = $1 AND c.board_id = $2 AND c.archived_at IS NULL
          LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(board_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("a card's lane");
    assert_eq!(lane, "intake", "no card was pulled while paused");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn finishing_one_card_pulls_exactly_one_more() {
    let (pg, running, seeded) = fixture().await;
    let (board, intake, active, done) = prepare_pull_board(&running, &pg, &seeded, None).await;
    let _first = bulk_pull_cards(&running, &pg, &seeded, &board, &intake).await;
    let first = pull_pg(&pg, &seeded, &board).await;
    assert_eq!(first.moved, 3, "the default fills the lane: {first:?}");
    let one_active = oldest_active(&pg, &seeded, &active).await;
    approve_card_done(&running, &one_active.to_string()).await;
    move_card(&running, &one_active.to_string(), &done).await;

    let next = pull_pg(&pg, &seeded, &board).await;
    assert_eq!(
        next.moved, 1,
        "finishing one card pulls exactly one: {next:?}"
    );
    assert_eq!(active_pull_cards(&pg, &seeded, &active).await, 3);

    // A second finished card pulls exactly one more, never two.
    let second = oldest_active(&pg, &seeded, &active).await;
    approve_card_done(&running, &second.to_string()).await;
    move_card(&running, &second.to_string(), &done).await;
    let again = pull_pg(&pg, &seeded, &board).await;
    assert_eq!(
        again.moved, 1,
        "finishing a second card pulls exactly one: {again:?}"
    );
    assert_eq!(active_pull_cards(&pg, &seeded, &active).await, 3);
    let none = pull_pg(&pg, &seeded, &board).await;
    assert_eq!(none.moved, 0, "the lane is full again: {none:?}");
}

/// The oldest live card in the active lane.
async fn oldest_active(pg: &support::Pg, seeded: &support::Seeded, active: &str) -> Uuid {
    sqlx::query_scalar(
        "SELECT id FROM card
          WHERE tenant_id = $1 AND list_id = $2 AND archived_at IS NULL
          ORDER BY position, id LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(active).expect("active uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("an active card")
}
