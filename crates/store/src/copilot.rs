//! Conversations, turns and copilot proposals (S10).
//!
//! Three rules shape this module:
//!
//! 1. **`seq` is allocated under the conversation row's lock.** `append_turn_tx` takes
//!    `SELECT … FOR UPDATE` on `conversation` before reading `MAX(seq)`, so two concurrent appends
//!    serialize on one row instead of racing the `uq (conversation_id, seq)` index. The index is the
//!    backstop; the lock is why the happy path never hits it.
//! 2. **A terminal turn is immutable.** `finish_turn_tx` updates only `meta->>'status' = 'streaming'`
//!    and returns `None` otherwise — a late writer is a no-op, not a second outcome (S10 trap 4).
//! 3. **External submissions are idempotent on their natural keys.** `upsert_external_conversation_tx`
//!    conflicts on `(tenant_id, external_id)` (the tenant partial unique index);
//!    `import_turns_tx` conflicts on `(conversation_id, seq)`, replaying identical content and
//!    refusing different content under the conversation row's lock (conveyor#2568).
//!
//! Proposals are `approval` rows (`kind = 'copilot.action'`), not a table of their own (S10-D2). The
//! claim is a conditional `UPDATE … RETURNING` whose lease makes a killed worker's claim reclaimable;
//! the idempotency key `proposal:<approval_id>` makes the re-Invocation safe.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::executor::INTERNAL_AGENT;
use conveyor_domain::organisation::{ReleaseAnatomy, parse_release_anatomy};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::organisation::{
    BindingRow, OrganisationStoreError, job_binding_get_tx, job_bindings_list_tx,
};
use crate::parent::{Parent, ParentError, ensure_optional_parent_tx, ensure_parent_tx};

/// The columns every `Turn` row carries.
pub const TURN_COLUMNS: &str = "id, tenant_id, conversation_id, seq, role, body, meta, trace_id, \
                                created_at, updated_at";

/// The columns every `Conversation` row carries.
pub const CONVERSATION_COLUMNS: &str = "id, tenant_id, user_id, project_id, subject_kind, \
                                        subject_id, position_id, title, status, external_id, \
                                        channel, external_customer_ref, meta, created_at, \
                                        updated_at";

/// One `conversation` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct Conversation {
    /// Primary key.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// The person the conversation belongs to.
    pub user_id: Option<Uuid>,
    /// The project it discusses, when there is one.
    pub project_id: Option<Uuid>,
    /// The kind of row the conversation is anchored to, when it has a subject
    /// (`project`, `programme`, `portfolio`, `card`, `approval`, `meeting`, `project_request`).
    pub subject_kind: Option<String>,
    /// The subject row id; set exactly when `subject_kind` is set.
    pub subject_id: Option<Uuid>,
    /// The seat the conversation is bound to; `None` uses the generic copilot path.
    pub position_id: Option<Uuid>,
    /// Display title; `''` until something sets it.
    pub title: String,
    /// `active` or `archived`.
    pub status: String,
    /// The caller's conversation identifier; `None` for copilot conversations.
    pub external_id: Option<String>,
    /// Source channel (`copilot` for the copilot; the caller's channel for external rows).
    pub channel: String,
    /// The caller's customer/visitor reference, when it supplied one.
    pub external_customer_ref: Option<String>,
    /// Free metadata supplied by the external front end.
    pub meta: Value,
    /// Creation time.
    pub created_at: DateTime<Utc>,
    /// Last activity.
    pub updated_at: DateTime<Utc>,
}

/// One `conversation_turn` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct Turn {
    /// Primary key.
    pub id: Uuid,
    /// Owning tenant.
    pub tenant_id: Uuid,
    /// The conversation it belongs to.
    pub conversation_id: Uuid,
    /// Position inside the conversation; unique per conversation.
    pub seq: i32,
    /// `user`, `assistant` or `system`.
    pub role: String,
    /// The message text.
    pub body: String,
    /// The turn record (S10 §5.4).
    pub meta: Value,
    /// Trace id inherited from the request.
    pub trace_id: Option<String>,
    /// Insertion time.
    pub created_at: DateTime<Utc>,
    /// Last update (the terminal update, or the reaper's).
    pub updated_at: DateTime<Utc>,
}

/// A conversation to create.
#[derive(Clone, Debug)]
pub struct NewConversation {
    /// The person it belongs to.
    pub user_id: Option<Uuid>,
    /// The project it discusses.
    pub project_id: Option<Uuid>,
    /// The kind of subject row the conversation is anchored to, set only with `subject_id`.
    pub subject_kind: Option<String>,
    /// The subject row id, set only with `subject_kind`.
    pub subject_id: Option<Uuid>,
    /// The seat the conversation is bound to; refused unless it resolves as a conversational
    /// seat.
    pub position_id: Option<Uuid>,
    /// Display title.
    pub title: String,
}

impl NewConversation {
    /// A conversation with no project, no subject, no seat and no title.
    pub fn new(user_id: Option<Uuid>) -> Self {
        Self {
            user_id,
            project_id: None,
            subject_kind: None,
            subject_id: None,
            position_id: None,
            title: String::new(),
        }
    }
}

/// An external conversation to upsert by its caller-owned identifier.
#[derive(Clone, Debug)]
pub struct UpsertExternalConversation {
    /// The caller's conversation identifier; unique per tenant.
    pub external_id: String,
    /// The source channel (`web_chat`, `chat`, …).
    pub channel: String,
    /// Display title; `None` keeps the stored title.
    pub title: Option<String>,
    /// The caller's customer/visitor reference; `None` keeps the stored reference.
    pub external_customer_ref: Option<String>,
    /// Metadata object; `None` keeps the stored metadata.
    pub meta: Option<Value>,
}

/// One imported turn.
#[derive(Clone, Debug)]
pub struct ImportTurn {
    /// Position inside the conversation; unique per conversation.
    pub seq: i32,
    /// `user`, `assistant` or `system`.
    pub role: String,
    /// The message text.
    pub body: String,
    /// The turn record.
    pub meta: Value,
    /// Trace id, when the source carried one.
    pub trace_id: Option<String>,
}

/// The result of importing a batch of turns.
#[derive(Clone, Debug)]
pub struct ImportedTurns {
    /// The conversation after the import.
    pub conversation: Conversation,
    /// How many turns were inserted by this call.
    pub inserted: i64,
    /// How many turns already existed with identical content.
    pub replayed: i64,
    /// The requested turns in ascending `seq` order.
    pub turns: Vec<Turn>,
}

/// A turn to append.
#[derive(Clone, Debug)]
pub struct NewTurn {
    /// The conversation it belongs to.
    pub conversation_id: Uuid,
    /// `user`, `assistant` or `system`.
    pub role: String,
    /// The message text.
    pub body: String,
    /// The turn record; `{"status":"streaming"}` for an assistant turn inserted at start.
    pub meta: Value,
    /// Trace id inherited from the request.
    pub trace_id: Option<String>,
}

/// The closed vocabulary of conversation subject kinds (migrations 0223 and 0241).
pub const SUBJECT_KINDS: [&str; 8] = [
    "project",
    "programme",
    "portfolio",
    "card",
    "approval",
    "meeting",
    "project_request",
    "authoring_intake",
];

/// True when `kind` is one of the eight conversation subject kinds.
pub fn is_valid_subject_kind(kind: &str) -> bool {
    SUBJECT_KINDS.contains(&kind)
}

/// The `Parent` whitelist variant for a subject kind that has one.
fn subject_parent(kind: &str) -> Option<Parent> {
    match kind {
        "project" => Some(Parent::Project),
        "programme" => Some(Parent::Programme),
        "card" => Some(Parent::Card),
        "approval" => Some(Parent::Approval),
        _ => None,
    }
}

/// The static table name for a subject kind the `Parent` whitelist does not carry.
fn subject_table(kind: &str) -> Option<&'static str> {
    match kind {
        "portfolio" => Some("portfolio"),
        "meeting" => Some("meeting"),
        "project_request" => Some("project_request"),
        "authoring_intake" => Some("authoring_intake"),
        _ => None,
    }
}

/// The scope a seat serves: the position row's `scope_kind` and its typed scope row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConversationScope {
    /// `tenant | department | portfolio | value_stream | programme | tranche | project | team |
    /// work_package | capability`.
    pub kind: String,
    /// The scope row id; `None` for a tenant seat.
    pub id: Option<Uuid>,
}

/// One askable agent: an active position holding a conversational binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConversationAgent {
    /// The position (seat) id.
    pub position_id: Uuid,
    /// The position's display title.
    pub title: String,
    /// The job catalogue key the binding's job carries.
    pub job_key: String,
    /// The scope the position serves.
    pub scope: ConversationScope,
}

/// Why a position cannot serve as a conversation seat.
#[derive(Debug, thiserror::Error)]
pub enum SeatError {
    /// No such position exists in this tenant (`seat_not_found`).
    #[error("seat_not_found: no position {position_id} exists in this tenant")]
    NotFound {
        /// The requested position.
        position_id: Uuid,
    },
    /// The position exists but is not `open` or `active` (closed), has no active binding, its
    /// release anatomy is unusable, or its capability agent is missing or not active
    /// (`seat_not_bound`).
    #[error(
        "seat_not_bound: position {position_id} has no active conversational job binding: {detail}"
    )]
    NotBound {
        /// The position.
        position_id: Uuid,
        /// What was missing or unusable.
        detail: String,
    },
    /// The bound executor is not a conversational internal agent (`seat_not_conversational`).
    #[error(
        "seat_not_conversational: position {position_id} is bound to executor kind \
         {executor_kind:?}, not an internal_agent"
    )]
    NotConversational {
        /// The position.
        position_id: Uuid,
        /// The executor kind the binding declares.
        executor_kind: String,
    },
    /// More than one active binding names the seat's job; the seat cannot pick one
    /// (`seat_ambiguous`).
    #[error("seat_ambiguous: position {position_id} has more than one active job binding")]
    Ambiguous {
        /// The position.
        position_id: Uuid,
    },
    /// The database refused the lookup.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl SeatError {
    /// The stable refusal code the API layer maps (`seat_not_found`, `seat_not_bound`, …).
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotFound { .. } => "seat_not_found",
            Self::NotBound { .. } => "seat_not_bound",
            Self::NotConversational { .. } => "seat_not_conversational",
            Self::Ambiguous { .. } => "seat_ambiguous",
            Self::Database(_) => "database_error",
        }
    }
}

/// A resolved conversational seat: the position, its active binding and release pin, the agent
/// configuration and the parsed release anatomy — everything the seat turn compiler needs.
#[derive(Clone, Debug)]
pub struct ConversationSeat {
    /// The seat's position id.
    pub position_id: Uuid,
    /// The position's display title.
    pub position_title: String,
    /// The bound job's catalogue key.
    pub job_key: String,
    /// The scope the position serves.
    pub scope: ConversationScope,
    /// The active binding id.
    pub binding_id: Uuid,
    /// The release row the binding pins.
    pub release_id: Uuid,
    /// The release hash the binding pins.
    pub release_hash: String,
    /// The parsed release anatomy (model/recipe pins, grants, limits, charter, authority).
    pub release_anatomy: ReleaseAnatomy,
    /// The binding's executor kind; a conversational seat is always `internal_agent`.
    pub executor_kind: String,
    /// The capability the binding narrows, when it names one.
    pub capability_id: Option<Uuid>,
    /// The bound capability agent id.
    pub capability_agent_id: Uuid,
    /// The agent's capability row id.
    pub agent_capability_id: Uuid,
    /// The agent's key (`capability_agent.key`).
    pub agent_key: String,
    /// The agent's configured model reference.
    pub agent_model_ref: String,
    /// The agent's configured prompt reference, when it has one.
    pub agent_prompt_ref: Option<String>,
    /// `capability_agent.params.role`, the agent's role perspective, when present.
    pub agent_role: Option<String>,
    /// The agent's full configuration params.
    pub agent_params: Value,
    /// The actions the agent allows.
    pub allowed_actions: Vec<String>,
    /// The agent's iteration cap.
    pub max_iterations: i32,
    /// The agent's timeout cap in seconds.
    pub timeout_secs: i32,
}

impl ConversationSeat {
    /// The prompt the turn compiles: the release's recipe when pinned, else the agent's row.
    pub fn effective_prompt_ref(&self) -> Option<&str> {
        self.release_anatomy
            .effective_prompt_ref(self.agent_prompt_ref.as_deref())
    }

    /// The model the turn calls: the release's pin when present, else the agent's row.
    pub fn effective_model_ref(&self) -> &str {
        self.release_anatomy
            .effective_model_ref(self.agent_model_ref.as_str())
    }
}

/// The default page size for [`list_conversations_tx`].
pub const DEFAULT_CONVERSATION_LIMIT: i64 = 50;

/// The largest page [`list_conversations_tx`] returns.
pub const MAX_CONVERSATION_LIMIT: i64 = 200;

/// Keyset cursor for [`list_conversations_tx`]: the last `(updated_at, id)` of the previous
/// page, ordered newest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConversationCursor {
    /// The row's last activity.
    pub updated_at: DateTime<Utc>,
    /// The row id (the tie-breaker).
    pub id: Uuid,
}

/// What [`list_conversations_tx`] should match.
#[derive(Clone, Debug, Default)]
pub struct ConversationFilter<'a> {
    /// Only conversations anchored to this subject kind.
    pub subject_kind: Option<&'a str>,
    /// Only conversations anchored to this subject row id.
    pub subject_id: Option<Uuid>,
    /// Only conversations bound to this seat position.
    pub position_id: Option<Uuid>,
    /// Only conversations belonging to this user.
    pub user_id: Option<Uuid>,
    /// Only conversations strictly older than this cursor.
    pub before: Option<ConversationCursor>,
    /// Page size; `None` uses [`DEFAULT_CONVERSATION_LIMIT`], clamped to
    /// `1..=MAX_CONVERSATION_LIMIT`.
    pub limit: Option<i64>,
}

/// Why a conversation/turn operation failed.
#[derive(Debug, thiserror::Error)]
pub enum CopilotStoreError {
    /// No such conversation in this tenant.
    #[error("the conversation does not exist in this tenant")]
    ConversationNotFound,
    /// No such turn in this tenant.
    #[error("the turn does not exist in this tenant")]
    TurnNotFound,
    /// A turn may not be appended to an archived conversation.
    #[error("conversation {0} is archived; no turn may be appended")]
    Archived(Uuid),
    /// A turn at this seq already exists with different content.
    #[error("turn seq {seq} already exists with different content")]
    TurnConflict {
        /// The colliding position.
        seq: i32,
    },
    /// A stored vocabulary value no longer parses.
    #[error("the database holds {what} = {value:?}, which the domain does not know")]
    Vocabulary {
        /// The column's meaning.
        what: &'static str,
        /// The stored value.
        value: String,
    },
    /// A referenced parent (`user_id`, `project_id`) does not exist in this tenant.
    #[error(transparent)]
    Parent(#[from] ParentError),
    /// A conversation subject is incomplete, unknown, or does not resolve in this tenant
    /// (`conversation_invalid_subject`).
    #[error("conversation_invalid_subject: {detail}")]
    InvalidSubject {
        /// Why the subject was refused.
        detail: String,
    },
    /// A conversation's seat is not receivable: the position is missing, unbound or not a
    /// conversational internal agent (`seat_not_found`, `seat_not_bound`,
    /// `seat_not_conversational`, `seat_ambiguous`).
    #[error(transparent)]
    SeatNotReceivable(SeatError),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl From<SeatError> for CopilotStoreError {
    fn from(error: SeatError) -> Self {
        match error {
            SeatError::Database(error) => Self::Database(error),
            other => Self::SeatNotReceivable(other),
        }
    }
}

/// Insert a conversation inside the caller's scoped transaction.
///
/// Both optional parents are resolved in the caller's tenant first (CONTRACT §2): a cross-tenant
/// `project_id` is a store error, not an FK acceptance. A subject (`subject_kind` + `subject_id`)
/// is a closed-kind pair that must resolve in the caller's tenant; a `position_id` must resolve
/// as a conversational seat, so an unbound or procedure seat is refused at create time.
pub async fn insert_conversation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewConversation,
) -> Result<Conversation, CopilotStoreError> {
    ensure_optional_parent_tx(conn, tenant, Parent::AppUser, input.user_id).await?;
    ensure_optional_parent_tx(conn, tenant, Parent::Project, input.project_id).await?;
    ensure_subject_pair_tx(
        conn,
        tenant,
        input.subject_kind.as_deref(),
        input.subject_id,
    )
    .await?;
    if let Some(position_id) = input.position_id {
        resolve_conversation_seat_tx(&mut *conn, tenant, position_id).await?;
    }
    let sql = format!(
        "INSERT INTO conversation
             (tenant_id, user_id, project_id, subject_kind, subject_id, position_id, title)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {CONVERSATION_COLUMNS}"
    );
    let row: Conversation = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.user_id)
        .bind(input.project_id)
        .bind(input.subject_kind.as_deref())
        .bind(input.subject_id)
        .bind(input.position_id)
        .bind(&input.title)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Validate the optional `(subject_kind, subject_id)` pair and resolve the subject row.
async fn ensure_subject_pair_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject_kind: Option<&str>,
    subject_id: Option<Uuid>,
) -> Result<(), CopilotStoreError> {
    match (subject_kind, subject_id) {
        (None, None) => Ok(()),
        (Some(kind), Some(id)) => ensure_subject_tx(conn, tenant, kind, id).await,
        (Some(_), None) => Err(CopilotStoreError::InvalidSubject {
            detail: "subject_kind requires subject_id".to_owned(),
        }),
        (None, Some(_)) => Err(CopilotStoreError::InvalidSubject {
            detail: "subject_id requires subject_kind".to_owned(),
        }),
    }
}

/// A subject kind is in the closed vocabulary and its row exists in the caller's tenant.
///
/// The subject is polymorphic (no FK), so this is the same polymorphic-resolve rule
/// `message_thread` follows: reuse the `Parent` whitelist where it carries the table, and
/// verify the remaining three tables with an explicit tenant predicate.
async fn ensure_subject_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
    id: Uuid,
) -> Result<(), CopilotStoreError> {
    if !is_valid_subject_kind(kind) {
        return Err(CopilotStoreError::InvalidSubject {
            detail: format!(
                "subject_kind {kind:?} is not one of {}",
                SUBJECT_KINDS.join(", ")
            ),
        });
    }
    if let Some(parent) = subject_parent(kind) {
        return match ensure_parent_tx(conn, tenant, parent, id).await {
            Ok(()) => Ok(()),
            Err(ParentError::NotFound { .. }) => Err(subject_missing(kind, id)),
            Err(ParentError::Database(error)) => Err(CopilotStoreError::Database(error)),
        };
    }
    let Some(table) = subject_table(kind) else {
        return Err(CopilotStoreError::InvalidSubject {
            detail: format!("subject_kind {kind:?} has no resolvable table"),
        });
    };
    let sql = format!("SELECT EXISTS (SELECT 1 FROM {table} WHERE tenant_id = $1 AND id = $2)");
    let exists: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    if exists {
        Ok(())
    } else {
        Err(subject_missing(kind, id))
    }
}

fn subject_missing(kind: &str, id: Uuid) -> CopilotStoreError {
    CopilotStoreError::InvalidSubject {
        detail: format!("the subject {kind} {id} does not exist in this tenant"),
    }
}

/// Create or update an externally sourced conversation by `(tenant_id, external_id)`.
///
/// An identical replay is a true no-op: the guarded `DO UPDATE ... WHERE` changes nothing, so the
/// CTE's fallback SELECT returns the existing row with its fields and `updated_at` unchanged and
/// the same id. `title`, `external_customer_ref` and `meta` update only when supplied; `channel`
/// is always set from the call. The partial unique index `conversation_tenant_external_id_key` is
/// the conflict target, so concurrent upserts serialize on the one row instead of creating
/// duplicates.
pub async fn upsert_external_conversation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &UpsertExternalConversation,
) -> Result<Conversation, CopilotStoreError> {
    let sql = format!(
        "WITH upserted AS (
             INSERT INTO conversation
                 (tenant_id, external_id, title, channel, external_customer_ref, meta)
             VALUES ($1, $2, COALESCE($3::text, ''), $4, $5::text,
                     COALESCE($6::jsonb, '{{}}'::jsonb))
             ON CONFLICT (tenant_id, external_id) WHERE external_id IS NOT NULL
             DO UPDATE SET
                 title = COALESCE($3::text, conversation.title),
                 channel = $4,
                 external_customer_ref = COALESCE($5::text, conversation.external_customer_ref),
                 meta = COALESCE($6::jsonb, conversation.meta),
                 updated_at = now()
             WHERE conversation.title IS DISTINCT FROM COALESCE($3::text, conversation.title)
                OR conversation.channel IS DISTINCT FROM $4
                OR conversation.external_customer_ref IS DISTINCT FROM
                   COALESCE($5::text, conversation.external_customer_ref)
                OR conversation.meta IS DISTINCT FROM COALESCE($6::jsonb, conversation.meta)
             RETURNING {CONVERSATION_COLUMNS}
         )
         SELECT {CONVERSATION_COLUMNS} FROM upserted
         UNION ALL
         SELECT {CONVERSATION_COLUMNS} FROM conversation
          WHERE tenant_id = $1 AND external_id = $2
            AND NOT EXISTS (SELECT 1 FROM upserted)
         LIMIT 1"
    );
    let row: Option<Conversation> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.external_id)
        .bind(input.title.as_deref())
        .bind(&input.channel)
        .bind(input.external_customer_ref.as_deref())
        .bind(input.meta.as_ref())
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(row) = row {
        return Ok(row);
    }
    // The guarded conflict update skipped a concurrent identical insert that was not in this
    // statement's snapshot; a fresh statement sees the committed row.
    let select_sql = format!(
        "SELECT {CONVERSATION_COLUMNS} FROM conversation
          WHERE tenant_id = $1 AND external_id = $2"
    );
    let row: Conversation = sqlx::query_as(sqlx::AssertSqlSafe(select_sql))
        .bind(tenant.as_uuid())
        .bind(&input.external_id)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one conversation by its caller-owned external identifier in this tenant.
pub async fn conversation_by_external_id(
    conn: &mut PgConnection,
    tenant: TenantId,
    external_id: &str,
) -> Result<Option<Conversation>, CopilotStoreError> {
    let sql = format!(
        "SELECT {CONVERSATION_COLUMNS} FROM conversation
          WHERE tenant_id = $1 AND external_id = $2"
    );
    let row: Option<Conversation> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(external_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Import a batch of turns idempotently on `(conversation_id, seq)`.
///
/// The conversation row is locked first, which serializes against `append_turn_tx` and any
/// concurrent import; a turn whose `(conversation_id, seq)` already exists with identical
/// `role`/`body`/`meta`/`trace_id` is a replay and writes nothing. A turn with the same `seq` but
/// different content is `TurnConflict` and aborts the transaction, so a batch is all-or-nothing.
/// The caller passes the batch in ascending unique `seq` order (the action validates and sorts);
/// newly inserted turns are metered exactly as `append_turn_tx` meters copilot turns.
pub async fn import_turns_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
    turns: &[ImportTurn],
) -> Result<ImportedTurns, CopilotStoreError> {
    let lock_sql = format!(
        "SELECT {CONVERSATION_COLUMNS} FROM conversation
          WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let locked: Option<Conversation> = sqlx::query_as(sqlx::AssertSqlSafe(lock_sql))
        .bind(tenant.as_uuid())
        .bind(conversation_id)
        .fetch_optional(&mut *conn)
        .await?;
    let Some(mut conversation) = locked else {
        return Err(CopilotStoreError::ConversationNotFound);
    };
    if conversation.status == "archived" {
        return Err(CopilotStoreError::Archived(conversation_id));
    }

    let mut ordered: Vec<&ImportTurn> = turns.iter().collect();
    ordered.sort_by_key(|turn| turn.seq);
    let mut inserted = 0i64;
    let mut replayed = 0i64;
    let mut out = Vec::with_capacity(ordered.len());
    for turn in ordered {
        let existing_sql = format!(
            "SELECT {TURN_COLUMNS} FROM conversation_turn
              WHERE tenant_id = $1 AND conversation_id = $2 AND seq = $3 FOR UPDATE"
        );
        let existing: Option<Turn> = sqlx::query_as(sqlx::AssertSqlSafe(existing_sql))
            .bind(tenant.as_uuid())
            .bind(conversation_id)
            .bind(turn.seq)
            .fetch_optional(&mut *conn)
            .await?;
        if let Some(existing) = existing {
            if existing.role == turn.role
                && existing.body == turn.body
                && existing.meta == turn.meta
                && existing.trace_id == turn.trace_id
            {
                replayed += 1;
                out.push(existing);
                continue;
            }
            return Err(CopilotStoreError::TurnConflict { seq: turn.seq });
        }
        let insert_sql = format!(
            "INSERT INTO conversation_turn
                 (tenant_id, conversation_id, seq, role, body, meta, trace_id)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             RETURNING {TURN_COLUMNS}"
        );
        let row: Turn = sqlx::query_as(sqlx::AssertSqlSafe(insert_sql))
            .bind(tenant.as_uuid())
            .bind(conversation_id)
            .bind(turn.seq)
            .bind(&turn.role)
            .bind(&turn.body)
            .bind(&turn.meta)
            .bind(&turn.trace_id)
            .fetch_one(&mut *conn)
            .await?;
        // #2443 P1: an imported turn is a conversation turn, so it joins the usage ledger once.
        crate::usage::record_usage_tx(
            &mut *conn,
            tenant,
            crate::usage::TURN,
            &row.id.to_string(),
            1,
        )
        .await?;
        inserted += 1;
        out.push(row);
    }
    if inserted > 0 {
        let touch_sql = format!(
            "UPDATE conversation SET updated_at = now()
              WHERE tenant_id = $1 AND id = $2
              RETURNING {CONVERSATION_COLUMNS}"
        );
        conversation = sqlx::query_as(sqlx::AssertSqlSafe(touch_sql))
            .bind(tenant.as_uuid())
            .bind(conversation_id)
            .fetch_one(&mut *conn)
            .await?;
    }
    Ok(ImportedTurns {
        conversation,
        inserted,
        replayed,
        turns: out,
    })
}

/// Read one conversation in this tenant.
pub async fn conversation(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<Conversation>, CopilotStoreError> {
    let sql =
        format!("SELECT {CONVERSATION_COLUMNS} FROM conversation WHERE tenant_id = $1 AND id = $2");
    let row: Option<Conversation> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// List conversations newest first (`updated_at DESC, id DESC`), optionally filtered by subject,
/// seat and owner.
///
/// Page size defaults to [`DEFAULT_CONVERSATION_LIMIT`] and is clamped to
/// `1..=MAX_CONVERSATION_LIMIT`; pass the last row's `(updated_at, id)` as
/// [`ConversationFilter::before`] for the next page.
pub async fn list_conversations_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    filter: &ConversationFilter<'_>,
) -> Result<Vec<Conversation>, CopilotStoreError> {
    let limit = filter
        .limit
        .unwrap_or(DEFAULT_CONVERSATION_LIMIT)
        .clamp(1, MAX_CONVERSATION_LIMIT);
    let sql = format!(
        "SELECT {CONVERSATION_COLUMNS} FROM conversation
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR subject_kind = $2)
            AND ($3::uuid IS NULL OR subject_id = $3)
            AND ($4::uuid IS NULL OR position_id = $4)
            AND ($5::uuid IS NULL OR user_id = $5)
            AND ($6::timestamptz IS NULL
                 OR (updated_at, id) < ($6::timestamptz, $7::uuid))
          ORDER BY updated_at DESC, id DESC
          LIMIT $8"
    );
    let rows: Vec<Conversation> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(filter.subject_kind)
        .bind(filter.subject_id)
        .bind(filter.position_id)
        .bind(filter.user_id)
        .bind(filter.before.map(|cursor| cursor.updated_at))
        .bind(filter.before.map(|cursor| cursor.id))
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// The `capability_agent` columns a conversational seat carries to the turn compiler.
#[derive(sqlx::FromRow)]
struct SeatAgentRow {
    id: Uuid,
    capability_id: Uuid,
    key: String,
    status: String,
    model_ref: String,
    prompt_ref: Option<String>,
    params: Value,
    allowed_actions: Vec<String>,
    max_iterations: i32,
    timeout_secs: i32,
}

/// Resolve a position into a conversational seat: its active binding, pinned release anatomy and
/// capability agent.
///
/// Refusals are distinct: [`SeatError::NotFound`] when the position is absent from the tenant,
/// [`SeatError::NotBound`] when its status is not `open` or `active` (a closed position is
/// refused — the detail names the position id and its status), it has no active binding, its
/// release anatomy is unusable, its capability agent is missing or its `capability_agent.status`
/// is not `active` (draft or retired — the detail names the agent id and status),
/// [`SeatError::NotConversational`] when the binding's executor is not an `internal_agent`, and
/// [`SeatError::Ambiguous`] when the seat names only a job and more than one active binding
/// exists for it. `None` is never used to mean both "no seat" and "ambiguous".
pub async fn resolve_conversation_seat_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position_id: Uuid,
) -> Result<ConversationSeat, SeatError> {
    let position = match crate::positions::position_get_tx(&mut *conn, tenant, position_id).await {
        Ok(row) => row,
        Err(crate::positions::PositionStoreError::NotFound(_)) => {
            return Err(SeatError::NotFound { position_id });
        }
        Err(crate::positions::PositionStoreError::Database(error)) => {
            return Err(SeatError::Database(error));
        }
        Err(other) => {
            return Err(SeatError::NotBound {
                position_id,
                detail: other.to_string(),
            });
        }
    };
    if position.status != "open" && position.status != "active" {
        return Err(SeatError::NotBound {
            position_id,
            detail: format!(
                "position {position_id} is {}, not open or active",
                position.status
            ),
        });
    }

    let binding =
        active_binding_for_position_tx(&mut *conn, tenant, &position, position_id).await?;

    if binding.executor_kind != INTERNAL_AGENT {
        return Err(SeatError::NotConversational {
            position_id,
            executor_kind: binding.executor_kind,
        });
    }
    let release_anatomy =
        parse_release_anatomy(&binding.release_snapshot).map_err(|error| SeatError::NotBound {
            position_id,
            detail: format!("the binding's release anatomy is unusable: {error}"),
        })?;
    if let Some(declared) = release_anatomy.executor_kind.as_ref()
        && declared.as_str() != INTERNAL_AGENT
    {
        return Err(SeatError::NotConversational {
            position_id,
            executor_kind: declared.as_str().to_owned(),
        });
    }

    let job_key: Option<String> =
        sqlx::query_scalar("SELECT job_key FROM job_catalogue WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(binding.job_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some(job_key) = job_key else {
        return Err(SeatError::NotBound {
            position_id,
            detail: format!(
                "the binding's job {} does not exist in this tenant",
                binding.job_id
            ),
        });
    };

    let Some(agent_id) = binding.capability_agent_id else {
        return Err(SeatError::NotBound {
            position_id,
            detail: "the internal_agent binding names no capability agent".to_owned(),
        });
    };
    let agent: Option<SeatAgentRow> = sqlx::query_as(
        "SELECT id, capability_id, key, status, model_ref, prompt_ref, params, allowed_actions, \
                max_iterations, timeout_secs
           FROM capability_agent
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(agent_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(agent) = agent else {
        return Err(SeatError::NotBound {
            position_id,
            detail: format!("capability agent {agent_id} does not exist in this tenant"),
        });
    };
    if agent.status != "active" {
        return Err(SeatError::NotBound {
            position_id,
            detail: format!(
                "capability agent {} is {}, not active",
                agent.id, agent.status
            ),
        });
    }

    let scope = ConversationScope {
        kind: position.scope_kind.clone(),
        id: position.scope_id(),
    };
    let agent_role = agent
        .params
        .get("role")
        .and_then(Value::as_str)
        .map(str::to_owned);
    Ok(ConversationSeat {
        position_id,
        position_title: position.title,
        job_key,
        scope,
        binding_id: binding.id,
        release_id: binding.release_id,
        release_hash: binding.release_hash,
        release_anatomy,
        executor_kind: binding.executor_kind,
        capability_id: binding.capability_id,
        capability_agent_id: agent.id,
        agent_capability_id: agent.capability_id,
        agent_key: agent.key,
        agent_model_ref: agent.model_ref,
        agent_prompt_ref: agent.prompt_ref,
        agent_role,
        agent_params: agent.params,
        allowed_actions: agent.allowed_actions,
        max_iterations: agent.max_iterations,
        timeout_secs: agent.timeout_secs,
    })
}

/// The active binding that serves a position.
///
/// A position's `binding_id` is authoritative when set (and must be `active`). A position that
/// names only a `job_id` resolves its job's single active binding; zero is `seat_not_bound`, more
/// than one is `seat_ambiguous`.
async fn active_binding_for_position_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    position: &crate::positions::PositionRow,
    position_id: Uuid,
) -> Result<BindingRow, SeatError> {
    if let Some(binding_id) = position.binding_id {
        return match job_binding_get_tx(&mut *conn, tenant, binding_id).await {
            Ok(binding) if binding.status == "active" => Ok(binding),
            Ok(binding) => {
                let status = binding.status;
                Err(SeatError::NotBound {
                    position_id,
                    detail: format!("binding {binding_id} is {status}"),
                })
            }
            Err(OrganisationStoreError::NotFound(_)) => Err(SeatError::NotBound {
                position_id,
                detail: format!("binding {binding_id} does not exist in this tenant"),
            }),
            Err(OrganisationStoreError::Database(error)) => Err(SeatError::Database(error)),
            Err(other) => Err(SeatError::NotBound {
                position_id,
                detail: format!("binding {binding_id} could not be read: {other}"),
            }),
        };
    }
    let Some(job_id) = position.job_id else {
        return Err(SeatError::NotBound {
            position_id,
            detail: "the position names no binding or job".to_owned(),
        });
    };
    let bindings = job_bindings_list_tx(&mut *conn, tenant, job_id)
        .await
        .map_err(SeatError::Database)?;
    let mut active = bindings
        .into_iter()
        .filter(|binding| binding.status == "active");
    let Some(binding) = active.next() else {
        return Err(SeatError::NotBound {
            position_id,
            detail: format!("the position's job {job_id} has no active binding"),
        });
    };
    if active.next().is_some() {
        return Err(SeatError::Ambiguous { position_id });
    }
    Ok(binding)
}

/// The tenant's askable agents: live positions (`open` or `active`) that hold a conversational
/// binding.
///
/// The candidate query narrows to positions naming a binding or job; the seat resolver is the
/// authoritative predicate, so the roster never lists a seat the resolver would refuse (a
/// procedure binding, a draft/retired binding, a draft/retired capability agent or an unusable
/// anatomy is skipped).
pub async fn conversational_positions_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<ConversationAgent>, SeatError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT p.id FROM position p
          WHERE p.tenant_id = $1
            AND p.status IN ('open', 'active')
            AND (p.binding_id IS NOT NULL OR p.job_id IS NOT NULL)
          ORDER BY p.created_at, p.id",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    let mut agents = Vec::new();
    for position_id in ids {
        match resolve_conversation_seat_tx(&mut *conn, tenant, position_id).await {
            Ok(seat) => agents.push(ConversationAgent {
                position_id: seat.position_id,
                title: seat.position_title,
                job_key: seat.job_key,
                scope: seat.scope,
            }),
            Err(
                SeatError::NotFound { .. }
                | SeatError::NotBound { .. }
                | SeatError::NotConversational { .. }
                | SeatError::Ambiguous { .. },
            ) => {}
            Err(error @ SeatError::Database(_)) => return Err(error),
        }
    }
    Ok(agents)
}

/// Append one turn, allocating `seq` under the conversation row's lock.
///
/// The lock is the ordering guarantee; `uq (conversation_id, seq)` is the backstop. An archived
/// conversation refuses the append — archiving is a display choice, but a conversation that keeps
/// growing is not archived.
pub async fn append_turn_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewTurn,
) -> Result<Turn, CopilotStoreError> {
    let status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM conversation WHERE tenant_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(input.conversation_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(status) = status else {
        return Err(CopilotStoreError::ConversationNotFound);
    };
    if status == "archived" {
        return Err(CopilotStoreError::Archived(input.conversation_id));
    }
    let seq: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(seq), 0) + 1 FROM conversation_turn
          WHERE tenant_id = $1 AND conversation_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(input.conversation_id)
    .fetch_one(&mut *conn)
    .await?;
    let sql = format!(
        "INSERT INTO conversation_turn (tenant_id, conversation_id, seq, role, body, meta, trace_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {TURN_COLUMNS}"
    );
    let row: Turn = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(input.conversation_id)
        .bind(seq)
        .bind(&input.role)
        .bind(&input.body)
        .bind(&input.meta)
        .bind(&input.trace_id)
        .fetch_one(&mut *conn)
        .await?;
    // #2443 P1: meter the turn in the same transaction. `conversation_turn.id` is the subject, so
    // the existing `(conversation_id, seq)` key plus `usage_event_unit_key` stop a double count.
    crate::usage::record_usage_tx(
        &mut *conn,
        tenant,
        crate::usage::TURN,
        &row.id.to_string(),
        1,
    )
    .await?;
    // Activity: the conversation's own clock is what the user's list sorts on.
    sqlx::query("UPDATE conversation SET updated_at = now() WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(input.conversation_id)
        .execute(&mut *conn)
        .await?;
    Ok(row)
}

/// Find the accepted assistant turn holding `client_turn_id` in one conversation (#3765).
///
/// The partial unique index `conversation_turn_client_key_idx` allows at most one row per
/// `(tenant_id, conversation_id, client_turn_id)`; a failed, refused or interrupted turn has
/// released its key (`client_turn_id = NULL`) and is never returned here.
pub async fn find_turn_by_client_key_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
    client_turn_id: &str,
) -> Result<Option<Turn>, CopilotStoreError> {
    let sql = format!(
        "SELECT {TURN_COLUMNS} FROM conversation_turn
          WHERE tenant_id = $1 AND conversation_id = $2
            AND client_turn_id = $3
          LIMIT 1"
    );
    let row: Option<Turn> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(conversation_id)
        .bind(client_turn_id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// The stored request hash for one turn, when it carries a client turn key.
pub async fn turn_request_hash_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    turn_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    let found: Option<Option<String>> = sqlx::query_scalar(
        "SELECT request_hash FROM conversation_turn WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(turn_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(found.flatten())
}

/// Record the client turn key and request hash on an accepted assistant turn (#3765).
pub async fn set_turn_client_key_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    turn_id: Uuid,
    client_turn_id: &str,
    request_hash: &str,
) -> Result<(), CopilotStoreError> {
    sqlx::query(
        "UPDATE conversation_turn
            SET client_turn_id = $3, request_hash = $4, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(turn_id)
    .bind(client_turn_id)
    .bind(request_hash)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Release the client turn key of a failed, refused or interrupted turn (#3765 P3).
pub async fn release_turn_client_key_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    turn_id: Uuid,
) -> Result<(), CopilotStoreError> {
    sqlx::query(
        "UPDATE conversation_turn
            SET client_turn_id = NULL, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND client_turn_id IS NOT NULL",
    )
    .bind(tenant.as_uuid())
    .bind(turn_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Prune client turn keys on terminal turns older than `older_than_secs` (#3765 P7).
pub async fn prune_turn_client_keys_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    older_than_secs: i64,
) -> Result<u64, CopilotStoreError> {
    let result = sqlx::query(
        "UPDATE conversation_turn
            SET client_turn_id = NULL, updated_at = now()
          WHERE tenant_id = $1
            AND client_turn_id IS NOT NULL
            AND coalesce(meta->>'status', '') <> 'streaming'
            AND updated_at < now() - ($2::bigint * interval '1 second')",
    )
    .bind(tenant.as_uuid())
    .bind(older_than_secs)
    .execute(&mut *conn)
    .await?;
    Ok(result.rows_affected())
}

/// Finish a streaming turn: one terminal `meta`, never a second one.
///
/// `None` means the turn was already terminal (or does not exist in this tenant) — the caller must
/// not write an event in that case, because nothing changed.
pub async fn finish_turn_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    turn_id: Uuid,
    body: &str,
    meta: &Value,
) -> Result<Option<Turn>, CopilotStoreError> {
    let sql = format!(
        "UPDATE conversation_turn
            SET body = $4, meta = $3, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND meta->>'status' = 'streaming'
          RETURNING {TURN_COLUMNS}"
    );
    let row: Option<Turn> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(turn_id)
        .bind(meta)
        .bind(body)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Complete a `proposed` turn once its proposal has executed.
///
/// S10 §7 (b) requires the turn to end `completed` with the executed tool call recorded, so this is
/// the one permitted write to a turn that is already terminal: it is guarded to `status='proposed'`
/// and both writes — the status and the tool call — are one statement. `None` means the turn was not
/// in `proposed` (already completed, or reaped), and the caller must not write a second event.
pub async fn complete_proposed_turn_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    turn_id: Uuid,
    action: &str,
    invocation_id: Uuid,
) -> Result<Option<Turn>, CopilotStoreError> {
    let sql = format!(
        "UPDATE conversation_turn
            SET meta = jsonb_set(
                    jsonb_set(meta, '{{status}}', '\"completed\"'::jsonb),
                    '{{tool_calls}}',
                    coalesce(meta->'tool_calls', '[]'::jsonb)
                      || jsonb_build_array(jsonb_build_object(
                             'action', $3::text,
                             'invocation_id', $4::text,
                             'outcome', 'ok'::text))
                ),
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND meta->>'status' = 'proposed'
          RETURNING {TURN_COLUMNS}"
    );
    let row: Option<Turn> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(turn_id)
        .bind(action)
        .bind(invocation_id.to_string())
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// Read one turn in this tenant.
pub async fn turn(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<Turn>, CopilotStoreError> {
    let sql =
        format!("SELECT {TURN_COLUMNS} FROM conversation_turn WHERE tenant_id = $1 AND id = $2");
    let row: Option<Turn> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row)
}

/// A page of turns, ascending by `seq`, optionally after a cursor.
pub async fn turns_page(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
    after_seq: Option<i32>,
    limit: i64,
) -> Result<Vec<Turn>, CopilotStoreError> {
    let sql = format!(
        "SELECT {TURN_COLUMNS} FROM conversation_turn
          WHERE tenant_id = $1 AND conversation_id = $2
            AND ($3::int IS NULL OR seq > $3)
          ORDER BY seq
          LIMIT $4"
    );
    let rows: Vec<Turn> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(conversation_id)
        .bind(after_seq)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// The most recent turns, returned oldest-first — the model's history window (S10 open question 3:
/// the last 20 turns).
pub async fn recent_turns(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
    limit: i64,
) -> Result<Vec<Turn>, CopilotStoreError> {
    let sql = format!(
        "SELECT {TURN_COLUMNS} FROM (
             SELECT {TURN_COLUMNS} FROM conversation_turn
              WHERE tenant_id = $1 AND conversation_id = $2
              ORDER BY seq DESC
              LIMIT $3
         ) recent
         ORDER BY seq"
    );
    let rows: Vec<Turn> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(conversation_id)
        .bind(limit)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// One copilot proposal as the executor reads it: the status that gates execution and the meta
/// that carries the action, its input and its proposer.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ProposalRow {
    /// The approval id (the proposal id).
    pub id: Uuid,
    /// `pending | approved | rejected | expired | voided`.
    pub status: String,
    /// The proposal document written at creation.
    pub meta: Value,
}

/// Read one copilot proposal in this tenant.
pub async fn proposal(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ProposalRow>, CopilotStoreError> {
    let row: Option<ProposalRow> = sqlx::query_as(
        "SELECT id, status, meta FROM approval
          WHERE tenant_id = $1 AND id = $2 AND kind = 'copilot.action'",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row)
}

/// Claim an approved, unexecuted copilot proposal for execution.
///
/// The lease makes a killed worker's claim reclaimable: a claim older than `lease_secs` may be
/// taken again, and the idempotency key `proposal:<approval_id>` makes the second Invocation a
/// replay instead of a second effect. `None` means somebody else holds a live claim, or the
/// proposal is not approved/unexecuted.
pub async fn claim_proposal_execution_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    lease_secs: i64,
) -> Result<Option<Uuid>, CopilotStoreError> {
    let claimed: Option<Uuid> = sqlx::query_scalar(
        "UPDATE approval
            SET meta = jsonb_set(meta, '{execute_claim_at}', to_jsonb(now())),
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
            AND kind = 'copilot.action' AND status = 'approved'
            AND meta->>'executed_invocation_id' IS NULL
            AND (meta->>'execute_claim_at' IS NULL
                 OR (meta->>'execute_claim_at')::timestamptz
                    < now() - ($3::bigint * interval '1 second'))
          RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .bind(lease_secs)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(claimed)
}

/// Record the invocation that executed a proposal — the step that makes it terminal.
pub async fn record_proposal_execution_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    invocation_id: Uuid,
) -> Result<bool, CopilotStoreError> {
    let done = sqlx::query(
        "UPDATE approval
            SET meta = (meta - 'execute_claim_at')
                       || jsonb_build_object('executed_invocation_id', $3::text,
                                             'executed_at', now()),
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND kind = 'copilot.action'",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .bind(invocation_id.to_string())
    .execute(&mut *conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// The approved proposals the sweep may execute, oldest first.
pub async fn proposals_ready(
    conn: &mut PgConnection,
    tenant: TenantId,
    limit: i64,
) -> Result<Vec<Uuid>, CopilotStoreError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM approval
          WHERE tenant_id = $1 AND kind = 'copilot.action' AND status = 'approved'
            AND meta->>'executed_invocation_id' IS NULL
          ORDER BY updated_at
          LIMIT $2",
    )
    .bind(tenant.as_uuid())
    .bind(limit)
    .fetch_all(&mut *conn)
    .await?;
    Ok(ids)
}

/// Claim stale queued turns for one re-drive: set `queue.redriven = true` and return them.
///
/// A turn accepted with `?mode=async` is re-driven at most once. This claims only turns older than
/// the bound that no live `copilot.turn.drain` job already covers, so a turn being drained (or
/// waiting in the queue) is not claimed here.
pub async fn claim_stale_queued_turns_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    older_than_secs: i64,
) -> Result<Vec<Turn>, CopilotStoreError> {
    let sql = format!(
        "UPDATE conversation_turn t
            SET meta = jsonb_set(t.meta, '{{queue,redriven}}', 'true'::jsonb),
                updated_at = now()
          WHERE t.tenant_id = $1
            AND t.meta->>'status' = 'streaming'
            AND t.meta ? 'queue'
            AND coalesce((t.meta->'queue'->>'redriven')::boolean, false) = false
            AND t.created_at < now() - ($2::bigint * interval '1 second')
            AND NOT EXISTS (
                SELECT 1 FROM job j
                 WHERE j.tenant_id = t.tenant_id
                   AND j.kind = 'copilot.turn.drain'
                   AND j.dedupe_key = 'copilot.turn:' || t.id::text
                   AND j.status IN ('pending', 'running')
            )
          RETURNING {TURN_COLUMNS}"
    );
    let rows: Vec<Turn> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(older_than_secs)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

/// Mark `streaming` turns older than `older_than_secs` as `interrupted`, returning them so the
/// caller can emit each turn's `conversation_turn.created` event in the same transaction.
///
/// A queued turn is interrupted only after its one re-drive has been claimed, and a turn with a
/// live drain job is never interrupted — a long drain is not a crash.
pub async fn reap_streaming_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    older_than_secs: i64,
) -> Result<Vec<Turn>, CopilotStoreError> {
    let sql = format!(
        "UPDATE conversation_turn t
            SET meta = jsonb_set(t.meta, '{{status}}', '\"interrupted\"'::jsonb),
                client_turn_id = NULL,
                updated_at = now()
          WHERE t.tenant_id = $1
            AND t.meta->>'status' = 'streaming'
            AND t.created_at < now() - ($2::bigint * interval '1 second')
            AND (
                NOT (t.meta ? 'queue')
                OR coalesce((t.meta->'queue'->>'redriven')::boolean, false)
            )
            AND NOT EXISTS (
                SELECT 1 FROM job j
                 WHERE j.tenant_id = t.tenant_id
                   AND j.kind = 'copilot.turn.drain'
                   AND j.dedupe_key = 'copilot.turn:' || t.id::text
                   AND j.status IN ('pending', 'running')
            )
          RETURNING {TURN_COLUMNS}"
    );
    let rows: Vec<Turn> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(older_than_secs)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows)
}

// ── S7.2: the asynchronous board question ───────────────────────────────────────────────

/// The standard card type a board question card is born as: the catalogue's `meeting_action`
/// type, the same card type the definition meeting uses for board-async agent work.
pub const ASK_CARD_TYPE_CODE: &str = "meeting_action";

/// The maximum characters a board question body may carry.
///
/// The handoff note (`cards.assign`) is a `work_package_memory` body, whose store rule caps it at
/// [`conveyor_domain::memory::MAX_BODY_CHARS`]. The route refuses an over-long body before any
/// write rather than failing mid-transaction.
pub const ASK_BODY_MAX_CHARS: usize = conveyor_domain::memory::MAX_BODY_CHARS;

/// Where a board question card is born: the resolved board, lane and owning project.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AskLane {
    /// The board the card is created on.
    pub board_id: Uuid,
    /// The live lane (never the archive lane) the card is born in.
    pub list_id: Uuid,
    /// The project that owns the board (validated by `cards.create` and `cards.assign`).
    pub project_id: Uuid,
}

/// Why a board question could not resolve a lane or its standard card type.
#[derive(Debug, thiserror::Error)]
pub enum AskLaneError {
    /// The given `list_id` is not a row in this tenant.
    #[error("lane {0} does not exist in this tenant")]
    LaneNotFound(Uuid),
    /// The given `list_id` is an archive lane; a card is never born in the archive.
    #[error("lane {0} is the archive lane; a question card is born in a live lane")]
    LaneArchived(Uuid),
    /// The given `list_id` is not on the given `board_id`.
    #[error("lane {list_id} is not on board {board_id}")]
    LaneBoardMismatch {
        /// The lane that was named.
        list_id: Uuid,
        /// The board that was named.
        board_id: Uuid,
    },
    /// The given `board_id` is not a board in this tenant.
    #[error("board {0} does not exist in this tenant")]
    BoardNotFound(Uuid),
    /// The board has no lane a card can be born in.
    #[error("board {0} has no live lane to hold the question card")]
    BoardEmpty(Uuid),
    /// The tenant has no existing live lane at all; the caller must name one.
    #[error(
        "no existing board lane in this tenant can hold the question card; pass list_id or \
         board_id"
    )]
    NoTenantLane,
    /// The standard question card type is not installed and the catalogue cannot supply it.
    #[error("the board question card type is unavailable: {0}")]
    CardTypeUnavailable(String),
    /// The database refused a lookup.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

/// The conversation↔card/run link a board question recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AskLink {
    /// The asking conversation.
    pub conversation_id: Uuid,
    /// The question card created for it.
    pub card_id: Uuid,
    /// The seat the question was addressed to, when recorded.
    pub position_id: Option<Uuid>,
}

/// Ensure the standard board-question card type (`meeting_action`) is installed in this tenant.
///
/// A tenant seeded by the full catalogue already holds it; a tenant seeded only with the dev
/// catalogue gets the exact row from the embedded `seed/catalogue.json`, exactly as
/// `ensure_video_project_card_type_tx` installs `video_project`.
pub async fn ensure_ask_card_type_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<(), AskLaneError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM card_type WHERE tenant_id = $1 AND code = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(ASK_CARD_TYPE_CODE)
    .fetch_one(&mut *conn)
    .await?;
    if exists {
        return Ok(());
    }
    let export = crate::seed::catalogue_export()
        .map_err(|error| AskLaneError::CardTypeUnavailable(error.to_string()))?;
    let card_type = export
        .card_types
        .into_iter()
        .find(|card_type| card_type.code == ASK_CARD_TYPE_CODE)
        .ok_or_else(|| {
            AskLaneError::CardTypeUnavailable(format!(
                "`{ASK_CARD_TYPE_CODE}` is not in seed/catalogue.json"
            ))
        })?;
    let code = conveyor_domain::Code::parse(&card_type.code)
        .map_err(|error| AskLaneError::CardTypeUnavailable(error.to_string()))?;
    crate::board::ensure_card_type_tx(
        &mut *conn,
        tenant,
        &crate::board::NewCardType {
            code,
            label: card_type.label,
            definition: card_type.definition,
            is_active: card_type.is_active,
        },
    )
    .await
    .map_err(|error| match error {
        crate::board::BoardStoreError::Database(error) => AskLaneError::Database(error),
        other => AskLaneError::CardTypeUnavailable(other.to_string()),
    })?;
    Ok(())
}

/// The board that holds a project's boards — the named default when present, else the first.
async fn project_board_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    let boards = crate::board::list_boards_tx(&mut *conn, tenant, project_id).await?;
    if let Some(board) = boards
        .iter()
        .find(|board| board.name == crate::board::DEFAULT_BOARD_NAME)
    {
        return Ok(Some(board.id));
    }
    Ok(boards.first().map(|board| board.id))
}

/// The live lane on one board: its intake lane when it has one, else its first live lane.
async fn live_lane_on_board_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    board_id: Uuid,
) -> Result<Option<AskLane>, sqlx::Error> {
    let row: Option<(Uuid, Uuid, Uuid)> = sqlx::query_as(
        "SELECT l.id, l.board_id, b.project_id
           FROM list l
           JOIN board b ON b.id = l.board_id AND b.tenant_id = l.tenant_id
          WHERE l.tenant_id = $1 AND l.board_id = $2 AND l.kind <> 'archive'
          ORDER BY (l.kind = 'intake') DESC, l.position, l.id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(board_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(|(list_id, board_id, project_id)| AskLane {
        board_id,
        list_id,
        project_id,
    }))
}

/// The first board of a programme's projects (deterministic: project key, board position).
async fn programme_board_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT b.id
           FROM board b
           JOIN project p ON p.id = b.project_id AND p.tenant_id = b.tenant_id
          WHERE b.tenant_id = $1 AND p.programme_id = $2
          ORDER BY p.created_at, p.id, b.position, b.id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_optional(&mut *conn)
    .await
}

/// The board a card sits on.
async fn card_board_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT board_id FROM card WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(card_id)
        .fetch_optional(&mut *conn)
        .await
}

/// The board the conversation's subject (or its project) points at, when it names one.
async fn conversation_subject_board_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation: &Conversation,
) -> Result<Option<Uuid>, sqlx::Error> {
    if let Some(project_id) = conversation.project_id
        && let Some(board_id) = project_board_tx(&mut *conn, tenant, project_id).await?
    {
        return Ok(Some(board_id));
    }
    let (Some(kind), Some(subject_id)) = (
        conversation.subject_kind.as_deref(),
        conversation.subject_id,
    ) else {
        return Ok(None);
    };
    match kind {
        "project" => project_board_tx(&mut *conn, tenant, subject_id).await,
        "card" => card_board_tx(&mut *conn, tenant, subject_id).await,
        "meeting" => {
            let card_id: Option<Uuid> =
                sqlx::query_scalar("SELECT card_id FROM meeting WHERE tenant_id = $1 AND id = $2")
                    .bind(tenant.as_uuid())
                    .bind(subject_id)
                    .fetch_optional(&mut *conn)
                    .await?;
            match card_id {
                Some(card_id) => card_board_tx(&mut *conn, tenant, card_id).await,
                None => Ok(None),
            }
        }
        "approval" => {
            let row: Option<(Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
                "SELECT project_id, card_id FROM approval WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_optional(&mut *conn)
            .await?;
            let Some((project_id, card_id)) = row else {
                return Ok(None);
            };
            if let Some(project_id) = project_id
                && let Some(board_id) = project_board_tx(&mut *conn, tenant, project_id).await?
            {
                return Ok(Some(board_id));
            }
            match card_id {
                Some(card_id) => card_board_tx(&mut *conn, tenant, card_id).await,
                None => Ok(None),
            }
        }
        "project_request" => {
            let row: Option<(Option<Uuid>, Option<String>, Option<Uuid>)> = sqlx::query_as(
                "SELECT project_id, scope_kind, scope_id
                   FROM project_request WHERE tenant_id = $1 AND id = $2",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_optional(&mut *conn)
            .await?;
            let Some((project_id, scope_kind, scope_id)) = row else {
                return Ok(None);
            };
            if let Some(project_id) = project_id
                && let Some(board_id) = project_board_tx(&mut *conn, tenant, project_id).await?
            {
                return Ok(Some(board_id));
            }
            match (scope_kind.as_deref(), scope_id) {
                (Some("project"), Some(project_id)) => {
                    project_board_tx(&mut *conn, tenant, project_id).await
                }
                (Some("programme"), Some(programme_id)) => {
                    programme_board_tx(&mut *conn, tenant, programme_id).await
                }
                _ => Ok(None),
            }
        }
        "programme" => programme_board_tx(&mut *conn, tenant, subject_id).await,
        "portfolio" => {
            sqlx::query_scalar(
                "SELECT b.id
                   FROM board b
                   JOIN project p ON p.id = b.project_id AND p.tenant_id = b.tenant_id
                  WHERE b.tenant_id = $1 AND p.portfolio_id = $2
                  ORDER BY p.created_at, p.id, b.position, b.id
                  LIMIT 1",
            )
            .bind(tenant.as_uuid())
            .bind(subject_id)
            .fetch_optional(&mut *conn)
            .await
        }
        _ => Ok(None),
    }
}

/// Resolve the board lane a board question card is born in.
///
/// The caller's explicit `list_id` wins (validated on the given `board_id` and never the archive
/// lane); then `board_id` (its intake lane, else its first live lane); then the conversation's
/// subject project's board; then the tenant's first existing live lane (deterministic: earliest
/// board, its intake lane, else its first lane). This never creates a board or a lane.
pub async fn resolve_ask_lane_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation: &Conversation,
    list_id: Option<Uuid>,
    board_id: Option<Uuid>,
) -> Result<AskLane, AskLaneError> {
    if let Some(list_id) = list_id {
        let row: Option<(Uuid, String)> =
            sqlx::query_as("SELECT board_id, kind FROM list WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(list_id)
                .fetch_optional(&mut *conn)
                .await?;
        let Some((lane_board, kind)) = row else {
            return Err(AskLaneError::LaneNotFound(list_id));
        };
        if let Some(given) = board_id
            && given != lane_board
        {
            return Err(AskLaneError::LaneBoardMismatch {
                list_id,
                board_id: given,
            });
        }
        if kind == "archive" {
            return Err(AskLaneError::LaneArchived(list_id));
        }
        let project_id: Option<Uuid> =
            sqlx::query_scalar("SELECT project_id FROM board WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(lane_board)
                .fetch_optional(&mut *conn)
                .await?;
        let Some(project_id) = project_id else {
            return Err(AskLaneError::BoardNotFound(lane_board));
        };
        return Ok(AskLane {
            board_id: lane_board,
            list_id,
            project_id,
        });
    }
    if let Some(board_id) = board_id {
        let project_id: Option<Uuid> =
            sqlx::query_scalar("SELECT project_id FROM board WHERE tenant_id = $1 AND id = $2")
                .bind(tenant.as_uuid())
                .bind(board_id)
                .fetch_optional(&mut *conn)
                .await?;
        if project_id.is_none() {
            return Err(AskLaneError::BoardNotFound(board_id));
        }
        return live_lane_on_board_tx(&mut *conn, tenant, board_id)
            .await?
            .ok_or(AskLaneError::BoardEmpty(board_id));
    }
    if let Some(subject_board) =
        conversation_subject_board_tx(&mut *conn, tenant, conversation).await?
        && let Some(lane) = live_lane_on_board_tx(&mut *conn, tenant, subject_board).await?
    {
        return Ok(lane);
    }
    let fallback: Option<(Uuid, Uuid, Uuid)> = sqlx::query_as(
        "SELECT l.id, l.board_id, b.project_id
           FROM list l
           JOIN board b ON b.id = l.board_id AND b.tenant_id = l.tenant_id
          WHERE l.tenant_id = $1 AND l.kind <> 'archive'
          ORDER BY b.created_at, b.id, (l.kind = 'intake') DESC, l.position, l.id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .fetch_optional(&mut *conn)
    .await?;
    fallback
        .map(|(list_id, board_id, project_id)| AskLane {
            board_id,
            list_id,
            project_id,
        })
        .ok_or(AskLaneError::NoTenantLane)
}

/// Record the conversation↔card/run link for one board question.
///
/// The conversation's `meta.asks` object is keyed by the run id (`{run_id: {card_id,
/// position_id}}`), so a completion can find the asking conversation from the run alone; the card
/// meta also carries the same link under `meta.ask` so the board shows who asked.
pub async fn record_ask_link_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
    card_id: Uuid,
    run_id: Uuid,
    position_id: Uuid,
) -> Result<(), CopilotStoreError> {
    let run_key = run_id.to_string();
    sqlx::query(
        "UPDATE conversation
            SET meta = jsonb_set(
                    coalesce(meta, '{}'::jsonb),
                    '{asks}',
                    coalesce(meta->'asks', '{}'::jsonb)
                      || jsonb_build_object(
                             $3::text,
                             jsonb_build_object(
                                 'card_id', $4::text,
                                 'position_id', $5::text)),
                    true)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(conversation_id)
    .bind(&run_key)
    .bind(card_id.to_string())
    .bind(position_id.to_string())
    .execute(&mut *conn)
    .await?;
    if let Some(record) = crate::card::get_card_record_tx(&mut *conn, tenant, card_id).await? {
        let mut map = match record.meta {
            Value::Object(map) => map,
            _ => serde_json::Map::new(),
        };
        map.insert(
            "ask".to_owned(),
            serde_json::json!({
                "conversation_id": conversation_id.to_string(),
                "run_id": run_key,
                "position_id": position_id.to_string(),
            }),
        );
        let meta = Value::Object(map);
        // A concurrent card edit loses the optimistic guard; the conversation link above is the
        // authority for the answer write-back, so a stale card meta is not fatal.
        let _ =
            crate::card::set_card_meta_tx(&mut *conn, tenant, card_id, &meta, record.card.version)
                .await?;
    }
    Ok(())
}

/// The asking conversation recorded for a run, if the run answers a board question.
///
/// The conversation's `meta.asks` map is the authority; the run's card `meta.ask` (or
/// `meta.conversation_id`) is the fallback, so a completion racing the route's link write still
/// finds the conversation.
pub async fn ask_link_for_run_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<AskLink>, CopilotStoreError> {
    let run_key = run_id.to_string();
    let row: Option<(Uuid, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT id,
                meta->'asks'->$2->>'card_id',
                meta->'asks'->$2->>'position_id'
           FROM conversation
          WHERE tenant_id = $1
            AND jsonb_exists(coalesce(meta->'asks', '{}'::jsonb), $2)
          ORDER BY updated_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(&run_key)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some((conversation_id, card_id, position_id)) = row {
        let card_id = card_id
            .as_deref()
            .and_then(|raw| Uuid::parse_str(raw).ok())
            .ok_or_else(|| CopilotStoreError::Vocabulary {
                what: "conversation.meta.asks.card_id",
                value: card_id.clone().unwrap_or_default(),
            })?;
        let position_id = position_id
            .as_deref()
            .and_then(|raw| Uuid::parse_str(raw).ok());
        return Ok(Some(AskLink {
            conversation_id,
            card_id,
            position_id,
        }));
    }
    // Fallback: the run's card carries the conversation link written at card creation.
    let card_row: Option<(Option<Uuid>,)> =
        sqlx::query_as("SELECT card_id FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(run_id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some((Some(card_id),)) = card_row else {
        return Ok(None);
    };
    let Some(record) = crate::card::get_card_record_tx(&mut *conn, tenant, card_id).await? else {
        return Ok(None);
    };
    let ask = record.meta.get("ask");
    let conversation_id = ask
        .and_then(|value| value.get("conversation_id"))
        .and_then(Value::as_str)
        .or_else(|| record.meta.get("conversation_id").and_then(Value::as_str))
        .and_then(|raw| Uuid::parse_str(raw).ok());
    let position_id = ask
        .and_then(|value| value.get("position_id"))
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok());
    // A later run on the same card is not the addressed ask's run.
    let linked_run = ask
        .and_then(|value| value.get("run_id"))
        .and_then(Value::as_str);
    let Some(conversation_id) = conversation_id else {
        return Ok(None);
    };
    if linked_run.is_some_and(|linked| linked != run_key.as_str()) {
        return Ok(None);
    }
    Ok(Some(AskLink {
        conversation_id,
        card_id,
        position_id,
    }))
}

/// Append the user turn of a board question, at most once per run id.
///
/// The final ask transaction writes the user turn, the ask link and the event together; when
/// that commit is retried after an ambiguous error it must not append the same user turn twice.
/// The turn is keyed by `meta.ask_run_id = run_id`, so an existing turn for this ask returns
/// `Ok(None)` and the caller skips the link/event writes as well. The conversation row is
/// locked so two concurrent finalisations serialise. Missing and archived conversations are the
/// same refusals as [`append_turn_tx`].
pub async fn append_ask_user_turn_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
    run_id: Uuid,
    body: &str,
) -> Result<Option<Turn>, CopilotStoreError> {
    let status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM conversation
          WHERE tenant_id = $1 AND id = $2
          FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(conversation_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(status) = status else {
        return Err(CopilotStoreError::ConversationNotFound);
    };
    if status == "archived" {
        return Err(CopilotStoreError::Archived(conversation_id));
    }
    let run_key = run_id.to_string();
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM conversation_turn
              WHERE tenant_id = $1 AND conversation_id = $2
                AND role = 'user' AND meta->>'ask_run_id' = $3
         )",
    )
    .bind(tenant.as_uuid())
    .bind(conversation_id)
    .bind(&run_key)
    .fetch_one(&mut *conn)
    .await?;
    if exists {
        return Ok(None);
    }
    let turn = append_turn_tx(
        &mut *conn,
        tenant,
        &NewTurn {
            conversation_id,
            role: "user".to_owned(),
            body: body.to_owned(),
            meta: serde_json::json!({ "ask_run_id": run_key }),
            trace_id: None,
        },
    )
    .await?;
    Ok(Some(turn))
}

/// The `conversation_turn.created` outbox event for one turn on `conversation:{id}`.
///
/// The topic and payload shape match the turn runner's event (`turns.rs`), so the rail refetches
/// its turns on the same frame; the board question adds the `card_id` and `run_id` it links.
pub fn conversation_turn_event(
    turn: &Turn,
    card_id: Option<Uuid>,
    run_id: Option<Uuid>,
) -> crate::outbox::NewEvent {
    let conversation_id = turn.conversation_id;
    crate::outbox::NewEvent {
        topic: format!("conversation:{conversation_id}"),
        event_type: "conversation_turn.created".to_owned(),
        aggregate_type: "conversation_turn".to_owned(),
        aggregate_id: turn.id,
        payload: serde_json::json!({
            "conversation_id": turn.conversation_id,
            "turn": {
                "id": turn.id,
                "conversation_id": turn.conversation_id,
                "seq": turn.seq,
                "role": turn.role,
                "body": turn.body,
                "meta": turn.meta,
                "trace_id": turn.trace_id,
                "created_at": turn.created_at,
            },
            "card_id": card_id,
            "run_id": run_id,
            "proposal_id": Value::Null,
        }),
        correlation_id: None,
        causation_id: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_subject_vocabulary_is_the_migration_0223_set() {
        assert_eq!(
            SUBJECT_KINDS,
            [
                "project",
                "programme",
                "portfolio",
                "card",
                "approval",
                "meeting",
                "project_request",
                "authoring_intake",
            ]
        );
        for kind in SUBJECT_KINDS {
            assert!(is_valid_subject_kind(kind), "{kind} is valid");
            assert!(
                subject_parent(kind).is_some() || subject_table(kind).is_some(),
                "{kind} resolves to a table"
            );
        }
        assert!(!is_valid_subject_kind("thread"));
        assert!(!is_valid_subject_kind(""));
        assert!(subject_parent("thread").is_none());
        assert!(subject_table("thread").is_none());
    }

    #[test]
    fn seat_refusal_codes_are_stable() {
        assert_eq!(
            SeatError::NotFound {
                position_id: Uuid::nil()
            }
            .code(),
            "seat_not_found"
        );
        assert_eq!(
            SeatError::NotBound {
                position_id: Uuid::nil(),
                detail: "x".to_owned()
            }
            .code(),
            "seat_not_bound"
        );
        assert_eq!(
            SeatError::NotConversational {
                position_id: Uuid::nil(),
                executor_kind: "procedure".to_owned()
            }
            .code(),
            "seat_not_conversational"
        );
        assert_eq!(
            SeatError::Ambiguous {
                position_id: Uuid::nil()
            }
            .code(),
            "seat_ambiguous"
        );
    }
}
