//! T20 U4: the collaboration, messaging and queue actions (SPEC_V2 §4.7, §10.4;
//! `docs/plans/T20-org-charts-and-chain-of-command.md` §4, §6, §8 U4; issue #1169).
//!
//! Ten actions in three families, one rule: only an `approval` decides.
//!
//! - `collaboration.request|answer|list` — the structured layer. A request names a requester
//!   seat and an addressee seat; a consultation also writes the addressee's `C` letter on the
//!   subject (SPEC_V2 §4.7: "a consultation is a `C` row plus a request"), so a consultation
//!   whose subject cannot carry RACI letters is refused and the request rolls back. The store
//!   (`conveyor_store::collaboration`) owns the vacancy refusal and the one-verdict rule; this
//!   module trims the wire input and maps every refusal to its code.
//! - `messages.open_thread|post|list|resolve` — a thread is anchored to a card or an approval,
//!   a note addresses a seat and rides at most one thread, and a thread resolves into a card or
//!   an approval (its own subject when it settles in place) — never a decision store. A note to
//!   a vacant seat is `409 position_vacant`, a note into a resolved or closed thread is
//!   `409 thread_closed`, and a note never moves a card. Opening a thread and posting a note
//!   are the `messages:write` scope (a member's collaboration act; M5V's editor comments ride
//!   it), while resolving a thread into a card or an approval stays an `organisation:write`
//!   administrative act.
//! - `queues.position|working_set|team` — three reads of one predicate over `card`, `run` and
//!   `lease` (SPEC_V2 §4.7). The migration's `security_invoker` views own the membership; this
//!   module returns their typed rows and the store applies the ordering.
//!
//! `messages.list` is one read in two modes: naming a note filter (`thread_id`,
//! `to_position_id`, `from_position_id`) returns that slice of notes; otherwise it returns the
//! tenant's threads, open ones unless `include_closed` or an explicit `status` says otherwise.
//! The envelope carries both arrays so one action serves the thread list and the thread log
//! without a second schema shape.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::views::position_f64;
use crate::control::{invalid, store_error};
use crate::handlers::cursor_error;
use crate::invoke::{ActionError, HandlerCtx};
use crate::raci::raci_error;
use crate::spec::FieldError;
use crate::views::{Page, PageIn};
use store::collaboration::{
    CollaborationRequestRow, CollaborationStoreError, MessageThreadRow, NewCollaborationRequest,
    NewMessageThread, NewNote, NoteRow, QueueRow,
};

// ── views ────────────────────────────────────────────────────────────────────────────────

/// One structured request between two seats.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CollaborationRequestOut {
    /// Row id.
    pub id: Uuid,
    /// `consultation | review | handoff | co_assignment`.
    pub kind: String,
    /// The requesting seat.
    pub from_position_id: Uuid,
    /// The addressee seat.
    pub to_position_id: Uuid,
    /// The kind of artefact the request is about.
    pub subject_kind: String,
    /// The artefact row.
    pub subject_id: Uuid,
    /// The addressee's answer; absent until answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdict: Option<String>,
    /// The card a handoff carries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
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

/// One message thread, anchored to the work it resolves into.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MessageThreadOut {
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
    /// `card | approval` — what the thread resolved into; absent until resolved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution_kind: Option<String>,
    /// The card or approval it resolved into; absent until resolved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution_id: Option<Uuid>,
    /// The seat that resolved it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolved_by_position_id: Option<Uuid>,
    /// When it was resolved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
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

/// One seat-addressed note.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct NoteOut {
    /// Row id.
    pub id: Uuid,
    /// The channel the note rides (`collaboration`).
    pub channel_kind: String,
    /// The sender user, when the sender is a user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_id: Option<Uuid>,
    /// The sender seat, when the sender is a seat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_position_id: Option<Uuid>,
    /// The addressee seat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_position_id: Option<Uuid>,
    /// The thread the note rides.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<Uuid>,
    /// `inform | ask | answer | notify`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
    /// The S06 message kind (`text` for a note).
    pub kind: String,
    /// The note's body.
    pub body: String,
    /// Free metadata.
    pub meta: Value,
    /// The S06 correlation id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<Uuid>,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
}

/// The messaging read: one thread list, or one thread's log.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MessagesListOut {
    /// The threads matching the filters; empty when a note filter named a log.
    pub threads: Vec<MessageThreadOut>,
    /// The notes matching the filters; empty unless a note filter was named.
    pub messages: Vec<NoteOut>,
    /// The cursor for the next page of the active mode; absent on the last page. The cursor is
    /// mode-scoped: a thread-list cursor continues the thread list and a note cursor continues
    /// the note slice that issued it; a cursor is never carried across modes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

/// One row of a computed queue.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QueueOut {
    /// The seat (or team root) the queue was read for.
    pub root_position_id: Uuid,
    /// The seat the card belongs to.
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
    pub board_position: f64,
    /// The lane's ordering position.
    pub list_position: f64,
    /// The card's position within its lane.
    pub card_position: f64,
    /// When the card is due.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_at: Option<DateTime<Utc>>,
    /// The user the card is assigned to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assignee_id: Option<Uuid>,
    /// The job binding the card is assigned to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_binding_id: Option<Uuid>,
    /// The lease expiry; set iff a lease token is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lease_expires_at: Option<DateTime<Utc>>,
    /// The lease is live.
    pub leased: bool,
    /// The card's live run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<Uuid>,
    /// The live run's status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_status: Option<String>,
    /// When the live run started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_started_at: Option<DateTime<Utc>>,
    /// The `R`/`A` letter that admitted the card through the team overlay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raci_letter: Option<String>,
    /// The seat has neither a holder nor a binding.
    pub vacant: bool,
    /// The seat's depth below the team root (0 = the root itself).
    pub depth: i32,
}

// ── inputs ───────────────────────────────────────────────────────────────────────────────

/// Create one structured request.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CollaborationRequestIn {
    /// `consultation | review | handoff | co_assignment`.
    pub kind: String,
    /// The requesting seat.
    pub from_position_id: Uuid,
    /// The addressee seat; it must have a holder or a binding.
    pub to_position_id: Uuid,
    /// The kind of artefact the request is about.
    pub subject_kind: String,
    /// The artefact row.
    pub subject_id: Uuid,
    /// The card a handoff carries; required when `kind = "handoff"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
}

/// Answer one request with its verdict.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CollaborationAnswerIn {
    /// The request row.
    pub id: Uuid,
    /// The addressee's answer; one verdict per request.
    pub verdict: String,
}

/// List the tenant's requests.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct CollaborationListIn {
    /// Restrict to one addressee seat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_position_id: Option<Uuid>,
    /// Restrict to one requester seat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_position_id: Option<Uuid>,
    /// Restrict to one subject kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_kind: Option<String>,
    /// Restrict to one subject row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_id: Option<Uuid>,
    /// The shared pagination envelope; the cursor is a bare request id.
    #[serde(flatten)]
    pub page: PageIn,
}

/// Open one thread on a card or an approval.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OpenThreadIn {
    /// `card | approval` — the work the thread resolves into.
    pub subject_kind: String,
    /// The subject row.
    pub subject_id: Uuid,
    /// The seat the thread belongs to.
    pub position_id: Uuid,
}

/// Structured metadata a note may carry. Today the only member is the studio comment's
/// timecode (M5V `video-editor-design.md` §9.4): the project card's thread is the comment
/// store, and the timeline marker lane places a note by `meta.studio`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NoteMetaIn {
    /// The video-editing studio's comment metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub studio: Option<StudioNoteMeta>,
}

/// The timecode a studio comment carries (M5V §9.4).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StudioNoteMeta {
    /// The timeline document the comment is about; it must be an active timeline in the
    /// caller's tenant, checked before the note is written.
    pub document_id: Uuid,
    /// The timecode in timeline ticks (90 kHz), the unit `studio.timeline/1` uses.
    pub timecode_ticks: u64,
    /// The clip the comment points at, when it points at one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip_id: Option<String>,
    /// The track the comment points at, when it points at one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_id: Option<String>,
}

/// Post one seat-addressed note.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MessagePostIn {
    /// The sending seat; its holder is the sender user when one exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_position_id: Option<Uuid>,
    /// The sending user; defaults to the caller when no seat is named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_user_id: Option<Uuid>,
    /// The addressee seat; it must have a holder or a binding.
    pub to_position_id: Uuid,
    /// The thread to post into; it must be open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<Uuid>,
    /// `inform | ask | answer | notify`.
    pub intent: String,
    /// The note's body.
    pub body: String,
    /// Structured metadata; a studio comment names its timeline document and timecode here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<NoteMetaIn>,
}

/// List threads, or one thread's notes when a note filter is named.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct MessagesListIn {
    /// A thread's log: return the notes posted into it, in posting order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<Uuid>,
    /// The addressee in-box: return the notes addressed to this seat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_position_id: Option<Uuid>,
    /// The sent log: return the notes sent from this seat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_position_id: Option<Uuid>,
    /// Restrict the thread list to one owning seat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position_id: Option<Uuid>,
    /// `open | resolved | closed`; overrides `include_closed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Restrict the thread list to one subject kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_kind: Option<String>,
    /// Restrict the thread list to one subject row (requires `subject_kind`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_id: Option<Uuid>,
    /// Include resolved and closed threads in the thread list.
    #[serde(default)]
    pub include_closed: bool,
    /// The shared pagination envelope; the cursor is a bare row id of the active mode.
    #[serde(flatten)]
    pub page: PageIn,
}

/// Resolve one thread.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MessageResolveIn {
    /// The thread row.
    pub id: Uuid,
    /// `card | approval` — given together with `resolution_id`; absent settles in place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution_kind: Option<String>,
    /// The card or approval the thread resolves into.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution_id: Option<Uuid>,
    /// The seat that resolves the thread.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolved_by_position_id: Option<Uuid>,
}

/// Read one seat's position queue.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QueuePositionIn {
    /// The seat.
    pub position_id: Uuid,
}

/// Read one seat's working set.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QueueWorkingSetIn {
    /// The seat.
    pub position_id: Uuid,
}

/// Read one team's queue.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct QueueTeamIn {
    /// The team root seat.
    pub team_root_id: Uuid,
    /// Keep rows on vacant descendant seats.
    #[serde(default)]
    pub include_vacant: bool,
}

// ── mapping ──────────────────────────────────────────────────────────────────────────────

fn request_view(row: &CollaborationRequestRow) -> CollaborationRequestOut {
    CollaborationRequestOut {
        id: row.id,
        kind: row.kind.clone(),
        from_position_id: row.from_position_id,
        to_position_id: row.to_position_id,
        subject_kind: row.subject_kind.clone(),
        subject_id: row.subject_id,
        verdict: row.verdict.clone(),
        card_id: row.card_id,
        meta: row.meta.clone(),
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn thread_view(row: &MessageThreadRow) -> MessageThreadOut {
    MessageThreadOut {
        id: row.id,
        subject_kind: row.subject_kind.clone(),
        subject_id: row.subject_id,
        position_id: row.position_id,
        status: row.status.clone(),
        resolution_kind: row.resolution_kind.clone(),
        resolution_id: row.resolution_id,
        resolved_by_position_id: row.resolved_by_position_id,
        resolved_at: row.resolved_at,
        meta: row.meta.clone(),
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn note_view(row: &NoteRow) -> NoteOut {
    NoteOut {
        id: row.id,
        channel_kind: row.channel_kind.clone(),
        sender_id: row.sender_id,
        from_position_id: row.from_position_id,
        to_position_id: row.to_position_id,
        thread_id: row.thread_id,
        intent: row.intent.clone(),
        kind: row.kind.clone(),
        body: row.body.clone(),
        meta: row.meta.clone(),
        correlation_id: row.correlation_id,
        created_at: row.created_at,
    }
}

fn queue_view(row: &QueueRow) -> QueueOut {
    QueueOut {
        root_position_id: row.root_position_id,
        position_id: row.position_id,
        card_id: row.card_id,
        card_name: row.card_name.clone(),
        board_id: row.board_id,
        project_id: row.project_id,
        list_id: row.list_id,
        list_kind: row.list_kind.clone(),
        board_position: position_f64(row.board_position),
        list_position: position_f64(row.list_position),
        card_position: position_f64(row.card_position),
        due_at: row.due_at,
        assignee_id: row.assignee_id,
        job_binding_id: row.job_binding_id,
        lease_expires_at: row.lease_expires_at,
        leased: row.leased,
        run_id: row.run_id,
        run_status: row.run_status.clone(),
        run_started_at: row.run_started_at,
        raci_letter: row.raci_letter.clone(),
        vacant: row.vacant,
        depth: row.depth,
    }
}

/// Map every store refusal to its code (SPEC_V2 §4.7).
fn collaboration_error(error: CollaborationStoreError, action: &str) -> ActionError {
    match error {
        CollaborationStoreError::Database(error) => store_error(error, action),
        CollaborationStoreError::NotFound(what) => {
            ActionError::resource_not_found(&format!("such {what}"))
        }
        CollaborationStoreError::Vacant => ActionError::new(
            409,
            "position_vacant",
            "the addressee seat has neither a holder nor a binding",
        )
        .with_errors(vec![FieldError {
            field: "to_position_id".to_owned(),
            code: "position_vacant".to_owned(),
            detail: "a seat is addressable with a holder or a job binding".to_owned(),
        }]),
        CollaborationStoreError::InvalidSender => invalid(
            "from_user_id",
            "required",
            "a note needs a sender seat or a sender user",
        ),
        CollaborationStoreError::InvalidSubject(detail) => {
            ActionError::new(422, "collaboration_invalid_subject", detail.to_owned()).with_errors(
                vec![FieldError {
                    field: "subject_kind".to_owned(),
                    code: "collaboration_invalid_subject".to_owned(),
                    detail: detail.to_owned(),
                }],
            )
        }
        CollaborationStoreError::AlreadyAnswered => ActionError::new(
            409,
            "collaboration_already_answered",
            "the request already carries a different verdict",
        )
        .with_errors(vec![FieldError {
            field: "id".to_owned(),
            code: "collaboration_already_answered".to_owned(),
            detail: "a verdict is recorded once; a different answer is refused".to_owned(),
        }]),
        CollaborationStoreError::ThreadClosed => ActionError::new(
            409,
            "thread_closed",
            "the thread is resolved or closed; a note posts into an open thread only",
        )
        .with_errors(vec![FieldError {
            field: "thread_id".to_owned(),
            code: "thread_closed".to_owned(),
            detail: "open a new thread for new work".to_owned(),
        }]),
        CollaborationStoreError::InvalidResolution(detail) => {
            ActionError::new(422, "invalid_resolution", detail.to_owned()).with_errors(vec![
                FieldError {
                    field: "resolution_id".to_owned(),
                    code: "invalid_resolution".to_owned(),
                    detail: detail.to_owned(),
                },
            ])
        }
        CollaborationStoreError::InvalidSeat(detail) => {
            invalid("position_id", "invalid_value", detail)
        }
    }
}

// ── actions ──────────────────────────────────────────────────────────────────────────────

/// Record one structured request between two seats.
///
/// A consultation also writes the addressee's `C` letter on the subject (§4.7). The request and
/// the letter commit together: a subject that cannot carry RACI letters refuses the whole call,
/// so a consultation never exists without its `C` row.
#[crate::action(
    name = "collaboration.request",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn collaboration_request(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CollaborationRequestIn,
) -> Result<CollaborationRequestOut, ActionError> {
    let action = "collaboration.request";
    let kind = input.kind.trim();
    if !matches!(
        kind,
        "consultation" | "review" | "handoff" | "co_assignment"
    ) {
        return Err(invalid(
            "kind",
            "invalid_value",
            "must be consultation, review, handoff or co_assignment",
        ));
    }
    let subject_kind = input.subject_kind.trim();
    if subject_kind.is_empty() {
        return Err(invalid("subject_kind", "required", "must not be empty"));
    }
    if kind == "handoff" && input.card_id.is_none() {
        return Err(invalid(
            "card_id",
            "required",
            "a handoff names the card that carries its work",
        ));
    }
    let row = store::collaboration::collaboration_request_create_tx(
        &mut *tx,
        ctx.tenant,
        &NewCollaborationRequest {
            kind: kind.to_owned(),
            from_position_id: input.from_position_id,
            to_position_id: input.to_position_id,
            subject_kind: subject_kind.to_owned(),
            subject_id: input.subject_id,
            card_id: input.card_id,
        },
    )
    .await
    .map_err(|error| collaboration_error(error, action))?;
    // "a consultation is a `C` row plus a request" (§4.7): the addressee is consulted on the
    // subject. A subject outside the RACI surface refuses the consultation by name and the
    // request rolls back with it.
    if row.kind == "consultation" {
        store::raci::raci_assign_tx(
            &mut *tx,
            ctx.tenant,
            &store::raci::NewRaci {
                subject_kind: row.subject_kind.clone(),
                subject_id: row.subject_id,
                letter: "C".to_owned(),
                position_id: row.to_position_id,
                meta: serde_json::json!({}),
            },
        )
        .await
        .map_err(|error| raci_error(error, action))?;
    }
    Ok(request_view(&row))
}

/// Record the addressee's verdict on one request.
#[crate::action(
    name = "collaboration.answer",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn collaboration_answer(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CollaborationAnswerIn,
) -> Result<CollaborationRequestOut, ActionError> {
    let verdict = input.verdict.trim();
    if verdict.is_empty() {
        return Err(invalid("verdict", "required", "must not be empty"));
    }
    let row = store::collaboration::collaboration_request_answer_tx(
        &mut *tx, ctx.tenant, input.id, verdict,
    )
    .await
    .map_err(|error| collaboration_error(error, "collaboration.answer"))?;
    Ok(request_view(&row))
}

/// List the tenant's requests, filtered.
#[crate::action(
    name = "collaboration.list",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn collaboration_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CollaborationListIn,
) -> Result<Page<CollaborationRequestOut>, ActionError> {
    let limit = store::actions::clamp_limit(input.page.limit);
    let after = match input.page.cursor.as_deref() {
        None => None,
        Some(cursor) => Some(
            Uuid::parse_str(cursor)
                .map_err(|_| cursor_error("a collaboration cursor is a bare request id"))?,
        ),
    };
    let subject_kind = input.subject_kind.as_deref().map(str::trim);
    // One extra row is read to decide whether a next page exists; it is not returned.
    let mut rows = store::collaboration::collaboration_requests_list_tx(
        &mut *tx,
        ctx.tenant,
        input.to_position_id,
        input.from_position_id,
        subject_kind,
        input.subject_id,
        limit + 1,
        after,
    )
    .await
    .map_err(|error| collaboration_error(error, "collaboration.list"))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last().map(|row| row.id.to_string())
    } else {
        None
    };
    Ok(Page {
        items: rows.iter().map(request_view).collect(),
        next_cursor,
    })
}

/// Open one thread on a card or an approval.
#[crate::action(
    name = "messages.open_thread",
    version = 1,
    kind = "internal",
    scopes = ["messages:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn messages_open_thread(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OpenThreadIn,
) -> Result<MessageThreadOut, ActionError> {
    let row = store::collaboration::message_thread_open_tx(
        &mut *tx,
        ctx.tenant,
        &NewMessageThread {
            subject_kind: input.subject_kind.trim().to_owned(),
            subject_id: input.subject_id,
            position_id: input.position_id,
        },
    )
    .await
    .map_err(|error| collaboration_error(error, "messages.open_thread"))?;
    Ok(thread_view(&row))
}

/// Post one seat-addressed note.
#[crate::action(
    name = "messages.post",
    version = 1,
    kind = "internal",
    scopes = ["messages:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn messages_post(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MessagePostIn,
) -> Result<NoteOut, ActionError> {
    let action = "messages.post";
    let intent = input.intent.trim();
    if !matches!(intent, "inform" | "ask" | "answer" | "notify") {
        return Err(invalid(
            "intent",
            "invalid_value",
            "must be inform, ask, answer or notify",
        ));
    }
    if input.body.trim().is_empty() {
        return Err(invalid("body", "required", "must not be empty"));
    }
    // A caller who names neither a seat nor a user speaks as themselves; a seat send is
    // attributed to the seat's holder by the store.
    let from_user_id = match (input.from_position_id, input.from_user_id) {
        (None, None) => Some(ctx.actor_id),
        (_, user) => user,
    };
    // A studio comment names its timeline; resolve it in the caller's tenant before the note is
    // written, so a foreign or non-timeline document id is the studio's typed 404 (§9.4/§9.5).
    let meta = match &input.meta {
        None => serde_json::json!({}),
        Some(meta) => {
            if let Some(studio) = &meta.studio {
                let document =
                    store::document::get_document_tx(&mut *tx, ctx.tenant, studio.document_id)
                        .await
                        .map_err(|error| crate::documents::document_error(error, action))?
                        .ok_or_else(|| ActionError::resource_not_found("such timeline"))?;
                if document.category.as_deref() != Some(crate::studio::timeline::TIMELINE_CATEGORY)
                    || document.status != "active"
                {
                    return Err(ActionError::resource_not_found("such timeline"));
                }
            }
            serde_json::to_value(meta).map_err(|_| ActionError::internal())?
        }
    };
    let row = store::collaboration::message_post_tx(
        &mut *tx,
        ctx.tenant,
        &NewNote {
            from_position_id: input.from_position_id,
            from_user_id,
            to_position_id: input.to_position_id,
            thread_id: input.thread_id,
            intent: intent.to_owned(),
            body: input.body,
            meta,
        },
    )
    .await
    .map_err(|error| collaboration_error(error, action))?;
    Ok(note_view(&row))
}

/// List threads, or one thread's notes when a note filter is named.
#[crate::action(
    name = "messages.list",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn messages_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MessagesListIn,
) -> Result<MessagesListOut, ActionError> {
    let action = "messages.list";
    if input.subject_id.is_some() && input.subject_kind.is_none() {
        return Err(invalid(
            "subject_kind",
            "required",
            "subject_id requires subject_kind",
        ));
    }
    if let Some(status) = input.status.as_deref()
        && !matches!(status, "open" | "resolved" | "closed")
    {
        return Err(invalid(
            "status",
            "invalid_value",
            "must be open, resolved or closed",
        ));
    }
    // The cursor is a bare row id of the active mode: a thread id in the thread list, a note id
    // when a note filter named a log. It only continues the mode that issued it.
    let limit = store::actions::clamp_limit(input.page.limit);
    let after = match input.page.cursor.as_deref() {
        None => None,
        Some(cursor) => Some(
            Uuid::parse_str(cursor)
                .map_err(|_| cursor_error("a messages cursor is a bare row id"))?,
        ),
    };
    // Naming any note filter selects the note mode; otherwise the read is the thread list.
    let notes_mode = input.thread_id.is_some()
        || input.to_position_id.is_some()
        || input.from_position_id.is_some();
    if notes_mode {
        let mut notes = store::collaboration::messages_list_tx(
            &mut *tx,
            ctx.tenant,
            input.to_position_id,
            input.from_position_id,
            input.thread_id,
            limit + 1,
            after,
        )
        .await
        .map_err(|error| collaboration_error(error, action))?;
        let next_cursor = if notes.len() as i64 > limit {
            notes.pop();
            notes.last().map(|row| row.id.to_string())
        } else {
            None
        };
        return Ok(MessagesListOut {
            threads: Vec::new(),
            messages: notes.iter().map(note_view).collect(),
            next_cursor,
        });
    }
    // `include_closed` widens the default open-only list to every status; an explicit `status`
    // is the caller's own narrowing and wins.
    let status = match input.status.as_deref() {
        Some(status) => Some(status),
        None if input.include_closed => None,
        None => Some("open"),
    };
    let subject_kind = input.subject_kind.as_deref().map(str::trim);
    let mut threads = store::collaboration::message_threads_list_tx(
        &mut *tx,
        ctx.tenant,
        input.position_id,
        status,
        subject_kind,
        input.subject_id,
        None,
        None,
        limit + 1,
        after,
    )
    .await
    .map_err(|error| collaboration_error(error, action))?;
    let next_cursor = if threads.len() as i64 > limit {
        threads.pop();
        threads.last().map(|row| row.id.to_string())
    } else {
        None
    };
    Ok(MessagesListOut {
        threads: threads.iter().map(thread_view).collect(),
        messages: Vec::new(),
        next_cursor,
    })
}

/// Resolve one thread into a card or an approval.
#[crate::action(
    name = "messages.resolve",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn messages_resolve(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MessageResolveIn,
) -> Result<MessageThreadOut, ActionError> {
    let row = store::collaboration::message_thread_resolve_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        input.resolution_kind.as_deref(),
        input.resolution_id,
        input.resolved_by_position_id,
    )
    .await
    .map_err(|error| collaboration_error(error, "messages.resolve"))?;
    Ok(thread_view(&row))
}

/// One seat's position queue: every live card the seat holds.
#[crate::action(
    name = "queues.position",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn queues_position(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: QueuePositionIn,
) -> Result<Vec<QueueOut>, ActionError> {
    let rows = store::collaboration::position_queue_tx(&mut *tx, ctx.tenant, input.position_id)
        .await
        .map_err(|error| collaboration_error(error, "queues.position"))?;
    Ok(rows.iter().map(queue_view).collect())
}

/// One seat's working set: the position queue, leased or live-run only.
#[crate::action(
    name = "queues.working_set",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn queues_working_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: QueueWorkingSetIn,
) -> Result<Vec<QueueOut>, ActionError> {
    let rows = store::collaboration::working_set_tx(&mut *tx, ctx.tenant, input.position_id)
        .await
        .map_err(|error| collaboration_error(error, "queues.working_set"))?;
    Ok(rows.iter().map(queue_view).collect())
}

/// One team's queue over the command chain, with the R/A overlay.
#[crate::action(
    name = "queues.team",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn queues_team(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: QueueTeamIn,
) -> Result<Vec<QueueOut>, ActionError> {
    let rows = store::collaboration::team_queue_tx(
        &mut *tx,
        ctx.tenant,
        input.team_root_id,
        input.include_vacant,
    )
    .await
    .map_err(|error| collaboration_error(error, "queues.team"))?;
    Ok(rows.iter().map(queue_view).collect())
}
