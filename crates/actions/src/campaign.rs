#![forbid(unsafe_code)]
//! AS-31 — marketing campaign and lead intake actions (conveyor#2719).
//!
//! `campaign.create` turns a reviewed brief into one campaign row and one typed lead card; it
//! fails closed when the tenant has no published campaign contract, before any model call.
//! `lead.intake` is the pull-based intake: a lead without a recorded consent to contact or an
//! accountable seat is refused 422 and writes no row. The lead card's typed custom fields are
//! ensured on the board and written in the same transaction.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use conveyor_store as store;
use conveyor_store::campaign::NewLead;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

/// `campaign.create` — a reviewed brief and its accountable seat.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignCreateIn {
    /// The campaign name.
    pub name: String,
    /// The reviewed campaign brief as a JSON object; `reviewed` must be `true`.
    pub brief: Value,
    /// The accountable marketing seat (`app_user.id`), an active member of the tenant.
    pub accountable_seat: Uuid,
    /// The CRM board that will carry the typed lead card.
    pub board_id: Uuid,
    /// The lane the lead card is born in.
    pub list_id: Uuid,
    /// The name of the lead produced by the brief.
    pub lead_name: String,
    /// The lead's contact email, when one is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_email: Option<String>,
    /// Whether the lead has consented to contact; recorded as a typed field and consent row.
    #[serde(default)]
    pub lead_consent: bool,
    /// The lead source label; `campaign` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_source: Option<String>,
}

/// The campaign and its typed lead as `campaign.create` returns them.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct CampaignCreateOut {
    /// The written campaign row.
    pub campaign_id: String,
    /// The campaign name.
    pub name: String,
    /// The accountable marketing seat.
    pub accountable_seat: String,
    /// The campaign status.
    pub status: String,
    /// The written lead row.
    pub lead_id: String,
    /// The typed lead card.
    pub lead_card_id: String,
    /// The lead's display name.
    pub lead_name: String,
    /// The board the lead card sits on.
    pub board_id: String,
    /// The lane the lead card was born in.
    pub list_id: String,
    /// Whether the lead consented to contact.
    pub consent_to_contact: bool,
    /// The typed custom fields ensured on the board, keyed by field name.
    pub custom_fields: Value,
    /// The campaign row version.
    pub version: i64,
}

/// `lead.intake` — one pull-based lead with its consent and accountable seat.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeadIntakeIn {
    /// The lead's display name.
    pub name: String,
    /// The lead's contact email, when one is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The CRM board that carries the typed lead card.
    pub board_id: Uuid,
    /// The lane the lead card is born in.
    pub list_id: Uuid,
    /// The campaign the lead belongs to, when one does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub campaign_id: Option<Uuid>,
    /// The accountable seat (`app_user.id`); absent is refused 422.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accountable_seat: Option<Uuid>,
    /// Whether a consent to contact was recorded; false is refused 422.
    #[serde(default)]
    pub consent_to_contact: bool,
    /// The lead source label; `intake` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The qualification evidence document; carries `qualified` for the typed field.
    #[serde(default)]
    pub qualification: Value,
}

/// A lead as `lead.intake` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LeadOut {
    /// The lead row.
    pub id: String,
    /// The typed lead card.
    pub card_id: String,
    /// The campaign the lead belongs to, when one.
    pub campaign_id: Option<String>,
    /// The lead's display name.
    pub name: String,
    /// The lead's contact email, when one is known.
    pub email: Option<String>,
    /// The lead source.
    pub source: String,
    /// The accountable seat.
    pub accountable_seat: String,
    /// Whether the lead consented to contact.
    pub consent_to_contact: bool,
    /// When the consent was recorded.
    pub consent_recorded_at: Option<DateTime<Utc>>,
    /// The typed custom fields ensured on the board, keyed by field name.
    pub custom_fields: Value,
    /// The lead row version.
    pub version: i64,
}

struct LeadWritten {
    lead: store::campaign::LeadRecord,
    card_id: Uuid,
    custom_fields: HashMap<String, Uuid>,
}

fn campaign_error(error: store::campaign::CampaignStoreError, action: &str) -> ActionError {
    use store::campaign::CampaignStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::Board(error) => match error {
            store::BoardStoreError::Database(error) => store_error(error, action),
            store::BoardStoreError::Parent(parent) => crate::control::parent_error(parent, action),
            store::BoardStoreError::List(error) => match error {
                store::ListStoreError::Database(error) => store_error(error, action),
                store::ListStoreError::Parent(parent) => {
                    crate::control::parent_error(parent, action)
                }
                other => {
                    tracing::error!(%other, action, "campaign lane error");
                    ActionError::internal()
                }
            },
            other => {
                tracing::error!(%other, action, "campaign board error");
                ActionError::internal()
            }
        },
        E::List(error) => match error {
            store::ListStoreError::Database(error) => store_error(error, action),
            store::ListStoreError::Parent(parent) => crate::control::parent_error(parent, action),
            other => {
                tracing::error!(%other, action, "campaign lane error");
                ActionError::internal()
            }
        },
        E::Card(error) => match error {
            store::CardStoreError::Database(error) => store_error(error, action),
            store::CardStoreError::Parent(parent) => crate::control::parent_error(parent, action),
            store::CardStoreError::ListNotFound => ActionError::resource_not_found("such list"),
            store::CardStoreError::ParentCardOnAnotherBoard => invalid(
                "parent_card_id",
                "invalid_value",
                "the parent card is on another board",
            ),
            store::CardStoreError::Feature(_) => ActionError::internal(),
        },
        E::CustomField(error) => match error {
            store::CustomFieldStoreError::Database(error) => store_error(error, action),
            store::CustomFieldStoreError::Parent(parent) => {
                crate::control::parent_error(parent, action)
            }
        },
        E::ListNotFound => ActionError::resource_not_found("such list"),
        E::ListBoardMismatch => invalid(
            "list_id",
            "invalid_value",
            "the lane is not on the given board",
        ),
        E::MissingCardType => ActionError::internal(),
    }
}

#[allow(clippy::too_many_arguments)] // the lead's typed fields are the draft's columns
async fn write_lead_tx(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    board_id: Uuid,
    list_id: Uuid,
    campaign_id: Option<Uuid>,
    name: &str,
    email: Option<&str>,
    source: &str,
    accountable_seat: Uuid,
    consent_to_contact: bool,
    qualification: &Value,
) -> Result<LeadWritten, ActionError> {
    let fields = store::campaign::ensure_lead_fields_tx(&mut *conn, ctx.tenant, board_id)
        .await
        .map_err(|error| campaign_error(error, ctx.action))?;
    let meta = json!({
        "lead": true,
        "source": source,
        "campaign_id": campaign_id.map(|id| id.to_string()),
        "accountable_seat": accountable_seat.to_string(),
    });
    let card = store::campaign::insert_lead_card_tx(
        &mut *conn,
        ctx.tenant,
        board_id,
        list_id,
        name,
        Some(ctx.actor_id),
        &meta,
    )
    .await
    .map_err(|error| campaign_error(error, ctx.action))?;
    let qualified = qualification
        .get("qualified")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let values: [(&str, Value); 6] = [
        ("accountable_seat", json!(accountable_seat.to_string())),
        ("consent_to_contact", json!(consent_to_contact)),
        ("qualified", json!(qualified)),
        ("source", json!(source)),
        (
            "campaign_id",
            json!(campaign_id.map(|id| id.to_string()).unwrap_or_default()),
        ),
        ("email", json!(email.unwrap_or(""))),
    ];
    for (field_name, content) in values {
        let field_id = fields
            .get(field_name)
            .copied()
            .ok_or_else(ActionError::internal)?;
        store::campaign::set_lead_field_tx(&mut *conn, ctx.tenant, card.id, field_id, &content)
            .await
            .map_err(|error| campaign_error(error, ctx.action))?;
    }
    let lead = store::campaign::insert_lead_tx(
        &mut *conn,
        ctx.tenant,
        &NewLead {
            campaign_id,
            card_id: card.id,
            name: name.to_owned(),
            email: email.map(str::to_owned),
            source: source.to_owned(),
            accountable_seat,
            consent_to_contact,
            qualification: qualification.clone(),
        },
    )
    .await
    .map_err(|error| campaign_error(error, ctx.action))?;
    Ok(LeadWritten {
        lead,
        card_id: card.id,
        custom_fields: fields,
    })
}

/// Turn a reviewed campaign brief into exactly one campaign row and one typed lead card.
///
/// The campaign contract is a prerequisite: no published campaign contract for the tenant is a
/// `409 campaign_contract_missing` before any row or model call is written.
#[crate::action(
    name = "campaign.create",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn campaign_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: CampaignCreateIn,
) -> Result<HandlerOutput<CampaignCreateOut>, ActionError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    if !input.brief.is_object()
        || input.brief.get("reviewed").and_then(Value::as_bool) != Some(true)
    {
        return Err(invalid(
            "brief",
            "not_reviewed",
            "a campaign brief must be a JSON object with `reviewed: true`",
        ));
    }
    let lead_name = input.lead_name.trim();
    if lead_name.is_empty() {
        return Err(invalid("lead_name", "required", "must not be empty"));
    }
    if !store::campaign::is_tenant_member_tx(&mut *tx, ctx.tenant, input.accountable_seat)
        .await
        .map_err(|error| store_error(error, ctx.action))?
    {
        return Err(invalid(
            "accountable_seat",
            "invalid_value",
            "the accountable seat must be an active member of this tenant",
        ));
    }
    if store::campaign::published_campaign_contract_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_error(error, ctx.action))?
        .is_none()
    {
        return Err(ActionError::new(
            409,
            "campaign_contract_missing",
            "no published campaign contract for this tenant; campaign.create fails closed before \
             any model call",
        ));
    }
    let campaign = store::campaign::insert_campaign_tx(
        &mut *tx,
        ctx.tenant,
        name,
        &input.brief,
        input.accountable_seat,
    )
    .await
    .map_err(|error| campaign_error(error, ctx.action))?;
    let source = input
        .lead_source
        .as_deref()
        .map(str::trim)
        .filter(|source| !source.is_empty())
        .unwrap_or("campaign");
    let lead = write_lead_tx(
        &mut *tx,
        &ctx,
        input.board_id,
        input.list_id,
        Some(campaign.id),
        lead_name,
        input.lead_email.as_deref(),
        source,
        input.accountable_seat,
        input.lead_consent,
        &json!({}),
    )
    .await?;
    store::campaign::set_campaign_lead_card_tx(&mut *tx, ctx.tenant, campaign.id, lead.card_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?;
    Ok(HandlerOutput::created(CampaignCreateOut {
        campaign_id: campaign.id.to_string(),
        name: campaign.name,
        accountable_seat: campaign.accountable_seat.to_string(),
        status: campaign.status,
        lead_id: lead.lead.id.to_string(),
        lead_card_id: lead.card_id.to_string(),
        lead_name: lead.lead.name,
        board_id: input.board_id.to_string(),
        list_id: input.list_id.to_string(),
        consent_to_contact: lead.lead.consent_to_contact,
        custom_fields: serde_json::to_value(lead.custom_fields).unwrap_or(Value::Null),
        version: campaign.version,
    }))
}

/// Pull-based lead intake: a lead without a recorded consent or accountable seat is refused 422.
#[crate::action(
    name = "lead.intake",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn lead_intake(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: LeadIntakeIn,
) -> Result<HandlerOutput<LeadOut>, ActionError> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    let Some(accountable_seat) = input.accountable_seat else {
        return Err(invalid(
            "accountable_seat",
            "required",
            "a lead needs an accountable seat",
        ));
    };
    if !input.consent_to_contact {
        return Err(invalid(
            "consent_to_contact",
            "required",
            "a lead intake needs a recorded consent to contact",
        ));
    }
    if !store::campaign::is_tenant_member_tx(&mut *tx, ctx.tenant, accountable_seat)
        .await
        .map_err(|error| store_error(error, ctx.action))?
    {
        return Err(invalid(
            "accountable_seat",
            "invalid_value",
            "the accountable seat must be an active member of this tenant",
        ));
    }
    if let Some(campaign_id) = input.campaign_id
        && store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, campaign_id)
            .await
            .map_err(|error| store_error(error, ctx.action))?
            .is_none()
    {
        return Err(ActionError::resource_not_found("such campaign"));
    }
    let source = input
        .source
        .as_deref()
        .map(str::trim)
        .filter(|source| !source.is_empty())
        .unwrap_or("intake");
    let qualification = if input.qualification.is_null() {
        json!({})
    } else {
        input.qualification.clone()
    };
    let lead = write_lead_tx(
        &mut *tx,
        &ctx,
        input.board_id,
        input.list_id,
        input.campaign_id,
        name,
        input.email.as_deref(),
        source,
        accountable_seat,
        input.consent_to_contact,
        &qualification,
    )
    .await?;
    Ok(HandlerOutput::created(LeadOut {
        id: lead.lead.id.to_string(),
        card_id: lead.card_id.to_string(),
        campaign_id: lead.lead.campaign_id.map(|id| id.to_string()),
        name: lead.lead.name,
        email: lead.lead.email,
        source: lead.lead.source,
        accountable_seat: lead.lead.accountable_seat.to_string(),
        consent_to_contact: lead.lead.consent_to_contact,
        consent_recorded_at: lead.lead.consent_recorded_at,
        custom_fields: serde_json::to_value(lead.custom_fields).unwrap_or(Value::Null),
        version: lead.lead.version,
    }))
}
