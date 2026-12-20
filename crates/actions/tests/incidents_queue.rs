//! #1388 (U9) P1 — the tenant incident queue (`incidents.list`, SPEC_V2 §9.2).
//!
//! Every test drives the real handler through the registry against a real Postgres and asserts
//! on rows: the queue lists the tenant's incidents newest first across two boards, the state
//! and severity filters select inside one complete page, another tenant's rows never appear,
//! and a role whose policy withholds `ops:read` is refused before the handler runs.

#[path = "support/mod.rs"]
mod support;

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde_json::{Value, json};
use uuid::Uuid;

use conveyor_actions::{InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::ListKind;

const TOKEN: &str = "dev:alice";
const TOKEN_BOB: &str = "dev:bob";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// One project with two boards, each with one active lane, and the `incident` card type
/// imported (the light seed carries only the three types a project needs).
async fn fixture(pg: &support::Pg, seeded: &support::Seeded) -> (String, String, String, String) {
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let export = conveyor_store::seed::catalogue_export().expect("the catalogue export");
    let incident: Vec<_> = export
        .card_types
        .into_iter()
        .filter(|card_type| card_type.code == "incident")
        .collect();
    assert_eq!(incident.len(), 1, "the catalogue export carries `incident`");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    conveyor_store::catalogue::import_card_types_tx(&mut tx, seeded.tenant, &incident)
        .await
        .expect("import the incident card type");
    let project = conveyor_store::project::insert_project_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::project::NewProject::new(
            format!("IQ{}", Uuid::now_v7().simple()),
            "Incident queue fixture",
        ),
    )
    .await
    .expect("the project");
    let mut boards = Vec::new();
    let mut lanes = Vec::new();
    for name in ["Board one", "Board two"] {
        let board = conveyor_store::board::insert_board_tx(
            &mut tx,
            seeded.tenant,
            &conveyor_store::board::NewBoard::new(project.id, name.to_owned()),
        )
        .await
        .expect("the board");
        let active = conveyor_store::list::insert_list_tx(
            &mut tx,
            seeded.tenant,
            &conveyor_store::list::NewList::new(
                board.id,
                "Active",
                Decimal::ZERO,
                ListKind::Active,
            ),
        )
        .await
        .expect("the lane");
        boards.push(board.id.to_string());
        lanes.push(active.id.to_string());
    }
    tx.commit().await.expect("commit the fixture");
    (
        boards[0].clone(),
        lanes[0].clone(),
        boards[1].clone(),
        lanes[1].clone(),
    )
}

/// Open one incident through the real action; returns its id.
async fn open_incident(
    running: &support::Running,
    token: &str,
    board: &str,
    lane: &str,
    severity: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "ops.incident",
            token,
            json!({
                "board_id": board,
                "list_id": lane,
                "service": "conveyor",
                "severity": severity,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    output(&body)["id"]
        .as_str()
        .expect("the incident id")
        .to_owned()
}

fn request(tenant_role: Role, policy: conveyor_auth::ScopePolicy) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: "incidents.list".to_owned(),
        input: json!({"limit": 10}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: Uuid::now_v7(),
        actor_kind: "user".to_owned(),
        role: tenant_role,
        policy,
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-incidents".to_owned()),
        trace_id: Some("trace-incidents".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

/// P1.1 — the queue lists incidents from every board newest first, with a working cursor.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_queue_lists_the_tenants_incidents_newest_first() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (board_a, lane_a, board_b, lane_b) = fixture(&pg, &seeded).await;
    let running = support::Running::start(&pg).await;

    let first = open_incident(&running, TOKEN, &board_a, &lane_a, "sev1").await;
    let second = open_incident(&running, TOKEN, &board_b, &lane_b, "sev2").await;
    let third = open_incident(&running, TOKEN, &board_a, &lane_a, "sev1").await;

    // One page of two: the newest two, from both boards, without any board id.
    let (status, body) = running
        .invoke(
            "incidents.list",
            TOKEN,
            json!({"limit": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let page = output(&body);
    let items = page["items"].as_array().expect("items");
    assert_eq!(items.len(), 2, "{body}");
    let ids: Vec<&str> = items
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        vec![third.as_str(), second.as_str()],
        "newest first: {body}"
    );
    assert_eq!(items[0]["severity"], "sev1");
    assert_eq!(
        items[1]["severity"], "sev2",
        "the second board's incident is here"
    );
    assert_eq!(items[0]["state"], "open");
    assert!(
        items[0]["detected_at"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
    );

    let cursor = page["next_cursor"].as_str().expect("a next cursor");
    let (status, body) = running
        .invoke(
            "incidents.list",
            TOKEN,
            json!({"limit": 2, "cursor": cursor}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert_eq!(
        items.len(),
        1,
        "the cursor continues where the page ended: {body}"
    );
    assert_eq!(items[0]["id"], first.as_str());
    assert!(
        output(&body).get("next_cursor").is_none() || output(&body)["next_cursor"].is_null(),
        "the last page carries no cursor: {body}"
    );
}

/// P1.2 — the state and severity filters select, and another tenant never appears.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_filters_select_and_never_leak_another_tenants_rows() {
    let pg = support::Pg::fresh().await;
    let first = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let second = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let (board_a, lane_a, board_b, lane_b) = fixture(&pg, &first).await;
    let (bob_board, bob_lane, _, _) = fixture(&pg, &second).await;
    let running = support::Running::start(&pg).await;

    let sev_one = open_incident(&running, TOKEN, &board_a, &lane_a, "sev1").await;
    let sev_two = open_incident(&running, TOKEN, &board_b, &lane_b, "sev2").await;
    // A triaged incident: write the triage timestamp the way the triage action does.
    {
        let mut tx = conveyor_store::begin_scoped(&pg.owner, first.tenant)
            .await
            .expect("scoped tx");
        let meta = json!({"service": "conveyor", "severity": "sev1",
                          "detected_at": "2026-12-03T10:00:00Z",
                          "triaged_at": "2026-12-03T10:05:00Z"});
        sqlx::query("UPDATE card SET meta = $2 WHERE id = $1")
            .bind(Uuid::parse_str(&sev_one).unwrap())
            .bind(&meta)
            .execute(&mut *tx)
            .await
            .expect("set the triage meta");
        tx.commit().await.expect("commit the triage meta");
    }
    open_incident(&running, TOKEN_BOB, &bob_board, &bob_lane, "sev1").await;

    let (status, body) = running
        .invoke(
            "incidents.list",
            TOKEN,
            json!({"state": "triaged", "limit": 10}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "only the triaged incident: {body}");
    assert_eq!(items[0]["id"], sev_one.as_str());
    assert_eq!(items[0]["state"], "triaged");

    let (status, body) = running
        .invoke(
            "incidents.list",
            TOKEN,
            json!({"severity": "sev2", "limit": 10}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "only the sev2 incident: {body}");
    assert_eq!(items[0]["id"], sev_two.as_str());

    // Every unfiltered row is the caller's tenant: alice sees her two, bob's incident never
    // appears.
    let (status, body) = running
        .invoke(
            "incidents.list",
            TOKEN,
            json!({"limit": 10}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert_eq!(
        items.len(),
        2,
        "alice sees exactly her tenant's two: {body}"
    );
    let seen: Vec<&str> = items
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect();
    assert!(seen.contains(&sev_one.as_str()) && seen.contains(&sev_two.as_str()));

    // Bob sees exactly his own one.
    let (status, body) = running
        .invoke(
            "incidents.list",
            TOKEN_BOB,
            json!({"limit": 10}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert_eq!(
        items.len(),
        1,
        "bob sees only his tenant's incident: {body}"
    );
    assert_eq!(items[0]["service"], "conveyor");
}

/// P1.3 — a role whose policy withholds `ops:read` is refused before the handler.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_role_without_ops_read_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let mut overrides = BTreeMap::new();
    overrides.insert("ops:read".to_owned(), false);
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
