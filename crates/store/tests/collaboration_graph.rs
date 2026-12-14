//! T20 U4 (#1169): the collaboration tables, the store's refusals and the three queues.
//!
//! `cargo test -p conveyor-store --test collaboration_graph -- --nocapture`.
//!
//! U4.1 a request to a vacant seat is `position_vacant` before any write; U4.2 a note to a
//! vacant seat is `position_vacant`; U4.3 a request round-trips and records one verdict; U4.5 a
//! thread resolves into a card or an approval (defaulting to its own subject), never a decision,
//! and a resolved/closed thread refuses a note; U4.4 the queues are three reads of one predicate
//! (`position_queue`, `working_set`, `team_queue`); the two new tables are FORCE RLS, the
//! message→thread link crosses no tenant, and the views are non-insertable. The rules run as
//! `conveyor_runtime` in a scoped transaction; the seed rows are written as the superuser (the
//! positive control), following `position_graph.rs`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::collaboration::{
    CollaborationStoreError, NewCollaborationRequest, NewMessageThread, NewNote,
    collaboration_request_answer_tx, collaboration_request_create_tx, collaboration_request_get_tx,
    collaboration_requests_list_tx, message_get_tx, message_post_tx, message_thread_get_tx,
    message_thread_open_tx, message_thread_resolve_tx, message_threads_list_tx, messages_list_tx,
    position_queue_tx, team_queue_tx, working_set_tx,
};
use conveyor_store::positions::{
    NewPosition, PositionPatch, PositionRow, position_create_tx, position_update_tx,
};
use rust_decimal::Decimal;
use serde_json::json;
use uuid::Uuid;

struct Fixture {
    db: support::TestDb,
    tenant: TenantId,
    user: Uuid,
    other_user: Uuid,
    programme: Uuid,
    project: Uuid,
    board: Uuid,
    list: Uuid,
    card_type: Uuid,
    card: Uuid,
    approval: Uuid,
}

async fn fixture(slug: &str) -> Fixture {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, slug).await;
    // A user holds a seat, and a note has a user sender, through a membership. The second user
    // holds the descendant seat in the queue test, so it needs a membership too.
    for user in [seeded.user, seeded.other_user] {
        sqlx::query(
            "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
             ON CONFLICT (tenant_id, user_id) DO NOTHING",
        )
        .bind(seeded.tenant)
        .bind(user)
        .execute(&db.super_pool)
        .await
        .expect("seed membership");
    }
    Fixture {
        db,
        tenant: TenantId::from_uuid(seeded.tenant).expect("non-nil tenant"),
        user: seeded.user,
        other_user: seeded.other_user,
        programme: seeded.programme,
        project: seeded.project,
        board: seeded.board,
        list: seeded.list,
        card_type: seeded.card_type,
        card: seeded.card,
        approval: seeded.approval,
    }
}

fn seat(title: &str) -> NewPosition {
    NewPosition {
        chain: "change".to_owned(),
        scope_kind: "programme".to_owned(),
        department_id: None,
        portfolio_id: None,
        value_stream_id: None,
        tranche_id: None,
        team_id: None,
        programme_id: None,
        project_id: None,
        work_package_id: None,
        capability_id: None,
        job_id: None,
        parent_position_id: None,
        holder_user_id: None,
        binding_id: None,
        title: title.to_owned(),
        meta: json!({}),
    }
}

/// A vacant seat at a programme scope. `parent` is the command edge; the position unique key
/// includes it, so two seats at one programme scope must sit on different edges.
async fn vacant_seat(
    conn: &mut sqlx::PgConnection,
    fx: &Fixture,
    title: &str,
    parent: Option<Uuid>,
) -> PositionRow {
    let mut input = seat(title);
    input.programme_id = Some(fx.programme);
    input.parent_position_id = parent;
    position_create_tx(&mut *conn, fx.tenant, &input)
        .await
        .expect("create a programme seat")
}

/// A seat held by the fixture user.
async fn held_seat(
    conn: &mut sqlx::PgConnection,
    fx: &Fixture,
    title: &str,
    parent: Option<Uuid>,
) -> PositionRow {
    held_seat_by(conn, fx, title, parent, fx.user).await
}

/// A seat held by `holder`.
async fn held_seat_by(
    conn: &mut sqlx::PgConnection,
    fx: &Fixture,
    title: &str,
    parent: Option<Uuid>,
    holder: Uuid,
) -> PositionRow {
    let created = vacant_seat(&mut *conn, fx, title, parent).await;
    position_update_tx(
        &mut *conn,
        fx.tenant,
        created.id,
        created.version,
        &PositionPatch {
            holder_user_id: Some(holder),
            ..Default::default()
        },
    )
    .await
    .expect("hold the seat")
}

/// A project-scope seat under `parent`, optionally held.
async fn project_seat(
    conn: &mut sqlx::PgConnection,
    fx: &Fixture,
    title: &str,
    parent: Uuid,
    holder: Option<Uuid>,
) -> PositionRow {
    let mut input = seat(title);
    input.scope_kind = "project".to_owned();
    input.programme_id = None;
    input.project_id = Some(fx.project);
    input.parent_position_id = Some(parent);
    let created = position_create_tx(&mut *conn, fx.tenant, &input)
        .await
        .expect("create a project seat");
    match holder {
        Some(holder) => position_update_tx(
            &mut *conn,
            fx.tenant,
            created.id,
            created.version,
            &PositionPatch {
                holder_user_id: Some(holder),
                ..Default::default()
            },
        )
        .await
        .expect("hold the project seat"),
        None => created,
    }
}

/// A card on the fixture board, in `list`, optionally assigned.
#[allow(clippy::too_many_arguments)]
async fn card_at(
    pool: &sqlx::PgPool,
    tenant: Uuid,
    board: Uuid,
    list: Uuid,
    card_type: Uuid,
    name: &str,
    position: i32,
    assignee: Option<Uuid>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO card
            (tenant_id, board_id, list_id, card_type_id, name, position, assignee_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(tenant)
    .bind(board)
    .bind(list)
    .bind(card_type)
    .bind(name)
    .bind(Decimal::from(position))
    .bind(assignee)
    .fetch_one(pool)
    .await
    .expect("seed card")
}

#[tokio::test]
async fn a_request_round_trips_and_records_one_verdict() {
    let fx = fixture("coll-u431").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant)
        .await
        .expect("scope the collaboration fixture");

    let requester = held_seat(&mut tx, &fx, "Requester seat", None).await;
    let addressee = held_seat(&mut tx, &fx, "Addressee seat", Some(requester.id)).await;

    let request = collaboration_request_create_tx(
        &mut tx,
        fx.tenant,
        &NewCollaborationRequest {
            kind: "review".to_owned(),
            from_position_id: requester.id,
            to_position_id: addressee.id,
            subject_kind: "card".to_owned(),
            subject_id: fx.card,
            card_id: None,
        },
    )
    .await
    .expect("create a review request");
    assert_eq!(request.kind, "review");
    assert_eq!(request.from_position_id, requester.id);
    assert_eq!(request.to_position_id, addressee.id);
    assert_eq!(request.subject_id, fx.card);
    assert_eq!(request.verdict, None, "a new request is unanswered");

    let read = collaboration_request_get_tx(&mut tx, fx.tenant, request.id)
        .await
        .expect("read the request back");
    assert_eq!(read.id, request.id);
    assert_eq!(read.from_position_id, requester.id);

    let listed = collaboration_requests_list_tx(
        &mut tx,
        fx.tenant,
        Some(addressee.id),
        None,
        Some("card"),
        Some(fx.card),
        50,
        None,
    )
    .await
    .expect("list the addressee's requests");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, request.id);

    let answered = collaboration_request_answer_tx(&mut tx, fx.tenant, request.id, "accept")
        .await
        .expect("answer the request");
    assert_eq!(answered.verdict.as_deref(), Some("accept"));

    // The same verdict is a replay; a different one is refused, never overwritten.
    let replay = collaboration_request_answer_tx(&mut tx, fx.tenant, request.id, "accept")
        .await
        .expect("a same-verdict answer is a replay");
    assert_eq!(replay.version, answered.version);
    let conflict = collaboration_request_answer_tx(&mut tx, fx.tenant, request.id, "reject").await;
    assert!(
        matches!(conflict, Err(CollaborationStoreError::AlreadyAnswered)),
        "a second, different verdict must be refused, got {conflict:?}"
    );

    tx.commit().await.expect("commit");
}

#[tokio::test]
async fn a_request_to_a_vacant_seat_is_refused() {
    let fx = fixture("coll-u411").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant)
        .await
        .expect("scope the collaboration fixture");
    let requester = held_seat(&mut tx, &fx, "Requester seat", None).await;
    let vacant = vacant_seat(&mut tx, &fx, "Vacant seat", Some(requester.id)).await;

    // U4.1: a consultation to a vacant seat is 409 position_vacant.
    let refused = collaboration_request_create_tx(
        &mut tx,
        fx.tenant,
        &NewCollaborationRequest {
            kind: "consultation".to_owned(),
            from_position_id: requester.id,
            to_position_id: vacant.id,
            subject_kind: "programme".to_owned(),
            subject_id: fx.programme,
            card_id: None,
        },
    )
    .await;
    assert!(
        matches!(refused, Err(CollaborationStoreError::Vacant)),
        "a request to a vacant seat must be position_vacant, got {refused:?}"
    );

    // The refusal wrote nothing.
    let counted: i64 = sqlx::query_scalar("SELECT count(*) FROM collaboration_request")
        .fetch_one(&mut *tx)
        .await
        .expect("count requests");
    assert_eq!(counted, 0, "the refused request left no row");
    tx.commit().await.expect("commit");

    // "a handoff is still a card" is the schema's CHECK: with a held addressee and no card, the
    // direct write fails in Postgres, not in the store, and the poisoned probe is dropped.
    let mut probe = begin_scoped(&fx.db.runtime, fx.tenant)
        .await
        .expect("scope the constraint probe");
    let held_addressee = held_seat(&mut probe, &fx, "Held addressee seat", Some(vacant.id)).await;
    let handoff = collaboration_request_create_tx(
        &mut probe,
        fx.tenant,
        &NewCollaborationRequest {
            kind: "handoff".to_owned(),
            from_position_id: requester.id,
            to_position_id: held_addressee.id,
            subject_kind: "card".to_owned(),
            subject_id: fx.card,
            card_id: None,
        },
    )
    .await;
    assert!(
        matches!(handoff, Err(CollaborationStoreError::Database(_))),
        "a handoff without its card must be refused by the CHECK, got {handoff:?}"
    );
}

#[tokio::test]
async fn a_note_to_a_vacant_seat_is_refused_at_the_store() {
    let fx = fixture("coll-u412").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant)
        .await
        .expect("scope the collaboration fixture");
    let sender = held_seat(&mut tx, &fx, "Sender seat", None).await;
    let vacant = vacant_seat(&mut tx, &fx, "Vacant seat", Some(sender.id)).await;
    let addressee = held_seat(&mut tx, &fx, "Addressee seat", Some(vacant.id)).await;

    // U4.2: a note to a vacant seat is 409 position_vacant.
    let refused = message_post_tx(
        &mut tx,
        fx.tenant,
        &NewNote {
            from_position_id: Some(sender.id),
            from_user_id: None,
            to_position_id: vacant.id,
            thread_id: None,
            intent: "ask".to_owned(),
            body: "Please review the register".to_owned(),
            meta: json!({}),
        },
    )
    .await;
    assert!(
        matches!(refused, Err(CollaborationStoreError::Vacant)),
        "a note to a vacant seat must be position_vacant, got {refused:?}"
    );

    // A held addressee accepts the note; the seat columns, intent and body round-trip.
    let note = message_post_tx(
        &mut tx,
        fx.tenant,
        &NewNote {
            from_position_id: Some(sender.id),
            from_user_id: None,
            to_position_id: addressee.id,
            thread_id: None,
            intent: "ask".to_owned(),
            body: "Please review the register".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("post the note");
    assert_eq!(note.from_position_id, Some(sender.id));
    assert_eq!(note.to_position_id, Some(addressee.id));
    assert_eq!(note.thread_id, None);
    // A note sent from a seat is attributed to the seat holder's user.
    assert_eq!(note.sender_id, Some(fx.user));
    assert_eq!(note.intent.as_deref(), Some("ask"));
    assert_eq!(note.body, "Please review the register");
    assert_eq!(note.channel_kind, "collaboration");

    let read = message_get_tx(&mut tx, fx.tenant, note.id)
        .await
        .expect("read the note back");
    assert_eq!(read.id, note.id);
    let inbox = messages_list_tx(&mut tx, fx.tenant, Some(addressee.id), None, None, 50, None)
        .await
        .expect("list the addressee's notes");
    assert_eq!(inbox.len(), 1);
    assert_eq!(inbox[0].id, note.id);

    // A note with no sender seat and no sender user is the store's refusal.
    let senderless = message_post_tx(
        &mut tx,
        fx.tenant,
        &NewNote {
            from_position_id: None,
            from_user_id: None,
            to_position_id: addressee.id,
            thread_id: None,
            intent: "inform".to_owned(),
            body: "anonymous".to_owned(),
            meta: json!({}),
        },
    )
    .await;
    assert!(
        matches!(senderless, Err(CollaborationStoreError::InvalidSender)),
        "a senderless note is collaboration_invalid_sender, got {senderless:?}"
    );

    tx.commit().await.expect("commit");
}

#[tokio::test]
async fn a_thread_resolves_into_a_card_and_never_a_decision() {
    let fx = fixture("coll-u435").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant)
        .await
        .expect("scope the collaboration fixture");
    let owner = vacant_seat(&mut tx, &fx, "Thread owner seat", None).await;

    let thread = message_thread_open_tx(
        &mut tx,
        fx.tenant,
        &NewMessageThread {
            subject_kind: "card".to_owned(),
            subject_id: fx.card,
            position_id: owner.id,
        },
    )
    .await
    .expect("open a thread on the card");
    assert_eq!(thread.status, "open");
    assert_eq!(thread.subject_kind, "card");
    assert_eq!(thread.subject_id, fx.card);

    let read = message_thread_get_tx(&mut tx, fx.tenant, thread.id)
        .await
        .expect("read the thread back");
    assert_eq!(read.id, thread.id);
    let listed = message_threads_list_tx(
        &mut tx,
        fx.tenant,
        Some(owner.id),
        Some("open"),
        Some("card"),
        Some(fx.card),
        None,
        None,
        50,
        None,
    )
    .await
    .expect("list the seat's open threads");
    assert_eq!(listed.len(), 1);

    // A held addressee for the notes (the thread's owner seat is vacant on purpose).
    let addressee = held_seat(&mut tx, &fx, "Thread addressee seat", Some(owner.id)).await;

    // U4.5: with no explicit resolution the thread settles into its own card subject, and the
    // resolving seat and instant are recorded.
    let resolved =
        message_thread_resolve_tx(&mut tx, fx.tenant, thread.id, None, None, Some(owner.id))
            .await
            .expect("resolve the thread into its subject");
    assert_eq!(resolved.status, "resolved");
    assert_eq!(resolved.resolution_kind.as_deref(), Some("card"));
    assert_eq!(resolved.resolution_id, Some(fx.card));
    assert_eq!(resolved.resolved_by_position_id, Some(owner.id));
    assert!(resolved.resolved_at.is_some(), "a resolution is dated");
    let replay = message_thread_resolve_tx(
        &mut tx,
        fx.tenant,
        thread.id,
        Some("card"),
        Some(fx.card),
        None,
    )
    .await
    .expect("a same-resolution replay returns the resolved row");
    assert_eq!(replay.status, "resolved");
    assert_eq!(replay.version, resolved.version);

    // A different resolution on a resolved thread is refused, never overwritten.
    let conflict = message_thread_resolve_tx(
        &mut tx,
        fx.tenant,
        thread.id,
        Some("approval"),
        Some(fx.approval),
        None,
    )
    .await;
    assert!(
        matches!(conflict, Err(CollaborationStoreError::InvalidResolution(_))),
        "a resolved thread keeps its resolution, got {conflict:?}"
    );

    // A note posts into an open thread only: a resolved thread is thread_closed.
    let closed_post = message_post_tx(
        &mut tx,
        fx.tenant,
        &NewNote {
            from_position_id: Some(addressee.id),
            from_user_id: None,
            to_position_id: addressee.id,
            thread_id: Some(thread.id),
            intent: "answer".to_owned(),
            body: "Resolved already".to_owned(),
            meta: json!({}),
        },
    )
    .await;
    assert!(
        matches!(closed_post, Err(CollaborationStoreError::ThreadClosed)),
        "a resolved thread refuses a note, got {closed_post:?}"
    );

    // An explicit card/approval resolution persists, and an unpaired kind/id is refused.
    let second = message_thread_open_tx(
        &mut tx,
        fx.tenant,
        &NewMessageThread {
            subject_kind: "card".to_owned(),
            subject_id: fx.card,
            position_id: addressee.id,
        },
    )
    .await
    .expect("open a second thread");
    let explicit = message_thread_resolve_tx(
        &mut tx,
        fx.tenant,
        second.id,
        Some("approval"),
        Some(fx.approval),
        Some(addressee.id),
    )
    .await
    .expect("resolve into the linked approval");
    assert_eq!(explicit.resolution_kind.as_deref(), Some("approval"));
    assert_eq!(explicit.resolution_id, Some(fx.approval));
    assert_eq!(explicit.resolved_by_position_id, Some(addressee.id));
    let listed = message_threads_list_tx(
        &mut tx,
        fx.tenant,
        None,
        Some("resolved"),
        None,
        None,
        Some("approval"),
        Some(fx.approval),
        50,
        None,
    )
    .await
    .expect("filter the threads by their resolution");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, second.id);
    let unpaired =
        message_thread_resolve_tx(&mut tx, fx.tenant, second.id, Some("card"), None, None).await;
    assert!(
        matches!(unpaired, Err(CollaborationStoreError::InvalidResolution(_))),
        "a resolution kind without its id is refused, got {unpaired:?}"
    );

    // A closed thread keeps no resolution and refuses a note too.
    let third = message_thread_open_tx(
        &mut tx,
        fx.tenant,
        &NewMessageThread {
            subject_kind: "card".to_owned(),
            subject_id: fx.card,
            position_id: addressee.id,
        },
    )
    .await
    .expect("open a third thread");
    sqlx::query("UPDATE message_thread SET status = 'closed' WHERE tenant_id = $1 AND id = $2")
        .bind(fx.tenant.as_uuid())
        .bind(third.id)
        .execute(&mut *tx)
        .await
        .expect("close the thread");
    let closed = message_thread_get_tx(&mut tx, fx.tenant, third.id)
        .await
        .expect("read the closed thread");
    assert_eq!(closed.status, "closed");
    assert_eq!(closed.resolution_id, None);
    let closed_note = message_post_tx(
        &mut tx,
        fx.tenant,
        &NewNote {
            from_position_id: Some(addressee.id),
            from_user_id: None,
            to_position_id: addressee.id,
            thread_id: Some(third.id),
            intent: "inform".to_owned(),
            body: "Into the void".to_owned(),
            meta: json!({}),
        },
    )
    .await;
    assert!(
        matches!(closed_note, Err(CollaborationStoreError::ThreadClosed)),
        "a closed thread refuses a note, got {closed_note:?}"
    );

    // The store refuses a decision subject before the database would.
    let decision = message_thread_open_tx(
        &mut tx,
        fx.tenant,
        &NewMessageThread {
            subject_kind: "decision".to_owned(),
            subject_id: Uuid::nil(),
            position_id: owner.id,
        },
    )
    .await;
    assert!(
        matches!(decision, Err(CollaborationStoreError::InvalidSubject(_))),
        "a decision is not a thread subject, got {decision:?}"
    );
    tx.commit().await.expect("commit");

    // The constraint is the backstop: even a direct insert cannot name a decision.
    let mut probe = begin_scoped(&fx.db.runtime, fx.tenant)
        .await
        .expect("scope the constraint probe");
    let raw = sqlx::query(
        "INSERT INTO message_thread (tenant_id, subject_kind, subject_id, position_id)
         VALUES ($1, 'decision', $2, $3)",
    )
    .bind(fx.tenant.as_uuid())
    .bind(fx.card)
    .bind(owner.id)
    .execute(&mut *probe)
    .await;
    assert!(
        raw.is_err(),
        "the message_thread subject CHECK must refuse a decision subject"
    );
}

#[tokio::test]
async fn a_thread_log_lists_its_notes_in_posting_order() {
    let fx = fixture("coll-thread-log").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant)
        .await
        .expect("scope the collaboration fixture");
    let sender = held_seat(&mut tx, &fx, "Log sender seat", None).await;
    let addressee = held_seat(&mut tx, &fx, "Log addressee seat", Some(sender.id)).await;
    let thread = message_thread_open_tx(
        &mut tx,
        fx.tenant,
        &NewMessageThread {
            subject_kind: "card".to_owned(),
            subject_id: fx.card,
            position_id: addressee.id,
        },
    )
    .await
    .expect("open a thread");
    let note = |body: &'static str, thread_id: Option<Uuid>| NewNote {
        from_position_id: Some(sender.id),
        from_user_id: None,
        to_position_id: addressee.id,
        thread_id,
        intent: "inform".to_owned(),
        body: body.to_owned(),
        meta: json!({}),
    };
    let first = message_post_tx(&mut tx, fx.tenant, &note("first", Some(thread.id)))
        .await
        .expect("post the first note");
    let second = message_post_tx(&mut tx, fx.tenant, &note("second", Some(thread.id)))
        .await
        .expect("post the second note");
    let elsewhere = message_post_tx(&mut tx, fx.tenant, &note("elsewhere", None))
        .await
        .expect("post an unthreaded note");
    tx.commit().await.expect("commit");

    // The transaction's `now()` is one instant for every insert; pin distinct instants so the
    // posting order is a fact of the read, not of whatever uuidv7 drew within the millisecond.
    for (id, at) in [
        (first.id, "2026-01-01T00:00:00Z"),
        (second.id, "2026-01-02T00:00:00Z"),
    ] {
        sqlx::query("UPDATE message SET created_at = $2::timestamptz WHERE id = $1")
            .bind(id)
            .bind(at)
            .execute(&fx.db.super_pool)
            .await
            .expect("pin the note instant");
    }

    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant)
        .await
        .expect("scope the log read");
    let log = messages_list_tx(&mut tx, fx.tenant, None, None, Some(thread.id), 50, None)
        .await
        .expect("list the thread's notes");
    let ids: Vec<Uuid> = log.iter().map(|note| note.id).collect();
    assert_eq!(ids, vec![first.id, second.id], "the thread log is in order");
    assert!(
        log.iter().all(|note| note.thread_id == Some(thread.id)),
        "every log row carries the thread"
    );
    assert!(
        !ids.contains(&elsewhere.id),
        "an unthreaded note is not in the thread log"
    );
    tx.commit().await.expect("commit");
}

#[tokio::test]
async fn the_queues_are_three_reads_of_one_predicate() {
    let fx = fixture("coll-queues").await;
    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant)
        .await
        .expect("scope the seat fixture");
    // root -> branch (programme) -> vacant project seat; root -> project seat held by other_user.
    let root = held_seat(&mut tx, &fx, "Team root seat", None).await;
    let branch = vacant_seat(&mut tx, &fx, "Team branch seat", Some(root.id)).await;
    let child = project_seat(&mut tx, &fx, "Project seat", root.id, Some(fx.other_user)).await;
    let vacant_child = project_seat(&mut tx, &fx, "Vacant project seat", branch.id, None).await;
    tx.commit().await.expect("commit");

    let done_list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Done', 2048, 'done') RETURNING id",
    )
    .bind(fx.tenant.as_uuid())
    .bind(fx.board)
    .fetch_one(&fx.db.super_pool)
    .await
    .expect("seed the done lane");

    let tenant = fx.tenant.as_uuid();
    let pool = &fx.db.super_pool;
    let seat_card = card_at(
        pool,
        tenant,
        fx.board,
        fx.list,
        fx.card_type,
        "Seat card",
        10,
        Some(fx.user),
    )
    .await;
    let leased_card = card_at(
        pool,
        tenant,
        fx.board,
        fx.list,
        fx.card_type,
        "Leased card",
        20,
        Some(fx.user),
    )
    .await;
    sqlx::query(
        "UPDATE card SET lease_token = uuidv7(), lease_expires_at = now() + interval '1 hour'
          WHERE id = $1",
    )
    .bind(leased_card)
    .execute(pool)
    .await
    .expect("lease the card");
    let descendant_card = card_at(
        pool,
        tenant,
        fx.board,
        fx.list,
        fx.card_type,
        "Descendant card",
        30,
        Some(fx.other_user),
    )
    .await;
    let archived_card = card_at(
        pool,
        tenant,
        fx.board,
        fx.list,
        fx.card_type,
        "Archived card",
        40,
        Some(fx.user),
    )
    .await;
    sqlx::query("UPDATE card SET archived_at = now() WHERE id = $1")
        .bind(archived_card)
        .execute(pool)
        .await
        .expect("archive the card");
    let done_card = card_at(
        pool,
        tenant,
        fx.board,
        done_list,
        fx.card_type,
        "Done card",
        50,
        Some(fx.user),
    )
    .await;
    let project_card = card_at(
        pool,
        tenant,
        fx.board,
        fx.list,
        fx.card_type,
        "Project card",
        60,
        None,
    )
    .await;

    // The R/A overlay: the held project seat is responsible, the vacant seat is accountable.
    for (letter, position_id) in [("R", child.id), ("A", vacant_child.id)] {
        sqlx::query(
            "INSERT INTO raci_assignment
                (tenant_id, subject_kind, subject_id, letter, position_id)
             VALUES ($1, 'project', $2, $3, $4)",
        )
        .bind(tenant)
        .bind(fx.project)
        .bind(letter)
        .bind(position_id)
        .execute(pool)
        .await
        .expect("seed the RACI letter");
    }

    let mut tx = begin_scoped(&fx.db.runtime, fx.tenant)
        .await
        .expect("scope the queue reads");
    let position = position_queue_tx(&mut tx, fx.tenant, root.id)
        .await
        .expect("read the position queue");
    let ids: Vec<Uuid> = position.iter().map(|row| row.card_id).collect();
    assert_eq!(
        ids,
        vec![seat_card, leased_card],
        "the position queue is the seat's live cards in board order"
    );
    assert!(
        position.iter().all(|row| row.position_id == root.id
            && row.root_position_id == root.id
            && row.depth == 0
            && !row.vacant),
        "a position-queue row names its seat: {position:?}"
    );
    assert_eq!(position[0].card_name, "Seat card");
    assert_eq!(position[0].list_kind, "active");
    assert_eq!(position[0].project_id, fx.project);
    assert!(!position[0].leased, "the first card carries no lease");
    assert_eq!(position[0].run_id, None, "the first card has no live run");
    assert!(position[1].leased, "the second card's lease is live");
    assert!(position[1].lease_expires_at.is_some());

    // The working set is the position queue narrowed to leased-or-live-run cards.
    let working = working_set_tx(&mut tx, fx.tenant, root.id)
        .await
        .expect("read the working set");
    let working_ids: Vec<Uuid> = working.iter().map(|row| row.card_id).collect();
    assert_eq!(
        working_ids,
        vec![leased_card],
        "the unleased, runless card is not in the working set"
    );

    // The team queue: the predicate over descendants, depth first, then the R/A overlay. The
    // child holds R on the project, so every card on the project's board is also a team card
    // for that seat; a card therefore appears once per seat that reaches it.
    let team = team_queue_tx(&mut tx, fx.tenant, root.id, false)
        .await
        .expect("read the team queue");
    let team_ids: Vec<Uuid> = team.iter().map(|row| row.card_id).collect();
    for expected in [
        seat_card,
        leased_card,
        descendant_card,
        project_card,
        fx.card,
    ] {
        assert!(
            team_ids.contains(&expected),
            "the team queue reaches every descendant card: {team_ids:?}"
        );
    }
    assert!(
        !team_ids.contains(&archived_card) && !team_ids.contains(&done_card),
        "archived cards and done lanes are excluded by default"
    );
    let descendant_row = team
        .iter()
        .find(|row| row.card_id == descendant_card)
        .expect("the descendant's card is in the team queue");
    assert_eq!(descendant_row.position_id, child.id);
    assert_eq!(descendant_row.depth, 1);
    assert_eq!(
        descendant_row.raci_letter, None,
        "the descendant's own card is by assignment"
    );
    let overlay_row = team
        .iter()
        .find(|row| row.card_id == project_card)
        .expect("the RACI card is in the team queue");
    assert_eq!(overlay_row.raci_letter.as_deref(), Some("R"));
    assert_eq!(overlay_row.position_id, child.id);
    assert!(
        team.iter().all(|row| !row.vacant),
        "vacant seats are excluded by default"
    );
    assert!(
        team.windows(2).all(|pair| pair[0].depth <= pair[1].depth),
        "the team queue leads with depth"
    );

    // A vacant seat's R/A letters surface only when asked for: the accountable seat reaches
    // every project card (none of which it holds by assignment).
    let inclusive = team_queue_tx(&mut tx, fx.tenant, root.id, true)
        .await
        .expect("read the team queue with vacant seats");
    let vacant_rows: Vec<_> = inclusive.iter().filter(|row| row.vacant).collect();
    assert_eq!(
        vacant_rows.len(),
        5,
        "the vacant accountable seat surfaces the project's cards: {inclusive:?}"
    );
    assert!(
        vacant_rows
            .iter()
            .all(|row| row.position_id == vacant_child.id
                && row.raci_letter.as_deref() == Some("A")
                && row.depth == 2)
    );

    // The child's own team queue is the R overlay for every project card it does not hold by
    // assignment, plus its own card, all at depth 0.
    let child_team = team_queue_tx(&mut tx, fx.tenant, child.id, false)
        .await
        .expect("read the child's team queue");
    let child_ids: Vec<Uuid> = child_team.iter().map(|row| row.card_id).collect();
    assert_eq!(
        child_ids,
        vec![
            seat_card,
            leased_card,
            descendant_card,
            project_card,
            fx.card
        ],
        "the child's team queue is the project in board order"
    );
    assert!(child_team.iter().all(|row| row.depth == 0));
    tx.commit().await.expect("commit");
}

#[tokio::test]
async fn the_two_new_tables_are_force_rls_and_read_only_their_tenant() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "coll-rls-a").await;
    let b = support::seed_tenant(&db.super_pool, "coll-rls-b").await;
    let tenant_a = TenantId::from_uuid(a.tenant).expect("non-nil tenant");
    let tenant_b = TenantId::from_uuid(b.tenant).expect("non-nil tenant");

    let forced: Vec<(String, bool)> = sqlx::query_as(
        "SELECT relname, relforcerowsecurity FROM pg_class
          WHERE relname IN ('collaboration_request', 'message_thread')
          ORDER BY relname",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("read pg_class");
    assert_eq!(forced.len(), 2, "the two tables exist: {forced:?}");
    assert!(
        forced.iter().all(|(_, forced)| *forced),
        "every collaboration table is FORCE RLS: {forced:?}"
    );

    // One request, one resolved thread and one threaded note per tenant, written as the
    // superuser (the positive control). The to_seat holds `user`, and the tenant's card is
    // assigned to that holder, so the queue views have a row each.
    let mut request_ids = Vec::new();
    let mut thread_ids = Vec::new();
    let mut open_thread_ids = Vec::new();
    let mut message_ids = Vec::new();
    let mut seat_ids = Vec::new();
    for (tenant, programme, card, user) in [
        (a.tenant, a.programme, a.card, a.user),
        (b.tenant, b.programme, b.card, b.user),
    ] {
        let from_seat: Uuid = sqlx::query_scalar(
            "INSERT INTO position (tenant_id, chain, scope_kind, programme_id, title)
             VALUES ($1, 'change', 'programme', $2, 'From seat') RETURNING id",
        )
        .bind(tenant)
        .bind(programme)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed from seat");
        let to_seat: Uuid = sqlx::query_scalar(
            "INSERT INTO position
                (tenant_id, chain, scope_kind, programme_id, parent_position_id, holder_user_id,
                 title)
             VALUES ($1, 'change', 'programme', $2, $3, $4, 'To seat') RETURNING id",
        )
        .bind(tenant)
        .bind(programme)
        .bind(from_seat)
        .bind(user)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed to seat");
        let seats = [from_seat, to_seat];
        sqlx::query("UPDATE card SET assignee_id = $3 WHERE tenant_id = $1 AND id = $2")
            .bind(tenant)
            .bind(card)
            .bind(user)
            .execute(&db.super_pool)
            .await
            .expect("assign the card to the seat holder");
        let request: Uuid = sqlx::query_scalar(
            "INSERT INTO collaboration_request
                (tenant_id, kind, from_position_id, to_position_id, subject_kind, subject_id)
             VALUES ($1, 'review', $2, $3, 'card', $4) RETURNING id",
        )
        .bind(tenant)
        .bind(seats[0])
        .bind(seats[1])
        .bind(card)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed request");
        let thread: Uuid = sqlx::query_scalar(
            "INSERT INTO message_thread
                (tenant_id, subject_kind, subject_id, position_id, status, resolution_kind,
                 resolution_id, resolved_at)
             VALUES ($1, 'card', $2, $3, 'resolved', 'card', $2, now()) RETURNING id",
        )
        .bind(tenant)
        .bind(card)
        .bind(seats[1])
        .fetch_one(&db.super_pool)
        .await
        .expect("seed thread");
        let open_thread: Uuid = sqlx::query_scalar(
            "INSERT INTO message_thread (tenant_id, subject_kind, subject_id, position_id)
             VALUES ($1, 'card', $2, $3) RETURNING id",
        )
        .bind(tenant)
        .bind(card)
        .bind(seats[1])
        .fetch_one(&db.super_pool)
        .await
        .expect("seed open thread");
        let message: Uuid = sqlx::query_scalar(
            "INSERT INTO message (tenant_id, channel_kind, body, thread_id)
             VALUES ($1, 'collaboration', 'hello', $2) RETURNING id",
        )
        .bind(tenant)
        .bind(thread)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed message");
        request_ids.push(request);
        thread_ids.push(thread);
        open_thread_ids.push(open_thread);
        message_ids.push(message);
        seat_ids.push(seats[1]);
    }

    // Tenant A reads only its own rows.
    let mut tx = begin_scoped(&db.runtime, tenant_a)
        .await
        .expect("scope tenant A");
    let requests: i64 = sqlx::query_scalar("SELECT count(*) FROM collaboration_request")
        .fetch_one(&mut *tx)
        .await
        .expect("count requests");
    assert_eq!(requests, 1, "A sees only its own request");
    let threads: i64 = sqlx::query_scalar("SELECT count(*) FROM message_thread")
        .fetch_one(&mut *tx)
        .await
        .expect("count threads");
    assert_eq!(threads, 2, "A sees only its own threads");
    assert!(
        matches!(
            collaboration_request_get_tx(&mut tx, tenant_a, request_ids[1]).await,
            Err(CollaborationStoreError::NotFound("collaboration request"))
        ),
        "B's request is not visible in A"
    );
    assert!(
        matches!(
            message_thread_get_tx(&mut tx, tenant_a, thread_ids[1]).await,
            Err(CollaborationStoreError::NotFound("message thread"))
        ),
        "B's thread is not visible in A"
    );
    // The resolution half travels with the row, and B's resolution is invisible in A.
    let own_thread = message_thread_get_tx(&mut tx, tenant_a, thread_ids[0])
        .await
        .expect("read A's thread");
    assert_eq!(own_thread.resolution_kind.as_deref(), Some("card"));
    assert_eq!(own_thread.resolution_id, Some(a.card));
    assert!(own_thread.resolved_at.is_some());

    // The threaded note is visible in its tenant only, and its thread_id is the thread.
    let messages: i64 = sqlx::query_scalar("SELECT count(*) FROM message")
        .fetch_one(&mut *tx)
        .await
        .expect("count messages");
    assert_eq!(messages, 1, "A sees only its own message");
    let own_message = message_get_tx(&mut tx, tenant_a, message_ids[0])
        .await
        .expect("read A's message");
    assert_eq!(own_message.thread_id, Some(thread_ids[0]));
    assert!(
        matches!(
            message_get_tx(&mut tx, tenant_a, message_ids[1]).await,
            Err(CollaborationStoreError::NotFound("message"))
        ),
        "B's message is not visible in A"
    );
    let foreign_log = messages_list_tx(
        &mut tx,
        tenant_a,
        None,
        None,
        Some(open_thread_ids[1]),
        50,
        None,
    )
    .await
    .expect("list B's thread as A");
    assert!(foreign_log.is_empty(), "B's thread log is invisible in A");

    // A note cannot be linked into B's thread: the store resolves the thread in the tenant
    // before the insert (the FK alone would accept a known foreign id).
    let cross = message_post_tx(
        &mut tx,
        tenant_a,
        &NewNote {
            from_position_id: Some(seat_ids[0]),
            from_user_id: None,
            to_position_id: seat_ids[0],
            thread_id: Some(open_thread_ids[1]),
            intent: "inform".to_owned(),
            body: "cross-tenant".to_owned(),
            meta: json!({}),
        },
    )
    .await;
    assert!(
        matches!(
            cross,
            Err(CollaborationStoreError::NotFound("message thread"))
        ),
        "a note cannot post into another tenant's thread, got {cross:?}"
    );
    // Its own thread accepts the note and persists the link.
    let own_post = message_post_tx(
        &mut tx,
        tenant_a,
        &NewNote {
            from_position_id: Some(seat_ids[0]),
            from_user_id: None,
            to_position_id: seat_ids[0],
            thread_id: Some(open_thread_ids[0]),
            intent: "inform".to_owned(),
            body: "in-thread".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("post into A's own thread");
    assert_eq!(own_post.thread_id, Some(open_thread_ids[0]));

    // The security_invoker views see only A's work, and they are not insertable.
    let queued: Vec<Uuid> = sqlx::query_scalar("SELECT card_id FROM position_queue")
        .fetch_all(&mut *tx)
        .await
        .expect("read A's position queue");
    assert_eq!(queued, vec![a.card], "A's queue lists only A's card");
    let forged = sqlx::query(
        "INSERT INTO position_queue (root_position_id, position_id, card_id)
         VALUES ($1, $1, $2)",
    )
    .bind(seat_ids[0])
    .bind(a.card)
    .execute(&mut *tx)
    .await;
    assert!(forged.is_err(), "a queue view is not insertable");

    tx.commit().await.expect("commit");
    let _ = tenant_b;
}
