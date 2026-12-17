#![forbid(unsafe_code)]
//! Marketing campaigns and lead intake (AS-31, conveyor#2719).
//!
//! A campaign is one tenant-scoped row whose brief is reviewed before creation; a lead is one
//! typed card (`crm_lead`) plus the `lead` row that records its accountable seat, source and
//! consent to contact. The lead card's typed custom fields are ensured on the board and
//! populated in the same transaction as the card and the lead row, so a refused intake writes
//! no row of either kind.
//!
//! `campaign.create` fails closed when the tenant has no published campaign contract: the
//! contract is an active, published `document` whose `meta.kind` is `campaign_contract`.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use conveyor_domain::{Card, Code, TenantId};
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

use crate::board::{self, BoardStoreError, NewCardType};
use crate::card::{self, CardStoreError, NewCard};
use crate::custom_field::{self, CustomFieldStoreError, NewCustomField};
use crate::list::{self, ListStoreError};
use crate::position;

/// The card type code every lead card carries.
pub const LEAD_CARD_TYPE_CODE: &str = "crm_lead";

/// The custom fields a typed lead card carries: `(name, kind)`.
pub const LEAD_FIELDS: [(&str, &str); 6] = [
    ("accountable_seat", "text"),
    ("consent_to_contact", "checkbox"),
    ("qualified", "checkbox"),
    ("source", "text"),
    ("campaign_id", "text"),
    ("email", "text"),
];

/// The document `meta.kind` that marks a published campaign contract.
pub const CAMPAIGN_CONTRACT_KIND: &str = "campaign_contract";

/// Failures that are more than a database error.
#[derive(Debug, thiserror::Error)]
pub enum CampaignStoreError {
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    /// A board or card-type operation failed.
    #[error(transparent)]
    Board(#[from] BoardStoreError),
    /// A lane operation failed.
    #[error(transparent)]
    List(#[from] ListStoreError),
    /// A card operation failed.
    #[error(transparent)]
    Card(#[from] CardStoreError),
    /// A custom-field operation failed.
    #[error(transparent)]
    CustomField(#[from] CustomFieldStoreError),
    /// The named lane is absent in the caller's tenant.
    #[error("the lane does not exist in this tenant")]
    ListNotFound,
    /// The lane belongs to another board.
    #[error("the lane is not on the given board")]
    ListBoardMismatch,
    /// The card type did not read back after ensure.
    #[error("the crm_lead card type is missing after ensure")]
    MissingCardType,
}

/// One campaign row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CampaignRecord {
    /// Row id.
    pub id: Uuid,
    /// Campaign name.
    pub name: String,
    /// The reviewed brief.
    pub brief: Value,
    /// The accountable marketing seat (`app_user.id`).
    pub accountable_seat: Uuid,
    /// `active | draft | archived`.
    pub status: String,
    /// The lead card created with the campaign, when one exists.
    pub lead_card_id: Option<Uuid>,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// One lead row beside its typed card.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct LeadRecord {
    /// Row id.
    pub id: Uuid,
    /// The campaign that produced the lead, when one did.
    pub campaign_id: Option<Uuid>,
    /// The lead card.
    pub card_id: Uuid,
    /// Lead display name.
    pub name: String,
    /// Contact email, when recorded.
    pub email: Option<String>,
    /// Where the lead came from.
    pub source: String,
    /// The accountable seat (`app_user.id`).
    pub accountable_seat: Uuid,
    /// Whether the lead consented to contact.
    pub consent_to_contact: bool,
    /// When the consent was recorded; `None` when not granted.
    pub consent_recorded_at: Option<DateTime<Utc>>,
    /// Qualification evidence recorded beside the typed fields.
    pub qualification: Value,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

/// A lead to write.
#[derive(Clone, Debug)]
pub struct NewLead {
    /// The campaign, when the lead belongs to one.
    pub campaign_id: Option<Uuid>,
    /// The typed card the lead is written on.
    pub card_id: Uuid,
    /// Lead display name.
    pub name: String,
    /// Contact email.
    pub email: Option<String>,
    /// Source label.
    pub source: String,
    /// Accountable seat (`app_user.id`).
    pub accountable_seat: Uuid,
    /// Whether consent to contact was recorded.
    pub consent_to_contact: bool,
    /// Qualification evidence document.
    pub qualification: Value,
}

const CAMPAIGN_COLUMNS: &str = "id, name, brief, accountable_seat, status, lead_card_id, \
                                 version, created_at, updated_at";
const LEAD_COLUMNS: &str = "id, campaign_id, card_id, name, email, source, accountable_seat, \
                            consent_to_contact, consent_recorded_at, qualification, version, \
                            created_at, updated_at";

/// Whether `user_id` is an active member of the tenant.
pub async fn is_tenant_member_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM membership m
              JOIN app_user u ON u.id = m.user_id
             WHERE m.tenant_id = $1 AND m.user_id = $2 AND u.status = 'active'
        )",
    )
    .bind(tenant.as_uuid())
    .bind(user_id)
    .fetch_one(&mut *conn)
    .await
}

/// The published campaign contract for the tenant, when one exists.
pub async fn published_campaign_contract_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM document
          WHERE tenant_id = $1
            AND status = 'active'
            AND published_at IS NOT NULL
            AND meta->>'kind' = $2
          ORDER BY published_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(CAMPAIGN_CONTRACT_KIND)
    .fetch_optional(&mut *conn)
    .await
}

/// Insert one campaign row.
pub async fn insert_campaign_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    name: &str,
    brief: &Value,
    accountable_seat: Uuid,
) -> Result<CampaignRecord, CampaignStoreError> {
    let sql = format!(
        "INSERT INTO campaign (tenant_id, name, brief, accountable_seat)
         VALUES ($1, $2, $3, $4)
         RETURNING {CAMPAIGN_COLUMNS}"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(name)
        .bind(brief)
        .bind(accountable_seat)
        .fetch_one(&mut *conn)
        .await?)
}

/// Read one campaign row in the caller's tenant.
pub async fn get_campaign_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<CampaignRecord>, sqlx::Error> {
    let sql = format!("SELECT {CAMPAIGN_COLUMNS} FROM campaign WHERE tenant_id = $1 AND id = $2");
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// Record the lead card on its campaign.
pub async fn set_campaign_lead_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
    lead_card_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE campaign
            SET lead_card_id = $3, version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(campaign_id)
    .bind(lead_card_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Insert one typed lead card on a board lane.
pub async fn insert_lead_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    board_id: Uuid,
    list_id: Uuid,
    name: &str,
    created_by: Option<Uuid>,
    meta: &Value,
) -> Result<Card, CampaignStoreError> {
    let lane = list::get_list_record_tx(&mut *conn, tenant, list_id)
        .await?
        .ok_or(CampaignStoreError::ListNotFound)?;
    if lane.list.board_id != board_id {
        return Err(CampaignStoreError::ListBoardMismatch);
    }
    let code = Code::parse(LEAD_CARD_TYPE_CODE)
        .map_err(|error| CampaignStoreError::Board(error.into()))?;
    board::ensure_card_type_tx(&mut *conn, tenant, &NewCardType::new(code, "CRM lead")).await?;
    let card_type = board::get_card_type_by_code_tx(&mut *conn, tenant, LEAD_CARD_TYPE_CODE)
        .await?
        .ok_or(CampaignStoreError::MissingCardType)?;
    position::lock_board_tx(&mut *conn, tenant, board_id).await?;
    let position = position::next_card_position_tx(&mut *conn, tenant, board_id, list_id).await?;
    let card = card::insert_card_tx(
        &mut *conn,
        tenant,
        &NewCard {
            list_id,
            card_type_id: card_type.id,
            name: name.to_owned(),
            description: String::new(),
            position,
            parent_card_id: None,
            due_at: None,
            start_at: None,
            assignee_id: None,
            created_by,
            job_binding_id: None,
            feature_id: None,
            meta: meta.clone(),
        },
    )
    .await?;
    Ok(card)
}

/// Ensure every typed lead custom field exists on the board, returning their ids by name.
pub async fn ensure_lead_fields_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    board_id: Uuid,
) -> Result<HashMap<String, Uuid>, CampaignStoreError> {
    let existing = board::list_custom_fields_tx(&mut *conn, tenant, board_id).await?;
    let mut fields: HashMap<String, Uuid> = existing
        .into_iter()
        .map(|field| (field.name, field.id))
        .collect();
    for (name, kind) in LEAD_FIELDS {
        if fields.contains_key(name) {
            continue;
        }
        let position =
            custom_field::next_custom_field_position_tx(&mut *conn, tenant, board_id).await?;
        let created = custom_field::insert_custom_field_tx(
            &mut *conn,
            tenant,
            &NewCustomField {
                board_id,
                group_name: "lead".to_owned(),
                group_position: Decimal::ZERO,
                name: name.to_owned(),
                kind: kind.to_owned(),
                options: Value::Array(Vec::new()),
                position,
            },
        )
        .await?;
        fields.insert(name.to_owned(), created.id);
    }
    Ok(fields)
}

/// Write one typed field value on the lead card.
pub async fn set_lead_field_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    custom_field_id: Uuid,
    content: &Value,
) -> Result<(), CampaignStoreError> {
    custom_field::upsert_value_tx(&mut *conn, tenant, card_id, custom_field_id, content).await?;
    Ok(())
}

/// Insert one lead row.
pub async fn insert_lead_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewLead,
) -> Result<LeadRecord, CampaignStoreError> {
    let sql = format!(
        "INSERT INTO lead
             (tenant_id, campaign_id, card_id, name, email, source, accountable_seat,
              consent_to_contact, consent_recorded_at, qualification)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8,
                 CASE WHEN $8 THEN now() ELSE NULL END, $9)
         RETURNING {LEAD_COLUMNS}"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.campaign_id)
        .bind(new.card_id)
        .bind(&new.name)
        .bind(new.email.as_deref())
        .bind(&new.source)
        .bind(new.accountable_seat)
        .bind(new.consent_to_contact)
        .bind(&new.qualification)
        .fetch_one(&mut *conn)
        .await?)
}

/// Read the lead row of a card, when the card is a lead.
pub async fn get_lead_by_card_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<LeadRecord>, sqlx::Error> {
    let sql = format!("SELECT {LEAD_COLUMNS} FROM lead WHERE tenant_id = $1 AND card_id = $2");
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(card_id)
        .fetch_optional(&mut *conn)
        .await
}

/// Read one named custom-field value on a card.
pub async fn card_field_value_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    name: &str,
) -> Result<Option<Value>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT v.content
           FROM custom_field f
           JOIN custom_field_value v
             ON v.tenant_id = f.tenant_id AND v.custom_field_id = f.id
           JOIN card c
             ON c.tenant_id = f.tenant_id AND c.board_id = f.board_id AND c.id = v.card_id
          WHERE f.tenant_id = $1 AND v.card_id = $2 AND f.name = $3
          ORDER BY f.position, f.id
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(name)
    .fetch_optional(&mut *conn)
    .await
}
