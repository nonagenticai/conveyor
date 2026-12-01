//! T20 U4 (#1169): the collaboration tables and the store's refusals.
//!
//! `cargo test -p conveyor-store --test collaboration_graph -- --nocapture`.
//!
//! U4.1 a request to a vacant seat is `position_vacant` before any write; U4.2 a note to a
//! vacant seat is `position_vacant`; U4.3 a request round-trips and records one verdict; U4.5 a
//! thread resolves into its card subject, and neither the store nor the schema lets it name a
//! decision; the two new tables are FORCE RLS and read only their tenant. The rules run as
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
};
use conveyor_store::positions::{
    NewPosition, PositionPatch, PositionRow, position_create_tx, position_update_tx,
};
use serde_json::json;
use uuid::Uuid;

struct Fixture {
    db: support::TestDb,
    tenant: TenantId,
    user: Uuid,
    programme: Uuid,
    card: Uuid,
}

async fn fixture(slug: &str) -> Fixture {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, slug).await;
    // A user holds a seat, and a note has a user sender, through a membership.
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(seeded.tenant)
    .bind(seeded.user)
    .execute(&db.super_pool)
    .await
    .expect("seed membership");
    Fixture {
        db,
        tenant: TenantId::from_uuid(seeded.tenant).expect("non-nil tenant"),
        user: seeded.user,
        programme: seeded.programme,
        card: seeded.card,
    }
}

fn seat(title: &str) -> NewPosition {
    NewPosition {
        chain: "change".to_owned(),
        scope_kind: "programme".to_owned(),
        department_id: None,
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
    let created = vacant_seat(&mut *conn, fx, title, parent).await;
    position_update_tx(
        &mut *conn,
        fx.tenant,
        created.id,
        created.version,
        &PositionPatch {
            holder_user_id: Some(fx.user),
            ..Default::default()
        },
    )
    .await
    .expect("hold the seat")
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
            intent: "ask".to_owned(),
            body: "Please review the register".to_owned(),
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
            intent: "ask".to_owned(),
            body: "Please review the register".to_owned(),
        },
    )
    .await
    .expect("post the note");
    assert_eq!(note.from_position_id, Some(sender.id));
    assert_eq!(note.to_position_id, Some(addressee.id));
    assert_eq!(note.intent.as_deref(), Some("ask"));
    assert_eq!(note.body, "Please review the register");
    assert_eq!(note.channel_kind, "collaboration");

    let read = message_get_tx(&mut tx, fx.tenant, note.id)
        .await
        .expect("read the note back");
    assert_eq!(read.id, note.id);
    let inbox = messages_list_tx(&mut tx, fx.tenant, Some(addressee.id), None)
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
            intent: "inform".to_owned(),
            body: "anonymous".to_owned(),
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
    )
    .await
    .expect("list the seat's open threads");
    assert_eq!(listed.len(), 1);

    // U4.5: the resolution is a status change on the thread's own card subject.
    let resolved = message_thread_resolve_tx(&mut tx, fx.tenant, thread.id)
        .await
        .expect("resolve the thread");
    assert_eq!(resolved.status, "resolved");
    let replay = message_thread_resolve_tx(&mut tx, fx.tenant, thread.id)
        .await
        .expect("a resolve replay returns the resolved row");
    assert_eq!(replay.status, "resolved");
    assert_eq!(replay.version, resolved.version);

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

    // One request and one thread per tenant, written as the superuser (the positive control).
    let mut request_ids = Vec::new();
    let mut thread_ids = Vec::new();
    for (tenant, programme, card) in [
        (a.tenant, a.programme, a.card),
        (b.tenant, b.programme, b.card),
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
                (tenant_id, chain, scope_kind, programme_id, parent_position_id, title)
             VALUES ($1, 'change', 'programme', $2, $3, 'To seat') RETURNING id",
        )
        .bind(tenant)
        .bind(programme)
        .bind(from_seat)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed to seat");
        let seats = [from_seat, to_seat];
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
            "INSERT INTO message_thread (tenant_id, subject_kind, subject_id, position_id)
             VALUES ($1, 'card', $2, $3) RETURNING id",
        )
        .bind(tenant)
        .bind(card)
        .bind(seats[1])
        .fetch_one(&db.super_pool)
        .await
        .expect("seed thread");
        request_ids.push(request);
        thread_ids.push(thread);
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
    assert_eq!(threads, 1, "A sees only its own thread");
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
    tx.commit().await.expect("commit");
    let _ = tenant_b;
}
