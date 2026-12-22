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
    /// The programme the campaign rolls up to, when anchored (C-U4).
    pub programme_id: Option<Uuid>,
    /// The project the campaign delivers under, when anchored (C-U4).
    pub project_id: Option<Uuid>,
    /// The strategy set the campaign executes, when anchored (C-U4).
    pub strategy_set_id: Option<Uuid>,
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
                                 programme_id, project_id, strategy_set_id, \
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
#[allow(clippy::too_many_arguments)]
pub async fn insert_campaign_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    name: &str,
    brief: &Value,
    accountable_seat: Uuid,
    programme_id: Uuid,
    project_id: Uuid,
    strategy_set_id: Uuid,
) -> Result<CampaignRecord, CampaignStoreError> {
    let sql = format!(
        "INSERT INTO campaign
             (tenant_id, name, brief, accountable_seat, programme_id, project_id,
              strategy_set_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {CAMPAIGN_COLUMNS}"
    );
    Ok(sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(name)
        .bind(brief)
        .bind(accountable_seat)
        .bind(programme_id)
        .bind(project_id)
        .bind(strategy_set_id)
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

// ── C-U4 join-anchor validation and reads ────────────────────────────────────────────────

/// The scope anchors a strategy set carries.
#[derive(Clone, Copy, Debug)]
pub struct StrategySetAnchor {
    /// The programme anchor, when set.
    pub programme_id: Option<Uuid>,
    /// The portfolio anchor, when set.
    pub portfolio_id: Option<Uuid>,
}

/// Read a strategy set's scope anchors in the caller's tenant, or `None` when it is absent.
pub async fn strategy_set_anchor_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    strategy_set_id: Uuid,
) -> Result<Option<StrategySetAnchor>, sqlx::Error> {
    let row: Option<(Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
        "SELECT programme_id, portfolio_id
           FROM strategy_set
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(strategy_set_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(|(programme_id, portfolio_id)| StrategySetAnchor {
        programme_id,
        portfolio_id,
    }))
}

/// The programme and portfolio anchors of a project in the caller's tenant, or `None` when absent.
#[derive(Clone, Debug)]
pub struct ProjectAnchor {
    /// The programme the project belongs to, when set.
    pub programme_id: Option<Uuid>,
    /// The portfolio the project belongs to, when set.
    pub portfolio_id: Option<Uuid>,
}

/// Read a project's scope anchors in the caller's tenant, or `None` when it is absent.
pub async fn project_anchor_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<Option<ProjectAnchor>, sqlx::Error> {
    let row: Option<(Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
        "SELECT programme_id, portfolio_id
           FROM project
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(|(programme_id, portfolio_id)| ProjectAnchor {
        programme_id,
        portfolio_id,
    }))
}

/// Read the portfolio anchor of a programme in the caller's tenant, or `None` when absent.
pub async fn programme_portfolio_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT portfolio_id
           FROM programme
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(programme_id)
    .fetch_optional(&mut *conn)
    .await
}

/// The programme and portfolio anchors of a model in the caller's tenant.
#[derive(Clone, Debug)]
pub struct ModelAnchor {
    /// The programme the model is anchored to, when set.
    pub programme_id: Option<Uuid>,
    /// The portfolio the model is anchored to, when set.
    pub portfolio_id: Option<Uuid>,
}

/// Read a model's scope anchors in the caller's tenant, or `None` when absent.
pub async fn model_anchors_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    model_id: Uuid,
) -> Result<Option<ModelAnchor>, sqlx::Error> {
    let row: Option<(Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
        "SELECT programme_id, portfolio_id
           FROM model
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(model_id)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row.map(|(programme_id, portfolio_id)| ModelAnchor {
        programme_id,
        portfolio_id,
    }))
}

/// Read one model element's kind and model in the caller's tenant, or `None` when absent.
pub async fn model_element_kind_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    element_id: Uuid,
) -> Result<Option<(String, Uuid)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT kind, model_id
           FROM model_element
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(element_id)
    .fetch_optional(&mut *conn)
    .await
}

/// The published revision of `model_id` whose frozen graph contains `element_id`, if any.
///
/// Mirrors `published_model_revision_tx` in `crates/store/src/architecture.rs`: only the model
/// header's `published_revision_id` joined to a `published` `model` revision counts, and the
/// element must be present in that revision's frozen `content->'elements'` array.
pub async fn published_model_element_revision_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    model_id: Uuid,
    element_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT r.id
           FROM model m
           JOIN revision r ON r.tenant_id = m.tenant_id AND r.id = m.published_revision_id
          WHERE m.tenant_id = $1 AND m.id = $2
            AND r.entity_type = 'model' AND r.entity_id = m.id
            AND r.status = 'published'
            AND EXISTS (
                SELECT 1
                  FROM jsonb_array_elements(
                           COALESCE(r.content->'elements', '[]'::jsonb)
                       ) AS element(value)
                 WHERE element.value->>'id' = $3
            )",
    )
    .bind(tenant.as_uuid())
    .bind(model_id)
    .bind(element_id.to_string())
    .fetch_optional(&mut *conn)
    .await
}

/// Whether the programme exists in the caller's tenant.
pub async fn programme_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    programme_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM programme WHERE tenant_id = $1 AND id = $2)")
        .bind(tenant.as_uuid())
        .bind(programme_id)
        .fetch_one(&mut *conn)
        .await
}

/// Whether the project exists in the caller's tenant.
pub async fn project_exists_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM project WHERE tenant_id = $1 AND id = $2)")
        .bind(tenant.as_uuid())
        .bind(project_id)
        .fetch_one(&mut *conn)
        .await
}

/// One campaign with its joined strategy set, programme, project, course of action and derived
/// lead counts (C-U4). Every count is computed by query; none is a stored column.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct CampaignJoinRow {
    /// Campaign row id.
    pub id: Uuid,
    /// Campaign name.
    pub name: String,
    /// The reviewed brief.
    pub brief: Value,
    /// The accountable marketing seat.
    pub accountable_seat: Uuid,
    /// `active | draft | archived`.
    pub status: String,
    /// The lead card created with the campaign, when one exists.
    pub lead_card_id: Option<Uuid>,
    /// The programme anchor.
    pub programme_id: Option<Uuid>,
    /// The project anchor.
    pub project_id: Option<Uuid>,
    /// The strategy set anchor.
    pub strategy_set_id: Option<Uuid>,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
    /// Joined strategy set subject.
    pub strategy_set_subject: Option<String>,
    /// Joined strategy set title.
    pub strategy_set_title: Option<String>,
    /// Joined strategy set programme anchor.
    pub strategy_set_programme_id: Option<Uuid>,
    /// Joined strategy set portfolio anchor.
    pub strategy_set_portfolio_id: Option<Uuid>,
    /// Joined programme name.
    pub programme_name: Option<String>,
    /// Joined project key.
    pub project_key: Option<String>,
    /// Joined project name.
    pub project_name: Option<String>,
    /// The course-of-action element the campaign realises.
    pub course_of_action_element_id: Option<Uuid>,
    /// The model that owns the course-of-action element.
    pub course_of_action_model_id: Option<Uuid>,
    /// The course-of-action element name.
    pub course_of_action_name: Option<String>,
    /// The course-of-action element kind.
    pub course_of_action_kind: Option<String>,
    /// Total leads of the campaign (derived).
    pub captured_leads: i64,
    /// Leads whose qualification marks `qualified: true` (derived).
    pub qualified_leads: i64,
    /// Leads with a `lead_handover` record (derived).
    pub handed_over_leads: i64,
}

const CAMPAIGN_JOIN_SELECT: &str = "SELECT c.id, c.name, c.brief, c.accountable_seat, c.status, \
        c.lead_card_id, c.programme_id, c.project_id, c.strategy_set_id, c.version, \
        c.created_at, c.updated_at, \
        ss.subject AS strategy_set_subject, ss.title AS strategy_set_title, \
        ss.programme_id AS strategy_set_programme_id, \
        ss.portfolio_id AS strategy_set_portfolio_id, \
        pr.name AS programme_name, pj.key AS project_key, pj.name AS project_name, \
        coa.element_id AS course_of_action_element_id, \
        coa.model_id AS course_of_action_model_id, \
        coa.name AS course_of_action_name, \
        coa.kind AS course_of_action_kind, \
        (SELECT count(*) FROM lead l \
          WHERE l.tenant_id = c.tenant_id AND l.campaign_id = c.id) AS captured_leads, \
        (SELECT count(*) FROM lead l \
           JOIN LATERAL ( \
               SELECT lq.band \
                 FROM lead_qualification lq \
                WHERE lq.tenant_id = l.tenant_id AND lq.card_id = l.card_id \
                ORDER BY lq.created_at DESC, lq.id DESC \
                LIMIT 1 \
           ) latest ON TRUE \
          WHERE l.tenant_id = c.tenant_id AND l.campaign_id = c.id \
            AND latest.band = 'qualified') AS qualified_leads, \
        (SELECT count(*) FROM lead l \
           JOIN lead_handover h ON h.tenant_id = l.tenant_id AND h.card_id = l.card_id \
          WHERE l.tenant_id = c.tenant_id AND l.campaign_id = c.id) AS handed_over_leads \
   FROM campaign c \
   LEFT JOIN strategy_set ss ON ss.tenant_id = c.tenant_id AND ss.id = c.strategy_set_id \
   LEFT JOIN programme pr ON pr.tenant_id = c.tenant_id AND pr.id = c.programme_id \
   LEFT JOIN project pj ON pj.tenant_id = c.tenant_id AND pj.id = c.project_id \
   LEFT JOIN LATERAL ( \
       SELECT e.id AS element_id, e.model_id, e.name, e.kind \
         FROM trace_link tl \
         JOIN model_element e ON e.tenant_id = tl.tenant_id AND e.id = tl.to_id \
         JOIN model m ON m.tenant_id = e.tenant_id AND m.id = e.model_id \
         JOIN revision r ON r.tenant_id = m.tenant_id AND r.id = m.published_revision_id \
        WHERE tl.tenant_id = c.tenant_id \
          AND tl.from_type = 'campaign' AND tl.from_id = c.id \
          AND tl.to_type = 'model_element' AND tl.kind = 'realises' \
          AND e.kind = 'course_of_action' \
          AND r.entity_type = 'model' AND r.entity_id = m.id \
          AND r.status = 'published' \
          AND EXISTS ( \
              SELECT 1 \
                FROM jsonb_array_elements( \
                         COALESCE(r.content->'elements', '[]'::jsonb) \
                     ) AS element(value) \
               WHERE element.value->>'id' = e.id::text \
          ) \
        ORDER BY tl.created_at DESC, tl.id DESC \
        LIMIT 1 \
   ) coa ON TRUE";

/// Read one campaign with its joins and derived lead counts in the caller's tenant.
pub async fn get_campaign_join_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    campaign_id: Uuid,
) -> Result<Option<CampaignJoinRow>, sqlx::Error> {
    let sql = format!("{CAMPAIGN_JOIN_SELECT} WHERE c.tenant_id = $1 AND c.id = $2");
    sqlx::query_as::<_, CampaignJoinRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(campaign_id)
        .fetch_optional(&mut *conn)
        .await
}

/// One page of the caller's campaigns with joins and derived lead counts, newest first.
pub async fn list_campaign_joins_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<CampaignJoinRow>, sqlx::Error> {
    let sql = format!(
        "{CAMPAIGN_JOIN_SELECT} \
          WHERE c.tenant_id = $1 \
            AND ($2::timestamptz IS NULL OR (c.created_at, c.id) < ($2::timestamptz, $3::uuid)) \
          ORDER BY c.created_at DESC, c.id DESC \
          LIMIT $4"
    );
    sqlx::query_as::<_, CampaignJoinRow>(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(cursor.map(|(at, _)| at))
        .bind(cursor.map(|(_, id)| id))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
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
