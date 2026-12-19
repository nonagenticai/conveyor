//! `conversations.upsert` and `conversations.import_turns` — the platform transcript store
//! (owner plan U3, conveyor#2568).
//!
//! The agent platform owns the conversation runtime, but its transcripts belong in the conveyor's
//! tenant store (the tables `0018_copilot.sql` created, extended by `0186_conversation_external.sql`)
//! so future merqi history does not live in another service's database. Two actions are enough:
//!
//! * `conversations.upsert` creates or updates a conversation by the caller's `external_id`
//!   (unique per tenant) and carries the source channel, customer reference and metadata. An
//!   identical replay returns the same row and writes nothing.
//! * `conversations.import_turns` imports a batch of turns idempotently on
//!   `(conversation_id, seq)`: an existing turn with identical content is replayed, a colliding
//!   turn with different content refuses the whole batch with 409, and the response is ordered
//!   by ascending `seq`.
//!
//! Every query is in `crates/store/src/copilot.rs` (CONTRACT §1). Tenant scoping is the action
//! transaction's `begin_scoped` plus the tables' ENABLE/FORCE RLS policy. Both actions declare
//! `documents:write`, the repository's tenant content-authoring scope (the same precedence as
//! storyboards, blog outputs and job storage); the machine `/mcp` surface is governed by the
//! channel allowlist, not the human role scope.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, parent_error, store_error};
use crate::invoke::{ActionError, HandlerCtx};

/// `conversations.upsert` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConversationUpsertIn {
    /// The caller's conversation identifier; unique inside the tenant.
    pub external_id: String,
    /// The source channel (`web_chat`, `chat`, …); must not be blank.
    pub channel: String,
    /// Display title; omitted keeps the stored title on an existing row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The caller's customer/visitor reference; omitted keeps the stored reference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_customer_ref: Option<String>,
    /// A JSON object stored as the conversation's metadata; omitted keeps the stored object.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// One conversation as both conversation actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ConversationOut {
    /// The conveyor conversation id.
    pub id: Uuid,
    /// The caller's external identifier, when this is an external conversation.
    pub external_id: Option<String>,
    /// The source channel (`copilot` for the copilot's own conversations).
    pub channel: String,
    /// The caller's customer/visitor reference.
    pub external_customer_ref: Option<String>,
    /// Display title.
    pub title: String,
    /// `active` or `archived`.
    pub status: String,
    /// The stored metadata object.
    pub meta: Value,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last mutation instant (unchanged by an idempotent replay).
    pub updated_at: DateTime<Utc>,
}

/// One turn in an import request.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConversationTurnIn {
    /// Position inside the conversation; positive and unique per conversation.
    pub seq: i32,
    /// `user`, `assistant` or `system`.
    pub role: String,
    /// The message text.
    pub body: String,
    /// A JSON object stored as the turn's meta; omitted stores `{}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
    /// Trace id, when the source carried one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
}

/// `conversations.import_turns` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConversationImportTurnsIn {
    /// The conveyor conversation id; supply exactly one of this and `external_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<Uuid>,
    /// The caller's external conversation id; supply exactly one of this and `conversation_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    /// The turns to import; validated, sorted by `seq`, and stored atomically.
    pub turns: Vec<ConversationTurnIn>,
}

/// One stored turn as the import returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ConversationTurnOut {
    /// The conveyor turn id.
    pub id: Uuid,
    /// The conversation it belongs to.
    pub conversation_id: Uuid,
    /// Position inside the conversation.
    pub seq: i32,
    /// `user`, `assistant` or `system`.
    pub role: String,
    /// The message text.
    pub body: String,
    /// The stored turn meta.
    pub meta: Value,
    /// Trace id, when present.
    pub trace_id: Option<String>,
    /// Insertion instant.
    pub created_at: DateTime<Utc>,
}

/// `conversations.import_turns` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ConversationImportTurnsOut {
    /// The conversation written to.
    pub conversation_id: Uuid,
    /// The conversation's external id, when it has one.
    pub external_id: Option<String>,
    /// How many turns this call inserted.
    pub inserted: i64,
    /// How many requested turns already existed with identical content.
    pub replayed: i64,
    /// The requested turns in ascending `seq` order.
    pub turns: Vec<ConversationTurnOut>,
}

fn conversation_out(row: &store::copilot::Conversation) -> ConversationOut {
    ConversationOut {
        id: row.id,
        external_id: row.external_id.clone(),
        channel: row.channel.clone(),
        external_customer_ref: row.external_customer_ref.clone(),
        title: row.title.clone(),
        status: row.status.clone(),
        meta: row.meta.clone(),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn turn_out(row: &store::copilot::Turn) -> ConversationTurnOut {
    ConversationTurnOut {
        id: row.id,
        conversation_id: row.conversation_id,
        seq: row.seq,
        role: row.role.clone(),
        body: row.body.clone(),
        meta: row.meta.clone(),
        trace_id: row.trace_id.clone(),
        created_at: row.created_at,
    }
}

fn copilot_error(error: store::copilot::CopilotStoreError, action: &str) -> ActionError {
    use store::copilot::CopilotStoreError as E;
    match error {
        E::ConversationNotFound => ActionError::resource_not_found("conversation"),
        E::TurnNotFound => ActionError::resource_not_found("turn"),
        E::Archived(_) => ActionError::new(
            409,
            "conversation_archived",
            "the conversation is archived; no turn may be imported",
        ),
        E::TurnConflict { seq } => ActionError::new(
            409,
            "conversation_turn_conflict",
            format!("turn seq {seq} already exists with different content"),
        ),
        E::Vocabulary { what, value } => {
            tracing::error!(what, value, "a stored copilot value does not parse");
            ActionError::internal()
        }
        E::Parent(error) => parent_error(error, action),
        E::InvalidSubject { detail } => {
            ActionError::new(422, "conversation_invalid_subject", detail)
        }
        E::SeatNotReceivable(error) => match error {
            store::copilot::SeatError::Database(_) => ActionError::internal(),
            other => ActionError::new(422, other.code(), other.to_string()),
        },
        E::Database(error) => store_error(error, action),
    }
}

/// Create or update a conversation by the caller's external id.
///
/// The conflict target is the tenant partial unique index, so an identical replay returns the
/// same conversation id, creates no row, and moves no timestamp.
#[crate::action(
    name = "conversations.upsert",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn conversations_upsert(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ConversationUpsertIn,
) -> Result<ConversationOut, ActionError> {
    let external_id = input.external_id.trim();
    if external_id.is_empty() {
        return Err(invalid("external_id", "required", "must not be empty"));
    }
    let channel = input.channel.trim();
    if channel.is_empty() {
        return Err(invalid("channel", "required", "must not be empty"));
    }
    let title = input.title.map(|value| value.trim().to_owned());
    let customer_ref = match input.external_customer_ref {
        Some(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                return Err(invalid(
                    "external_customer_ref",
                    "required",
                    "must not be empty when supplied",
                ));
            }
            Some(trimmed.to_owned())
        }
        None => None,
    };
    let meta = match input.meta {
        Some(value) if !value.is_object() => {
            return Err(invalid("meta", "object_required", "must be a JSON object"));
        }
        other => other,
    };
    let row = store::copilot::upsert_external_conversation_tx(
        &mut *tx,
        ctx.tenant,
        &store::copilot::UpsertExternalConversation {
            external_id: external_id.to_owned(),
            channel: channel.to_owned(),
            title,
            external_customer_ref: customer_ref,
            meta,
        },
    )
    .await
    .map_err(|error| copilot_error(error, "conversations.upsert"))?;
    Ok(conversation_out(&row))
}

/// Import a batch of turns into one conversation, idempotently on `(conversation_id, seq)`.
#[crate::action(
    name = "conversations.import_turns",
    version = 1,
    kind = "internal",
    scopes = ["documents:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn conversations_import_turns(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ConversationImportTurnsIn,
) -> Result<ConversationImportTurnsOut, ActionError> {
    let action = "conversations.import_turns";
    let (conversation_id, external_id) = match (input.conversation_id, input.external_id.as_deref())
    {
        (Some(id), None) => (id, None),
        (None, Some(raw)) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Err(invalid("external_id", "required", "must not be empty"));
            }
            let row = store::copilot::conversation_by_external_id(&mut *tx, ctx.tenant, trimmed)
                .await
                .map_err(|error| copilot_error(error, action))?
                .ok_or_else(|| ActionError::resource_not_found("conversation"))?;
            (row.id, row.external_id)
        }
        _ => {
            return Err(invalid(
                "conversation_id",
                "invalid_value",
                "supply exactly one of conversation_id or external_id",
            ));
        }
    };

    let mut seen = std::collections::BTreeSet::new();
    let mut turns = Vec::with_capacity(input.turns.len());
    for (index, turn) in input.turns.into_iter().enumerate() {
        if turn.seq <= 0 {
            return Err(invalid(
                &format!("turns[{index}].seq"),
                "invalid_value",
                "seq must be positive",
            ));
        }
        if !seen.insert(turn.seq) {
            return Err(invalid(
                &format!("turns[{index}].seq"),
                "duplicate_seq",
                "seq already appears in this request",
            ));
        }
        if !matches!(turn.role.as_str(), "user" | "assistant" | "system") {
            return Err(invalid(
                &format!("turns[{index}].role"),
                "invalid_value",
                "must be user, assistant or system",
            ));
        }
        let meta = match turn.meta {
            Some(value) if !value.is_object() => {
                return Err(invalid(
                    &format!("turns[{index}].meta"),
                    "object_required",
                    "must be a JSON object",
                ));
            }
            Some(value) => value,
            None => Value::Object(Map::new()),
        };
        turns.push(store::copilot::ImportTurn {
            seq: turn.seq,
            role: turn.role,
            body: turn.body,
            meta,
            trace_id: turn.trace_id,
        });
    }
    turns.sort_by_key(|turn| turn.seq);

    let result = store::copilot::import_turns_tx(&mut *tx, ctx.tenant, conversation_id, &turns)
        .await
        .map_err(|error| copilot_error(error, action))?;
    Ok(ConversationImportTurnsOut {
        conversation_id: result.conversation.id,
        external_id: result.conversation.external_id.or(external_id),
        inserted: result.inserted,
        replayed: result.replayed,
        turns: result.turns.iter().map(turn_out).collect(),
    })
}
