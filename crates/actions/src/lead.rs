#![forbid(unsafe_code)]
//! `lead.capture` — every inbound enquiry is recorded, and none is merged into another.
//!
//! The action is the conveyor home for the book funnel's `POST /api/requests` and the merqi site
//! form (#2377 U3). Its rules (#4595; the reasons are in `docs/plans/merqi/M4/enquiry-limits.md`):
//!
//! - **every enquiry makes its own lead card**: one `card` row of the tenant's `lead` card type
//!   plus one `lead_capture` row in the same transaction. An address is not verified, so it never
//!   decides that two enquiries come from one person; the new card names the earlier one instead;
//! - **an identical resend within 24 hours changes nothing** and returns the first reference;
//! - **over a soft limit** (per address, source or tenant) the enquiry is held for a person to
//!   review ([`crate::lead_held`]): no card, event or webhook;
//! - **at the held ceiling** the enquiry is refused `429 enquiry_not_recorded`, in words a website
//!   can show to the sender;
//! - **the reply is one reference and nothing else**, the same for all three recorded outcomes, so
//!   a website cannot leak whether an address wrote before.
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

use crate::board::events::{CARD_CREATED, RawEvent, append_raw_event};
use crate::board::views::card_out;
use crate::board::{invalid, list_error, store_error};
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
/// The card meta key that names the newest earlier lead card from the same (unverified) address.
pub const EARLIER_LEAD_META_KEY: &str = "earlier_lead_card_id";
/// The card meta key that holds the reference the sender's website received, so staff can look up
/// the one a sender quotes.
pub const LEAD_REFERENCE_META_KEY: &str = "lead_reference";
/// Card meta keys the action owns; the caller's `meta` cannot set them.
pub(crate) const RESERVED_META_KEYS: [&str; 9] = [
    "address",
    "source",
    "site",
    "locale",
    "utm",
    "consent_to_contact",
    "received_at",
    EARLIER_LEAD_META_KEY,
    LEAD_REFERENCE_META_KEY,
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

/// `lead.capture` output: a reference, whatever happened to the enquiry.
///
/// It does not say whether the enquiry is a lead, waits for review or repeats an earlier one, so
/// a website that passes the reply on cannot reveal that an address wrote before.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeadCaptureOut {
    /// The reference of the recorded enquiry. An identical resend returns the first reference.
    pub capture_id: Uuid,
}

/// The reference `lead.capture` gives out for an enquiry.
///
/// A row id holds the time it was made, so an identical resend would tell its sender when the first
/// one came in. This is a one-way hash of the id: always the same for one enquiry, and it says
/// nothing about it.
pub fn public_reference(enquiry: Uuid) -> Uuid {
    Uuid::new_v5(&enquiry, b"lead.capture reference")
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
    pub(crate) fn content_sha256(&self) -> Result<String, ActionError> {
        let bytes = serde_json::to_vec(&(&self.address, &self.source, &self.content))
            .map_err(|_| ActionError::internal())?;
        Ok(crate::spec::sha256_hex(&bytes))
    }
}

/// A recorded enquiry and its lead card.
pub(crate) struct Recorded {
    pub capture_id: Uuid,
    pub card_id: Uuid,
}

/// Text on one line: a run of white space or control characters becomes one space, so a name can
/// never look like a second field of the record.
fn one_line(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A message keeps its lines and tabs; other control characters are dropped, because Postgres
/// cannot store a NUL and a real enquiry must not be lost over one.
fn message_text(text: &str) -> String {
    text.chars()
        .filter(|c| matches!(c, '\n' | '\t') || !c.is_control())
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Validate the input. Size is checked before anything is read or stored.
fn validate(input: LeadCaptureIn) -> Result<Enquiry, ActionError> {
    let address = normalize_address(&input.address)?;
    let source = one_line(&input.source);
    if source.is_empty() || source.len() > 128 {
        return Err(invalid(
            "source",
            "invalid_value",
            "source must be 1–128 non-blank characters",
        ));
    }
    let text = |value: &Option<String>| one_line(value.as_deref().unwrap_or_default());
    let message = message_text(input.message.as_deref().unwrap_or_default());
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
    let serialized = serde_json::to_string(&meta).map_err(|_| ActionError::internal())?;
    if serialized.contains("\\u0000") {
        return Err(invalid(
            "meta",
            "invalid_value",
            "meta must not contain a NUL character",
        ));
    }
    if serialized.len() > 16 * 1024 {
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

/// The same lock for a reader: `lead.held_list` waits for a running decision and a decision waits
/// for it, so the decision can delete every stored copy of the list.
pub(crate) async fn lock_intake_shared(
    tx: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    action: &str,
) -> Result<(), ActionError> {
    sqlx::query("SELECT pg_advisory_xact_lock_shared(hashtextextended($1, 0))")
        .bind(format!("lead:intake:{}", tenant.as_uuid()))
        .execute(&mut *tx)
        .await
        .map_err(|error| store_error(error, action))?;
    Ok(())
}

/// Record an enquiry as its own lead card, with its event.
///
/// `released` is the held enquiry this came from and when it was received. The caller holds the
/// intake lock and has applied the limits.
pub(crate) async fn record_enquiry(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    enquiry: &Enquiry,
    content_sha256: &str,
    released: Option<(Uuid, DateTime<Utc>)>,
) -> Result<Recorded, ActionError> {
    let earlier: Option<Uuid> = sqlx::query_scalar(
        "SELECT card_id
           FROM lead_capture
          WHERE tenant_id = $1 AND address = $2
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(&enquiry.address)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, ctx.action))?;
    let received_at = released.map(|(_, received_at)| received_at);
    let capture_id = Uuid::now_v7();
    let reference = public_reference(released.map_or(capture_id, |(held_id, _)| held_id));
    let card_id = create_lead(&mut *tx, ctx, enquiry, reference, received_at, earlier).await?;
    sqlx::query(
        "INSERT INTO lead_capture
             (tenant_id, card_id, address, source, content_sha256, held_enquiry_id, id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(card_id)
    .bind(&enquiry.address)
    .bind(&enquiry.source)
    .bind(content_sha256)
    .bind(released.map(|(held_id, _)| held_id))
    .bind(capture_id)
    .execute(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, "lead.capture: insert the capture row");
        ActionError::internal()
    })?;
    let card = store::card::get_card_record_tx(&mut *tx, ctx.tenant, card_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?
        .ok_or_else(ActionError::internal)?;
    append_raw_event(
        &mut *tx,
        ctx,
        &RawEvent {
            topic: format!("board:{}", card.card.board_id),
            board_id: Some(card.card.board_id),
            aggregate_type: "card",
            aggregate_id: card_id,
            event_type: CARD_CREATED,
            payload: json!({
                "card_id": card_id,
                "list_id": card.card.list_id,
                "capture_id": reference,
                "source": &enquiry.source,
            }),
            data: serde_json::to_value(card_out(&card)).unwrap_or(Value::Null),
            prev_data: Value::Null,
        },
    )
    .await?;
    Ok(Recorded {
        capture_id,
        card_id,
    })
}

async fn create_lead(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    enquiry: &Enquiry,
    reference: Uuid,
    received_at: Option<DateTime<Utc>>,
    earlier: Option<Uuid>,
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
    meta.insert(LEAD_REFERENCE_META_KEY.to_owned(), json!(reference));
    if let Some(received_at) = received_at {
        meta.insert("received_at".to_owned(), json!(received_at));
    }
    if let Some(earlier) = earlier {
        meta.insert(EARLIER_LEAD_META_KEY.to_owned(), json!(earlier));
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
            created_by: (ctx.actor_kind != "service").then_some(ctx.actor_id),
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
    lock_intake(&mut *tx, ctx.tenant).await?;

    // A double click or a retry: the same content again changes nothing. A released enquiry keeps
    // the reference it was given while it was held.
    let identical: Option<Uuid> = sqlx::query_scalar(
        "SELECT coalesce(held_enquiry_id, id)
           FROM lead_capture
          WHERE tenant_id = $1 AND address = $2 AND content_sha256 = $3
            AND created_at > now() - interval '24 hours'
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(&enquiry.address)
    .bind(&content_sha256)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, action))?;
    let known = match identical {
        Some(id) => Some(id),
        None => {
            find_identical_held_tx(&mut *tx, ctx.tenant, &enquiry, &content_sha256, action).await?
        }
    };
    let enquiry_id = if let Some(id) = known {
        id
    } else if let Some(reason) = limit_reached_tx(&mut *tx, ctx.tenant, &enquiry, action).await? {
        hold_enquiry_tx(
            &mut *tx,
            ctx.tenant,
            &enquiry,
            &content_sha256,
            reason,
            action,
        )
        .await?
    } else {
        record_enquiry(&mut *tx, &ctx, &enquiry, &content_sha256, None)
            .await?
            .capture_id
    };
    // One status for every outcome: a different one would say the address wrote before.
    Ok(HandlerOutput::created(LeadCaptureOut {
        capture_id: public_reference(enquiry_id),
    }))
}
