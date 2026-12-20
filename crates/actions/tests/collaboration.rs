//! T20 U4 (#1169): the structured collaboration actions through the real invoke surface.
//!
//! `cargo test -p conveyor-actions --test collaboration -- --nocapture`.
//!
//! U4.1 a request to a vacant seat is `409 position_vacant` and writes nothing; U4.3 a
//! consultation writes the addressee's `C` row and a consultation on a non-RACI subject is
//! refused (the request rolls back with it); U4.4 an answer records its verdict without a
//! decision row and a different verdict is `409 collaboration_already_answered`. The store
//! suite (`crates/store/tests/collaboration_graph.rs`) proves the data; this file proves the
//! wire refusals and the composition.

#[path = "support/mod.rs"]
mod support;

use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    programme: Uuid,
    project: Uuid,
    card: Uuid,
    /// The seeded tenant admin (`dev:alice`).
    user: Uuid,
    /// `dev:reviewer`, a second member.
    reviewer: Uuid,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = seeded.tenant_id;
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'Collaboration programme', $2) RETURNING id",
    )
    .bind(tenant)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed programme");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'COLL', 'Collaboration project', $2) RETURNING id",
    )
    .bind(tenant)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Collaboration board', 0) RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed board");
    let list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 1024, 'active') RETURNING id",
    )
    .bind(tenant)
    .bind(board)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed list");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'feature', 'Feature') RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed card type");
    let card: Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position, created_by)
         VALUES ($1, $2, $3, $4, 'Collaboration card', 1024, $5) RETURNING id",
    )
    .bind(tenant)
    .bind(board)
    .bind(list)
    .bind(card_type)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed card");
    let reviewer: Uuid =
        sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = 'dev:reviewer'")
            .fetch_one(&pg.super_pool)
            .await
            .expect("dev:reviewer");
    let user = seeded.user_id;
    Fixture {
        pg,
        seeded,
        programme,
        project,
        card,
        user,
        reviewer,
    }
}

/// The real action surface, as the fixture admin. Returns the status and the envelope body.
async fn call_raw(
    fx: &Fixture,
    action: &str,
    input: Value,
) -> Result<(u16, Value), conveyor_actions::ActionError> {
    conveyor_actions::invoke(
        &fx.pg.runtime,
        conveyor_actions::registry(),
        fx.seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: fx.seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-{action}")),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .map(|outcome| (outcome.status, outcome.body))
}

/// A 200 call's output document.
async fn call(
    fx: &Fixture,
    action: &str,
    input: Value,
) -> Result<Value, conveyor_actions::ActionError> {
    let (status, body) = call_raw(fx, action, input).await?;
    assert_eq!(status, 200, "{action}: {body}");
    Ok(body["output"].clone())
}

async fn seat(fx: &Fixture, input: Value) -> Uuid {
    let out = call(fx, "positions.create", input)
        .await
        .expect("positions.create");
    serde_json::from_value(out["id"].clone()).expect("seat id")
}

/// A requester seat (held by alice) and its addressee child (held by the reviewer).
async fn held_seats(fx: &Fixture) -> (Uuid, Uuid) {
    let requester = seat(
        fx,
        json!({
            "chain": "change", "scope_kind": "programme", "scope_id": fx.programme,
            "title": "Requester seat", "holder_user_id": fx.user
        }),
    )
    .await;
    let addressee = seat(
        fx,
        json!({
            "chain": "change", "scope_kind": "project", "scope_id": fx.project,
            "title": "Addressee seat", "parent_position_id": requester,
            "holder_user_id": fx.reviewer
        }),
    )
    .await;
    (requester, addressee)
}

#[tokio::test]
async fn a_request_round_trips_and_one_verdict_is_recorded() {
    let fx = fixture().await;
    let (requester, addressee) = held_seats(&fx).await;

    let created = call(
        &fx,
        "collaboration.request",
        json!({
            "kind": "review",
            "from_position_id": requester,
            "to_position_id": addressee,
            "subject_kind": "card",
            "subject_id": fx.card,
        }),
    )
    .await
    .expect("a review request");
    assert_eq!(created["kind"], "review");
    assert_eq!(created["verdict"], Value::Null, "{created}");

    let answered = call(
        &fx,
        "collaboration.answer",
        json!({"id": created["id"], "verdict": "accept"}),
    )
    .await
    .expect("answer the request");
    assert_eq!(answered["verdict"], "accept");

    // The same verdict is a replay; a different one is refused by its code.
    let replay = call(
        &fx,
        "collaboration.answer",
        json!({"id": created["id"], "verdict": "accept"}),
    )
    .await
    .expect("a same-verdict answer is a replay");
    assert_eq!(replay["version"], answered["version"]);
    let refused = call_raw(
        &fx,
        "collaboration.answer",
        json!({"id": created["id"], "verdict": "reject"}),
    )
    .await
    .expect_err("a second, different verdict is refused");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "collaboration_already_answered");

    // The verdict is a request field, never a decision row.
    let decisions: i64 = sqlx::query_scalar("SELECT count(*) FROM approval_decision")
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("count decisions");
    assert_eq!(decisions, 0, "an answer writes no decision");

    let listed = call(
        &fx,
        "collaboration.list",
        json!({"to_position_id": addressee, "subject_kind": "card"}),
    )
    .await
    .expect("collaboration.list");
    let items = listed["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{listed}");
    assert_eq!(items[0]["id"], created["id"]);

    // A handoff is still a card ("a handoff names the card that carries its work").
    let no_card = call_raw(
        &fx,
        "collaboration.request",
        json!({
            "kind": "handoff",
            "from_position_id": requester,
            "to_position_id": addressee,
            "subject_kind": "card",
            "subject_id": fx.card,
        }),
    )
    .await
    .expect_err("a handoff without a card is refused");
    assert_eq!(no_card.status, 422, "{}", no_card.detail);
    let with_card = call(
        &fx,
        "collaboration.request",
        json!({
            "kind": "handoff",
            "from_position_id": requester,
            "to_position_id": addressee,
            "subject_kind": "card",
            "subject_id": fx.card,
            "card_id": fx.card,
        }),
    )
    .await
    .expect("a handoff that names its card");
    assert_eq!(with_card["card_id"], json!(fx.card));
}

#[tokio::test]
async fn a_request_to_a_vacant_seat_is_refused_and_writes_nothing() {
    let fx = fixture().await;
    let requester = seat(
        &fx,
        json!({
            "chain": "change", "scope_kind": "programme", "scope_id": fx.programme,
            "title": "Requester seat", "holder_user_id": fx.user
        }),
    )
    .await;
    // A bound seat with no holder is addressable; a seat with neither is vacant.
    let vacant = seat(
        &fx,
        json!({
            "chain": "change", "scope_kind": "project", "scope_id": fx.project,
            "title": "Vacant seat", "parent_position_id": requester
        }),
    )
    .await;

    let refused = call_raw(
        &fx,
        "collaboration.request",
        json!({
            "kind": "consultation",
            "from_position_id": requester,
            "to_position_id": vacant,
            "subject_kind": "programme",
            "subject_id": fx.programme,
        }),
    )
    .await
    .expect_err("a consultation to a vacant seat is refused");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "position_vacant");

    let listed = call(&fx, "collaboration.list", json!({}))
        .await
        .expect("collaboration.list");
    assert_eq!(
        listed["items"].as_array().map(Vec::len),
        Some(0),
        "the refusal wrote no request: {listed}"
    );
}

#[tokio::test]
async fn a_consultation_writes_the_c_row_and_a_non_raci_subject_is_refused() {
    let fx = fixture().await;
    let (requester, addressee) = held_seats(&fx).await;

    // U4.3: the consultation is a request plus the addressee's C letter on the subject.
    let created = call(
        &fx,
        "collaboration.request",
        json!({
            "kind": "consultation",
            "from_position_id": requester,
            "to_position_id": addressee,
            "subject_kind": "project",
            "subject_id": fx.project,
        }),
    )
    .await
    .expect("a consultation on the project");
    assert_eq!(created["kind"], "consultation");

    let letters = call(
        &fx,
        "raci.list",
        json!({"subject_kind": "project", "subject_id": fx.project}),
    )
    .await
    .expect("raci.list");
    let rows = letters.as_array().expect("rows");
    assert_eq!(rows.len(), 1, "{letters}");
    assert_eq!(rows[0]["letter"], "C");
    assert_eq!(rows[0]["position_id"], json!(addressee));

    // A consultation on a subject that cannot carry RACI letters names the reason and rolls
    // the request back with the refused letter.
    let refused = call_raw(
        &fx,
        "collaboration.request",
        json!({
            "kind": "consultation",
            "from_position_id": requester,
            "to_position_id": addressee,
            "subject_kind": "card",
            "subject_id": fx.card,
        }),
    )
    .await
    .expect_err("a card subject cannot carry a C letter");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.errors[0].field, "subject_kind", "{refused:?}");
    assert!(
        refused.errors[0]
            .detail
            .contains("capability, department, programme, project, work_package"),
        "the refusal names the reason: {refused:?}"
    );

    let listed = call(
        &fx,
        "collaboration.list",
        json!({"subject_kind": "card", "subject_id": fx.card}),
    )
    .await
    .expect("collaboration.list");
    assert_eq!(
        listed["items"].as_array().map(Vec::len),
        Some(0),
        "the refused consultation left no request: {listed}"
    );
}

/// @verify=T20P.1 — the collaboration list pages by a bare request id: a limit returns that many
/// rows and a `next_cursor`, the cursor continues with no duplicate or gap, and the last page
/// carries no cursor.
#[tokio::test]
async fn collaboration_list_pages_with_a_cursor() {
    let fx = fixture().await;
    let (requester, addressee) = held_seats(&fx).await;

    let mut created = Vec::new();
    for _ in 0..3 {
        let request = call(
            &fx,
            "collaboration.request",
            json!({
                "kind": "review",
                "from_position_id": requester,
                "to_position_id": addressee,
                "subject_kind": "card",
                "subject_id": fx.card,
            }),
        )
        .await
        .expect("a review request");
        created.push(request["id"].as_str().expect("id").to_owned());
    }

    let filter = json!({"limit": 2, "subject_kind": "card", "subject_id": fx.card});
    let first = call(&fx, "collaboration.list", filter)
        .await
        .expect("the first page");
    let first_items = first["items"].as_array().expect("items");
    assert_eq!(first_items.len(), 2, "{first}");
    let cursor = first["next_cursor"]
        .as_str()
        .expect("a next cursor")
        .to_owned();

    let second = call(
        &fx,
        "collaboration.list",
        json!({"limit": 2, "cursor": cursor, "subject_kind": "card", "subject_id": fx.card}),
    )
    .await
    .expect("the second page");
    let rest = second["items"].as_array().expect("items");
    assert_eq!(rest.len(), 1, "{second}");
    assert!(second["next_cursor"].is_null(), "{second}");

    let mut seen: Vec<String> = first_items
        .iter()
        .chain(rest.iter())
        .map(|row| row["id"].as_str().expect("id").to_owned())
        .collect();
    let total = seen.len();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), total, "the two pages share no row");
    let mut expected = created.clone();
    expected.sort();
    assert_eq!(seen, expected, "every request is on exactly one page");

    // A cursor the service never issued is a field error, not an empty page.
    let refused = call_raw(&fx, "collaboration.list", json!({"cursor": "not-a-uuid"}))
        .await
        .expect_err("a malformed cursor is refused");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert!(
        refused
            .errors
            .iter()
            .any(|row| row.code == "invalid_cursor"),
        "a malformed cursor names the field: {:?}",
        refused.errors
    );
}
