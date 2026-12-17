#![forbid(unsafe_code)]
//! `lead.capture` — one inbound request becomes exactly one typed lead card (#2377 U3).
//!
//! The action is the conveyor home for the book funnel's `POST /api/requests` and the merqi site
//! form. Its rules are the measured parity rows:
//!
//! - **one request, one lead card**: a new capture writes one `card` row of the tenant's `lead`
//!   card type plus one `lead_capture` row in the same transaction;
//! - **same address inside 10 minutes returns the existing outcome**: the same card id, capture
//!   id and first-seen time, with `deduplicated: true`, and no second card or capture row;
//! - **caps**: 3 captures per address and 20 per source in a rolling 24 hours, refused `429`
//!   (`lead_address_cap` / `lead_source_cap`).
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
use crate::spec::HandlerOutput;

/// The card type code every captured lead carries.
pub const LEAD_CARD_TYPE: &str = "lead";
/// The lazily provisioned project key for a tenant's default leads board.
pub const DEFAULT_LEADS_PROJECT_KEY: &str = "LEADS";
/// The lazily provisioned project/board name.
pub const DEFAULT_LEADS_BOARD_NAME: &str = "Leads";
/// The dedupe window, in minutes, for a repeat from the same address.
pub const DEDUPE_WINDOW_MINUTES: i64 = 10;
/// The rolling-day cap per address.
pub const DAILY_PER_ADDRESS: i64 = 3;
/// The rolling-day cap per source (site, campaign or connector).
pub const DAILY_PER_SOURCE: i64 = 20;

/// `lead.capture` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeadCaptureIn {
    /// The lead's email address; trimmed and lower-cased before dedupe and storage.
    pub address: String,
    /// The source (site slug, campaign or connector) the 20/day cap counts.
    pub source: String,
    /// The lead's display name; defaults to the address.
    #[serde(default)]
    pub name: Option<String>,
    /// Free-text message from the request form.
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

/// `lead.capture` output. A repeat inside ten minutes returns the same capture and card ids with
/// `deduplicated: true`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeadCaptureOut {
    /// The `lead_capture` row id (the dedupe unit).
    pub capture_id: Uuid,
    /// The lead card id.
    pub card_id: Uuid,
    /// The card's board.
    pub board_id: Uuid,
    /// The lane the card was born in.
    pub list_id: Uuid,
    /// The card type code (`lead`).
    pub card_type_code: String,
    /// The normalised address.
    pub address: String,
    /// The source that was recorded (the existing row's source on a dedupe).
    pub source: String,
    /// `true` when this call returned the capture made inside the last ten minutes.
    pub deduplicated: bool,
    /// When the capture was first recorded.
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
    input: &LeadCaptureIn,
) -> Result<(Uuid, Uuid), ActionError> {
    let board_id = if let Some(list_id) = input.list_id {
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
        if let Some(board_id) = input.board_id
            && board_id != lane.list.board_id
        {
            return Err(invalid(
                "list_id",
                "invalid_value",
                "the lane is not on the given board",
            ));
        }
        return Ok((lane.list.board_id, lane.list.id));
    } else if let Some(board_id) = input.board_id {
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

/// Capture an inbound lead as one typed `lead` card.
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

    // Serialise concurrent captures for this address and this source before reading the dedupe
    // window and the caps: the counts and the insert are one decision.
    let tenant_key = ctx.tenant.as_uuid();
    lock_key(&mut *tx, &format!("lead:address:{tenant_key}:{address}")).await?;
    lock_key(&mut *tx, &format!("lead:source:{tenant_key}:{source}")).await?;

    let existing: Option<(Uuid, Uuid, String, DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, card_id, source, created_at
           FROM lead_capture
          WHERE tenant_id = $1 AND address = $2
            AND created_at > now() - interval '10 minutes'
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant_key)
    .bind(&address)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| store_error(error, "lead.capture"))?;
    if let Some((capture_id, card_id, recorded_source, created_at)) = existing {
        let record = store::card::get_card_record_tx(&mut *tx, ctx.tenant, card_id)
            .await
            .map_err(|error| store_error(error, "lead.capture"))?
            .ok_or_else(ActionError::internal)?;
        return Ok(HandlerOutput::ok(LeadCaptureOut {
            capture_id,
            card_id,
            board_id: record.card.board_id,
            list_id: record.card.list_id,
            card_type_code: record.card_type_code,
            address,
            source: recorded_source,
            deduplicated: true,
            created_at,
        }));
    }

    let address_count: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint
           FROM lead_capture
          WHERE tenant_id = $1 AND address = $2
            AND created_at > now() - interval '24 hours'",
    )
    .bind(tenant_key)
    .bind(&address)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, "lead.capture"))?;
    if address_count >= DAILY_PER_ADDRESS {
        return Err(ActionError::new(
            429,
            "lead_address_cap",
            format!(
                "this address already produced {} leads in the last 24 hours",
                DAILY_PER_ADDRESS
            ),
        ));
    }
    let source_count: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint
           FROM lead_capture
          WHERE tenant_id = $1 AND source = $2
            AND created_at > now() - interval '24 hours'",
    )
    .bind(tenant_key)
    .bind(&source)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| store_error(error, "lead.capture"))?;
    if source_count >= DAILY_PER_SOURCE {
        return Err(ActionError::new(
            429,
            "lead_source_cap",
            format!(
                "this source already produced {} leads in the last 24 hours",
                DAILY_PER_SOURCE
            ),
        ));
    }

    let card_type = ensure_lead_card_type(&mut *tx, ctx.tenant).await?;

    let mut meta_map = serde_json::Map::new();
    meta_map.insert("address".to_owned(), Value::String(address.clone()));
    meta_map.insert("source".to_owned(), Value::String(source.clone()));
    meta_map.insert(
        "consent_to_contact".to_owned(),
        Value::Bool(input.consent_to_contact),
    );
    if let Some(site) = input
        .site
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        meta_map.insert("site".to_owned(), Value::String(site.to_owned()));
    }
    if let Some(locale) = input
        .locale
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        meta_map.insert("locale".to_owned(), Value::String(locale.to_owned()));
    }
    if let Some(utm) = &input.utm {
        meta_map.insert(
            "utm".to_owned(),
            serde_json::to_value(utm).unwrap_or(Value::Null),
        );
    }
    if let Some(extra) = &input.meta {
        let Some(object) = extra.as_object() else {
            return Err(invalid(
                "meta",
                "invalid_value",
                "meta must be a JSON object",
            ));
        };
        for (key, value) in object {
            if matches!(
                key.as_str(),
                "address" | "source" | "site" | "locale" | "utm" | "consent_to_contact"
            ) {
                continue;
            }
            meta_map.insert(key.clone(), value.clone());
        }
    }
    let meta = Value::Object(meta_map);
    let size = serde_json::to_vec(&meta)
        .map(|bytes| bytes.len())
        .unwrap_or(usize::MAX);
    if size > 16 * 1024 {
        return Err(invalid(
            "meta",
            "too_large",
            "the merged card meta must be at most 16 KiB when serialized",
        ));
    }
    let name = match input
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        Some(name) => name.to_owned(),
        None => address.clone(),
    };
    let description = input
        .message
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .to_owned();

    let (board_id, list_id) = resolve_target(&mut *tx, ctx.tenant, &input).await?;
    store::position::lock_board_tx(&mut *tx, ctx.tenant, board_id)
        .await
        .map_err(|error| store_error(error, "lead.capture"))?;
    let position = store::position::next_card_position_tx(&mut *tx, ctx.tenant, board_id, list_id)
        .await
        .map_err(|error| store_error(error, "lead.capture"))?;
    let created = store::card::insert_card_tx(
        &mut *tx,
        ctx.tenant,
        &store::card::NewCard {
            list_id,
            card_type_id: card_type.id,
            name,
            description,
            position,
            parent_card_id: None,
            due_at: None,
            start_at: None,
            assignee_id: None,
            created_by: if ctx.actor_kind == "service" {
                None
            } else {
                Some(ctx.actor_id)
            },
            job_binding_id: None,
            feature_id: None,
            meta,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "lead.capture: insert the lead card");
        ActionError::internal()
    })?;
    let record = store::card::get_card_record_tx(&mut *tx, ctx.tenant, created.id)
        .await
        .map_err(|error| store_error(error, "lead.capture"))?
        .ok_or_else(ActionError::internal)?;

    let (capture_id, created_at): (Uuid, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO lead_capture (tenant_id, card_id, address, source)
         VALUES ($1, $2, $3, $4)
         RETURNING id, created_at",
    )
    .bind(tenant_key)
    .bind(record.card.id)
    .bind(&address)
    .bind(&source)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(%error, "lead.capture: insert the capture row");
        ActionError::internal()
    })?;

    append_raw_event(
        &mut *tx,
        &ctx,
        &RawEvent {
            topic: format!("board:{}", record.card.board_id),
            board_id: Some(record.card.board_id),
            aggregate_type: "card",
            aggregate_id: record.card.id,
            event_type: CARD_CREATED,
            payload: json!({
                "card_id": record.card.id,
                "list_id": record.card.list_id,
                "capture_id": capture_id,
                "source": &source,
            }),
            data: serde_json::to_value(card_out(&record)).unwrap_or(Value::Null),
            prev_data: Value::Null,
        },
    )
    .await?;

    Ok(HandlerOutput::created(LeadCaptureOut {
        capture_id,
        card_id: record.card.id,
        board_id: record.card.board_id,
        list_id: record.card.list_id,
        card_type_code: record.card_type_code,
        address,
        source,
        deduplicated: false,
        created_at,
    }))
}
