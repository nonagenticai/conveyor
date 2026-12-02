//! #1308 (U10) P1 — the coach queue read (`coach.list`, SPEC_V2 §6.2).
//!
//! Every test drives the real handler through the registry against a real Postgres and asserts
//! on rows: the queue lists the tenant's interruptions by state with each one's remedy, never
//! another tenant's, and a role whose policy withholds `coach:read` is refused before the
//! handler runs.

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
    let card_type: Uuid =
        sqlx::query_scalar("SELECT id FROM card_type WHERE tenant_id = $1 ORDER BY code LIMIT 1")
            .bind(seeded.tenant_id)
            .fetch_one(&mut *tx)
            .await
            .expect("a seeded card type");
    let card = |name: &str| {
        let query = sqlx::query_scalar(
            "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
             VALUES ($1, $2, $3, $4, $5, 1) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(board.id)
        .bind(lane.id)
        .bind(card_type)
        .bind(name.to_owned());
        query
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
