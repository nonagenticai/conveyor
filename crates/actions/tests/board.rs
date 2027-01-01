//! S05a — the board actions and read projections over real HTTP.
//!
//! Every call goes through `POST /api/actions/<name>/invocations` with
//! `authorization: Bearer dev:alice`, against a real Postgres 18 and the served router, so
//! the registry, the input validator, the transaction and the response envelope are all
//! exercised — not a handler directly.
//!
//! The read projections are called on the same server, proving a GET never needs an action.

use crate::support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

use conveyor_actions::board::matrix;

/// Seed the catalogue exactly as `migrate --dev-seed` does, then start the server.
async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    // A process may have denied a matrix lookup before the row existed; the cache never
    // stores a miss, but dropping THIS tenant's entries makes the test independent of
    // execution order. Per-tenant, never the whole map: another test in this binary may be
    // mid-assertion about its own cached matrix (see `clear_cache_for`).
    matrix::clear_cache_for(seeded.tenant);
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn id_of(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn lane_by_kind(running: &support::Running, board_id: &str, kind: &str) -> (String, i64) {
    let (status, body) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    for row in output(&body)["lists"].as_array().expect("lists") {
        if row["list"]["kind"] == kind {
            return (
                id_of(&row["list"], "id"),
                row["list"]["version"].as_i64().unwrap(),
            );
        }
    }
    panic!("no {kind} lane on {board_id}");
}

/// @verify=COACH.7 — a coach card is the coach's own record of an interruption, created only by
/// `coach.interrupt`; the public `cards.create` refuses it with a typed error and writes no row
/// (T4, v1-p6-6).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cards_create_refuses_orphan_coach_card() {
    let (pg, running, seeded) = fixture().await;
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "Coach orphan test", "project_type_code": "delivery"}),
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
    let board_id = id_of(&output(&view)["boards"][0], "id");
    let (active, _) = lane_by_kind(&running, &board_id, "active").await;

    // A fresh project is born with its start card (S13 §5.8), so the refusal is measured
    // against the count before the call, not against zero.
    let before: i64 = sqlx::query_scalar("SELECT count(*) FROM card WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count cards before");

    let (status, refused) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board_id,
                "list_id": active,
                "name": "orphan coach",
                "card_type_code": "coach",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "a public coach card is refused: {refused}");
    assert_eq!(refused["type"], "coach_card_internal", "{refused}");

    let cards: i64 = sqlx::query_scalar("SELECT count(*) FROM card WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count cards");
    assert_eq!(
        cards, before,
        "a refused create writes no card row beyond the project's start card"
    );
}

/// @verify=COACH.8 — flow/WIP counts delivery cards, not coach cards (D-T4-3), so a coach card
/// never consumes WIP capacity. The read is `boards.get`'s per-lane `card_count`; the coach card
/// is inserted by the store path because `cards.create` refuses it (COACH.7).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn flow_wip_excludes_coach_cards() {
    let (pg, running, seeded) = fixture().await;

    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "WIP coach test", "project_type_code": "delivery"}),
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
    let board_id = id_of(&output(&view)["boards"][0], "id");
    let (active, _) = lane_by_kind(&running, &board_id, "active").await;

    // One delivery card, through the action.
    let (status, _headers, card) = running
        .invoke_full(
            "cards.create",
            "dev:alice",
            json!({"board_id": board_id, "list_id": active, "name": "Delivery", "card_type_code": "feature"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");

    // The coach card type exists in the tenant; the card itself is inserted by the store path
    // `coach.interrupt` uses, since the public `cards.create` refuses it.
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
    let mut type_tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::catalogue::import_card_types_tx(&mut type_tx, seeded.tenant, &coach)
        .await
        .expect("import the coach card type");
    type_tx.commit().await.expect("commit the card type");

    let active_uuid = Uuid::parse_str(&active).expect("lane uuid");
    let coach_type_id: Uuid =
        sqlx::query_scalar("SELECT id FROM card_type WHERE tenant_id = $1 AND code = 'coach'")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the coach card type id");
    let mut card_tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::card::insert_card_tx(
        &mut card_tx,
        seeded.tenant,
        &conveyor_store::card::NewCard::new(
            active_uuid,
            coach_type_id,
            "coach record",
            rust_decimal::Decimal::from(2048),
        ),
    )
    .await
    .expect("insert the coach card");
    card_tx.commit().await.expect("commit the coach card");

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
    let active_row = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .expect("the active lane");
    assert_eq!(
        active_row["card_count"], 1,
        "only the delivery card counts; the coach card is excluded: {board}"
    );

    // The coach card really is on the lane, so the exclusion is why it is not counted.
    let live: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM card WHERE tenant_id = $1 AND list_id = $2 AND archived_at IS NULL",
    )
    .bind(seeded.tenant_id)
    .bind(active_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count live cards");
    assert_eq!(
        live, 2,
        "the lane holds the delivery card and the coach card"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_twelve_board_actions_work_over_http() {
    let (pg, running, seeded) = fixture().await;

    // ── projects.create ────────────────────────────────────────────────────────────────
    let (status, headers, created) = running
        .invoke_full(
            "projects.create",
            "dev:alice",
            json!({
                "title": "Board test",
                "project_type_code": "delivery",
                "description": "the description",
                "problem_statement": "the problem",
                "desired_outcome": "the outcome",
                "repo_url": "https://example.invalid/repo"
            }),
            None,
            None,
            None,
        )
        .await;
    // CONTRACT §3: a creation returns 201 and the created representation's ETag.
    assert_eq!(status, 201, "{created}");
    assert_eq!(
        headers.get("etag").map(String::as_str),
        Some("\"1\""),
        "{headers:?}"
    );
    let project = output(&created);
    assert_eq!(project["key"], "BOARD-TEST");
    assert_eq!(project["name"], "Board test");
    assert_eq!(project["meta"]["problem_statement"], "the problem");
    assert_eq!(project["meta"]["desired_outcome"], "the outcome");
    assert_eq!(project["repo_url"], "https://example.invalid/repo");
    let project_id = id_of(project, "id");

    // A second project with the same title derives a suffixed key.
    let (status, twin) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "Board test"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{twin}");
    assert_eq!(output(&twin)["key"], "BOARD-TEST-2");

    // ── projects.get: the project plus its one board ──────────────────────────────────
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
    assert_eq!(boards.len(), 1, "{view}");
    let board_id = id_of(&boards[0], "id");

    // ── boards.get: five template lanes, the start card in intake ─────────────────────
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
    let board = output(&board);
    let kinds: Vec<&str> = board["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .map(|row| row["list"]["kind"].as_str().expect("kind"))
        .collect();
    assert_eq!(kinds, ["intake", "active", "waiting", "done", "archive"]);
    let counts: Vec<i64> = board["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .map(|row| row["card_count"].as_i64().expect("card_count"))
        .collect();
    assert_eq!(
        counts,
        [1, 0, 0, 0, 0],
        "projects.create starts the project with its start card in intake"
    );
    for empty in ["labels", "fields", "members"] {
        assert_eq!(
            board[empty].as_array().map(Vec::len),
            Some(0),
            "{empty} must be an empty array, not absent: {board}"
        );
    }
    let active_id = id_of(&board["lists"][1]["list"], "id");
    let intake_id = id_of(&board["lists"][0]["list"], "id");
    let archive_id = id_of(&board["lists"][4]["list"], "id");

    // ── lists.create: a midpoint insert after the active lane ─────────────────────────
    let (status, headers, lane) = running
        .invoke_full(
            "lists.create",
            "dev:alice",
            json!({"board_id": board_id, "name": "Triage", "kind": "active", "after_id": active_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{lane}");
    assert_eq!(
        headers.get("etag").map(String::as_str),
        Some("\"1\""),
        "{headers:?}"
    );
    let lane = output(&lane);
    assert_eq!(
        lane["position"], 2560.0,
        "the midpoint of 2048 and 3072: {lane}"
    );
    let triage_id = id_of(lane, "id");

    // ── lists.update (If-Match) ───────────────────────────────────────────────────────
    let (status, named) = running
        .invoke(
            "lists.update",
            "dev:alice",
            json!({"id": triage_id, "name": "Refinement"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{named}");
    assert_eq!(output(&named)["name"], "Refinement");
    assert_eq!(output(&named)["version"], 2);

    // ── lists.move: to the end of the board ───────────────────────────────────────────
    let (status, moved) = running
        .invoke(
            "lists.move",
            "dev:alice",
            json!({"id": triage_id}),
            Some("\"2\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{moved}");
    assert_eq!(
        output(&moved)["position"],
        6144.0,
        "max(5120)+1024: {moved}"
    );

    // ── cards.create: 201 + ETag, appended ────────────────────────────────────────────
    let (status, headers, card) = running
        .invoke_full(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board_id,
                "list_id": active_id,
                "name": "First card",
                "description": "body",
                "card_type_code": "feature"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    assert_eq!(
        headers.get("etag").map(String::as_str),
        Some("\"1\""),
        "{headers:?}"
    );
    let card = output(&card);
    assert_eq!(card["position"], 1024.0);
    assert_eq!(card["board_id"], board_id.as_str());
    assert_eq!(card["card_type_code"], "feature");
    let card_id = id_of(card, "id");

    let (status, _, second) = running
        .invoke_full(
            "cards.create",
            "dev:alice",
            json!({"board_id": board_id, "list_id": active_id, "name": "Second card", "card_type_code": "feature"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{second}");
    assert_eq!(output(&second)["position"], 2048.0, "append: max+1024");

    // A card is not born in the archive lane (S5-D6).
    let (status, refused) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({"board_id": board_id, "list_id": archive_id, "name": "Nope", "card_type_code": "feature"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "card-create-not-allowed");

    // ── cards.get ─────────────────────────────────────────────────────────────────────
    let (status, got) = running
        .invoke(
            "cards.get",
            "dev:alice",
            json!({"id": card_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{got}");
    assert_eq!(output(&got)["card"]["name"], "First card");

    // ── cards.update: 200 with the new ETag, then 412 with the current card ───────────
    let (status, headers, updated) = running
        .invoke_full(
            "cards.update",
            "dev:alice",
            json!({"id": card_id, "name": "Renamed"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{updated}");
    assert_eq!(headers.get("etag").map(String::as_str), Some("\"2\""));
    assert_eq!(output(&updated)["name"], "Renamed");

    let (status, stale) = running
        .invoke(
            "cards.update",
            "dev:alice",
            json!({"id": card_id, "name": "Again"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "{stale}");
    assert_eq!(stale["type"], "precondition-failed");
    assert_eq!(
        stale["current"]["id"],
        card_id.as_str(),
        "the 412 carries the current card"
    );
    assert_eq!(stale["current"]["version"], 2);

    // ── cards.archive: 204, in the archive lane, stamped ──────────────────────────────
    // #285: archiving is destructive; the gate names this card's target, computed by the
    // action itself from this exact input.
    let archive_gate = support::approved_gate(
        &pg,
        seeded.tenant,
        &running,
        "dev:alice",
        "cards.archive",
        &json!({"id": card_id}),
    )
    .await;
    let (status, headers, body) = running
        .invoke_approved_full(
            "cards.archive",
            "dev:alice",
            json!({"id": card_id}),
            Some("\"2\""),
            archive_gate,
        )
        .await;
    assert_eq!(status, 204, "{body}");
    assert_eq!(body, Value::Null, "204 has no body");
    assert!(
        !headers.contains_key("etag"),
        "204 carries no representation"
    );

    let (status, archived) = running
        .invoke(
            "cards.get",
            "dev:alice",
            json!({"id": card_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{archived}");
    assert_eq!(output(&archived)["card"]["list_id"], archive_id.as_str());
    assert!(output(&archived)["card"]["archived_at"].is_string());
    assert_eq!(output(&archived)["card"]["version"], 3);

    // A `kind` edit that would strand the stamped card is refused.
    let (status, stranded) = running
        .invoke(
            "lists.update",
            "dev:alice",
            json!({"id": archive_id, "kind": "active"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{stranded}");
    assert_eq!(stranded["type"], "conflict");

    // ── cards.unarchive: an edit, so `If-Match` is required (CONTRACT §3) ─────────────
    let (status, missing) = running
        .invoke(
            "cards.unarchive",
            "dev:alice",
            json!({"id": card_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "{missing}");
    assert_eq!(missing["type"], "precondition-failed");
    assert_eq!(
        missing["current"]["id"],
        card_id.as_str(),
        "the 412 carries the current card"
    );

    let (status, restored) = running
        .invoke(
            "cards.unarchive",
            "dev:alice",
            json!({"id": card_id}),
            Some("\"3\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{restored}");
    let restored = output(&restored);
    assert_eq!(restored["list_id"], intake_id.as_str());
    assert_eq!(restored["prev_list_id"], archive_id.as_str());
    assert!(restored["archived_at"].is_null());
    assert_eq!(restored["version"], 4);

    // ── one event per mutation, on the board topic ────────────────────────────────────
    let events: Vec<(String, String)> = sqlx::query_as(
        "SELECT type, topic FROM event
          WHERE tenant_id = $1 AND aggregate_type = 'card' AND aggregate_id = $2
          ORDER BY seq",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card_id).expect("uuid"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("read events");
    assert_eq!(
        events.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>(),
        [
            "card.created",
            "card.updated",
            "card.archived",
            "card.unarchived"
        ]
    );
    assert!(
        events
            .iter()
            .all(|(_, topic)| topic == &format!("board:{board_id}")),
        "{events:?}"
    );

    // ── projects.close: status-guarded ────────────────────────────────────────────────
    // #283: destructive; the gate names this object.
    let (status, closed) = running
        .invoke_gated(
            &pg,
            seeded.tenant,
            "projects.close",
            "dev:alice",
            json!({"id": project_id, "reason": "done"}),
            None,
        )
        .await;
    assert_eq!(status, 200, "{closed}");
    assert_eq!(output(&closed)["project"]["status"], "closed");
    assert_eq!(output(&closed)["project"]["meta"]["close_reason"], "done");
    // #283: the gate fires before the handler, so even the second close — the one whose 409 is
    // under test — has to reach the handler through an approval.
    let (status, again) = running
        .invoke_gated(
            &pg,
            seeded.tenant,
            "projects.close",
            "dev:alice",
            json!({"id": project_id}),
            None,
        )
        .await;
    assert_eq!(status, 409, "{again}");

    // ── read projections: GET only, same documents ────────────────────────────────────
    let (status, page) = running
        .http(
            reqwest::Method::GET,
            "/api/projects?limit=1",
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{page}");
    assert_eq!(page["items"].as_array().map(Vec::len), Some(1));
    let cursor = page["next_cursor"]
        .as_str()
        .expect("a next page")
        .to_owned();
    let (status, rest) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/projects?limit=1&cursor={cursor}"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{rest}");
    assert_eq!(rest["items"][0]["key"], "BOARD-TEST-2");

    let (status, one) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/projects/{project_id}"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{one}");
    assert_eq!(one["project"]["id"], project_id.as_str());

    let (status, read_board) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/boards/{board_id}"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{read_board}");
    assert_eq!(read_board["lists"].as_array().map(Vec::len), Some(6));
    // The restored card and the project's start card both live in intake; every other lane
    // is empty.
    assert_eq!(read_board["lists"][0]["list"]["kind"], "intake");
    assert_eq!(read_board["lists"][0]["card_count"], 2);

    let (status, first_page) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/boards/{board_id}/cards?limit=1"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{first_page}");
    let first = &first_page["items"][0];
    let card_cursor = first_page["next_cursor"].as_str().expect("a next page");
    let (status, second_page) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/boards/{board_id}/cards?limit=1&cursor={card_cursor}"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{second_page}");
    // The board holds the test's card and the project's start card; the two pages partition them.
    let page_ids = [
        first["id"].as_str().expect("first id"),
        second_page["items"][0]["id"].as_str().expect("second id"),
    ];
    assert_ne!(page_ids[0], page_ids[1], "the pages are distinct cards");
    assert!(
        page_ids.contains(&card_id.as_str()),
        "the test's card is on one of the pages: {page_ids:?}"
    );

    let (status, read_card) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/cards/{card_id}"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{read_card}");
    assert_eq!(read_card["card"]["name"], "Renamed");

    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_matrix_denies_a_restore_the_project_type_does_not_allow() {
    let (pg, running, seeded) = fixture().await;
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "Matrix test", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let (_, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": id_of(output(&created), "id")}),
            None,
            None,
            None,
        )
        .await;
    let board_id = id_of(&output(&view)["boards"][0], "id");
    let (active_id, _) = lane_by_kind(&running, &board_id, "active").await;

    // A `bug` card may be archived (bug.active lists "archive") but the worked matrix has no
    // `bug.archive` row, so the restore is denied.
    let (status, _, card) = running
        .invoke_full(
            "cards.create",
            "dev:alice",
            json!({"board_id": board_id, "list_id": active_id, "name": "Bug card", "card_type_code": "bug"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    let card_id = id_of(output(&card), "id");

    // #285: the archive is destructive, so the call names the gate for this card.
    let archive_gate = support::approved_gate(
        &pg,
        seeded.tenant,
        &running,
        "dev:alice",
        "cards.archive",
        &json!({"id": card_id}),
    )
    .await;
    let (status, body) = running
        .invoke_approved(
            "cards.archive",
            "dev:alice",
            json!({"id": card_id}),
            Some("\"1\""),
            archive_gate,
        )
        .await;
    assert_eq!(status, 204, "{body}");

    let (status, refused) = running
        .invoke(
            "cards.unarchive",
            "dev:alice",
            json!({"id": card_id}),
            Some("\"2\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "card-move-not-allowed");

    // The same denial, directly against the domain function: absent row / entry / kind.
    let rules = {
        let tenant = conveyor_domain::TenantId::from_uuid(seeded.tenant_id).unwrap();
        let mut tx = begin_scoped(&pg.owner, tenant).await.expect("tx");
        let card_type = conveyor_store::board::get_card_type_by_code_tx(&mut tx, tenant, "bug")
            .await
            .expect("read card type")
            .expect("bug exists");
        let rules = matrix::rules_tx(&mut tx, tenant, &card_type, "delivery")
            .await
            .expect("rules");
        tx.rollback().await.expect("rollback");
        rules
    };
    assert!(
        rules
            .allowed_from(conveyor_domain::ListKind::Active)
            .is_some()
    );
    assert!(
        rules
            .allowed_from(conveyor_domain::ListKind::Archive)
            .is_none()
    );
    // The denial maps onto the ONE wire code: a 409 whose problem `type` is the slug the S05
    // contract names — not merely a string that happens to appear in its Display.
    let denial = matrix::refused("the matrix says no");
    assert_eq!(denial.status, 409);
    assert_eq!(denial.code, matrix::MOVE_REFUSED);
    let problem = denial.problem(Some("/api/actions/cards.move/invocations"), None);
    assert_eq!(problem["type"], "card-move-not-allowed");
    assert_eq!(problem["status"], 409);
    assert_eq!(problem["detail"], "the matrix says no");

    running.shutdown().await;
}

/// The matrix cache is bounded: a warm process must stop serving a changed or deleted
/// `catalogue_entry` row once the entry is older than the TTL.
///
/// Three assertions, in the order that makes each one meaningful:
/// 1. inside the TTL a CHANGED row is still served from the cache (so the cache is live);
/// 2. with the TTL at zero the same read picks the change up (so the TTL is what expires it);
/// 3. a DELETED row denies — `409 card-move-not-allowed`, never a default allow.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_matrix_cache_expires_so_a_changed_or_deleted_row_takes_effect() {
    use std::time::Duration;

    let (pg, _running, seeded) = fixture().await;
    let tenant = seeded.tenant;

    matrix::set_ttl(Duration::from_secs(60));
    matrix::clear_cache_for(tenant);

    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    let warm = matrix::matrix_tx(&mut tx, tenant, "delivery")
        .await
        .expect("the seeded matrix reads");
    assert_eq!(
        warm["feature"]["active"],
        json!(["waiting", "done", "archive"])
    );

    // A catalogue edit AFTER the entry was cached.
    sqlx::query(
        "UPDATE catalogue_entry SET meta = $3, version = version + 1
          WHERE tenant_id = $1 AND kind = 'project_type' AND code = $2",
    )
    .bind(seeded.tenant_id)
    .bind("delivery")
    .bind(json!({"matrix": {"feature": {"active": ["archive"]}}}))
    .execute(&mut *tx)
    .await
    .expect("change the matrix");

    // (1) Still cached: the process keeps serving the value it read, which is exactly the
    // staleness the TTL exists to bound.
    let cached = matrix::matrix_tx(&mut tx, tenant, "delivery")
        .await
        .expect("the cached matrix reads");
    assert_eq!(
        cached, warm,
        "inside the TTL the cached matrix is served, not re-read"
    );

    // (2) TTL zero: the same call re-reads and sees the edit.
    matrix::set_ttl(Duration::ZERO);
    let fresh = matrix::matrix_tx(&mut tx, tenant, "delivery")
        .await
        .expect("the re-read matrix");
    assert_eq!(fresh["feature"]["active"], json!(["archive"]));

    // (3) A deleted row denies, with the one wire code.
    sqlx::query(
        "DELETE FROM catalogue_entry
          WHERE tenant_id = $1 AND kind = 'project_type' AND code = $2",
    )
    .bind(seeded.tenant_id)
    .bind("delivery")
    .execute(&mut *tx)
    .await
    .expect("delete the matrix row");
    let denied = matrix::matrix_tx(&mut tx, tenant, "delivery")
        .await
        .expect_err("a deleted row must deny");
    assert_eq!(denied.status, 409);
    assert_eq!(denied.code, matrix::MOVE_REFUSED);

    tx.rollback().await.expect("rollback");
    matrix::set_ttl(conveyor_actions::board::matrix::DEFAULT_MATRIX_TTL);
    matrix::clear_cache_for(tenant);
}

/// A tenant with no `board_template` row must not get an invented lane list: the action is
/// `409 board-template-missing` and NOTHING is written (S5-D5: a board-less or lane-less
/// project is unusable, and guessing the lanes hides a missing seed).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn projects_create_without_a_board_template_is_a_409_and_writes_nothing() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // Deliberately NO `seed::catalogue`: the tenant has no `board_template` row.
    matrix::clear_cache_for(seeded.tenant);
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "No template"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "board-template-missing");

    let projects: i64 = sqlx::query_scalar("SELECT count(*) FROM project WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count projects");
    assert_eq!(projects, 0, "the refused creation wrote nothing");

    running.shutdown().await;
}

/// The programme's declared order is enforced at the project task: a typed `blocks` edge from
/// an open project stops the dependent's run; closing the blocker unblocks.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn projects_execute_refuses_an_open_dependency() {
    let (pg, running, seeded) = fixture().await;

    let (status, dependency) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": format!("Dependency {}", Uuid::now_v7().simple())}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{dependency}");
    let dependency_id = id_of(output(&dependency), "id");
    let dependency_key = id_of(output(&dependency), "key");

    let (status, dependent) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": format!("Dependent {}", Uuid::now_v7().simple())}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{dependent}");
    let dependent_id = id_of(output(&dependent), "id");

    // #2604: the dependency authority is the typed `project_dependency` `blocks` edge, source
    // (`dependency`) blocking target (`dependent`).
    let (status, edge) = running
        .invoke(
            "project_dependencies.create",
            "dev:alice",
            json!({
                "from_project": &dependency_id,
                "to_project": &dependent_id,
                "kind": "blocks",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{edge}");

    let (status, body) = running
        .invoke(
            "projects.execute",
            "dev:alice",
            json!({"project_id": &dependent_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "blocked_by", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&dependency_key),
        "{body}"
    );

    // #283: destructive; the gate names this object.
    let (status, closed) = running
        .invoke_gated(
            &pg,
            seeded.tenant,
            "projects.close",
            "dev:alice",
            json!({"id": &dependency_id, "reason": "dependency met for the test"}),
            None,
        )
        .await;
    assert_eq!(status, 200, "{closed}");
    // #4677 G8: a closed prerequisite is FULLY DONE only with a clean published closure review.
    support::close::publish_closure_review(&pg, seeded.tenant, &running, &dependency_id, "None.")
        .await;

    // #2609: `projects.execute` now dispatches the tenant's published start process; publish
    // the ready start process so the unblocked execute has real work to start.
    publish_start_process(&running).await;
    let (status, body) = running
        .invoke(
            "projects.execute",
            "dev:alice",
            json!({"project_id": &dependent_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

/// A live lane holding a card cannot be re-kinded `done`: its cards would enter finished work
/// without passing their `card_done` gates. An empty lane may become done, and a populated
/// lane may still change to another live kind.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn re_kinding_a_populated_lane_to_done_is_refused() {
    let (_pg, running, _seeded) = fixture().await;

    let (status, project) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "Lane re-kind"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{project}");
    let project_id = id_of(output(&project), "id");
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
    let board_id = id_of(&output(&view)["boards"][0], "id");
    let (active_id, active_version) = lane_by_kind(&running, &board_id, "active").await;

    // A live card on the lane, and the lane may not become done.
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board_id,
                "list_id": active_id,
                "name": "Worked card",
                "card_type_code": "feature"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    let if_match = format!("\"{active_version}\"");
    let (status, refused) = running
        .invoke(
            "lists.update",
            "dev:alice",
            json!({"id": active_id, "kind": "done"}),
            Some(&if_match),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "list-kind-not-allowed", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("gates"),
        "the refusal names the gate the cards must pass: {refused}"
    );

    // Another live kind is allowed; the refused edit wrote nothing, so the version still holds.
    let (status, waiting) = running
        .invoke(
            "lists.update",
            "dev:alice",
            json!({"id": active_id, "kind": "waiting"}),
            Some(&if_match),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{waiting}");
    assert_eq!(output(&waiting)["kind"], "waiting", "{waiting}");

    // An empty active lane may become done.
    let (status, empty) = running
        .invoke(
            "lists.create",
            "dev:alice",
            json!({"board_id": board_id, "name": "Empty active", "kind": "active"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{empty}");
    let empty_id = id_of(output(&empty), "id");
    let (status, done) = running
        .invoke(
            "lists.update",
            "dev:alice",
            json!({"id": empty_id, "kind": "done"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{done}");
    assert_eq!(output(&done)["kind"], "done", "{done}");
}

/// @verify=PS2.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn run_creation_refuses_card_node_project_mismatch() {
    let (pg, running, seeded) = fixture().await;

    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Mismatch A {}", Uuid::now_v7().simple()),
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
                "title": format!("Mismatch B {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_b = id_of(output(&created), "id");

    // The WBS deliverable is owned by project B.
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

    // The card carrying that node sits on project A's board.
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
    let (active, _) = lane_by_kind(&running, &board_a, "active").await;
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board_a,
                "list_id": active,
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

    let before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND card_id = $2")
            .bind(seeded.tenant_id)
            .bind(card_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the card's runs before");
    assert_eq!(before, 0, "the card starts with no run row");

    let (status, refused) = running
        .invoke(
            "runs.create",
            "dev:alice",
            json!({"card_id": card_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "the project mismatch is refused: {refused}");
    assert_eq!(refused["type"], "project_mismatch", "{refused}");
    let detail = refused["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("project") && detail.contains(&project_b),
        "the refusal names the project mismatch: {refused}"
    );

    let after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND card_id = $2")
            .bind(seeded.tenant_id)
            .bind(card_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the card's runs after");
    assert_eq!(after, 0, "the refusal writes no run row");

    running.shutdown().await;
}

// ── #2609 — starting a project dispatches real work or names what is missing ───────────────

const START_CARD_TYPE: &str = "project_start_request_analysis";
const START_PROCESS_KEY: &str = "project_start_request_analysis.READY";

/// Publish a ready `project_start_request_analysis.READY` process for the fixture tenant: two
/// `cards.comment` steps over a published SOP, with no capability binding that could make the
/// start unready.
async fn publish_start_process(running: &support::Running) -> String {
    publish_start_process_with_card_type(running, START_CARD_TYPE).await
}

async fn publish_start_process_with_card_type(
    running: &support::Running,
    card_type: &str,
) -> String {
    let sop =
        support::publish_sop(running, &format!("start-sop-{}", Uuid::now_v7().simple())).await;
    let steps = json!([
        {
            "action": "cards.comment",
            "procedure_id": &sop,
            "input_template": {"id": "{{card.id}}", "body": "start step one"}
        },
        {
            "action": "cards.comment",
            "procedure_id": &sop,
            "input_template": {"id": "{{card.id}}", "body": "start step two"}
        }
    ]);
    let (status, body) = running
        .invoke(
            "processes.create",
            "dev:alice",
            json!({
                "key": START_PROCESS_KEY,
                "title": "Project start request analysis",
                "card_type_code": card_type,
                "steps": steps,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "processes.create start process: {body}");
    let id = id_of(output(&body), "id");
    let (status, body) = running
        .invoke(
            "processes.publish",
            "dev:alice",
            json!({"process_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "processes.publish start process: {body}");
    id
}

/// Bind an unready capability (an allowed action the registry does not carry) to the published
/// start process, making `process_runs.start` refuse `409 capability_not_ready`.
async fn make_start_capability_unready(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    process_id: &str,
) {
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, $2, 'Unready start', 'active') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("unready-start-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert unready capability");
    sqlx::query(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, allowed_actions)
         VALUES ($1, $2, $3, 'tool_agent', 'active', 'local-llm', NULL, $4)",
    )
    .bind(tenant.as_uuid())
    .bind(capability)
    .bind(format!("agent-{}", Uuid::now_v7().simple()))
    .bind(vec!["does.not_exist".to_owned()])
    .execute(&pg.super_pool)
    .await
    .expect("insert unready agent");
    sqlx::query("UPDATE process SET capability_id = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(Uuid::parse_str(process_id).expect("process id"))
        .bind(capability)
        .execute(&pg.super_pool)
        .await
        .expect("bind unready capability");
}

async fn start_card_of(pg: &support::Pg, tenant_id: Uuid, project_id: &str) -> Uuid {
    sqlx::query_scalar(
        "SELECT c.id
           FROM card c
           JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.tenant_id = $1 AND b.project_id = $2 AND t.code = $3
            AND c.archived_at IS NULL
          ORDER BY c.id
          LIMIT 1",
    )
    .bind(tenant_id)
    .bind(Uuid::parse_str(project_id).expect("project id"))
    .bind(START_CARD_TYPE)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project's start card")
}

async fn card_lane(pg: &support::Pg, tenant_id: Uuid, card: Uuid) -> String {
    sqlx::query_scalar(
        "SELECT l.kind FROM card c
           JOIN list l ON l.tenant_id = c.tenant_id AND l.id = c.list_id
          WHERE c.tenant_id = $1 AND c.id = $2",
    )
    .bind(tenant_id)
    .bind(card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the card's lane")
}

async fn project_run_count(pg: &support::Pg, tenant_id: Uuid, project_id: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND project_id = $2")
        .bind(tenant_id)
        .bind(Uuid::parse_str(project_id).expect("project id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the project's runs")
}

async fn zero_step_running_runs(pg: &support::Pg, tenant_id: Uuid, project_id: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*)
           FROM run r
          WHERE r.tenant_id = $1 AND r.project_id = $2 AND r.status = 'running'
            AND NOT EXISTS (
                SELECT 1 FROM run_step s
                 WHERE s.tenant_id = r.tenant_id AND s.run_id = r.id
            )",
    )
    .bind(tenant_id)
    .bind(Uuid::parse_str(project_id).expect("project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count zero-step running runs")
}

async fn project_run_inputs(pg: &support::Pg, tenant_id: Uuid, project_id: &str) -> Value {
    sqlx::query_scalar(
        "SELECT inputs FROM run
          WHERE tenant_id = $1 AND project_id = $2
          ORDER BY id
          LIMIT 1",
    )
    .bind(tenant_id)
    .bind(Uuid::parse_str(project_id).expect("project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project's start run inputs")
}

async fn project_start_run_id(pg: &support::Pg, tenant_id: Uuid, project_id: &str) -> Uuid {
    sqlx::query_scalar(
        "SELECT id FROM run
          WHERE tenant_id = $1 AND project_id = $2
          ORDER BY id
          LIMIT 1",
    )
    .bind(tenant_id)
    .bind(Uuid::parse_str(project_id).expect("project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project's start run id")
}

/// The effective spend ceiling `run_budget_tx` resolves for a run, as a float.
async fn resolved_run_budget_limit(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    run_id: Uuid,
) -> Option<f64> {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the budget read");
    let budget = conveyor_store::inference::run_budget_tx(&mut tx, tenant, run_id, &[])
        .await
        .expect("read the run's spend budget");
    tx.commit().await.expect("commit the budget read");
    budget.limit_usd.map(|limit| {
        limit
            .to_string()
            .parse::<f64>()
            .expect("the decimal budget parses as f64")
    })
}

async fn create_programme(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            "dev:alice",
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    id_of(output(&body), "id")
}

/// Put a programme-bound project in an authorised tranche and activate it.
async fn authorise_and_activate_project(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project_id: &str,
    programme_id: &str,
) {
    let programme_uuid = Uuid::parse_str(programme_id).expect("programme uuid");
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, name, state)
         VALUES ($1, $2, 1, 'Tranche 1', 'authorised') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the authorised tranche");
    let review: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche_review (tenant_id, tranche_id, decision, evidence,
                                               reviewed_by)
         VALUES ($1, $2, 'continue', '{\"acceptance\": \"fixture\"}'::jsonb, $3)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the authorising review");
    sqlx::query(
        "UPDATE programme_tranche SET authorisation_review_id = $2
          WHERE tenant_id = $1 AND id = $3",
    )
    .bind(seeded.tenant_id)
    .bind(review)
    .bind(tranche)
    .execute(&pg.super_pool)
    .await
    .expect("link the review");
    sqlx::query(
        "UPDATE project SET meta = meta || '{\"tranche\": 1}'::jsonb
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(project_id).expect("project uuid"))
    .execute(&pg.super_pool)
    .await
    .expect("name the project's tranche");
    let (status, activated) = running
        .invoke(
            "projects.activate",
            "dev:alice",
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{activated}");
}

/// The approved human PI-plan gate `materialise_pi_tx` requires.
async fn approve_plan(pg: &support::Pg, tenant: conveyor_domain::TenantId, cadence: Uuid) {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope");
    let mut new = conveyor_store::approval::NewApproval::new(
        conveyor_store::spine::PI_PLAN_APPROVAL_GATE,
        "plan",
    );
    new.meta = json!({ "target": cadence.to_string() });
    let approval = conveyor_store::approval::insert_approval_tx(&mut tx, tenant, &new)
        .await
        .expect("insert the plan gate");
    let approver: Uuid =
        sqlx::query_scalar("INSERT INTO app_user (display_name) VALUES ('Approver') RETURNING id")
            .fetch_one(&mut *tx)
            .await
            .expect("insert the approver");
    conveyor_store::approval::record_decision_tx(
        &mut tx,
        tenant,
        approval.id,
        &conveyor_domain::Decision::approve(approver),
        false,
    )
    .await
    .expect("approve the plan");
    tx.commit().await.expect("commit the plan gate");
}

/// @verify=PX8.1 — execute with a ready start process runs real steps; a second call re-attaches.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn project_execute_dispatches_start_process() {
    let (pg, running, seeded) = fixture().await;
    // Create while the tenant has no start process: the project is born with a pending start.
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Execute start {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = id_of(output(&created), "id");
    let start_card = start_card_of(&pg, seeded.tenant_id, &project_id).await;
    let process_id = publish_start_process(&running).await;

    let (status, body) = running
        .invoke(
            "projects.execute",
            "dev:alice",
            json!({"project_id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let run = output(&body);
    let run_id = id_of(run, "id");
    let run_uuid = Uuid::parse_str(&run_id).expect("run id");
    assert_eq!(run["status"], "running", "{run}");
    assert_eq!(run["card_id"], json!(start_card.to_string()), "{run}");
    assert_eq!(run["project_id"], json!(project_id), "{run}");

    let (process_of_run, card_of_run, parent): (Option<Uuid>, Option<Uuid>, Option<Uuid>) =
        sqlx::query_as(
            "SELECT process_id, card_id, parent_run_id
               FROM run WHERE tenant_id = $1 AND id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(run_uuid)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the run row");
    assert_eq!(
        process_of_run,
        Some(Uuid::parse_str(&process_id).expect("process id")),
        "the run is bound to the published start process"
    );
    assert_eq!(
        card_of_run,
        Some(start_card),
        "the run runs on the start card"
    );
    assert_eq!(parent, None, "the start run is a root run");

    let steps: Vec<(i32, String, String)> = sqlx::query_as(
        "SELECT position, action, status
           FROM run_step WHERE tenant_id = $1 AND run_id = $2 ORDER BY position",
    )
    .bind(seeded.tenant_id)
    .bind(run_uuid)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the run steps");
    assert_eq!(
        steps.len(),
        2,
        "both start-process steps materialised: {steps:?}"
    );
    assert_eq!(steps[0].2, "queued");
    let step_jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'process.step' AND payload->>'run_id' = $2",
    )
    .bind(seeded.tenant_id)
    .bind(&run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count process.step jobs");
    assert_eq!(step_jobs, 1, "the first step job is enqueued");
    let drivers: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'run.execute' AND dedupe_key = $2",
    )
    .bind(seeded.tenant_id)
    .bind(format!("run:{run_id}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count run.execute jobs");
    assert_eq!(
        drivers, 0,
        "a process run is driven by process.step, not run.execute"
    );

    // The real step executor runs the first step; the run stays live on its remaining step.
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        run_uuid,
        1,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("step failed: {}", failure.message));
    let (step_status, step_error): (String, Option<String>) = sqlx::query_as(
        "SELECT status, error FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(run_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the executed step");
    assert_eq!(step_status, "succeeded", "{step_error:?}");

    // A second call re-attaches to the same live run instead of creating another.
    let (status, again) = running
        .invoke(
            "projects.execute",
            "dev:alice",
            json!({"project_id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{again}");
    assert_eq!(
        id_of(output(&again), "id"),
        run_id,
        "the second execute re-attaches to the same live run"
    );
    assert_eq!(
        project_run_count(&pg, seeded.tenant_id, &project_id).await,
        1,
        "exactly one start-process run exists"
    );
    running.shutdown().await;
}

/// @verify=PX8.2 — execute with a missing or unready start process refuses 409 and leaves no
/// running zero-step run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn project_execute_refuses_missing_start_process() {
    let (pg, running, seeded) = fixture().await;
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Refuse start {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = id_of(output(&created), "id");

    // Missing: no published start process exists in this tenant.
    let (status, body) = running
        .invoke(
            "projects.execute",
            "dev:alice",
            json!({"project_id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "start_process_missing", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(START_PROCESS_KEY),
        "the refusal names the missing start process: {body}"
    );
    assert_eq!(
        project_run_count(&pg, seeded.tenant_id, &project_id).await,
        0,
        "a missing start process creates no run"
    );
    assert_eq!(
        zero_step_running_runs(&pg, seeded.tenant_id, &project_id).await,
        0,
        "no running zero-step run is left"
    );

    // Unready: the published start process's capability names an unregistered action.
    let process_id = publish_start_process(&running).await;
    make_start_capability_unready(&pg, seeded.tenant, &process_id).await;
    let (status, body) = running
        .invoke(
            "projects.execute",
            "dev:alice",
            json!({"project_id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "capability_not_ready", "{body}");
    assert!(
        !body["detail"].as_str().unwrap_or_default().is_empty(),
        "the refusal names the unready capability: {body}"
    );
    assert_eq!(
        project_run_count(&pg, seeded.tenant_id, &project_id).await,
        0,
        "an unready capability creates no run"
    );
    assert_eq!(
        zero_step_running_runs(&pg, seeded.tenant_id, &project_id).await,
        0,
        "no running zero-step run is left"
    );
    running.shutdown().await;
}

/// @verify=PX8.3 — create records a pending start with its reason; activation starts exactly one
/// run once the start capability is ready.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn project_create_records_pending_start() {
    let (pg, running, seeded) = fixture().await;
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Pending start {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project = output(&created);
    let project_id = id_of(project, "id");
    assert_eq!(
        project["meta"]["start_state"], "pending",
        "creation records an explicit pending start: {project}"
    );
    assert_eq!(
        project["meta"]["start_reason"], "start_process_missing",
        "the pending start names its reason: {project}"
    );
    assert!(
        project["meta"]["start_card_id"].is_string(),
        "the project records which card is its start card: {project}"
    );
    assert_eq!(
        project_run_count(&pg, seeded.tenant_id, &project_id).await,
        0,
        "no run exists while the start is pending"
    );

    // Make the capability ready after a pause, then activate: the handoff starts one run.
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
    let process_id = publish_start_process(&running).await;
    let (status, activated) = running
        .invoke(
            "projects.activate",
            "dev:alice",
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{activated}");
    let activated_project = &output(&activated)["project"];
    assert_eq!(
        activated_project["meta"]["start_state"], "started",
        "activation starts the pending start: {activated}"
    );
    assert!(
        activated_project["meta"]
            .get("start_reason")
            .is_none_or(|value| value.is_null()),
        "the pending reason clears once started: {activated}"
    );
    assert_eq!(
        project_run_count(&pg, seeded.tenant_id, &project_id).await,
        1,
        "activation starts exactly one start-process run"
    );
    let start_card = start_card_of(&pg, seeded.tenant_id, &project_id).await;
    let (run_process, run_card): (Option<Uuid>, Option<Uuid>) = sqlx::query_as(
        "SELECT process_id, card_id FROM run
          WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&project_id).expect("project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the one start run");
    assert_eq!(
        run_process,
        Some(Uuid::parse_str(&process_id).expect("process id"))
    );
    assert_eq!(run_card, Some(start_card));

    // A second handoff (pause then activate again) starts no second run.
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
    let (status, activated) = running
        .invoke(
            "projects.activate",
            "dev:alice",
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{activated}");
    assert_eq!(
        project_run_count(&pg, seeded.tenant_id, &project_id).await,
        1,
        "a pending start begins once"
    );
    running.shutdown().await;
}

/// @verify=PX8.4 — wip.pull hands a cadence-materialised card to the project start seam.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wip_pull_starts_materialised_card() {
    let (pg, running, seeded) = fixture().await;
    let programme_id = create_programme(
        &running,
        &format!("WIP pull programme {}", Uuid::now_v7().simple()),
    )
    .await;
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("WIP pull project {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
                "programme_id": programme_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = id_of(output(&created), "id");
    authorise_and_activate_project(&pg, &running, &seeded, &project_id, &programme_id).await;

    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = id_of(&output(&view)["boards"][0], "id");

    let (status, deliverable) = running
        .invoke(
            "wbs.create",
            "dev:alice",
            json!({
                "project_id": &project_id,
                "kind": "deliverable",
                "title": "Cadence increment",
                "business_value": 3,
                "time_criticality": 1,
                "risk_reduction": 1,
                "job_size": 1,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{deliverable}");

    let cadence: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'pi', 'PI 1', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&programme_id).expect("programme id"))
    .bind(json!({"board_id": board_id, "card_type_code": "feature"}))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the PI cadence");
    approve_plan(&pg, seeded.tenant, cadence).await;

    let (status, planned) = running
        .invoke(
            "cadences.plan",
            "dev:alice",
            json!({"cadence_id": cadence}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{planned}");
    let card_ids = output(&planned)["card_ids"]
        .as_array()
        .expect("the drafted card ids");
    assert_eq!(
        card_ids.len(),
        1,
        "the cadence materialised one card: {planned}"
    );
    let materialised_id = card_ids[0].as_str().expect("card id").to_owned();
    let materialised_uuid = Uuid::parse_str(&materialised_id).expect("card uuid");

    assert_eq!(
        card_lane(&pg, seeded.tenant_id, materialised_uuid).await,
        "intake",
        "the materialised card starts in intake"
    );

    // Materialisation called the seam: with no start process yet, the start is pending.
    let (status, before) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{before}");
    assert_eq!(
        output(&before)["project"]["meta"]["start_state"],
        "pending",
        "cadence materialisation called the start seam and recorded pending: {before}"
    );
    assert_eq!(
        project_run_count(&pg, seeded.tenant_id, &project_id).await,
        0,
        "no run exists while the start process is missing"
    );

    let process_id = publish_start_process(&running).await;

    let outcome = conveyor_actions::board::pull::wip_pull(
        &pg.runtime,
        "conveyor",
        seeded.tenant,
        Uuid::parse_str(&board_id).expect("board id"),
    )
    .await
    .expect("wip.pull");
    assert!(
        outcome.moved >= 1,
        "the materialised card moved to active: {outcome:?}"
    );
    assert_eq!(
        card_lane(&pg, seeded.tenant_id, materialised_uuid).await,
        "active",
        "wip.pull moved the materialised card to active"
    );

    let (status, after) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{after}");
    let meta = &output(&after)["project"]["meta"];
    assert_eq!(
        meta["start_state"], "started",
        "wip.pull handed the card to the start seam: {after}"
    );
    assert!(
        meta.get("start_reason").is_none_or(|value| value.is_null()),
        "no pending reason remains after the handoff: {after}"
    );
    assert_eq!(
        project_run_count(&pg, seeded.tenant_id, &project_id).await,
        2,
        "the start-process run plus the materialised card's delivery run"
    );
    let start_card = start_card_of(&pg, seeded.tenant_id, &project_id).await;
    let (run_process, run_card): (Option<Uuid>, Option<Uuid>) = sqlx::query_as(
        "SELECT process_id, card_id FROM run
          WHERE tenant_id = $1 AND project_id = $2 AND card_id = $3",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&project_id).expect("project id"))
    .bind(start_card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the one start run");
    assert_eq!(
        run_process,
        Some(Uuid::parse_str(&process_id).expect("process id"))
    );
    assert_eq!(run_card, Some(start_card));
    running.shutdown().await;
}

/// @verify=UF2.1 — a non-pending handoff refusal leaves no card stranded in Active.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wip_pull_non_pending_refusal_strands_no_card() {
    let (pg, running, seeded) = fixture().await;
    // Create while the tenant has no start process: the project is born with a pending start.
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("WIP pull refusal {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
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
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = id_of(&output(&view)["boards"][0], "id");
    let (intake_id, _) = lane_by_kind(&running, &board_id, "intake").await;
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": &board_id,
                "list_id": &intake_id,
                "name": "Handoff candidate",
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    let card_uuid = Uuid::parse_str(&id_of(output(&card), "id")).expect("card id");

    // A published start process for the wrong card type makes the handoff refuse with a
    // non-pending 409 (`process.card_type_mismatch`), while `assert_project_can_start` passes.
    publish_start_process_with_card_type(&running, "feature").await;

    let error = conveyor_actions::board::pull::wip_pull(
        &pg.runtime,
        "conveyor",
        seeded.tenant,
        Uuid::parse_str(&board_id).expect("board id"),
    )
    .await
    .expect_err("the non-pending handoff refusal is surfaced");
    assert_eq!(error.status, 409, "{}", error.detail);
    assert_eq!(error.code, "process.card_type_mismatch", "{}", error.detail);

    assert_eq!(
        card_lane(&pg, seeded.tenant_id, card_uuid).await,
        "intake",
        "the refused pull moves no card into active"
    );
    let start_card = start_card_of(&pg, seeded.tenant_id, &project_id).await;
    assert_eq!(
        card_lane(&pg, seeded.tenant_id, start_card).await,
        "intake",
        "the start card stays in intake"
    );
    let active_cards: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM card c
           JOIN list l ON l.tenant_id = c.tenant_id AND l.id = c.list_id
          WHERE c.tenant_id = $1 AND l.board_id = $2 AND l.kind = 'active'",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&board_id).expect("board id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count active cards");
    assert_eq!(
        active_cards, 0,
        "no card remains in active without a live run or a pending start reason"
    );
    assert_eq!(
        project_run_count(&pg, seeded.tenant_id, &project_id).await,
        0,
        "the refused handoff writes no run"
    );
    running.shutdown().await;
}

/// @verify=UF2.2 — a pull that moves zero cards does not invoke the start seam.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wip_pull_zero_moved_skips_start_seam() {
    let (pg, running, seeded) = fixture().await;
    // Both projects are born before the start process exists, so each records a pending start
    // and holds its start card in intake.
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("WIP pull zero {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = id_of(output(&created), "id");
    let (status, refused_created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("WIP pull refused moves {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{refused_created}");
    let refused_project_id = id_of(output(&refused_created), "id");

    // Publish the start process: if either pull invoked the seam, the pending start would begin.
    publish_start_process(&running).await;

    // ── empty selection: the active lane's WIP cap is met ─────────────────────────────────
    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = id_of(&output(&view)["boards"][0], "id");
    let (active_id, _) = lane_by_kind(&running, &board_id, "active").await;
    sqlx::query("UPDATE list SET wip_limit = 1 WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&active_id).expect("active lane id"))
        .execute(&pg.super_pool)
        .await
        .expect("cap the active lane at one");
    let (status, occupying) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": &board_id,
                "list_id": &active_id,
                "name": "Occupying active slot",
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{occupying}");

    let outcome = conveyor_actions::board::pull::wip_pull(
        &pg.runtime,
        "conveyor",
        seeded.tenant,
        Uuid::parse_str(&board_id).expect("board id"),
    )
    .await
    .expect("wip.pull");
    assert_eq!(outcome.moved, 0, "no card moved: {outcome:?}");
    assert_eq!(outcome.busy, 1, "the active lane is full: {outcome:?}");
    assert_eq!(outcome.limit, Some(1), "the active lane cap: {outcome:?}");
    assert_eq!(outcome.skipped, 0, "nothing was selected: {outcome:?}");

    let (status, after) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{after}");
    let meta = &output(&after)["project"]["meta"];
    assert_eq!(
        meta["start_state"], "pending",
        "a zero-move pull does not invoke the start seam: {after}"
    );
    assert_eq!(
        meta["start_reason"], "start_process_missing",
        "the recorded pending reason is untouched: {after}"
    );
    assert_eq!(
        project_run_count(&pg, seeded.tenant_id, &project_id).await,
        0,
        "no start run is written by a zero-move pull"
    );
    let start_card = start_card_of(&pg, seeded.tenant_id, &project_id).await;
    assert_eq!(
        card_lane(&pg, seeded.tenant_id, start_card).await,
        "intake",
        "the start card stays in intake"
    );

    // ── selected but every move refused: empty the delivery matrix so no move is legal ───
    let (status, refused_view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": &refused_project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{refused_view}");
    let refused_board_id = id_of(&output(&refused_view)["boards"][0], "id");
    let (refused_intake_id, _) = lane_by_kind(&running, &refused_board_id, "intake").await;
    let (status, extra) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": &refused_board_id,
                "list_id": &refused_intake_id,
                "name": "Unmovable intake card",
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{extra}");
    sqlx::query(
        "UPDATE catalogue_entry
            SET meta = jsonb_set(meta, '{matrix}', '{}'::jsonb, true)
          WHERE tenant_id = $1 AND kind = 'project_type' AND code = 'delivery'",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("empty the delivery matrix");
    matrix::clear_cache_for(seeded.tenant);

    let refused_outcome = conveyor_actions::board::pull::wip_pull(
        &pg.runtime,
        "conveyor",
        seeded.tenant,
        Uuid::parse_str(&refused_board_id).expect("board id"),
    )
    .await
    .expect("wip.pull");
    assert_eq!(
        refused_outcome.moved, 0,
        "every selected card was refused: {refused_outcome:?}"
    );
    assert_eq!(
        refused_outcome.skipped, 2,
        "the start card and the feature card were both refused: {refused_outcome:?}"
    );

    let (status, refused_after) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": &refused_project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{refused_after}");
    let refused_meta = &output(&refused_after)["project"]["meta"];
    assert_eq!(
        refused_meta["start_state"], "pending",
        "selected-but-all-refused does not invoke the start seam: {refused_after}"
    );
    assert_eq!(
        refused_meta["start_reason"], "start_process_missing",
        "no pending state was rewritten: {refused_after}"
    );
    assert_eq!(
        project_run_count(&pg, seeded.tenant_id, &refused_project_id).await,
        0,
        "no start run is written when every move was refused"
    );
    let refused_start_card = start_card_of(&pg, seeded.tenant_id, &refused_project_id).await;
    assert_eq!(
        card_lane(&pg, seeded.tenant_id, refused_start_card).await,
        "intake",
        "the refused start card stays in intake"
    );
    running.shutdown().await;
}

/// #2609 — two concurrent `projects.execute` calls serialise on the start card and re-attach to
/// the one live run; neither loses to `LiveRunExists` nor overwrites the started state.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_project_execute_reattaches_one_start_run() {
    let (pg, running, seeded) = fixture().await;
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Concurrent execute {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = id_of(output(&created), "id");
    publish_start_process(&running).await;

    let left = running.invoke(
        "projects.execute",
        "dev:alice",
        json!({"project_id": &project_id}),
        None,
        None,
        None,
    );
    let right = running.invoke(
        "projects.execute",
        "dev:alice",
        json!({"project_id": &project_id}),
        None,
        None,
        None,
    );
    let ((left_status, left_body), (right_status, right_body)) = tokio::join!(left, right);
    assert_eq!(left_status, 200, "{left_body}");
    assert_eq!(right_status, 200, "{right_body}");
    let left_run = id_of(output(&left_body), "id");
    let right_run = id_of(output(&right_body), "id");
    assert_eq!(
        left_run, right_run,
        "concurrent execute calls re-attach to the same live run"
    );
    assert_eq!(
        project_run_count(&pg, seeded.tenant_id, &project_id).await,
        1,
        "exactly one start-process run exists"
    );
    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(
        output(&view)["project"]["meta"]["start_state"],
        "started",
        "the race does not overwrite the started state back to pending: {view}"
    );
    running.shutdown().await;
}

/// #2609 — a handoff does not swallow a non-pending refusal: a published start process for the
/// wrong card type fails the creation instead of recording a pending start over it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn project_create_surfaces_a_non_pending_start_refusal() {
    let (pg, running, seeded) = fixture().await;
    publish_start_process_with_card_type(&running, "feature").await;
    let (status, body) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "Mismatched start process"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "process.card_type_mismatch", "{body}");
    let projects: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project
          WHERE tenant_id = $1 AND name = 'Mismatched start process'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count projects");
    assert_eq!(
        projects, 0,
        "a non-pending start refusal rolls the creation back"
    );
    running.shutdown().await;
}

// ── #2925 — project-start runs declare a validated spend ceiling ───────────────────────────

/// @verify=PSB.1 — a project created through the handoff starts its start-process run with the
/// documented finite default `limits.cost_budget_usd`, and `run_budget_tx` resolves it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn project_start_run_declares_default_spend_budget() {
    let (pg, running, seeded) = fixture().await;
    publish_start_process(&running).await;
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Start budget default {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = id_of(output(&created), "id");

    let inputs = project_run_inputs(&pg, seeded.tenant_id, &project_id).await;
    let budget = inputs["limits"]["cost_budget_usd"]
        .as_f64()
        .unwrap_or_else(|| panic!("start run inputs carry no cost budget: {inputs}"));
    assert_eq!(
        budget,
        conveyor_actions::board::projects::DEFAULT_PROJECT_START_COST_BUDGET_USD,
        "the handoff supplies the documented default ceiling: {inputs}"
    );
    assert!(
        budget.is_finite() && budget > 0.0,
        "finite positive: {budget}"
    );

    let run_id = project_start_run_id(&pg, seeded.tenant_id, &project_id).await;
    assert_eq!(
        resolved_run_budget_limit(&pg, seeded.tenant, run_id).await,
        Some(budget),
        "run_budget_tx resolves the declared default"
    );

    // projects.execute re-attaches the one live run and does not rewrite its inputs.
    let (status, executed) = running
        .invoke(
            "projects.execute",
            "dev:alice",
            json!({"project_id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{executed}");
    assert_eq!(id_of(output(&executed), "id"), run_id.to_string());
    assert_eq!(
        project_run_count(&pg, seeded.tenant_id, &project_id).await,
        1,
        "one start run"
    );
    assert_eq!(
        project_run_inputs(&pg, seeded.tenant_id, &project_id).await,
        inputs,
        "reattach keeps the run's inputs"
    );
    running.shutdown().await;
}

/// @verify=PSB.2 — an explicit project meta `limits.cost_budget_usd` override is honored by the
/// start run, and clearing it back to null restores the documented default.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn project_start_run_honors_meta_cost_budget_override() {
    let (pg, running, seeded) = fixture().await;
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Start budget override {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = id_of(output(&created), "id");
    let version = output(&created)["version"]
        .as_i64()
        .expect("created project version");
    let etag = format!("\"{version}\"");
    let (status, updated) = running
        .invoke(
            "projects.update",
            "dev:alice",
            json!({
                "id": &project_id,
                "meta": {"limits": {"cost_budget_usd": 2.5}},
            }),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{updated}");
    assert_eq!(
        output(&updated)["project"]["meta"]["limits"]["cost_budget_usd"].as_f64(),
        Some(2.5),
        "{updated}"
    );

    // A second project is created before the start process exists as well; its limits are set
    // and then cleared to null.
    let (status, second) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Start budget cleared {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{second}");
    let second_id = id_of(output(&second), "id");
    let second_version = output(&second)["version"]
        .as_i64()
        .expect("second project version");
    let second_etag = format!("\"{second_version}\"");
    let (status, set) = running
        .invoke(
            "projects.update",
            "dev:alice",
            json!({
                "id": &second_id,
                "meta": {"limits": {"cost_budget_usd": 3.0}},
            }),
            Some(&second_etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{set}");
    let next_version = output(&set)["project"]["version"]
        .as_i64()
        .expect("updated project version");
    let next_etag = format!("\"{next_version}\"");
    let (status, cleared) = running
        .invoke(
            "projects.update",
            "dev:alice",
            json!({"id": &second_id, "meta": {"limits": null}}),
            Some(&next_etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{cleared}");

    publish_start_process(&running).await;

    let (status, executed) = running
        .invoke(
            "projects.execute",
            "dev:alice",
            json!({"project_id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{executed}");
    let inputs = project_run_inputs(&pg, seeded.tenant_id, &project_id).await;
    assert_eq!(
        inputs["limits"]["cost_budget_usd"].as_f64(),
        Some(2.5),
        "the explicit override is used: {inputs}"
    );
    let run_id = project_start_run_id(&pg, seeded.tenant_id, &project_id).await;
    assert_eq!(
        resolved_run_budget_limit(&pg, seeded.tenant, run_id).await,
        Some(2.5)
    );

    let (status, executed) = running
        .invoke(
            "projects.execute",
            "dev:alice",
            json!({"project_id": &second_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{executed}");
    let inputs = project_run_inputs(&pg, seeded.tenant_id, &second_id).await;
    assert_eq!(
        inputs["limits"]["cost_budget_usd"].as_f64(),
        Some(conveyor_actions::board::projects::DEFAULT_PROJECT_START_COST_BUDGET_USD),
        "clearing limits restores the default: {inputs}"
    );
    running.shutdown().await;
}

/// @verify=PSB.3 — pending start retry and a later execute keep the declared ceiling, start one
/// run, and preserve the existing no-duplicate and reattach behaviour.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pending_start_retry_and_reattach_keep_budget() {
    let (pg, running, seeded) = fixture().await;
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Start budget retry {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = id_of(output(&created), "id");
    assert_eq!(
        output(&created)["meta"]["start_state"],
        "pending",
        "creation without a start process records pending: {created}"
    );
    let version = output(&created)["version"]
        .as_i64()
        .expect("project version");
    let etag = format!("\"{version}\"");
    let (status, updated) = running
        .invoke(
            "projects.update",
            "dev:alice",
            json!({
                "id": &project_id,
                "meta": {"limits": {"cost_budget_usd": 1.5}},
            }),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{updated}");

    publish_start_process(&running).await;
    let started = conveyor_actions::board::projects::retry_pending_project_starts(
        &pg.runtime,
        "conveyor",
        seeded.tenant,
    )
    .await
    .expect("retry pending starts");
    assert_eq!(
        started.len(),
        1,
        "the pending start retried exactly once: {started:?}"
    );
    let run_id = started[0];
    assert_eq!(
        project_start_run_id(&pg, seeded.tenant_id, &project_id).await,
        run_id
    );
    let inputs = project_run_inputs(&pg, seeded.tenant_id, &project_id).await;
    assert_eq!(
        inputs["limits"]["cost_budget_usd"].as_f64(),
        Some(1.5),
        "the retried run carries the project ceiling: {inputs}"
    );
    assert_eq!(
        resolved_run_budget_limit(&pg, seeded.tenant, run_id).await,
        Some(1.5)
    );
    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    assert_eq!(
        output(&view)["project"]["meta"]["start_state"],
        "started",
        "the retry records the started state: {view}"
    );

    // A second retry starts nothing; projects.execute reattaches the same run.
    let again = conveyor_actions::board::projects::retry_pending_project_starts(
        &pg.runtime,
        "conveyor",
        seeded.tenant,
    )
    .await
    .expect("second retry");
    assert!(
        again.is_empty(),
        "a started project is not retried: {again:?}"
    );
    let (status, executed) = running
        .invoke(
            "projects.execute",
            "dev:alice",
            json!({"project_id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{executed}");
    assert_eq!(id_of(output(&executed), "id"), run_id.to_string());
    assert_eq!(
        project_run_count(&pg, seeded.tenant_id, &project_id).await,
        1,
        "no second start run is created"
    );
    running.shutdown().await;
}

/// @verify=PSB.4 — invalid meta.limits.cost_budget_usd values (zero, negative, non-number,
/// null or non-object limits) are refused with a typed 422 error at write and at start, and no
/// run is created with a silently substituted default.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_project_meta_cost_budget_is_refused() {
    let (pg, running, seeded) = fixture().await;
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Start budget invalid {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = id_of(output(&created), "id");
    let version = output(&created)["version"]
        .as_i64()
        .expect("project version");
    let etag = format!("\"{version}\"");

    for invalid in [
        json!({"limits": {"cost_budget_usd": 0}}),
        json!({"limits": {"cost_budget_usd": -2.5}}),
        json!({"limits": {"cost_budget_usd": "2.5"}}),
        json!({"limits": {"cost_budget_usd": null}}),
        json!({"limits": "not-an-object"}),
    ] {
        let (status, refused) = running
            .invoke(
                "projects.update",
                "dev:alice",
                json!({"id": &project_id, "meta": invalid}),
                Some(&etag),
                None,
                None,
            )
            .await;
        assert_eq!(
            status, 422,
            "invalid limits refused at write ({invalid}): {refused}"
        );
        assert_eq!(refused["errors"][0]["field"], "meta", "{refused}");
        assert_eq!(refused["errors"][0]["code"], "invalid_value", "{refused}");
        let detail = refused["errors"][0]["detail"].as_str().unwrap_or_default();
        assert!(
            detail.contains("limits.cost_budget_usd") || detail.contains("meta.limits"),
            "the refusal names the invalid limit: {refused}"
        );
    }

    publish_start_process(&running).await;
    // A stored invalid value (written outside the action) is refused by the start seam too.
    for invalid in [
        json!({"cost_budget_usd": 0}),
        json!({"cost_budget_usd": -1}),
        json!({"cost_budget_usd": "2.5"}),
    ] {
        sqlx::query(
            "UPDATE project
                SET meta = coalesce(meta, '{}'::jsonb)
                           || jsonb_build_object('limits', $3::jsonb)
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&project_id).expect("project id"))
        .bind(invalid.to_string())
        .execute(&pg.super_pool)
        .await
        .expect("store invalid limits meta");
        let (status, refused) = running
            .invoke(
                "projects.execute",
                "dev:alice",
                json!({"project_id": &project_id}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(
            status, 422,
            "invalid stored limits refused at start ({invalid}): {refused}"
        );
        assert_eq!(refused["errors"][0]["field"], "meta", "{refused}");
        assert_eq!(refused["errors"][0]["code"], "invalid_value", "{refused}");
        let detail = refused["errors"][0]["detail"].as_str().unwrap_or_default();
        assert!(
            detail.contains("limits.cost_budget_usd") || detail.contains("meta.limits"),
            "the refusal names the invalid limit: {refused}"
        );
        assert_eq!(
            project_run_count(&pg, seeded.tenant_id, &project_id).await,
            0,
            "a refused start creates no run"
        );
    }
    running.shutdown().await;
}
