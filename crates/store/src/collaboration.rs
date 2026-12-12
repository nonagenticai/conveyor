//! T20 U4 (#1169): the collaboration layer's data store (SPEC_V2 §4.7, §10.3;
//! `docs/plans/T20-org-charts-and-chain-of-command.md` §4, §6, §8 U4).
//!
//! Three layers, one rule: only an `approval` decides. This module stores the structured
//! requests and the seat-addressed notes; it never writes a decision.
//!
//! - **A request has a requester seat and an addressee seat.** Both are validated in the
//!   caller's tenant, the addressee must hold its seat (`409 position_vacant` — a note to a
//!   vacant seat loses its vote, it never moves up the chain), and a handoff must name the card
//!   that carries its work (`collaboration_request_handoff_card`, backed by the store's card
//!   check so a foreign tenant's card is refused too).
//! - **A thread resolves into a card or an approval.** The migration's
//!   `message_thread_subject_kind` CHECK owns the "never a decision" half; this module owns the
//!   subject-exists read and the open → resolved transition. Resolution defaults to the thread's
//!   own subject (it settles in place) and may name another card or approval in the same tenant;
//!   it records the resolving seat and instant and never writes a decision row.
//! - **A note addresses a seat.** [`message_post_tx`] writes an S06 `message` row with the seat
//!   columns, an optional `thread_id`, an intent and a body. A seat is addressable with a holder
//!   **or** a job binding; only a seat with neither is vacant. A seat-addressed note sets
//!   `sender_id` to the seat holder's user; a user-only sender must be a tenant member. A note
//!   posts into an open thread only — a resolved or closed thread refuses `409 thread_closed`.
//! - **The three queues are three reads of one predicate** (SPEC_V2 §4.7): a card belongs to
//!   seat `p` when `card.assignee_id = p.holder_user_id` or
//!   `card.job_binding_id = p.binding_id`; `position_queue` is that predicate for one seat,
//!   `working_set` adds "leased or live run", and `team_queue` applies it to the seat's
//!   `chain_of_command` descendants and unions the cards whose project a descendant holds `R`
//!   or `A` on. The migration's `security_invoker` views own the membership; this module owns
//!   the typed read and the ordering.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::positions::{PositionStoreError, position_get_tx};

/// Why a collaboration read or write failed.
#[derive(Debug, thiserror::Error)]
pub enum CollaborationStoreError {
    /// The database refused the statement (a CHECK, FK or RLS policy).
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// No such row in this tenant.
    #[error("the {0} does not exist in this tenant")]
    NotFound(&'static str),
    /// The addressee seat has neither a holder nor a job binding (SPEC_V2 §4.7: `409
    /// position_vacant`).
    #[error("position_vacant: the seat has no holder or binding")]
    Vacant,
    /// A note names neither a sender seat nor a sender user.
    #[error("collaboration_invalid_sender: a note needs a sender seat or a sender user")]
    InvalidSender,
    /// A thread's subject is outside the resolvable set (a card or an approval).
    #[error("collaboration_invalid_subject: {0}")]
    InvalidSubject(&'static str),
    /// The request already carries a different verdict; a verdict is recorded once.
    #[error("collaboration_already_answered: the request carries a different verdict")]
    AlreadyAnswered,
    /// The thread is resolved or closed; a note posts into an open thread only.
    #[error("thread_closed: the thread is resolved or closed")]
    ThreadClosed,
    /// The requested resolution is outside the resolvable set or contradicts the thread.
    #[error("invalid_resolution: {0}")]
    InvalidResolution(&'static str),
    /// The seat cannot take part in the collaboration.
    #[error("collaboration_invalid_seat: {0}")]
    InvalidSeat(&'static str),
}

impl From<PositionStoreError> for CollaborationStoreError {
    fn from(error: PositionStoreError) -> Self {
        match error {
            PositionStoreError::Database(error) => CollaborationStoreError::Database(error),
            PositionStoreError::NotFound(what) => CollaborationStoreError::NotFound(what),
            PositionStoreError::Vacant => CollaborationStoreError::Vacant,
            // The seat read's other refusals cannot arise from a plain `position_get_tx`, but a
            // total mapping must exist; report them as an unusable seat, never as a raw error.
            _ => CollaborationStoreError::InvalidSeat("the seat is not usable"),
        }
    }
}

/// One structured request between two seats.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CollaborationRequestRow {
    /// Row id.
    pub id: Uuid,
    /// `consultation | review | handoff | co_assignment` (SPEC_V2 §4.7).
    pub kind: String,
    /// The requesting seat.
    pub from_position_id: Uuid,
    /// The addressee seat.
    pub to_position_id: Uuid,
    /// The kind of artefact the request is about.
    pub subject_kind: String,
    /// The artefact row.
    pub subject_id: Uuid,
    /// The addressee's answer; NULL until answered.
    pub verdict: Option<String>,
    /// The card a handoff carries (§6.6 rule 1).
    pub card_id: Option<Uuid>,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// A new request.
#[derive(Clone, Debug)]
pub struct NewCollaborationRequest {
    /// `consultation | review | handoff | co_assignment`.
    pub kind: String,
    /// The requesting seat.
    pub from_position_id: Uuid,
    /// The addressee seat.
    pub to_position_id: Uuid,
    /// The kind of artefact the request is about.
    pub subject_kind: String,
    /// The artefact row a review judges.
    pub subject_id: Uuid,
    /// The card a handoff carries; required when `kind = 'handoff'`.
    pub card_id: Option<Uuid>,
}

/// One message thread, anchored to the work it resolves into.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct MessageThreadRow {
    /// Row id.
    pub id: Uuid,
    /// `card | approval` — the resolvable subject, never a decision store.
    pub subject_kind: String,
    /// The subject row.
    pub subject_id: Uuid,
    /// The seat the thread belongs to.
    pub position_id: Uuid,
    /// `open | resolved | closed`.
    pub status: String,
    /// `card | approval` — what the thread resolved into; NULL until resolved.
    pub resolution_kind: Option<String>,
    /// The card or approval it resolved into; NULL until resolved.
    pub resolution_id: Option<Uuid>,
    /// The seat that resolved it, when one is recorded.
    pub resolved_by_position_id: Option<Uuid>,
    /// When it was resolved.
    pub resolved_at: Option<DateTime<Utc>>,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// A new thread.
#[derive(Clone, Debug)]
pub struct NewMessageThread {
    /// `card | approval`.
    pub subject_kind: String,
    /// The subject row.
    pub subject_id: Uuid,
    /// The seat the thread belongs to.
    pub position_id: Uuid,
}

/// One seat-addressed note: the S06 `message` row's collaboration half.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct NoteRow {
    /// Row id.
    pub id: Uuid,
    /// The channel the note rides (`collaboration`).
    pub channel_kind: String,
    /// The sender user, when the sender is a user.
    pub sender_id: Option<Uuid>,
    /// The sender seat, when the sender is a seat.
    pub from_position_id: Option<Uuid>,
    /// The addressee seat.
    pub to_position_id: Option<Uuid>,
    /// The thread the note is posted into, when it rides one.
    pub thread_id: Option<Uuid>,
    /// `inform | ask | answer | notify`; NULL on legacy delivery messages.
    pub intent: Option<String>,
    /// The S06 message kind (`text` for a note).
    pub kind: String,
    /// The note's body.
    pub body: String,
    /// Free metadata.
    pub meta: Value,
    /// The S06 correlation id.
    pub correlation_id: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// A new note.
#[derive(Clone, Debug)]
pub struct NewNote {
    /// The sender seat, when the sender is a seat.
    pub from_position_id: Option<Uuid>,
    /// The sender user, when the sender is a user.
    pub from_user_id: Option<Uuid>,
    /// The addressee seat; it must be addressable (a holder or a binding).
    pub to_position_id: Uuid,
    /// The thread to post into, when the note rides one; it must be open.
    pub thread_id: Option<Uuid>,
    /// `inform | ask | answer | notify`.
    pub intent: String,
    /// The body.
    pub body: String,
    /// Free metadata (`message.meta`). A studio comment carries
    /// `{"studio":{"document_id","timecode_ticks",…}}` here (M5V §9.4); every other note
    /// posts `{}`.
    pub meta: Value,
}

const REQUEST_COLUMNS: &str = "id, kind, from_position_id, to_position_id, subject_kind, \
                               subject_id, verdict, card_id, meta, version, created_at, \
                               updated_at";
const THREAD_COLUMNS: &str = "id, subject_kind, subject_id, position_id, status, \
                              resolution_kind, resolution_id, resolved_by_position_id, \
                              resolved_at, meta, version, created_at, updated_at";
const NOTE_COLUMNS: &str = "id, channel_kind, sender_id, from_position_id, to_position_id, \
                            thread_id, intent, kind, body, meta, correlation_id, created_at";

/// Create one request. The addressee seat must be addressable (a holder or a job binding) and,
/// for a handoff, the card must resolve in this tenant.
pub async fn collaboration_request_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewCollaborationRequest,
) -> Result<CollaborationRequestRow, CollaborationStoreError> {
    position_get_tx(&mut *conn, tenant, input.from_position_id).await?;
    let to = position_get_tx(&mut *conn, tenant, input.to_position_id).await?;
    // A bound execution seat has an agent to answer; only a seat with neither is vacant.
    if to.holder_user_id.is_none() && to.binding_id.is_none() {
        return Err(CollaborationStoreError::Vacant);
    }
    if let Some(card_id) = input.card_id {
        ensure_card_tx(&mut *conn, tenant, card_id).await?;
    }
    let sql = format!(
        "INSERT INTO collaboration_request
            (tenant_id, kind, from_position_id, to_position_id, subject_kind, subject_id, card_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {REQUEST_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.kind)
        .bind(input.from_position_id)
        .bind(input.to_position_id)
        .bind(&input.subject_kind)
        .bind(input.subject_id)
        .bind(input.card_id)
        .fetch_one(&mut *conn)
        .await?)
}

/// Read one request.
pub async fn collaboration_request_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<CollaborationRequestRow, CollaborationStoreError> {
    let sql = format!(
        "SELECT {REQUEST_COLUMNS} FROM collaboration_request WHERE tenant_id = $1 AND id = $2"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(CollaborationStoreError::NotFound("collaboration request"))
}

/// One page of the tenant's requests, filtered by addressee, requester and subject. The keyset
/// is the row id (UUIDv7, so id order is creation order): `after` is the last id of the previous
/// page, and at most `limit` rows are returned.
#[allow(clippy::too_many_arguments)]
pub async fn collaboration_requests_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    to_position_id: Option<Uuid>,
    from_position_id: Option<Uuid>,
    subject_kind: Option<&str>,
    subject_id: Option<Uuid>,
    limit: i64,
    after: Option<Uuid>,
) -> Result<Vec<CollaborationRequestRow>, CollaborationStoreError> {
    let sql = format!(
        "SELECT {REQUEST_COLUMNS} FROM collaboration_request
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR to_position_id = $2)
            AND ($3::uuid IS NULL OR from_position_id = $3)
            AND ($4::text IS NULL OR subject_kind = $4)
            AND ($5::uuid IS NULL OR subject_id = $5)
            AND ($6::uuid IS NULL OR id > $6)
          ORDER BY id
          LIMIT $7"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(to_position_id)
        .bind(from_position_id)
        .bind(subject_kind.map(str::to_owned))
        .bind(subject_id)
        .bind(after)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}

/// Record the addressee's verdict. One verdict per request: a replay of the same verdict returns
/// the answered row, a different verdict is [`CollaborationStoreError::AlreadyAnswered`], and no
/// decision row is written anywhere.
pub async fn collaboration_request_answer_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    verdict: &str,
) -> Result<CollaborationRequestRow, CollaborationStoreError> {
    if verdict.trim().is_empty() {
        return Err(CollaborationStoreError::InvalidSubject(
            "a verdict is not blank",
        ));
    }
    let current = collaboration_request_get_tx(&mut *conn, tenant, id).await?;
    if let Some(existing) = current.verdict.as_deref() {
        return if existing == verdict {
            Ok(current)
        } else {
            Err(CollaborationStoreError::AlreadyAnswered)
        };
    }
    let sql = format!(
        "UPDATE collaboration_request
            SET verdict = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND verdict IS NULL
          RETURNING {REQUEST_COLUMNS}"
    );
    match sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(verdict)
        .fetch_optional(&mut *conn)
        .await?
    {
        Some(row) => Ok(row),
        None => {
            // Lost a race: the other answer either matches (replay) or conflicts.
            let row = collaboration_request_get_tx(&mut *conn, tenant, id).await?;
            match row.verdict.as_deref() {
                Some(existing) if existing == verdict => Ok(row),
                _ => Err(CollaborationStoreError::AlreadyAnswered),
            }
        }
    }
}

/// Open one thread on a card or an approval. The subject must resolve in this tenant (an FK
/// cannot: the pair is polymorphic), and its kind is the closed resolvable set.
pub async fn message_thread_open_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewMessageThread,
) -> Result<MessageThreadRow, CollaborationStoreError> {
    match input.subject_kind.as_str() {
        "card" => ensure_card_tx(&mut *conn, tenant, input.subject_id).await?,
        "approval" => ensure_approval_tx(&mut *conn, tenant, input.subject_id).await?,
        _ => {
            return Err(CollaborationStoreError::InvalidSubject(
                "a thread resolves into a card or an approval, never a decision",
            ));
        }
    }
    position_get_tx(&mut *conn, tenant, input.position_id).await?;
    let sql = format!(
        "INSERT INTO message_thread (tenant_id, subject_kind, subject_id, position_id)
         VALUES ($1, $2, $3, $4)
         RETURNING {THREAD_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.subject_kind)
        .bind(input.subject_id)
        .bind(input.position_id)
        .fetch_one(&mut *conn)
        .await?)
}

/// Read one thread.
pub async fn message_thread_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<MessageThreadRow, CollaborationStoreError> {
    let sql =
        format!("SELECT {THREAD_COLUMNS} FROM message_thread WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(CollaborationStoreError::NotFound("message thread"))
}

/// One page of the tenant's threads, filtered by seat, status, subject and resolution. The
/// keyset is the row id (UUIDv7, so id order is creation order): `after` is the last id of the
/// previous page, and at most `limit` rows are returned.
#[allow(clippy::too_many_arguments)]
pub async fn message_threads_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Option<Uuid>,
    status: Option<&str>,
    subject_kind: Option<&str>,
    subject_id: Option<Uuid>,
    resolution_kind: Option<&str>,
    resolution_id: Option<Uuid>,
    limit: i64,
    after: Option<Uuid>,
) -> Result<Vec<MessageThreadRow>, CollaborationStoreError> {
    let sql = format!(
        "SELECT {THREAD_COLUMNS} FROM message_thread
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR position_id = $2)
            AND ($3::text IS NULL OR status = $3)
            AND ($4::text IS NULL OR subject_kind = $4)
            AND ($5::uuid IS NULL OR subject_id = $5)
            AND ($6::text IS NULL OR resolution_kind = $6)
            AND ($7::uuid IS NULL OR resolution_id = $7)
            AND ($8::uuid IS NULL OR id > $8)
          ORDER BY id
          LIMIT $9"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(position_id)
        .bind(status.map(str::to_owned))
        .bind(subject_kind.map(str::to_owned))
        .bind(subject_id)
        .bind(resolution_kind.map(str::to_owned))
        .bind(resolution_id)
        .bind(after)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}

/// Resolve one thread into a card or an approval. With neither argument the thread settles into
/// its own subject (the default); an explicit pair must resolve in this tenant. `open →
/// resolved`; a replay with the same resolution returns the resolved row, a different resolution
/// on a resolved thread is [`CollaborationStoreError::InvalidResolution`], and a closed thread is
/// returned untouched. The outcome is a card or an approval, never a row in a decision store.
pub async fn message_thread_resolve_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    resolution_kind: Option<&str>,
    resolution_id: Option<Uuid>,
    resolved_by_position_id: Option<Uuid>,
) -> Result<MessageThreadRow, CollaborationStoreError> {
    let current = message_thread_get_tx(&mut *conn, tenant, id).await?;
    let (kind, target) = match (resolution_kind, resolution_id) {
        // Settles in place: the thread's own subject is the resolution.
        (None, None) => (current.subject_kind.clone(), current.subject_id),
        (Some(kind), Some(target)) => (kind.to_owned(), target),
        _ => {
            return Err(CollaborationStoreError::InvalidResolution(
                "resolution_kind and resolution_id are given together",
            ));
        }
    };
    match kind.as_str() {
        "card" => ensure_card_tx(&mut *conn, tenant, target).await?,
        "approval" => ensure_approval_tx(&mut *conn, tenant, target).await?,
        _ => {
            return Err(CollaborationStoreError::InvalidResolution(
                "a thread resolves into a card or an approval",
            ));
        }
    }
    if let Some(position_id) = resolved_by_position_id {
        position_get_tx(&mut *conn, tenant, position_id).await?;
    }
    if current.status == "closed" {
        return Ok(current);
    }
    if current.status == "resolved" {
        return if current.resolution_kind.as_deref() == Some(kind.as_str())
            && current.resolution_id == Some(target)
        {
            Ok(current)
        } else {
            Err(CollaborationStoreError::InvalidResolution(
                "a resolved thread keeps its resolution",
            ))
        };
    }
    let sql = format!(
        "UPDATE message_thread
            SET status = 'resolved', resolution_kind = $3, resolution_id = $4,
                resolved_by_position_id = $5, resolved_at = now(),
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'open'
          RETURNING {THREAD_COLUMNS}"
    );
    match sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(&kind)
        .bind(target)
        .bind(resolved_by_position_id)
        .fetch_optional(&mut *conn)
        .await?
    {
        Some(row) => Ok(row),
        None => {
            // Lost a race: the other resolution either matches (replay) or conflicts.
            let row = message_thread_get_tx(&mut *conn, tenant, id).await?;
            match (row.resolution_kind.as_deref(), row.resolution_id) {
                (Some(existing), Some(existing_id))
                    if existing == kind.as_str() && existing_id == target =>
                {
                    Ok(row)
                }
                _ => Err(CollaborationStoreError::InvalidResolution(
                    "a resolved thread keeps its resolution",
                )),
            }
        }
    }
}

/// Post one seat-addressed note. The addressee seat must hold its seat (`409 position_vacant`);
/// the sender is a seat or a member of this tenant.
pub async fn message_post_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewNote,
) -> Result<NoteRow, CollaborationStoreError> {
    if input.from_position_id.is_none() && input.from_user_id.is_none() {
        return Err(CollaborationStoreError::InvalidSender);
    }
    // A user-only sender must be a tenant member; when a seat is also named, the seat is the
    // attribution (SPEC_V2 §4.7) and the named user is still checked if it was supplied.
    if let Some(from_user_id) = input.from_user_id {
        let found: Option<i32> =
            sqlx::query_scalar("SELECT 1 FROM membership WHERE tenant_id = $1 AND user_id = $2")
                .bind(tenant.as_uuid())
                .bind(from_user_id)
                .fetch_optional(&mut *conn)
                .await?;
        found
            .map(|_| ())
            .ok_or(CollaborationStoreError::NotFound("member"))?;
    }
    let mut sender_id = input.from_user_id;
    if let Some(from_position_id) = input.from_position_id {
        let seat = position_get_tx(&mut *conn, tenant, from_position_id).await?;
        // Sending from a seat attributes the message to the seat holder's user; a bound seat
        // with no holder keeps the seat attribution and a NULL user sender.
        sender_id = seat.holder_user_id;
    }
    // A note posts into an open thread only; resolved and closed threads refuse.
    if let Some(thread_id) = input.thread_id {
        let thread = message_thread_get_tx(&mut *conn, tenant, thread_id).await?;
        if thread.status != "open" {
            return Err(CollaborationStoreError::ThreadClosed);
        }
    }
    let to = position_get_tx(&mut *conn, tenant, input.to_position_id).await?;
    // A bound execution seat has an agent to read the note; only a seat with neither is vacant.
    if to.holder_user_id.is_none() && to.binding_id.is_none() {
        return Err(CollaborationStoreError::Vacant);
    }
    let sql = format!(
        "INSERT INTO message
            (tenant_id, channel_kind, sender_id, from_position_id, to_position_id, thread_id,
             intent, body, meta)
         VALUES ($1, 'collaboration', $2, $3, $4, $5, $6, $7, $8)
         RETURNING {NOTE_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(sender_id)
        .bind(input.from_position_id)
        .bind(input.to_position_id)
        .bind(input.thread_id)
        .bind(&input.intent)
        .bind(&input.body)
        .bind(&input.meta)
        .fetch_one(&mut *conn)
        .await?)
}

/// Read one note.
pub async fn message_get_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<NoteRow, CollaborationStoreError> {
    let sql = format!("SELECT {NOTE_COLUMNS} FROM message WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(CollaborationStoreError::NotFound("message"))
}

/// One page of the tenant's notes, filtered by addressee, sender seat and thread. A thread's
/// log is `thread_id` alone, in posting order. The keyset is the row id (UUIDv7, so id order is
/// creation order): `after` is the last id of the previous page, and at most `limit` rows are
/// returned.
#[allow(clippy::too_many_arguments)]
pub async fn messages_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    to_position_id: Option<Uuid>,
    from_position_id: Option<Uuid>,
    thread_id: Option<Uuid>,
    limit: i64,
    after: Option<Uuid>,
) -> Result<Vec<NoteRow>, CollaborationStoreError> {
    let sql = format!(
        "SELECT {NOTE_COLUMNS} FROM message
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR to_position_id = $2)
            AND ($3::uuid IS NULL OR from_position_id = $3)
            AND ($4::uuid IS NULL OR thread_id = $4)
            AND ($5::uuid IS NULL OR id > $5)
          ORDER BY id
          LIMIT $6"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(to_position_id)
        .bind(from_position_id)
        .bind(thread_id)
        .bind(after)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?)
}

/// One row of a computed queue, keyed by the seat or team root it was read for. The membership
/// is the migration view's; this row is its typed read.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct QueueRow {
    /// The seat (or team root) the queue was read for.
    pub root_position_id: Uuid,
    /// The seat the card belongs to; a team descendant below the root.
    pub position_id: Uuid,
    /// The card.
    pub card_id: Uuid,
    /// The card's name.
    pub card_name: String,
    /// The card's board.
    pub board_id: Uuid,
    /// `board.project_id` — the card's project.
    pub project_id: Uuid,
    /// The card's lane.
    pub list_id: Uuid,
    /// `intake | active | waiting | done | archive`.
    pub list_kind: String,
    /// The board's ordering position.
    pub board_position: Decimal,
    /// The lane's ordering position.
    pub list_position: Decimal,
    /// The card's position within its lane.
    pub card_position: Decimal,
    /// When the card is due.
    pub due_at: Option<DateTime<Utc>>,
    /// The user the card is assigned to.
    pub assignee_id: Option<Uuid>,
    /// The job binding the card is assigned to.
    pub job_binding_id: Option<Uuid>,
    /// The lease expiry; set iff a lease token is.
    pub lease_expires_at: Option<DateTime<Utc>>,
    /// The lease is live (`lease_token` set and `lease_expires_at > now()`).
    pub leased: bool,
    /// The card's live run: `queued | running | waiting_approval`.
    pub run_id: Option<Uuid>,
    /// The live run's status.
    pub run_status: Option<String>,
    /// When the live run started.
    pub run_started_at: Option<DateTime<Utc>>,
    /// The `R`/`A` letter that admitted the card through the team overlay; NULL through the
    /// assignment predicate.
    pub raci_letter: Option<String>,
    /// The seat has neither a holder nor a binding.
    pub vacant: bool,
    /// The seat's depth below the team root (0 = the root itself).
    pub depth: i32,
}

const QUEUE_COLUMNS: &str = "root_position_id, position_id, card_id, card_name, board_id, \
                             project_id, list_id, list_kind, board_position, list_position, \
                             card_position, due_at, assignee_id, job_binding_id, \
                             lease_expires_at, leased, run_id, run_status, run_started_at, \
                             raci_letter, vacant, depth";

/// One seat's position queue: every live card the seat holds, by its holder or its binding.
pub async fn position_queue_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Uuid,
) -> Result<Vec<QueueRow>, CollaborationStoreError> {
    position_get_tx(&mut *conn, tenant, position_id).await?;
    let sql = format!(
        "SELECT {QUEUE_COLUMNS} FROM position_queue
          WHERE position_id = $1
          ORDER BY due_at NULLS LAST, board_position, list_position, card_position, card_id"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(position_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// One seat's working set: the position queue narrowed to cards that are leased or carry a live
/// run, with the lease leading the order.
pub async fn working_set_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Uuid,
) -> Result<Vec<QueueRow>, CollaborationStoreError> {
    position_get_tx(&mut *conn, tenant, position_id).await?;
    let sql = format!(
        "SELECT {QUEUE_COLUMNS} FROM working_set
          WHERE position_id = $1
          ORDER BY lease_expires_at NULLS LAST, due_at NULLS LAST, board_position,
                   list_position, card_position, card_id"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(position_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// A team's queue: the assignment predicate over the `chain_of_command` descendants of
/// `team_root_id`, union the cards on a descendant's project where it holds `R` or `A`. Vacant
/// seats are excluded unless `include_vacant`.
pub async fn team_queue_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    team_root_id: Uuid,
    include_vacant: bool,
) -> Result<Vec<QueueRow>, CollaborationStoreError> {
    position_get_tx(&mut *conn, tenant, team_root_id).await?;
    let sql = format!(
        "SELECT {QUEUE_COLUMNS} FROM team_queue
          WHERE root_position_id = $1 AND ($2 OR NOT vacant)
          ORDER BY depth, due_at NULLS LAST, board_position, list_position, card_position,
                   card_id"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(team_root_id)
        .bind(include_vacant)
        .fetch_all(&mut *conn)
        .await?)
}

/// An approval must resolve in this tenant (an FK bypasses RLS).
async fn ensure_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<(), CollaborationStoreError> {
    let found: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
    found
        .map(|_| ())
        .ok_or(CollaborationStoreError::NotFound("approval"))
}

/// A card must resolve in this tenant (an FK bypasses RLS).
async fn ensure_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<(), CollaborationStoreError> {
    let found: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
    found
        .map(|_| ())
        .ok_or(CollaborationStoreError::NotFound("card"))
}
