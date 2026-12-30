#![forbid(unsafe_code)]
//! `lead.capture` — every inbound enquiry is recorded, and one sender's enquiries stay together.
//!
//! The action is the conveyor home for the book funnel's `POST /api/requests` and the merqi site
//! form (#2377 U3). Its rules (#4595; the reasons are in `docs/plans/merqi/M4/enquiry-limits.md`):
//!
//! - **a new sender makes one lead card**: one `card` row of the tenant's `lead` card type plus
//!   one `lead_capture` row in the same transaction;
//! - **an identical resend within 24 hours changes nothing** and returns the first record;
//! - **different content from the same address within 24 hours** is added to the same lead as a
//!   comment, with its own `lead_capture` row and no second card;
//! - **over a soft limit** (per address, source or tenant) the enquiry is held for a person to
//!   review ([`crate::lead_held`]): no card, comment, event or webhook. The reply then has no card;
//! - **at the held ceiling** the enquiry is refused `429 enquiry_not_recorded`, in words a website
//!   can show to the sender.
//!
//! The card is born in an intake lane. A caller may name `board_id` and/or `list_id`; with
//! neither, the action lazily ensures a tenant `LEADS` project, its `Leads` board, the `lead`
//! card type and an `intake` lane, so a website connector needs no pre-provisioned board.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use conveyor_domain::{Code, ListKind};
use conveyor_store as store;
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::events::{CARD_CREATED, COMMENT_CREATED, RawEvent, append_raw_event};
use crate::board::views::{card_out, comment_out};
use crate::board::{invalid, list_error, parent_error, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::lead_held::{find_identical_held_tx, hold_enquiry_tx, limit_reached_tx};
use crate::spec::HandlerOutput;

/// The card type code every captured lead carries.
pub const LEAD_CARD_TYPE: &str = "lead";
/// The lazily provisioned project key for a tenant's default leads board.
pub const DEFAULT_LEADS_PROJECT_KEY: &str = "LEADS";
/// The lazily provisioned project/board name.
pub const DEFAULT_LEADS_BOARD_NAME: &str = "Leads";
/// The longest message an enquiry may carry, in characters.
pub const MAX_MESSAGE_CHARS: usize = 10_000;
/// The longest name an enquiry may carry, in characters.
pub const MAX_NAME_CHARS: usize = 200;
/// Card meta keys the action owns; the caller's `meta` cannot set them.
const RESERVED_META_KEYS: [&str; 7] = [
    "address",
    "source",
    "site",
    "locale",
    "utm",
    "consent_to_contact",
    "received_at",
];

/// `lead.capture` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeadCaptureIn {
    /// The lead's email address; trimmed and lower-cased before dedupe and storage.
    pub address: String,
    /// The source (site slug, campaign or connector). The connector sets it, never the visitor.
    pub source: String,
    /// The lead's display name, at most 200 characters; defaults to the address.
    #[serde(default)]
    pub name: Option<String>,
    /// Free-text message from the request form, at most 10,000 characters.
    #[serde(default)]
    pub message: Option<String>,
    /// The site or channel the request came through.
    #[serde(default)]
    pub site: Option<String>,
    /// The locale the request was made in.
    #[serde(default)]
    pub locale: Option<String>,
    /// UTM parameters carried by the request.
    #[serde(default)]
    pub utm: Option<BTreeMap<String, String>>,
    /// A board to place the lead card on; with neither board nor list the tenant's leads board
    /// is ensured lazily.
    #[serde(default)]
    pub board_id: Option<Uuid>,
    /// The lane the lead card is born in; defaults to the board's `intake` lane.
    #[serde(default)]
    pub list_id: Option<Uuid>,
    /// Whether the lead consented to be contacted; defaults to false.
    #[serde(default)]
    pub consent_to_contact: bool,
    /// Additional JSON metadata; must be an object and the merged card meta is capped at 16 KiB.
    #[serde(default)]
    pub meta: Option<Value>,
}

/// `lead.capture` output. The enquiry is recorded; `card_id` is absent while no lead card exists.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeadCaptureOut {
    /// The id of the recorded enquiry.
    pub capture_id: Uuid,
    /// The lead card id; absent when the enquiry is recorded but has no lead card yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<Uuid>,
    /// The card's board.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board_id: Option<Uuid>,
    /// The lane the card is in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_id: Option<Uuid>,
    /// The card type code (`lead`).
    pub card_type_code: String,
    /// The normalised address.
    pub address: String,
    /// The source that was recorded.
    pub source: String,
    /// `true` when no second record was made: an identical resend, or content added to the lead the
    /// sender already has.
    pub deduplicated: bool,
    /// When the enquiry was recorded.
    pub created_at: DateTime<Utc>,
}

pub(crate) fn normalize_address(raw: &str) -> Result<String, ActionError> {
    let trimmed = raw.trim();
    let lower = trimmed.to_lowercase();
    if lower.is_empty()
        || lower.len() > 254
        || lower.chars().any(char::is_whitespace)
        || lower.chars().any(char::is_control)
    {
        return Err(invalid(
            "address",
            "invalid_address",
            "must be an email address of at most 254 characters",
        ));
    }
    let mut parts = lower.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return Err(invalid(
            "address",
            "invalid_address",
            "must be an email address with one '@'",
        ));
    };
    if local.is_empty()
        || domain.is_empty()
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
        || domain.contains("..")
    {
        return Err(invalid(
            "address",
            "invalid_address",
            "must be an email address whose domain has a dot",
        ));
    }
    Ok(lower)
}

async fn lock_key(tx: &mut PgConnection, key: &str) -> Result<(), ActionError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(key)
        .execute(&mut *tx)
        .await
        .map_err(|error| {
            tracing::error!(%error, "lead.capture: acquire advisory lock");
            ActionError::internal()
        })?;
    Ok(())
}

async fn ensure_lead_card_type(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
) -> Result<conveyor_domain::CardType, ActionError> {
    let code = Code::parse(LEAD_CARD_TYPE).map_err(|_| ActionError::internal())?;
    store::board::ensure_card_type_tx(
        &mut *tx,
        tenant,
        &store::board::NewCardType {
            code,
            label: "Lead".to_owned(),
            definition: json!({
                "kind": "lead",
                "fields": ["address", "source", "site", "locale", "utm"],
            }),
            is_active: true,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "lead.capture: ensure the lead card type");
        ActionError::internal()
    })?;
    store::board::get_card_type_by_code_tx(&mut *tx, tenant, LEAD_CARD_TYPE)
        .await
        .map_err(|error| {
            tracing::error!(%error, "lead.capture: read the lead card type");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)
}

async fn resolve_default_board(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
) -> Result<Uuid, ActionError> {
    lock_key(tx, &format!("lead:defaults:{}", tenant.as_uuid())).await?;
    let project = store::project::ensure_project_tx(
        &mut *tx,
        tenant,
        &store::project::NewProject::new(DEFAULT_LEADS_PROJECT_KEY, DEFAULT_LEADS_BOARD_NAME),
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "lead.capture: ensure the leads project");
        ActionError::internal()
    })?;
    let boards = store::board::list_boards_tx(&mut *tx, tenant, project.id)
        .await
        .map_err(|error| store_error(error, "lead.capture"))?;
    if let Some(board) = boards
        .into_iter()
        .find(|board| board.name == DEFAULT_LEADS_BOARD_NAME)
    {
        return Ok(board.id);
    }
    let board = store::board::insert_board_tx(
        &mut *tx,
        tenant,
        &store::board::NewBoard::new(project.id, DEFAULT_LEADS_BOARD_NAME),
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "lead.capture: insert the leads board");
        ActionError::internal()
    })?;
    Ok(board.id)
}

async fn resolve_target(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    board_id: Option<Uuid>,
    list_id: Option<Uuid>,
) -> Result<(Uuid, Uuid), ActionError> {
    let board_id = if let Some(list_id) = list_id {
        let lane = store::list::get_list_record_tx(&mut *tx, tenant, list_id)
            .await
            .map_err(|error| list_error(error, "lead.capture"))?
            .ok_or_else(|| ActionError::resource_not_found("lane"))?;
        if lane.list.kind == ListKind::Archive {
            return Err(invalid(
                "list_id",
                "invalid_value",
                "a lead card is not born in the archive lane",
            ));
        }
        if let Some(board_id) = board_id
            && board_id != lane.list.board_id
        {
            return Err(invalid(
                "list_id",
                "invalid_value",
                "the lane is not on the given board",
            ));
        }
        return Ok((lane.list.board_id, lane.list.id));
    } else if let Some(board_id) = board_id {
        let board = store::board::get_board_tx(&mut *tx, tenant, board_id)
            .await
            .map_err(|error| store_error(error, "lead.capture"))?
            .ok_or_else(|| ActionError::resource_not_found("board"))?;
        board.id
    } else {
        resolve_default_board(&mut *tx, tenant).await?
    };

    store::position::lock_board_tx(&mut *tx, tenant, board_id)
        .await
        .map_err(|error| store_error(error, "lead.capture"))?;
    if let Some(list_id) =
        store::list::list_id_of_kind_tx(&mut *tx, tenant, board_id, ListKind::Intake)
            .await
            .map_err(|error| store_error(error, "lead.capture"))?
    {
        return Ok((board_id, list_id));
    }
    let position = store::position::next_list_position_tx(&mut *tx, tenant, board_id)
        .await
        .map_err(|error| store_error(error, "lead.capture"))?;
    let list = store::list::insert_list_tx(
        &mut *tx,
        tenant,
        &store::list::NewList::new(
            board_id,
            "Intake",
            position.max(Decimal::ZERO),
            ListKind::Intake,
        ),
    )
    .await
    .map_err(|error| list_error(error, "lead.capture"))?;
    Ok((board_id, list.id))
}

/// The content of one enquiry, as it is kept while the enquiry is held.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct EnquiryContent {
    /// The sender's name, or the address when none was given.
    pub name: String,
    /// The message; empty when none was given.
    pub message: String,
    /// The lead card meta: address, source, consent and the caller's extra fields.
    pub meta: serde_json::Map<String, Value>,
    /// The board the caller named.
    pub board_id: Option<Uuid>,
    /// The lane the caller named.
    pub list_id: Option<Uuid>,
}

/// One validated enquiry.
#[derive(Clone, Debug)]
pub(crate) struct Enquiry {
    pub address: String,
    pub source: String,
    pub content: EnquiryContent,
}

impl Enquiry {
    /// The hash that recognises an identical resend.
    fn content_sha256(&self) -> Result<String, ActionError> {
        let bytes = serde_json::to_vec(&(&self.address, &self.source, &self.content))
            .map_err(|_| ActionError::internal())?;
        Ok(crate::spec::sha256_hex(&bytes))
    }
}

/// A recorded enquiry and the lead card it is on.
pub(crate) struct Recorded {
    pub capture_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub card: store::card::CardRecord,
    /// `true` when the enquiry was added to a lead that already existed.
    pub joined: bool,
}

/// Validate the input. Size is checked before anything is read or stored.
fn validate(input: LeadCaptureIn) -> Result<Enquiry, ActionError> {
    let address = normalize_address(&input.address)?;
    let source = input.source.trim();
    if source.is_empty() || source.len() > 128 {
        return Err(invalid(
            "source",
            "invalid_value",
            "source must be 1–128 non-blank characters",
        ));
    }
    let source = source.to_owned();
    let text = |value: &Option<String>| value.as_deref().map(str::trim).unwrap_or("").to_owned();
    let message = text(&input.message);
    if message.chars().count() > MAX_MESSAGE_CHARS {
        return Err(invalid(
            "message",
            "too_large",
            format!("message must be at most {MAX_MESSAGE_CHARS} characters"),
        ));
    }
    let mut name = text(&input.name);
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(invalid(
            "name",
            "too_large",
            format!("name must be at most {MAX_NAME_CHARS} characters"),
        ));
    }
    if name.is_empty() {
        name.clone_from(&address);
    }

    let mut meta = serde_json::Map::new();
    meta.insert("address".to_owned(), Value::String(address.clone()));
    meta.insert("source".to_owned(), Value::String(source.clone()));
    meta.insert(
        "consent_to_contact".to_owned(),
        Value::Bool(input.consent_to_contact),
    );
    for (key, value) in [("site", text(&input.site)), ("locale", text(&input.locale))] {
        if !value.is_empty() {
            meta.insert(key.to_owned(), Value::String(value));
        }
    }
    if let Some(utm) = &input.utm {
        meta.insert(
            "utm".to_owned(),
            serde_json::to_value(utm).unwrap_or(Value::Null),
        );
    }
    if let Some(extra) = input.meta {
        let Value::Object(object) = extra else {
            return Err(invalid(
                "meta",
                "invalid_value",
                "meta must be a JSON object",
            ));
        };
        for (key, value) in object {
            if !RESERVED_META_KEYS.contains(&key.as_str()) {
                meta.insert(key, value);
            }
        }
    }
    let size = serde_json::to_vec(&meta).map_or(usize::MAX, |bytes| bytes.len());
    if size > 16 * 1024 {
        return Err(invalid(
            "meta",
            "too_large",
            "the merged card meta must be at most 16 KiB when serialized",
        ));
    }
    Ok(Enquiry {
        address,
        source,
        content: EnquiryContent {
            name,
            message,
            meta,
            board_id: input.board_id,
            list_id: input.list_id,
        },
    })
}

/// Serialise the tenant's intake: the counts and the insert are one decision, and one lock per
/// tenant covers the address, source and tenant limits without a lock order to get wrong.
pub(crate) async fn lock_intake(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
) -> Result<(), ActionError> {
    lock_key(tx, &format!("lead:intake:{}", tenant.as_uuid())).await
}

/// The live lead card an enquiry from this address belongs to: the newest one captured in the
/// last 24 hours, on the board the caller named if it named one.
async fn open_lead_for(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    enquiry: &Enquiry,
) -> Result<Option<Uuid>, ActionError> {
    sqlx::query_scalar(
        "SELECT c.card_id
           FROM lead_capture c
           JOIN card k ON k.tenant_id = c.tenant_id AND k.id = c.card_id
          WHERE c.tenant_id = $1 AND c.address = $2
            AND c.created_at > now() - interval '24 hours'
            AND k.archived_at IS NULL
            AND ($3::uuid IS NULL OR k.board_id = $3)
            AND ($4::uuid IS NULL
                 OR k.board_id = (SELECT board_id FROM list WHERE tenant_id = $1 AND id = $4))
          ORDER BY c.created_at DESC, c.id DESC
          LIMIT 1",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(&enquiry.address)
    .bind(enquiry.content.board_id)
    .bind(enquiry.content.list_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, ctx.action))
}

/// The comment that keeps a repeat enquiry on its lead.
fn repeat_comment(enquiry: &Enquiry, received_at: Option<DateTime<Utc>>) -> String {
    let content = &enquiry.content;
    let consent = content.meta.get("consent_to_contact") == Some(&Value::Bool(true));
    let mut body = format!(
        "Another enquiry from the same address (the address is not verified).\n\
         Name: {}\nSource: {}\nConsent to contact: {}",
        content.name,
        enquiry.source,
        if consent { "yes" } else { "no" },
    );
    if let Some(received_at) = received_at {
        body.push_str(&format!("\nReceived: {}", received_at.to_rfc3339()));
    }
    let details: serde_json::Map<String, Value> = content
        .meta
        .iter()
        .filter(|(key, _)| !matches!(key.as_str(), "address" | "source" | "consent_to_contact"))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    if !details.is_empty() {
        body.push_str(&format!("\nDetails: {}", Value::Object(details)));
    }
    if !content.message.is_empty() {
        body.push_str("\n\n");
        body.push_str(&content.message);
    }
    body
}

/// Record an enquiry as a lead: added to the sender's open lead, or a new lead card.
///
/// `released` is the held enquiry this came from and when it was received. The caller holds the
/// intake lock and has applied the limits.
pub(crate) async fn record_enquiry(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    enquiry: Enquiry,
    released: Option<(Uuid, DateTime<Utc>)>,
) -> Result<Recorded, ActionError> {
    let content_sha256 = enquiry.content_sha256()?;
    let received_at = released.map(|(_, received_at)| received_at);
    let existing = open_lead_for(&mut *tx, ctx, &enquiry).await?;
    let joined = existing.is_some();
    let card_id = match existing {
        Some(card_id) => {
            add_to_lead(&mut *tx, ctx, card_id, &enquiry, received_at).await?;
            card_id
        }
        None => create_lead(&mut *tx, ctx, &enquiry, received_at).await?,
    };
    let (capture_id, created_at): (Uuid, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO lead_capture
             (tenant_id, card_id, address, source, content_sha256, held_enquiry_id)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, created_at",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(card_id)
    .bind(&enquiry.address)
    .bind(&enquiry.source)
    .bind(&content_sha256)
    .bind(released.map(|(held_id, _)| held_id))
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, "lead.capture: insert the capture row");
        ActionError::internal()
    })?;
    let card = read_lead(&mut *tx, ctx, card_id).await?;
    if !joined {
        append_raw_event(
            &mut *tx,
            ctx,
            &RawEvent {
                topic: format!("board:{}", card.card.board_id),
                board_id: Some(card.card.board_id),
                aggregate_type: "card",
                aggregate_id: card.card.id,
                event_type: CARD_CREATED,
                payload: json!({
                    "card_id": card.card.id,
                    "list_id": card.card.list_id,
                    "capture_id": capture_id,
                    "source": &enquiry.source,
                }),
                data: serde_json::to_value(card_out(&card)).unwrap_or(Value::Null),
                prev_data: Value::Null,
            },
        )
        .await?;
    }
    Ok(Recorded {
        capture_id,
        created_at,
        card,
        joined,
    })
}

async fn read_lead(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
) -> Result<store::card::CardRecord, ActionError> {
    store::card::get_card_record_tx(&mut *tx, ctx.tenant, card_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?
        .ok_or_else(ActionError::internal)
}

fn recording_user(ctx: &HandlerCtx) -> Option<Uuid> {
    (ctx.actor_kind != "service").then_some(ctx.actor_id)
}

async fn add_to_lead(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
    enquiry: &Enquiry,
    received_at: Option<DateTime<Utc>>,
) -> Result<(), ActionError> {
    let card = read_lead(&mut *tx, ctx, card_id).await?;
    let comment = store::comment::insert_comment_tx(
        &mut *tx,
        ctx.tenant,
        &store::comment::NewComment {
            card_id,
            author_id: recording_user(ctx),
            body: repeat_comment(enquiry, received_at),
        },
    )
    .await
    .map_err(|error| match error {
        store::comment::CommentStoreError::Database(error) => store_error(error, ctx.action),
        store::comment::CommentStoreError::Parent(parent) => parent_error(parent, ctx.action),
    })?;
    append_raw_event(
        &mut *tx,
        ctx,
        &RawEvent {
            topic: format!("board:{}", card.card.board_id),
            board_id: Some(card.card.board_id),
            aggregate_type: "comment",
            aggregate_id: comment.id,
            event_type: COMMENT_CREATED,
            payload: json!({"comment_id": comment.id, "card_id": card_id}),
            data: serde_json::to_value(comment_out(&comment)).unwrap_or(Value::Null),
            prev_data: Value::Null,
        },
    )
    .await
}

async fn create_lead(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    enquiry: &Enquiry,
    received_at: Option<DateTime<Utc>>,
) -> Result<Uuid, ActionError> {
    let content = &enquiry.content;
    let card_type = ensure_lead_card_type(&mut *tx, ctx.tenant).await?;
    let (board_id, list_id) =
        match resolve_target(&mut *tx, ctx.tenant, content.board_id, content.list_id).await {
            // The board or lane was removed while the enquiry waited: a release must still work,
            // so the lead goes to the default leads board.
            Err(error) if received_at.is_some() && matches!(error.status, 404 | 422) => {
                resolve_target(&mut *tx, ctx.tenant, None, None).await?
            }
            target => target?,
        };
    store::position::lock_board_tx(&mut *tx, ctx.tenant, board_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?;
    let position = store::position::next_card_position_tx(&mut *tx, ctx.tenant, board_id, list_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?;
    let mut meta = content.meta.clone();
    if let Some(received_at) = received_at {
        meta.insert("received_at".to_owned(), json!(received_at));
    }
    let created = store::card::insert_card_tx(
        &mut *tx,
        ctx.tenant,
        &store::card::NewCard {
            list_id,
            card_type_id: card_type.id,
            name: content.name.clone(),
            description: content.message.clone(),
            position,
            parent_card_id: None,
            due_at: None,
            start_at: None,
            assignee_id: None,
            created_by: recording_user(ctx),
            job_binding_id: None,
            feature_id: None,
            meta: Value::Object(meta),
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "lead.capture: insert the lead card");
        ActionError::internal()
    })?;
    Ok(created.id)
}

/// Record an inbound enquiry as a lead card, or hold it for review when it is over a limit.
#[crate::action(
    name = "lead.capture",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn lead_capture(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: LeadCaptureIn,
) -> Result<HandlerOutput<LeadCaptureOut>, ActionError> {
    let action = ctx.action;
    let enquiry = validate(input)?;
    let content_sha256 = enquiry.content_sha256()?;
    let address = enquiry.address.clone();
    let source = enquiry.source.clone();
    lock_intake(&mut *tx, ctx.tenant).await?;

    // A double click or a retry: the same content again changes nothing.
    let identical: Option<(Uuid, Uuid, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, card_id, created_at
           FROM lead_capture
          WHERE tenant_id = $1 AND address = $2 AND content_sha256 = $3
            AND created_at > now() - interval '24 hours'
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(&address)
    .bind(&content_sha256)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    if let Some((capture_id, card_id, created_at)) = identical {
        let card = read_lead(&mut *tx, &ctx, card_id).await?;
        return Ok(HandlerOutput::ok(lead_out(
            address,
            source,
            Recorded {
                capture_id,
                created_at,
                card,
                joined: true,
            },
        )));
    }
    let mut held =
        find_identical_held_tx(&mut *tx, ctx.tenant, &enquiry, &content_sha256, action).await?;
    if held.is_none()
        && let Some(reason) = limit_reached_tx(&mut *tx, ctx.tenant, &enquiry, action).await?
    {
        held = Some(
            hold_enquiry_tx(
                &mut *tx,
                ctx.tenant,
                &enquiry,
                &content_sha256,
                reason,
                action,
            )
            .await?,
        );
    }
    if let Some(held) = held {
        let out = LeadCaptureOut {
            capture_id: held.id,
            card_id: None,
            board_id: None,
            list_id: None,
            card_type_code: LEAD_CARD_TYPE.to_owned(),
            address,
            source,
            deduplicated: held.already_held,
            created_at: held.created_at,
        };
        return Ok(if held.already_held {
            HandlerOutput::ok(out)
        } else {
            HandlerOutput::created(out)
        });
    }

    let recorded = record_enquiry(&mut *tx, &ctx, enquiry, None).await?;
    let joined = recorded.joined;
    let out = lead_out(address, source, recorded);
    Ok(if joined {
        HandlerOutput::ok(out)
    } else {
        HandlerOutput::created(out)
    })
}

fn lead_out(address: String, source: String, recorded: Recorded) -> LeadCaptureOut {
    LeadCaptureOut {
        capture_id: recorded.capture_id,
        card_id: Some(recorded.card.card.id),
        board_id: Some(recorded.card.card.board_id),
        list_id: Some(recorded.card.card.list_id),
        card_type_code: recorded.card.card_type_code,
        address,
        source,
        deduplicated: recorded.joined,
        created_at: recorded.created_at,
    }
}
