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
//!   subject-exists read and the open → resolved transition. Resolution is a status change on
//!   the thread's own subject — there is nowhere else to write an outcome.
//! - **A note addresses a seat.** [`message_post_tx`] writes an S06 `message` row with the seat
//!   columns, an intent and a body; the addressee seat must be held, and the sender is either a
//!   seat or a tenant member.
//!
//! The three computed queues (`queues.position`, `queues.working_set`, `queues.team`) are NOT
//! implemented here: SPEC_V2 §4.7 / §10.3 name them only as "computed, no table — over `card`,
//! `run`, `lease`" and give no membership definition. Inventing one would make the read model
//! the source of truth the spec forbids, so the definition is returned as an open question on
//! issue #1169 instead.
//!
//! SPEC_V2 §10.3's messaging row names `refs` beside the seat columns, but neither the spec's
//! own DDL paragraph nor any migration names storage for it, and no message→thread column is
//! named anywhere. This module therefore stores a note against its addressee seat and does not
//! invent a thread linkage; that gap is returned on the issue too, not guessed at here.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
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
    /// The addressee seat has no holder (SPEC_V2 §4.7: `409 position_vacant`).
    #[error("position_vacant: the seat has no holder")]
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
    /// The addressee seat; it must hold its seat.
    pub to_position_id: Uuid,
    /// `inform | ask | answer | notify`.
    pub intent: String,
    /// The body.
    pub body: String,
}

const REQUEST_COLUMNS: &str = "id, kind, from_position_id, to_position_id, subject_kind, \
                               subject_id, verdict, card_id, meta, version, created_at, \
                               updated_at";
const THREAD_COLUMNS: &str =
    "id, subject_kind, subject_id, position_id, status, meta, version, created_at, updated_at";
const NOTE_COLUMNS: &str = "id, channel_kind, sender_id, from_position_id, to_position_id, \
                            intent, kind, body, meta, correlation_id, created_at";

/// Create one request. The addressee seat must hold its seat and, for a handoff, the card must
/// resolve in this tenant.
pub async fn collaboration_request_create_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewCollaborationRequest,
) -> Result<CollaborationRequestRow, CollaborationStoreError> {
    position_get_tx(&mut *conn, tenant, input.from_position_id).await?;
    let to = position_get_tx(&mut *conn, tenant, input.to_position_id).await?;
    if to.holder_user_id.is_none() {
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

/// The tenant's requests, filtered by addressee, requester and subject.
pub async fn collaboration_requests_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    to_position_id: Option<Uuid>,
    from_position_id: Option<Uuid>,
    subject_kind: Option<&str>,
    subject_id: Option<Uuid>,
) -> Result<Vec<CollaborationRequestRow>, CollaborationStoreError> {
    let sql = format!(
        "SELECT {REQUEST_COLUMNS} FROM collaboration_request
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR to_position_id = $2)
            AND ($3::uuid IS NULL OR from_position_id = $3)
            AND ($4::text IS NULL OR subject_kind = $4)
            AND ($5::uuid IS NULL OR subject_id = $5)
          ORDER BY created_at, id"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(to_position_id)
        .bind(from_position_id)
        .bind(subject_kind.map(str::to_owned))
        .bind(subject_id)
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
        "approval" => {
            let found: Option<i32> =
                sqlx::query_scalar("SELECT 1 FROM approval WHERE tenant_id = $1 AND id = $2")
                    .bind(tenant.as_uuid())
                    .bind(input.subject_id)
                    .fetch_optional(&mut *conn)
                    .await?;
            found
                .map(|_| ())
                .ok_or(CollaborationStoreError::NotFound("approval"))?;
        }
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

/// The tenant's threads, filtered by seat, status and subject.
pub async fn message_threads_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Option<Uuid>,
    status: Option<&str>,
    subject_kind: Option<&str>,
    subject_id: Option<Uuid>,
) -> Result<Vec<MessageThreadRow>, CollaborationStoreError> {
    let sql = format!(
        "SELECT {THREAD_COLUMNS} FROM message_thread
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR position_id = $2)
            AND ($3::text IS NULL OR status = $3)
            AND ($4::text IS NULL OR subject_kind = $4)
            AND ($5::uuid IS NULL OR subject_id = $5)
          ORDER BY created_at, id"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(position_id)
        .bind(status.map(str::to_owned))
        .bind(subject_kind.map(str::to_owned))
        .bind(subject_id)
        .fetch_all(&mut *conn)
        .await?)
}

/// Resolve one thread into its subject. `open → resolved`; a replay returns the resolved row,
/// and a closed thread is returned untouched. The outcome is the thread's own subject — a card
/// or an approval — never a row in a decision store.
pub async fn message_thread_resolve_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<MessageThreadRow, CollaborationStoreError> {
    let sql = format!(
        "UPDATE message_thread
            SET status = 'resolved', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'open'
          RETURNING {THREAD_COLUMNS}"
    );
    match sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
    {
        Some(row) => Ok(row),
        None => message_thread_get_tx(&mut *conn, tenant, id).await,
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
    if let Some(from_position_id) = input.from_position_id {
        position_get_tx(&mut *conn, tenant, from_position_id).await?;
    }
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
    let to = position_get_tx(&mut *conn, tenant, input.to_position_id).await?;
    if to.holder_user_id.is_none() {
        return Err(CollaborationStoreError::Vacant);
    }
    let sql = format!(
        "INSERT INTO message
            (tenant_id, channel_kind, sender_id, from_position_id, to_position_id, intent, body)
         VALUES ($1, 'collaboration', $2, $3, $4, $5, $6)
         RETURNING {NOTE_COLUMNS}"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.from_user_id)
        .bind(input.from_position_id)
        .bind(input.to_position_id)
        .bind(&input.intent)
        .bind(&input.body)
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

/// The tenant's notes, filtered by addressee and sender seat.
pub async fn messages_list_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    to_position_id: Option<Uuid>,
    from_position_id: Option<Uuid>,
) -> Result<Vec<NoteRow>, CollaborationStoreError> {
    let sql = format!(
        "SELECT {NOTE_COLUMNS} FROM message
          WHERE tenant_id = $1
            AND ($2::uuid IS NULL OR to_position_id = $2)
            AND ($3::uuid IS NULL OR from_position_id = $3)
          ORDER BY created_at, id"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(to_position_id)
        .bind(from_position_id)
        .fetch_all(&mut *conn)
        .await?)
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
