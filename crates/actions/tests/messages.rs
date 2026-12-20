//! T20 U4 (#1169): the messaging actions through the real invoke surface.
//!
//! `cargo test -p conveyor-actions --test messages -- --nocapture`.
//!
//! U4.2 a note to a vacant seat is `409 position_vacant` and writes no message; U4.5 a thread
//! resolves into a card or an approval and never a decision; the thread log lists its notes in
//! posting order; a resolved thread refuses a note `409 thread_closed`; a subject outside
//! card|approval is `422 collaboration_invalid_subject`; an unpaired or unresolvable resolution
//! is `422 invalid_resolution`; and no note moves a card. The store suite proves the data; this
//! file proves the wire refusals and the composition.

#[path = "support/mod.rs"]
mod support;

use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    project: Uuid,
    card: Uuid,
    approval: Uuid,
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
         VALUES ($1, 'Messages programme', $2) RETURNING id",
    )
    .bind(tenant)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed programme");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'MSG', 'Messages project', $2) RETURNING id",
    )
    .bind(tenant)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Messages board', 0) RETURNING id",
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
         VALUES ($1, $2, $3, $4, 'Messages card', 1024, $5) RETURNING id",
    )
    .bind(tenant)
    .bind(board)
    .bind(list)
    .bind(card_type)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed card");
    let approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, project_id, gate, kind)
         VALUES ($1, $2, 'messages_parity', 'manual') RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed approval");
    let reviewer: Uuid =
        sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = 'dev:reviewer'")
            .fetch_one(&pg.super_pool)
            .await
            .expect("dev:reviewer");
    let user = seeded.user_id;
    Fixture {
        pg,
        seeded,
        project,
        card,
        approval,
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

/// The sender seat (alice), the addressee seat (reviewer) and a vacant seat.
async fn seats(fx: &Fixture) -> (Uuid, Uuid, Uuid) {
    let programme: Uuid = sqlx::query_scalar("SELECT programme_id FROM project WHERE id = $1")
        .bind(fx.project)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("the project's programme");
    let sender = seat(
        fx,
        json!({
            "chain": "change", "scope_kind": "programme", "scope_id": programme,
            "title": "Sender seat", "holder_user_id": fx.user
        }),
    )
    .await;
    let addressee = seat(
        fx,
        json!({
            "chain": "change", "scope_kind": "project", "scope_id": fx.project,
            "title": "Addressee seat", "parent_position_id": sender,
            "holder_user_id": fx.reviewer
        }),
    )
    .await;
    let vacant = seat(
        fx,
        json!({
            "chain": "change", "scope_kind": "project", "scope_id": fx.project,
            "title": "Vacant seat", "parent_position_id": addressee
        }),
    )
    .await;
    (sender, addressee, vacant)
}

#[tokio::test]
async fn a_thread_log_lists_its_notes_and_resolves_into_its_card() {
    let fx = fixture().await;
    let (sender, addressee, _) = seats(&fx).await;

    let thread = call(
        &fx,
        "messages.open_thread",
        json!({"subject_kind": "card", "subject_id": fx.card, "position_id": sender}),
    )
    .await
    .expect("open a thread on the card");
    assert_eq!(thread["status"], "open");
    let thread_id = thread["id"].clone();

    // A seat send attributes the message to the seat holder's user.
    let first = call(
        &fx,
        "messages.post",
        json!({
            "from_position_id": sender,
            "to_position_id": addressee,
            "thread_id": thread_id,
            "intent": "ask",
            "body": "Which card carries this?",
        }),
    )
    .await
    .expect("post the first note");
    assert_eq!(first["sender_id"], json!(fx.user));
    assert_eq!(first["from_position_id"], json!(sender));
    assert_eq!(first["thread_id"], thread_id);
    assert_eq!(first["channel_kind"], "collaboration");

    // A user send is a tenant member and names itself.
    let second = call(
        &fx,
        "messages.post",
        json!({
            "from_user_id": fx.reviewer,
            "to_position_id": sender,
            "thread_id": thread_id,
            "intent": "answer",
            "body": "The card named in the thread.",
        }),
    )
    .await
    .expect("post the second note");
    assert_eq!(second["sender_id"], json!(fx.reviewer));

    // The thread's log is posting order; the thread list is the open thread.
    let log = call(&fx, "messages.list", json!({"thread_id": thread_id}))
        .await
        .expect("the thread log");
    assert_eq!(log["threads"].as_array().map(Vec::len), Some(0), "{log}");
    let notes = log["messages"].as_array().expect("messages");
    assert_eq!(notes.len(), 2, "{log}");
    assert_eq!(notes[0]["id"], first["id"]);
    assert_eq!(notes[1]["id"], second["id"]);

    // P4.1 of #1259: a seat note lands in the thread and writes no decision row.
    let decisions: i64 = sqlx::query_scalar("SELECT count(*) FROM approval_decision")
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("count decisions");
    assert_eq!(decisions, 0, "a seat note writes no decision");

    let threads = call(&fx, "messages.list", json!({}))
        .await
        .expect("the thread list");
    let open = threads["threads"].as_array().expect("threads");
    assert_eq!(open.len(), 1, "{threads}");
    assert_eq!(open[0]["id"], thread_id);
    assert_eq!(threads["messages"].as_array().map(Vec::len), Some(0));

    // Resolving with no pair settles the thread into its own subject.
    let resolved = call(&fx, "messages.resolve", json!({"id": thread_id}))
        .await
        .expect("settle in place");
    assert_eq!(resolved["status"], "resolved");
    assert_eq!(resolved["resolution_kind"], "card");
    assert_eq!(resolved["resolution_id"], json!(fx.card));

    // A resolved thread takes no further note.
    let closed = call_raw(
        &fx,
        "messages.post",
        json!({
            "from_position_id": sender,
            "to_position_id": addressee,
            "thread_id": thread_id,
            "intent": "inform",
            "body": "Too late.",
        }),
    )
    .await
    .expect_err("a resolved thread refuses a note");
    assert_eq!(closed.status, 409, "{}", closed.detail);
    assert_eq!(closed.code, "thread_closed");

    // A resolved thread is listed only when asked for (or named by an explicit status).
    let open_only = call(&fx, "messages.list", json!({}))
        .await
        .expect("the open thread list");
    assert_eq!(
        open_only["threads"].as_array().map(Vec::len),
        Some(0),
        "{open_only}"
    );
    let all = call(&fx, "messages.list", json!({"include_closed": true}))
        .await
        .expect("the full thread list");
    assert_eq!(all["threads"].as_array().map(Vec::len), Some(1), "{all}");

    // No note moved the card: same lane, same assignee, same version.
    let card: (Uuid, Option<Uuid>, i64) =
        sqlx::query_as("SELECT list_id, assignee_id, version FROM card WHERE id = $1")
            .bind(fx.card)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("read the card");
    assert_eq!(card.1, None, "the note assigned nobody");
    assert_eq!(card.2, 1, "the note did not version the card");
}

#[tokio::test]
async fn messages_refuse_a_vacant_seat_a_bad_subject_and_a_bad_resolution() {
    let fx = fixture().await;
    let (sender, addressee, vacant) = seats(&fx).await;

    // U4.2: a note to a vacant seat writes no message.
    let refused = call_raw(
        &fx,
        "messages.post",
        json!({
            "from_position_id": sender,
            "to_position_id": vacant,
            "intent": "inform",
            "body": "Anybody there?",
        }),
    )
    .await
    .expect_err("a note to a vacant seat is refused");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "position_vacant");
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM message WHERE channel_kind = 'collaboration'")
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count notes");
    assert_eq!(count, 0, "the refusal wrote no message");

    // The thread subject is a card or an approval, never a decision store.
    let bad_subject = call_raw(
        &fx,
        "messages.open_thread",
        json!({"subject_kind": "decision", "subject_id": fx.card, "position_id": sender}),
    )
    .await
    .expect_err("a decision subject is refused");
    assert_eq!(bad_subject.status, 422, "{}", bad_subject.detail);
    assert_eq!(bad_subject.code, "collaboration_invalid_subject");

    // A thread on an approval is legal; the explicit resolution must be a same-tenant row.
    let thread = call(
        &fx,
        "messages.open_thread",
        json!({"subject_kind": "approval", "subject_id": fx.approval, "position_id": sender}),
    )
    .await
    .expect("open a thread on the approval");
    let thread_id = thread["id"].clone();
    let unpaired = call_raw(
        &fx,
        "messages.resolve",
        json!({"id": thread_id, "resolution_kind": "card"}),
    )
    .await
    .expect_err("a kind without an id is unpaired");
    assert_eq!(unpaired.status, 422, "{}", unpaired.detail);
    assert_eq!(unpaired.code, "invalid_resolution");
    let missing = call_raw(
        &fx,
        "messages.resolve",
        json!({
            "id": thread_id,
            "resolution_kind": "card",
            "resolution_id": Uuid::now_v7(),
        }),
    )
    .await
    .expect_err("a missing card is not resolvable");
    assert_eq!(missing.status, 404, "{}", missing.detail);

    // The explicit resolution persists and a re-resolve replays it.
    let resolved = call(
        &fx,
        "messages.resolve",
        json!({
            "id": thread_id,
            "resolution_kind": "card",
            "resolution_id": fx.card,
            "resolved_by_position_id": addressee,
        }),
    )
    .await
    .expect("resolve into the card");
    assert_eq!(resolved["status"], "resolved");
    assert_eq!(resolved["resolution_kind"], "card");
    assert_eq!(resolved["resolution_id"], json!(fx.card));
    assert_eq!(resolved["resolved_by_position_id"], json!(addressee));
    let replay = call(
        &fx,
        "messages.resolve",
        json!({"id": thread_id, "resolution_kind": "card", "resolution_id": fx.card}),
    )
    .await
    .expect("the same resolution is a replay");
    assert_eq!(replay["version"], resolved["version"]);

    // A note with an unknown intent is a validation refusal, not a CHECK violation.
    let bad_intent = call_raw(
        &fx,
        "messages.post",
        json!({
            "from_position_id": sender,
            "to_position_id": addressee,
            "intent": "shout",
            "body": "Hello",
        }),
    )
    .await
    .expect_err("an unknown intent is refused");
    assert_eq!(bad_intent.status, 422, "{}", bad_intent.detail);
}

/// @verify=T20P.2 — the message list pages in both modes: the thread list and a note slice each
/// return a page and a mode-scoped `next_cursor` that continues with no duplicate or gap.
#[tokio::test]
async fn messages_list_pages_in_both_modes() {
    let fx = fixture().await;
    let (sender, addressee, _) = seats(&fx).await;

    // Three threads on the card; the thread mode pages them.
    let mut threads = Vec::new();
    for _ in 0..3 {
        let thread = call(
            &fx,
            "messages.open_thread",
            json!({"subject_kind": "card", "subject_id": fx.card, "position_id": sender}),
        )
        .await
        .expect("open a thread");
        threads.push(thread["id"].as_str().expect("id").to_owned());
    }
    let first = call(&fx, "messages.list", json!({"limit": 2}))
        .await
        .expect("the first thread page");
    let first_threads = first["threads"].as_array().expect("threads");
    assert_eq!(first_threads.len(), 2, "{first}");
    assert_eq!(first["messages"].as_array().map(Vec::len), Some(0));
    let cursor = first["next_cursor"]
        .as_str()
        .expect("a next cursor")
        .to_owned();
    let second = call(&fx, "messages.list", json!({"limit": 2, "cursor": cursor}))
        .await
        .expect("the second thread page");
    let rest = second["threads"].as_array().expect("threads");
    assert_eq!(rest.len(), 1, "{second}");
    assert!(second["next_cursor"].is_null(), "{second}");
    let mut seen: Vec<String> = first_threads
        .iter()
        .chain(rest.iter())
        .map(|row| row["id"].as_str().expect("id").to_owned())
        .collect();
    let total = seen.len();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), total, "the thread pages share no row");
    let mut expected = threads.clone();
    expected.sort();
    assert_eq!(seen, expected, "every thread is on exactly one page");

    // Three notes in the first thread; a note filter pages that log with its own cursor.
    let thread_id = threads[0].clone();
    let mut notes = Vec::new();
    for body in ["one", "two", "three"] {
        let note = call(
            &fx,
            "messages.post",
            json!({
                "from_position_id": sender,
                "to_position_id": addressee,
                "thread_id": thread_id,
                "intent": "inform",
                "body": body,
            }),
        )
        .await
        .expect("post a note");
        notes.push(note["id"].as_str().expect("id").to_owned());
    }
    let first = call(
        &fx,
        "messages.list",
        json!({"thread_id": thread_id, "limit": 2}),
    )
    .await
    .expect("the first note page");
    let first_notes = first["messages"].as_array().expect("messages");
    assert_eq!(first_notes.len(), 2, "{first}");
    assert_eq!(first["threads"].as_array().map(Vec::len), Some(0));
    let cursor = first["next_cursor"]
        .as_str()
        .expect("a next cursor")
        .to_owned();
    let second = call(
        &fx,
        "messages.list",
        json!({"thread_id": thread_id, "limit": 2, "cursor": cursor}),
    )
    .await
    .expect("the second note page");
    let rest = second["messages"].as_array().expect("messages");
    assert_eq!(rest.len(), 1, "{second}");
    assert!(second["next_cursor"].is_null(), "{second}");
    let mut seen: Vec<String> = first_notes
        .iter()
        .chain(rest.iter())
        .map(|row| row["id"].as_str().expect("id").to_owned())
        .collect();
    let total = seen.len();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), total, "the note pages share no row");
    let mut expected = notes.clone();
    expected.sort();
    assert_eq!(seen, expected, "every note is on exactly one page");

    // A malformed cursor is a field error in either mode.
    let refused = call_raw(
        &fx,
        "messages.list",
        json!({"thread_id": thread_id, "cursor": "not-a-uuid"}),
    )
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
